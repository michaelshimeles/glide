//! Timeline: ruler, clip track (slices), zoom track, mask track and camera
//! layout track.
//! Everything is drawn in playback time; edits are stored in source time.

use egui::{Color32, CornerRadius, Rect, Sense, Stroke, Ui, pos2, vec2};

use super::editor::{Editor, Selection, Tab};
use super::icons::Icon;
use super::rail;
use super::theme::{self, pal};
use crate::project::model::{LayoutKind, Mask, MaskKind, Zoom, ZoomMode};

const LABEL_H: f32 = theme::CAPTION_LINE_H;
pub(super) const RULER_GAP: f32 = 4.;
const PIN_H: f32 = 12.;
const RULER_TOP_INSET: f32 = PIN_H + 1.;
const DOT_Y: f32 = RULER_TOP_INSET + LABEL_H + 3.;
const RULER_H: f32 = DOT_Y + 4.;
const TRACK_H: f32 = 40.0;
const GUTTER: f32 = 104.0;
const GAP: f32 = theme::DETAIL_GAP;
const EDGE: f32 = 7.0;
/// Row of "data may be visible" warnings above the masks (only when any).
const WARN_H: f32 = 20.0;
const SPEECH_H: f32 = TRACK_H;
const HANDLE_HALF_W: f32 = 7.0;

pub(super) const MASK_ICON: Icon = Icon::EyeSlash;
pub(super) const CAMERA_ICON: Icon = rail::icon(Some(Tab::Camera));

const TRACKS: [(Icon, &str); 4] = [
    (rail::icon(Some(Tab::Background)), "Clip"),
    (rail::icon(Some(Tab::Animation)), "Zoom"),
    (MASK_ICON, "Mask"),
    (CAMERA_ICON, "Camera"),
];

fn track_label(ui: &Ui, x: f32, y: f32, icon: Icon, name: &str) {
    let color = pal(ui).secondary;
    icon.paint(ui, pos2(x + rail::ICON_SIZE / 2., y), rail::ICON_SIZE, color);
    ui.painter().text(pos2(x + 26., y), egui::Align2::LEFT_CENTER, name, theme::TypeRole::Compact.font(), color);
}

pub(super) fn fit_scale(width: f32, duration_ms: f64) -> f32 {
    (width - GUTTER).max(1.) * 1000. / duration_ms.max(1.) as f32
}

fn track_fill(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode { pal(ui).field } else { Color32::from_rgb(230, 230, 233) }
}

fn ruler_time(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn pin(painter: &egui::Painter, tip: egui::Pos2, radius: f32, color: Color32) {
    let center = tip - vec2(0., radius * 1.4);
    painter.circle_filled(center, radius, color);
    painter.add(egui::Shape::convex_polygon(vec![
        center + vec2(-radius * 0.71, radius * 0.7),
        center + vec2(radius * 0.71, radius * 0.7),
        tip,
    ], color, Stroke::NONE));
}

fn paint_playhead(painter: &egui::Painter, tracks: Rect, x: f32, radius: f32, stroke: Stroke) {
    let tip = pos2(x, tracks.top() + PIN_H);
    painter.vline(x, tip.y..=tracks.bottom() - 1.0, stroke);
    pin(painter, tip, radius, stroke.color);
}

fn cut_marker(ui: &Ui, tip: egui::Pos2, gap_ms: f64) {
    let radius = if gap_ms > 0. { 13. } else { 9. };
    pin(ui.painter(), tip, radius, theme::accent());
    let center = tip - vec2(0., radius * 1.4);
    if gap_ms > 0. {
        let label = if gap_ms < 100. { "<0.1s".into() }
            else if gap_ms < 10000. && gap_ms.round() % 1000. != 0. { format!("{:.1}s", gap_ms / 1000.) }
            else if gap_ms < 60000. { format!("{:.0}s", gap_ms / 1000.) }
            else { format!("{:.0}m", gap_ms / 60000.) };
        ui.painter().text(center - vec2(0., 5.), egui::Align2::CENTER_CENTER, label, theme::TypeRole::Micro.font(), theme::ON_YELLOW);
        Icon::Scissors.paint(ui, center + vec2(0., 5.), 11., theme::ON_YELLOW);
    } else {
        Icon::Scissors.paint(ui, center, 12., theme::ON_YELLOW);
    }
}

/// Ranges where content under a mask moved, in playback ms (cut parts
/// don't show).
fn warnings(ed: &Editor) -> Vec<(crate::exposure::Exposure, f64, f64)> {
    let map = &ed.preview.scene.map;
    ed.mask_watch
        .found
        .iter()
        .map(|e| (*e, map.to_playback_nearest(e.start), map.to_playback_nearest(e.end)))
        .filter(|(_, a, b)| b - a >= 1.0)
        .collect()
}

pub(super) fn panel_height(ed: &Editor, inset: f32) -> f32 {
    let tools = theme::CONTROL_H + 2. * inset + RULER_GAP;
    let tracks = if ed.rec.meta.camera.is_some() { 4. } else { 3. };
    let scrollbar = 6.;
    tools + RULER_H + tracks * (TRACK_H + GAP) + 4. + theme::DETAIL_GAP + extra_height(ed) + scrollbar
}

/// Extra height the timeline needs right now.
pub fn extra_height(ed: &Editor) -> f32 {
    let warnings = if warnings(ed).is_empty() { 0.0 } else { WARN_H + GAP };
    warnings + speech_height(ed) + voice_height(ed)
}

fn voice_height(ed: &Editor) -> f32 {
    if ed.project.timeline.voiceovers.is_empty() { 0.0 } else { TRACK_H + GAP }
}

fn speech_height(ed: &Editor) -> f32 {
    if ed.project.timeline.speech.is_empty() { 0.0 } else { SPEECH_H + GAP }
}

#[derive(Clone, Copy)]
enum Drag {
    SliceEdge { id: u64, left: bool, scale: f32 },
    Zoom { id: u64, part: Part, grab_src: f64, orig: (f64, f64) },
    Layout { id: u64, part: Part, grab_src: f64, orig: (f64, f64) },
    Mask { id: u64, part: Part, grab_src: f64, orig: (f64, f64) },
    VoiceOver { id: u64, grab_pb: f64, orig_pb: f64 },
    Playhead,
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Body,
    Left,
    Right,
}

fn speech_chip_rect(row: Rect, left: f32, width: f32) -> Rect {
    Rect::from_min_size(pos2(left, row.top() + 1.0), vec2(width, SPEECH_H - 2.0))
}

fn block(ui: &Ui, r: Rect, kind: Selection, selected: bool, disabled: bool, label: &str) {
    if !r.is_positive() || !ui.is_rect_visible(r) { return; }
    let colors = match (kind, ui.visuals().dark_mode) {
        (Selection::Slice(_), true) => (0x594526, 0xf1bb56, 0xfde4ac),
        (Selection::Slice(_), false) => (0xfff0cb, 0xa76b10, 0x65440e),
        (Selection::Zoom(_), true) => (0x453560, 0xb793ff, 0xe7daff),
        (Selection::Zoom(_), false) => (0xe6ddf9, 0x7b53c2, 0x493477),
        (Selection::Mask(_), true) => (0x573047, 0xff92c8, 0xffdeed),
        (Selection::Mask(_), false) => (0xfce0ed, 0xaf356f, 0x702346),
        (Selection::Layout(_), true) => (0x244b41, 0x76d9b5, 0xd2ffec),
        (Selection::Layout(_), false) => (0xd6f4e8, 0x238261, 0x19513d),
        (Selection::VoiceOver(_), true) => (0x263e60, 0x85baff, 0xd2e7ff),
        (Selection::VoiceOver(_), false) => (0xdbeafe, 0x3476bc, 0x204875),
        (Selection::None, _) => return,
    };
    paint_block(ui, r, colors, selected, disabled, label);
}

fn paint_block(ui: &Ui, r: Rect, (fill, stripe, ink): (u32, u32, u32), selected: bool, disabled: bool, label: &str) {
    let p = pal(ui);
    let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
    let painter = ui.painter();
    let background = if disabled { p.control } else { rgb(fill) };
    painter.rect_filled(r, 6, background);
    if selected {
        painter.rect_stroke(r, 6, Stroke::new(2., p.accent_line), egui::StrokeKind::Inside);
    }
    let visible = r.intersect(ui.clip_rect());
    if visible.width() >= 18. {
        let bar = Rect::from_center_size(visible.left_center() + vec2(10., 0.), vec2(3., (r.height()-4.).clamp(1.,16.)));
        painter.rect_filled(bar, 1.5, if disabled { p.tertiary } else { rgb(stripe) });
    }
    if visible.width() >= 44. && r.height() >= theme::CAPTION_LINE_H {
        let clip = visible.shrink2(vec2(5., 0.));
        let text = painter.with_clip_rect(clip).text(visible.left_center() + vec2(24., 0.),
            egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(12.), if disabled { p.secondary } else { rgb(ink) });
        if text.right() > clip.right() {
            let mut fade = clip.shrink2(vec2(0., 2.));
            fade.min.x = fade.right() - ((fade.right() - text.left()) * 0.6).min(16.);
            super::widgets::gradient_polygon(painter,
                [fade.left_top(), fade.right_top(), fade.right_bottom(), fade.left_bottom()],
                Color32::TRANSPARENT, background);
        }
    }
}

/// `v.clamp(lo, hi)`, or `keep` when the range is empty (an item already
/// shorter than the minimum length can't be resized further; `clamp` would
/// panic).
fn clamp_or(v: f64, lo: f64, hi: f64, keep: f64) -> f64 {
    if lo <= hi { v.clamp(lo, hi) } else { keep }
}

/// Narration plays at normal speed in the edited timeline, so drag in playback
/// space and only convert the final start back to the source clock.
fn move_voiceover(
    map: &crate::engine::timemap::TimeMap,
    voice: &mut crate::project::model::VoiceOver,
    grab_pb: f64,
    orig_pb: f64,
    pointer_pb: f64,
) {
    let pointer_pb = pointer_pb.clamp(0.0, map.duration());
    let grab_pb = grab_pb.clamp(0.0, map.duration());
    let start_pb = (orig_pb + pointer_pb - grab_pb).clamp(0.0, (map.duration() - voice.playback_ms()).max(0.0));
    voice.start = map.to_source(start_pb);
}

/// Greedy lane assignment so overlapping ranges don't cover each other.
fn lanes(ranges: &[(f64, f64)]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..ranges.len()).collect();
    order.sort_by(|&a, &b| ranges[a].0.total_cmp(&ranges[b].0));
    let mut ends: Vec<f64> = vec![];
    let mut out = vec![0; ranges.len()];
    for i in order {
        let (s, e) = ranges[i];
        let lane = ends.iter().position(|&end| end <= s).unwrap_or_else(|| {
            ends.push(f64::MIN);
            ends.len() - 1
        });
        ends[lane] = e;
        out[i] = lane;
    }
    out
}

/// The timeline before anything is recorded: the transport and tracks,
/// disabled and empty.
pub fn empty(ui: &mut Ui) {
    let p = pal(ui);
    super::transport::empty(ui);
    super::widgets::gap(ui, theme::ROW_GAP);
    let width = ui.available_width() - 4.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, RULER_H + 3.0 * (TRACK_H + GAP) + 4.0), Sense::hover());
    let painter = ui.painter_at(rect);
    for (i, (icon, name)) in TRACKS.into_iter().take(3).enumerate() {
        let r = Rect::from_min_size(pos2(rect.left()+GUTTER, rect.top() + RULER_H + 2.0 + i as f32 * (TRACK_H + GAP)), vec2(width-GUTTER, TRACK_H));
        painter.rect_filled(r, CornerRadius::same(6), track_fill(ui));
        track_label(ui, rect.left(), r.center().y, icon, name);
        if i == 0 {
            painter.text(r.center(), egui::Align2::CENTER_CENTER, "Your recording opens here when you stop", theme::TypeRole::Body.font(), p.secondary);
        }
    }
}

pub fn ui(ui: &mut Ui, ed: &mut Editor) {
    let p = pal(ui);
    let has_cam = ed.rec.meta.camera.is_some();
    let tracks = if has_cam { 4 } else { 3 };
    let warns = warnings(ed);
    let extra = if warns.is_empty() { 0.0 } else { WARN_H + GAP };
    let speech_h = speech_height(ed);
    let voice_h = voice_height(ed);
    let height = RULER_H + tracks as f32 * (TRACK_H + GAP) + 4.0 + extra + speech_h + voice_h;
    let dur = ed.duration().max(1.0);
    let mut area = ui.available_rect_before_wrap();
    let left = area.left();
    let top = area.top();
    let drag_id = ui.id().with("timeline-drag");
    let mut drag: Option<Drag> = ui.data(|d| d.get_temp(drag_id));
    // Trimming changes duration. Hold the ruler steady until the pointer is released.
    let scale = match drag {
        Some(Drag::SliceEdge { scale, .. }) => scale,
        _ if ed.px_per_sec > 0. => ed.px_per_sec,
        _ => fit_scale(area.width(), dur),
    };
    area.min.x += GUTTER;
    let width = (dur as f32 / 1000.0 * scale).max(area.width());
    let track_top = |i: usize| {
        RULER_H + 2. + speech_h + i as f32 * (TRACK_H + GAP) + if i >= 2 { extra } else { 0. }
    };
    for (i, (icon, name)) in TRACKS.into_iter().take(tracks).enumerate() {
        track_label(ui, left, top + track_top(i) + TRACK_H / 2., icon, name);
    }
    if speech_h > 0. {
        track_label(ui, left, top + RULER_H + 2. + SPEECH_H / 2., rail::icon(Some(Tab::Transcript)), "Speech");
    }
    if voice_h > 0. {
        track_label(ui, left, top + track_top(tracks) + TRACK_H / 2., rail::icon(Some(Tab::Audio)), "Voice-over");
    }
    let panel_clip = ui.clip_rect();
    let mut tracks_ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
    tracks_ui.set_clip_rect(area.intersect(panel_clip));
    egui::ScrollArea::horizontal().id_salt("timeline-scroll").auto_shrink(false).show_viewport(&mut tracks_ui, |ui, view| {
        let (rect, bg) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
        let px_per_ms = scale / 1000.0;
        let x_of = |pb: f64| rect.left() + pb as f32 * px_per_ms;
        let pb_of = |x: f32| ((x - rect.left()) / px_per_ms) as f64;
        let painter = ui.painter_at(rect);
        let map = ed.preview.scene.map.clone();

        // Ruler.
        let ruler = Rect::from_min_size(rect.min, vec2(width, RULER_H));
        let mut cuts = Vec::new();
        let mut restore = None;
        let mut last_cut = f32::NEG_INFINITY;
        for pair in map.links.windows(2) {
            let x = x_of(pair[1].pb_start);
            if x >= rect.left() + 13. && x <= rect.right() - 13. && x - last_cut >= 28. {
                // Off-screen cuts must not suppress a nearby visible marker.
                if x + 13. >= painter.clip_rect().left() && x - 13. <= painter.clip_rect().right() {
                    let tip = pos2(x, ruler.bottom() + 1.);
                    let gap = pair[1].src_start - pair[0].src_end;
                    cuts.push((tip, gap));
                    let side = if gap > 0. { 26. } else { 18. };
                    let target = Rect::from_center_size(tip - vec2(0., side * 0.6), vec2(side, side * 1.2));
                    let index = pair[1].slice;
                    if pair[0].slice.checked_add(1) == Some(index) {
                        let response = ui.interact(target, ui.id().with(("restore-cut", index)), Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(if gap > 0. { "Restore cut" } else { "Join clips with matching settings" });
                        if response.clicked() {
                            restore = Some(index);
                        }
                    }
                    last_cut = x;
                }
            }
        }
        let step = [1., 2., 5., 10., 15., 30., 60., 120., 300., 600., 1800., 3600.]
            .into_iter().find(|s| *s * scale >= 80.).unwrap_or_else(|| (80. / scale).ceil());
        let first = (view.left() / (step * scale)).floor().max(0.) as usize;
        let last = (view.right().min(width) / (step * scale)).ceil() as usize;
        let mut label_end = f32::NEG_INFINITY;
        for i in first..=last {
            let seconds = i as u64 * step as u64;
            let t = seconds as f64 * 1000.;
            if t > dur + 0.01 { break; }
            let x = x_of(t);
            let label = painter.layout_no_wrap(ruler_time(seconds), theme::TypeRole::SmallLabel.font(), p.secondary);
            let lx = (x-label.size().x/2.).min(ruler.right()-label.size().x).max(ruler.left());
            let bounds = Rect::from_min_size(pos2(lx, ruler.top() + RULER_TOP_INSET), label.size());
            if lx >= label_end && !cuts.iter().any(|(tip, _)| bounds.expand(16.).x_range().contains(tip.x)) {
                painter.circle_filled(pos2(x, ruler.top() + DOT_Y), 2., p.tertiary);
                label_end = lx + label.size().x + GAP;
                painter.galley(pos2(lx, ruler.top()+RULER_TOP_INSET), label, p.secondary);
            }
        }

        let track = |i: usize| {
            Rect::from_min_size(pos2(rect.left(), rect.top() + track_top(i)), vec2(width, TRACK_H))
        };
        let clip_row = track(0);
        let zoom_row = track(1);
        let mask_row = track(2);
        let layout_row = track(3);
        let track_bg = track_fill(ui);
        for r in [clip_row, zoom_row, mask_row].into_iter().chain(has_cam.then_some(layout_row)) {
            painter.rect_filled(r, CornerRadius::same(6), track_bg);
        }

        let pointer = ui.input(|i| i.pointer.interact_pos());
        let hit_pos = if bg.drag_started() { ui.input(|i| i.pointer.press_origin()).or(pointer) } else { pointer };
        let mut hover_cursor = None;
        let mut resize_edge = None;
        let mut hit = None;
        let mut speech_action = None;
        if speech_h > 0.0 {
            use super::speech::Action;
            let row = Rect::from_min_size(pos2(rect.left(), ruler.bottom()+2.), vec2(width,SPEECH_H));
            painter.rect_filled(row, CornerRadius::same(6), track_bg);
            let tl = &ed.project.timeline;
            let mut marks: Vec<_> = tl.speech.iter().enumerate().map(|(i,m)|
                (i, m, x_of(m.playback(tl, &map)))
            ).collect();
            marks.sort_by(|a,b|a.2.total_cmp(&b.2));
            for (k, &(i, mark, x)) in marks.iter().enumerate() {
                let next = marks.get(k+1).map_or(rect.right(), |m| m.2);
                let w = (next - x - 5.).clamp(21., 116.);
                let left = (x-1.).clamp(rect.left(), (rect.right()-w).max(rect.left()));
                let r = speech_chip_rect(row, left, w);
                let resp = ui.interact(r,ui.id().with(("speech-cut",i)),Sense::click())
                    .on_hover_text(format!("{} · {:.2} s\nClick to restore · Right-click to listen",mark.words,mark.saved_ms(tl)/1000.));
                let active = ed.speech.focus == Some(i) || resp.hovered();
                let color = theme::accent();
                painter.line_segment([pos2(x,row.bottom()), pos2(x,clip_row.bottom())], Stroke::new(2.,p.accent_line));
                painter.rect_filled(r,CornerRadius::same(5),if active {color} else {color.gamma_multiply(0.25)});
                let ink = if active {theme::ON_YELLOW} else {p.text};
                painter.text(pos2(r.left()+10.,r.center().y),egui::Align2::CENTER_CENTER,format!("{}",i+1),theme::TypeRole::Caption.font(),ink);
                if w >= 45. {
                    let label = mark.words.split_whitespace().next().unwrap_or("");
                    let suffix = if mark.words.contains(' ') { "…" } else { "" };
                    painter.with_clip_rect(r.shrink(3.)).text(pos2(r.left()+22.,r.center().y), egui::Align2::LEFT_CENTER,
                        format!("{label}{suffix}  −{:.1}s",mark.saved_ms(tl)/1000.),theme::TypeRole::Caption.font(),ink);
                }
                if resp.hovered() { hover_cursor = Some(egui::CursorIcon::PointingHand); }
                if resp.clicked() { speech_action = Some(Action::Restore(i)); }
                if resp.secondary_clicked() { speech_action = Some(Action::Listen(i)); }
            }
        }

        // Clip track: one block per kept slice.
        for l in &map.links {
            let r = Rect::from_min_max(pos2(x_of(l.pb_start) + 1.0, clip_row.top()), pos2(x_of(l.pb_end) - 1.0, clip_row.bottom()));
            let slice = ed.project.timeline.slices.get(l.slice).copied();
            let id = slice.map_or(0, |s| s.id);
            let selected = ed.selection == Selection::Slice(id);
            let mut label = format!("Screen  ·  {:.1} s", (l.pb_end-l.pb_start)/1000.);
            if (l.speed - 1.0).abs() > 1e-3 {
                label = format!("{}×  ·  {label}", l.speed);
            }
            if slice.is_some_and(|s| s.hide_cursor) {
                label.push_str(" · cursor hidden");
            }
            block(ui, r, Selection::Slice(id), selected, false, &label);
            if let Some(pos) = hit_pos
                && r.expand(2.0).contains(pos)
                && slice.is_some()
            {
                let near_l = (pos.x - r.left()).abs() < EDGE;
                let near_r = (pos.x - r.right()).abs() < EDGE;
                if near_l || near_r {
                    resize_edge = Some((r, near_l));
                }
                hit = Some((Selection::Slice(id), (near_l || near_r).then_some(Drag::SliceEdge { id, left: near_l, scale })));
            }
        }

        if voice_h > 0. {
            let row = track(tracks);
            painter.rect_filled(row, 6, track_bg);
            let voiceovers = ed.project.timeline.voiceovers.clone();
            let ranges: Vec<_> = voiceovers.iter().map(|vo| {
                let start = map.to_playback_nearest(vo.start);
                (start, (start + vo.playback_ms()).min(map.duration()))
            }).collect();
            let slots = lanes(&ranges);
            let lane_h = row.height() / (slots.iter().max().copied().unwrap_or(0) + 1) as f32;
            for (index, (vo, ((a, b), lane))) in voiceovers.iter().zip(ranges.into_iter().zip(slots)).enumerate() {
                if b <= a { continue; }
                let top = row.top() + lane as f32 * lane_h;
                let r = Rect::from_min_max(pos2(x_of(a) + 1., top), pos2(x_of(b) - 1., top + lane_h));
                let selected = ed.selection == Selection::VoiceOver(vo.id);
                let label = format!("Take {}  ·  {:.1} s", index + 1, (b - a) / 1000.);
                block(ui, r, Selection::VoiceOver(vo.id), selected, false, &label);
                if let Some(pos) = hit_pos
                    && r.expand2(vec2(2., 0.5)).contains(pos)
                {
                    hit = Some((Selection::VoiceOver(vo.id), Some(Drag::VoiceOver {
                        id: vo.id,
                        grab_pb: pb_of(pos.x),
                        orig_pb: map.to_playback_nearest(vo.start),
                    })));
                }
            }
        }

        // Zoom track.
        let zooms = ed.project.timeline.zooms.clone();
        for z in &zooms {
            let (a, b) = (map.to_playback_nearest(z.start), map.to_playback_nearest(z.end));
            if b <= a {
                continue;
            }
            let r = Rect::from_min_max(pos2(x_of(a) + 1.0, zoom_row.top()), pos2(x_of(b) - 1.0, zoom_row.bottom()));
            let selected = ed.selection == Selection::Zoom(z.id);
            let mode = match z.mode {
                ZoomMode::Auto => "Auto",
                ZoomMode::Manual { .. } => "Manual",
                ZoomMode::FollowMouse => "Cursor",
            };
            let scale = format!("{:.2}", z.scale);
            let scale = scale.trim_end_matches('0').trim_end_matches('.');
            let label = if r.width() < 150. { format!("{scale}× {mode}") } else { format!("{mode} zoom  ·  {scale}×") };
            block(ui, r, Selection::Zoom(z.id), selected, z.disabled, &label);
            if let Some(pos) = hit_pos
                && r.expand(2.0).contains(pos)
            {
                let part = if (pos.x - r.left()).abs() < EDGE {
                    Part::Left
                } else if (pos.x - r.right()).abs() < EDGE {
                    Part::Right
                } else {
                    Part::Body
                };
                if part != Part::Body {
                    resize_edge = Some((r, part == Part::Left));
                }
                hit = Some((Selection::Zoom(z.id), Some(Drag::Zoom { id: z.id, part, grab_src: map.to_source(pb_of(pos.x)), orig: (z.start, z.end) })));
            }
        }
        // Double-click empty zoom track to add a zoom there.
        if bg.double_clicked()
            && let Some(pos) = pointer
            && zoom_row.contains(pos)
            && !zooms.iter().any(|z| {
                let (a, b) = (map.to_playback_nearest(z.start), map.to_playback_nearest(z.end));
                pos.x >= x_of(a) && pos.x <= x_of(b)
            })
        {
            let (start, end) = ed.effect_range(pb_of(pos.x), 2500.);
            let scale = ed.project.style.default_zoom;
            let mut new_id = 0;
            ed.edit(|p| {
                let id = p.timeline.new_id();
                new_id = id;
                p.timeline.zooms.push(Zoom { id, start, end, scale, ..Default::default() });
            });
            hit = Some((Selection::Zoom(new_id), None));
        }

        // Mask track: overlapping masks stack in lanes.
        let masks = ed.project.timeline.masks.clone();
        let mask_lanes = lanes(&masks.iter().map(|m| (m.start, m.end)).collect::<Vec<_>>());
        let lane_count = mask_lanes.iter().copied().max().map_or(1, |n| n + 1) as f32;
        for (m, lane) in masks.iter().zip(&mask_lanes) {
            let (a, b) = (map.to_playback_nearest(m.start), map.to_playback_nearest(m.end));
            if b <= a {
                continue;
            }
            let lane_h = mask_row.height() / lane_count;
            let top = mask_row.top() + *lane as f32 * lane_h;
            let r = Rect::from_min_max(pos2(x_of(a) + 1.0, top + 0.5), pos2(x_of(b) - 1.0, top + lane_h - 0.5));
            let selected = ed.selection == Selection::Mask(m.id);
            let label = match m.kind {
                MaskKind::Blur => "Blur",
                MaskKind::Pixelate => "Pixelate",
                MaskKind::Highlight => "Highlight",
            };
            block(ui, r, Selection::Mask(m.id), selected, false, label);
            if let Some(pos) = hit_pos
                && r.expand2(vec2(2., 0.5)).contains(pos)
            {
                let part = if (pos.x - r.left()).abs() < EDGE {
                    Part::Left
                } else if (pos.x - r.right()).abs() < EDGE {
                    Part::Right
                } else {
                    Part::Body
                };
                if part != Part::Body {
                    resize_edge = Some((r, part == Part::Left));
                }
                hit = Some((Selection::Mask(m.id), Some(Drag::Mask { id: m.id, part, grab_src: map.to_source(pb_of(pos.x)), orig: (m.start, m.end) })));
            }
        }
        // "Data may be visible": content under a blur/pixelate mask moved.
        let warn_row = Rect::from_min_size(pos2(rect.left(), zoom_row.bottom() + GAP), vec2(width, WARN_H));
        let mut warning_clicked = None;
        for (i, (e, a, b)) in warns.iter().enumerate() {
            let r = Rect::from_min_max(pos2(x_of(*a) + 1.0, warn_row.top()), pos2((x_of(*b) - 1.0).max(x_of(*a) + 20.0), warn_row.bottom()));
            let resp = ui.interact(r, ui.id().with(("exposure", i)), Sense::click()).on_hover_text(
                "The content under this mask moved here, so what it was hiding may show. Click to cut this part.",
            );
            let amber = Color32::from_rgb(0xff, 0x9f, 0x0a);
            painter.rect_filled(r, CornerRadius::same(5), amber.gamma_multiply(if resp.hovered() { 0.95 } else { 0.75 }));
            let c = pos2(r.left() + 11.0, r.center().y);
            super::icons::Icon::TriangleExclamation.paint(ui, c, 16.0, Color32::WHITE);
            if r.width() >= 128.0 {
                painter.text(pos2(r.left() + 22.0, r.center().y), egui::Align2::LEFT_CENTER, "Data may be visible", theme::TypeRole::SmallLabel.font(), Color32::WHITE);
            }
            if resp.clicked() {
                warning_clicked = Some(*e);
            }
            if resp.hovered() {
                hover_cursor = Some(egui::CursorIcon::PointingHand);
            }
        }
        if let Some(e) = warning_clicked {
            ed.cut_exposure(e);
        }

        // Double-click empty mask track to add a mask there.
        if bg.double_clicked()
            && let Some(pos) = pointer
            && mask_row.contains(pos)
            && !masks.iter().any(|m| {
                let (a, b) = (map.to_playback_nearest(m.start), map.to_playback_nearest(m.end));
                pos.x >= x_of(a) && pos.x <= x_of(b)
            })
        {
            let (start, end) = ed.effect_range(pb_of(pos.x), 3000.);
            let mut new_id = 0;
            ed.edit(|p| {
                let id = p.timeline.new_id();
                new_id = id;
                p.timeline.masks.push(Mask { id, start, end, ..Default::default() });
            });
            hit = Some((Selection::Mask(new_id), None));
        }

        // Layout track.
        if has_cam {
            let layouts = ed.project.timeline.layouts.clone();
            let layout_lanes = lanes(&layouts.iter().map(|l| (l.start, l.end)).collect::<Vec<_>>());
            let lane_h = layout_row.height() / layout_lanes.iter().copied().max().map_or(1, |n| n + 1) as f32;
            for (l, lane) in layouts.iter().zip(layout_lanes) {
                let (a, b) = (map.to_playback_nearest(l.start), map.to_playback_nearest(l.end));
                if b <= a {
                    continue;
                }
                let top = layout_row.top() + lane as f32 * lane_h;
                let r = Rect::from_min_max(pos2(x_of(a) + 1.0, top + 0.5), pos2(x_of(b) - 1.0, top + lane_h - 0.5));
                let selected = ed.selection == Selection::Layout(l.id);
                let label = match l.kind {
                    LayoutKind::Both => "Screen + camera",
                    LayoutKind::ScreenOnly => "Screen only",
                    LayoutKind::CameraOnly => "Camera only",
                };
                block(ui, r, Selection::Layout(l.id), selected, false, label);
                if let Some(pos) = hit_pos
                    && r.expand2(vec2(2., 0.5)).contains(pos)
                {
                    let part = if (pos.x - r.left()).abs() < EDGE {
                        Part::Left
                    } else if (pos.x - r.right()).abs() < EDGE {
                        Part::Right
                    } else {
                        Part::Body
                    };
                    if part != Part::Body {
                        resize_edge = Some((r, part == Part::Left));
                    }
                    hit = Some((Selection::Layout(l.id), Some(Drag::Layout { id: l.id, part, grab_src: map.to_source(pb_of(pos.x)), orig: (l.start, l.end) })));
                }
            }
        }

        // Seek immediately on press, before egui's drag threshold is reached.
        // Effect bodies and trim handles own their drags.
        let scrub = hit.is_none() || matches!(hit, Some((Selection::Slice(_), None)));
        if scrub && bg.is_pointer_button_down_on() && bg.hovered()
            && ui.input(|i| i.pointer.primary_pressed()) && let Some(pos) = pointer
        {
            ed.seek(pb_of(pos.x));
        }
        if let Some((selection, target)) = hit {
            if bg.hovered() {
                hover_cursor.get_or_insert(egui::CursorIcon::PointingHand);
                if !matches!(selection, Selection::Slice(_) if ed.project.timeline.slices.len() <= 1) {
                    bg.clone().on_hover_text("Click to edit · Right-click to delete");
                }
            }
            if bg.clicked() || bg.secondary_clicked() || bg.drag_started() {
                ed.selection = selection;
                ui.ctx().request_repaint();
            }
            if matches!(selection, Selection::Slice(_)) && target.is_none() {
                if bg.clicked() && let Some(pos) = pointer {
                    ed.seek(pb_of(pos.x));
                }
                if bg.drag_started() {
                    drag = Some(Drag::Playhead);
                }
            } else if bg.drag_started() && drag.is_none() {
                drag = target;
            }
        } else if (bg.clicked() || bg.drag_started()) && drag.is_none() && let Some(pos) = pointer {
            ed.seek(pb_of(pos.x));
            if bg.drag_started() {
                drag = Some(Drag::Playhead);
            } else if !ruler.contains(pos) {
                ed.selection = Selection::None;
            }
        }
        let context_id = egui::Id::new("timeline-context-menu");
        if (bg.secondary_clicked() && hit.is_some())
            || egui::Popup::is_id_open(ui.ctx(), context_id)
        {
            super::widgets::context_menu_with_id(ui, &bg, context_id).show(|ui| {
                super::widgets::menu_contents(ui, super::widgets::CONTEXT_MENU_W);
                if ed.selection == Selection::None || super::inspector::menu_delete_action(ui, ed) {
                    ui.close();
                }
            });
        }

        // Apply an ongoing drag.
        if let (Some(d), Some(pos)) = (drag, pointer)
            && (bg.dragged() || (bg.drag_stopped() && matches!(d, Drag::Playhead)))
        {
            let src = map.to_source(pb_of(pos.x).clamp(0.0, map.duration()));
            let dur_src = ed.rec.meta.duration_ms;
            match d {
                Drag::Playhead => ed.seek(pb_of(pos.x)),
                Drag::SliceEdge { id, left, .. } => {
                    let raw = map.to_source(pb_of(pos.x).clamp(0.0, map.duration()));
                    let mut draft = ed.project.clone();
                    let slices = &mut draft.timeline.slices;
                    if let Some(i) = slices.iter().position(|s| s.id == id) {
                        let lo = if i > 0 { slices[i - 1].end } else { 0.0 };
                        let hi = if i + 1 < slices.len() { slices[i + 1].start } else { dur_src };
                        let s = &mut slices[i];
                        if left {
                            // Dragging a left edge past its current source start
                            // extends into the cut region before it.
                            let target = if pos.x < x_of(map.to_playback_nearest(s.start)) - 1.0 { s.start - (x_of(map.to_playback_nearest(s.start)) - pos.x) as f64 / px_per_ms as f64 * s.speed } else { raw };
                            s.start = clamp_or(target, lo, s.end - 200.0, s.start);
                        } else {
                            let target = if pos.x > x_of(map.to_playback_nearest(s.end)) + 1.0 { s.end + (pos.x - x_of(map.to_playback_nearest(s.end))) as f64 / px_per_ms as f64 * s.speed } else { raw };
                            s.end = clamp_or(target, s.start + 200.0, hi, s.end);
                        }
                    }
                    ed.commit(draft);
                }
                Drag::Zoom { id, part, grab_src, orig } => {
                    let delta = src - grab_src;
                    let mut draft = ed.project.clone();
                    if let Some(z) = draft.timeline.zooms.iter_mut().find(|z| z.id == id) {
                        match part {
                            Part::Body => {
                                let len = orig.1 - orig.0;
                                z.start = (orig.0 + delta).clamp(0.0, (dur_src - len).max(0.0));
                                z.end = z.start + len;
                            }
                            Part::Left => z.start = clamp_or(orig.0 + delta, 0.0, orig.1 - Zoom::MIN_LEN_MS / 2.0, orig.0),
                            Part::Right => z.end = clamp_or(orig.1 + delta, orig.0 + Zoom::MIN_LEN_MS / 2.0, dur_src, orig.1),
                        }
                    }
                    ed.commit(draft);
                }
                Drag::Mask { id, part, grab_src, orig } => {
                    let delta = src - grab_src;
                    let mut draft = ed.project.clone();
                    if let Some(m) = draft.timeline.masks.iter_mut().find(|m| m.id == id) {
                        match part {
                            Part::Body => {
                                let len = orig.1 - orig.0;
                                m.start = (orig.0 + delta).clamp(0.0, (dur_src - len).max(0.0));
                                m.end = m.start + len;
                            }
                            Part::Left => m.start = clamp_or(orig.0 + delta, 0.0, orig.1 - Mask::MIN_LEN_MS, orig.0),
                            Part::Right => m.end = clamp_or(orig.1 + delta, orig.0 + Mask::MIN_LEN_MS, dur_src, orig.1),
                        }
                    }
                    ed.commit(draft);
                }
                Drag::Layout { id, part, grab_src, orig } => {
                    let delta = src - grab_src;
                    let mut draft = ed.project.clone();
                    if let Some(l) = draft.timeline.layouts.iter_mut().find(|l| l.id == id) {
                        match part {
                            Part::Body => {
                                let len = orig.1 - orig.0;
                                l.start = (orig.0 + delta).clamp(0.0, (dur_src - len).max(0.0));
                                l.end = l.start + len;
                            }
                            Part::Left => l.start = clamp_or(orig.0 + delta, 0.0, orig.1 - 300.0, orig.0),
                            Part::Right => l.end = clamp_or(orig.1 + delta, orig.0 + 300.0, dur_src, orig.1),
                        }
                    }
                    ed.commit(draft);
                }
                Drag::VoiceOver { id, grab_pb, orig_pb } => {
                    let mut draft = ed.project.clone();
                    if let Some(v) = draft.timeline.voiceovers.iter_mut().find(|v| v.id == id) {
                        move_voiceover(&map, v, grab_pb, orig_pb, pb_of(pos.x));
                    }
                    ed.commit(draft);
                }
            }
        }
        if bg.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            drag = None;
        }
        ui.data_mut(|d| match drag {
            Some(v) => {
                d.insert_temp(drag_id, v);
            }
            None => {
                d.remove::<Drag>(drag_id);
            }
        });
        if let Some((r, left)) = resize_edge && bg.hovered() && drag.is_none() {
            let grip = Rect::from_center_size(
                pos2(if left { r.left() + 4. } else { r.right() - 4. }, r.center().y),
                vec2(6., (r.height() - 6.).clamp(3., 24.)),
            );
            painter.rect_filled(grip, 3, p.accent_line);
            painter.vline(grip.center().x, grip.top() + 3. ..=grip.bottom() - 3., Stroke::new(1., theme::ON_YELLOW));
            hover_cursor = Some(egui::CursorIcon::ResizeHorizontal);
        }
        if let Some(c) = hover_cursor {
            ui.ctx().set_cursor_icon(c);
        }

        // Playhead.
        let x = x_of(ed.playhead);
        // Let the handle use the panel inset at either end of the timeline.
        let viewport = painter.clip_rect();
        let mut head = painter.clone();
        head.set_clip_rect(viewport.expand2(vec2(HANDLE_HALF_W + 1., 0.)).intersect(panel_clip));
        if bg.hovered() && drag.is_none() && resize_edge.is_none()
            && let Some(pos) = ui.input(|i| i.pointer.hover_pos())
            && viewport.contains(pos) && pos.x <= x_of(map.duration()) && (pos.x - x).abs() > 1.
        {
            let hairline = Stroke::new(1. / ui.ctx().pixels_per_point(), p.secondary);
            paint_playhead(&head, rect, pos.x, 4., hairline);
        }
        if viewport.x_range().contains(x) {
            let hovered = bg.hovered() && pointer.is_some_and(|pos| ruler.contains(pos) && (pos.x - x).abs() <= HANDLE_HALF_W);
            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            let active = hovered || matches!(drag, Some(Drag::Playhead));
            paint_playhead(&head, rect, x, if active { 5. } else { 4. }, Stroke::new(1., p.accent_line));
        }
        // Keep the duration and scissors legible when the playhead crosses a cut.
        for (tip, gap) in cuts {
            cut_marker(ui, tip, gap);
        }
        if let Some(index) = restore {
            ed.edit(|project| {
                crate::engine::cleanup::review::restore_join(&mut project.timeline.slices, index);
            });
        } else if let Some(action)=speech_action { super::speech::perform(ed,action); }
        if ed.is_playing() || ed.speech.scroll_timeline {
            ed.speech.scroll_timeline=false;
            ui.scroll_to_rect(Rect::from_center_size(pos2(x, rect.center().y), vec2(200.0, 10.0)), None);
        }
    });
    ui.advance_cursor_after_rect(tracks_ui.min_rect());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_reserves_fixed_labels_for_short_and_long_recordings() {
        for seconds in [0.25, 3., 600., 7200.] {
            let scale = fit_scale(916., seconds * 1000.);
            assert!((scale * seconds as f32 + GUTTER - 916.).abs() < 0.01);
        }
    }

    #[test]
    fn ruler_dots_stay_on_ticks_at_both_edges() {
        let dir = std::env::temp_dir().join(format!("glide-ruler-edges-{}", std::process::id()));
        let path = dir.join("Edges.glide");
        crate::synth::write_package(&path, 2., 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        ed.px_per_sec = (720. - GUTTER) / 2.;
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(720., 360.))),
            ..Default::default()
        }, |panel| ui(panel, &mut ed));
        for x in [GUTTER, 720.] {
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Circle(circle) if circle.radius == 2.0
                    && (circle.center.x - x).abs() < 0.01
                    && (circle.center.y - DOT_Y).abs() < 0.01
            )), "missing ruler dot at tick {x}");
        }
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn timeline_hover_clip_scrub_and_cut_restore() {
        use egui::{Event, PointerButton, RawInput};
        let dir = std::env::temp_dir().join(format!("glide-scrub-{}", std::process::id()));
        let path = dir.join("Scrub.glide");
        crate::synth::write_package(&path, 2., 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        ed.px_per_sec = 200.;
        ed.seek(1000.);
        ed.split();
        ed.edit(|p| p.timeline.slices[0].end = 750.);
        let cut = ed.project.timeline.clone();
        ed.seek(0.);
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let frame = |ed: &mut Editor, events| crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(720., 360.))),
            events, ..Default::default()
        }, |panel| ui(panel, ed));
        let button = |pos, pressed| Event::PointerButton {
            pos, pressed, button: PointerButton::Primary, modifiers: egui::Modifiers::NONE,
        };
        frame(&mut ed, vec![]);
        let clip = pos2(GUTTER + 80., RULER_H + 22.);
        let near = pos2(GUTTER + 8., PIN_H);
        let out = frame(&mut ed, vec![Event::PointerMoved(near)]);
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::LineSegment { points, .. }
            if points[0] == near && points[1].y > RULER_H)));
        frame(&mut ed, vec![Event::PointerMoved(clip), button(clip, true)]);
        assert!((ed.playhead - 400.).abs() < 0.01);
        frame(&mut ed, vec![button(clip, false)]);
        assert!((ed.playhead - 400.).abs() < 0.01);
        let to = clip + vec2(40., 0.);
        frame(&mut ed, vec![button(clip, true)]);
        frame(&mut ed, vec![Event::PointerMoved(to)]);
        frame(&mut ed, vec![button(to, false)]);
        assert!((ed.playhead - 600.).abs() < 0.01);
        let edge = pos2(GUTTER + 146., clip.y);
        let out = frame(&mut ed, vec![Event::PointerMoved(edge)]);
        assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::ResizeHorizontal);
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r)
            if r.rect.contains(edge) && r.rect.width() <= 8. && r.rect.height() >= 16.)));
        let pin = pos2(GUTTER + 150., RULER_H - 17.);
        frame(&mut ed, vec![Event::PointerMoved(pin), button(pin, true)]);
        frame(&mut ed, vec![button(pin, false)]);
        assert_eq!(ed.project.timeline.slices.len(), 1);
        assert_eq!(ed.duration(), 2000.);
        ed.undo();
        assert_eq!(ed.project.timeline, cut);
        ed.edit(|p| {
            p.timeline.slices[1].speed = 2.;
            p.timeline.speech.push(crate::project::model::SpeechMark {
                voice_id: None, start: 750., end: 1000., words: "um".into(),
            });
        });
        let speech = ed.project.timeline.clone();
        frame(&mut ed, vec![]);
        let chip = pos2(GUTTER + 165., RULER_H + 20.);
        frame(&mut ed, vec![Event::PointerMoved(chip), button(chip, true)]);
        frame(&mut ed, vec![button(chip, false)]);
        assert!(ed.project.timeline.speech.is_empty());
        assert_eq!(ed.project.timeline.slices[0].end, 1000.);
        assert_eq!(ed.project.timeline.slices[1].speed, 2.);
        ed.undo();
        assert_eq!(ed.project.timeline, speech);
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn overlapping_blocks_select_without_seeking_and_delete_from_the_timeline() {
        use egui::{Event, PointerButton, RawInput};
        let dir = std::env::temp_dir().join(format!("glide-track-click-{}", std::process::id()));
        let path = dir.join("Tracks.glide");
        crate::synth::write_package(&path, 2., 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        ed.rec.meta.camera = Some(ed.rec.meta.screen.clone());
        ed.px_per_sec = 100.;
        ed.seek(ed.duration());
        ed.add_mask();
        let first_mask = ed.selection;
        ed.seek(0.);
        ed.add_mask();
        let second_mask = ed.selection;
        ed.add_camera_layout();
        let first_layout = ed.selection;
        ed.add_camera_layout();
        let second_layout = ed.selection;
        let voice_id = ed.project.timeline.new_id();
        ed.project.timeline.voiceovers.push(crate::project::model::VoiceOver {
            id: voice_id, file: "test.wav".into(), start: 0.0, duration: 1500.0, ..Default::default()
        });
        let voiceover = Selection::VoiceOver(voice_id);
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let frame = |ed: &mut Editor, events| crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(720., 360.))),
            events,
            ..Default::default()
        }, |panel| ui(panel, ed));
        let click = |ed: &mut Editor, pos, button| {
            let event = |pressed| Event::PointerButton { pos, button, pressed, modifiers: egui::Modifiers::NONE };
            frame(ed, vec![Event::PointerMoved(pos), event(true)]);
            frame(ed, vec![event(false)]);
        };
        for ms in [0., 1000., 1120.] {
            ed.seek(ms);
            let output = frame(&mut ed, vec![]);
            for label in ["0:00", "0:01"] {
                assert!(output.shapes.iter().any(|s| matches!(&s.shape,
                    egui::Shape::Text(t) if t.galley.text() == label
                        && t.pos.y >= RULER_TOP_INSET
                        && t.pos.y + t.galley.size().y <= RULER_TOP_INSET + LABEL_H
                )), "ruler label {label} missing, outside its inset, or overlapping the handle at {ms} ms");
            }
        }
        ed.seek(0.);
        let hover = pos2(GUTTER + 100., RULER_TOP_INSET + LABEL_H / 2.);
        let output = frame(&mut ed, vec![Event::PointerMoved(hover)]);
        assert_eq!(ed.playhead, 0.);
        assert!(output.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Text(t) if t.galley.text() == "0:01" && Rect::from_min_size(t.pos, t.galley.size()).contains(hover))));
        for x in [GUTTER, hover.x] {
            assert!(output.shapes.iter().any(|s| matches!(&s.shape,
                egui::Shape::LineSegment { points, stroke } if stroke.width == 1.
                    && (points[0].x - x).abs() < 0.01 && points[0].y == PIN_H && points[1].y - points[0].y > TRACK_H
            )), "missing timeline guide at {x}");
        }
        assert!(output.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Circle(c) if c.radius == 2. && c.center == pos2(GUTTER + 100., DOT_Y))));
        for (row, lane, expected, label) in [
            (2, 0, first_mask, "Delete mask"), (2, 1, second_mask, "Delete mask"),
            (3, 0, first_layout, "Delete camera layout"), (3, 1, second_layout, "Delete camera layout"),
            (4, 0, voiceover, "Delete voice-over"),
        ] {
            let y = RULER_H + 2. + row as f32 * (TRACK_H + GAP) + (lane as f32 + 0.5) * TRACK_H / 2.;
            let pos = pos2(GUTTER + 90., y);
            ed.selection = Selection::None;
            click(&mut ed, pos, PointerButton::Primary);
            assert_eq!(ed.selection, expected);
            assert_eq!(ed.playhead, 0.);
            ed.selection = Selection::None;
            click(&mut ed, pos, PointerButton::Secondary);
            assert_eq!(ed.selection, expected);
            let out = frame(&mut ed, vec![]);
            let delete = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() / 2.),
                _ => None,
            }).expect("contextual delete");
            let before = ed.project.timeline.clone();
            click(&mut ed, delete, PointerButton::Primary);
            assert_eq!(ed.selection, Selection::None);
            assert_ne!(ed.project.timeline, before);
            ed.undo();
            assert_eq!(ed.project.timeline, before);
            frame(&mut ed, vec![]);
        }
        let center = pos2(GUTTER + 90., RULER_H + 2. + 4.0 * (TRACK_H + GAP) + TRACK_H / 2.);
        let press = |pressed, pos| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        ed.selection = Selection::None;
        frame(&mut ed, vec![Event::PointerMoved(center)]);
        frame(&mut ed, vec![Event::PointerMoved(center), press(true, center)]);
        frame(&mut ed, vec![Event::PointerMoved(pos2(center.x + 20., center.y))]);
        frame(&mut ed, vec![Event::PointerMoved(pos2(center.x + 50., center.y))]);
        frame(&mut ed, vec![Event::PointerMoved(pos2(center.x + 50., center.y)), press(false, pos2(center.x + 50., center.y))]);
        assert_eq!(ed.selection, voiceover);
        assert_eq!(ed.project.timeline.voiceovers[0].start, 500.0);
        assert_eq!(ed.project.timeline.voiceovers[0].duration, 1500.0);
        ed.selection = Selection::None;
        ed.project.timeline.voiceovers.clear();
        let baseline = extra_height(&ed);
        ed.project.timeline.voiceovers.push(crate::project::model::VoiceOver { duration: 2000., ..Default::default() });
        assert_eq!(extra_height(&ed), baseline + TRACK_H + GAP);
        ed.mask_watch.found.push(crate::exposure::Exposure { mask: 1, start: 100., end: 700. });
        assert_eq!(extra_height(&ed), baseline + TRACK_H + GAP + WARN_H + GAP);
        ed.selection = Selection::Slice(ed.project.timeline.slices[0].id);
        let output = frame(&mut ed, vec![]);
        let label_y = |prefix: &str| output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(t) if t.galley.text().starts_with(prefix) => Some(t.pos.y),
            _ => None,
        }).unwrap();
        assert!((label_y("Voice-over") - label_y("Take 1  ·")).abs() < 1.);
        assert_eq!(output.shapes.iter().filter(|shape| matches!(&shape.shape,
            egui::Shape::Text(text) if text.galley.text() == "Voice-over"
        )).count(), 1, "Voice-over track label is duplicated");
        ed.mask_watch.found.clear();
        ed.seek(1000.);
        ed.split();
        ed.edit(|p| {
            p.timeline.slices[0].end = 500.;
            p.timeline.slices[1].start = 1500.;
        });
        let output = frame(&mut ed, vec![]);
        assert!(output.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
            if t.galley.text() == "1s" && (t.pos.x + t.galley.size().x / 2. - GUTTER - 50.).abs() < 1.)));
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_truncated_block_labels_fade() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for (width, truncated) in [(50., true), (220., false)] {
            let output = crate::app::test_frame(&ctx, Default::default(), |ui| {
                let rect = Rect::from_min_size(pos2(10., 10.), vec2(width, TRACK_H));
                block(ui, rect, Selection::Layout(1), true, false, "Camera only");
            });
            let faded = output.shapes.iter().any(|s| matches!(&s.shape,
                egui::Shape::Mesh(m) if m.vertices.len() == 4
                    && m.vertices[0].color == Color32::TRANSPARENT
                    && m.vertices[1].color.a() == 255
                    && m.vertices[1].pos.x == 10. + width - 5.
            ));
            assert_eq!(faded, truncated);
        }
    }

    #[test]
    fn speech_chips_match_the_standard_track_row() {
        let row = Rect::from_min_size(pos2(20., 40.), vec2(200., SPEECH_H));
        let chip = speech_chip_rect(row, 24., 80.);
        assert_eq!(SPEECH_H, TRACK_H);
        assert_eq!(chip.height(), TRACK_H - 2.);
        assert_eq!(chip.top(), row.top() + 1.);
        assert_eq!(chip.bottom(), row.bottom() - 1.);
    }

    #[test]
    fn ruler_inset_leaves_clearance() {
        let ruler = Rect::from_min_size(pos2(0., 10.), vec2(200., RULER_H));
        let label_bottom = ruler.top() + RULER_TOP_INSET + LABEL_H;
        let first_track_top = ruler.bottom() + 2.;
        assert!(PIN_H < RULER_TOP_INSET);
        assert!(label_bottom < ruler.top() + DOT_Y - 2.);
        assert_eq!(first_track_top - (ruler.top() + DOT_Y + 2.), theme::DETAIL_GAP);
        assert!(RULER_GAP + first_track_top - ruler.top() <= 42.);
        assert!(ruler.bottom() + 1. - 2.4 * 13. >= ruler.top());
        assert_eq!(ruler_time(70), "1:10");
    }

    #[test]
    fn visible_cut_markers_do_not_depend_on_offscreen_neighbors() {
        use crate::project::model::Slice;
        use egui::scroll_area::State as ScrollState;

        let dir = std::env::temp_dir().join(format!("glide-ruler-scroll-{}", std::process::id()));
        let path = dir.join("Scroll.glide");
        crate::synth::write_package(&path, 4., 160, 90).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        ed.edit(|p| {
            p.timeline.slices = [
                Slice { id: 1, start: 0., end: 500., ..Default::default() },
                Slice { id: 2, start: 1000., end: 1270., ..Default::default() },
                Slice { id: 3, start: 2000., end: 4000., ..Default::default() },
            ].into();
        });
        assert_eq!(ed.duration(), 2770.);
        ed.px_per_sec = 100.;
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(264., 360.))),
            ..Default::default()
        }, |panel| {
            // Put the first cut at x=90, just outside the viewport starting at
            // x=104, and the second at x=117, fully visible 27 points later.
            let id = panel.id()
                .with(egui::IdSalt::new("child"))
                .with(egui::IdSalt::new("timeline-scroll"));
            let mut scroll = ScrollState::load(panel.ctx(), id).unwrap_or_default();
            scroll.offset.x = 64.;
            scroll.store(panel.ctx(), id);
            ui(panel, &mut ed);
        });
        let marker_at = |x: f32| output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Circle(circle) if circle.radius == 13. && (circle.center.x - x).abs() < 0.01
        ));
        let markers: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Circle(circle) if circle.radius == 13. => Some(circle.center),
            _ => None,
        }).collect();
        assert!(!marker_at(90.), "the off-screen marker should not be painted: {markers:?}");
        assert!(marker_at(117.), "an off-screen cut hid the nearby visible cut marker: {markers:?}");
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn clamp_or_never_panics() {
        assert_eq!(super::clamp_or(5.0, 0.0, 3.0, 9.0), 3.0);
        assert_eq!(super::clamp_or(5.0, 4.0, 3.0, 9.0), 9.0);
    }

    #[test]
    fn voiceover_drag_uses_playback_time_across_cuts_and_speed_changes() {
        use crate::engine::timemap::TimeMap;
        use crate::project::model::{Slice, VoiceOver};

        let slices = [
            Slice { start: 0.0, end: 1000.0, ..Default::default() },
            Slice { start: 2000.0, end: 5000.0, ..Default::default() },
        ];
        let map = TimeMap::new(&slices, 5000.0);
        assert_eq!(map.duration(), 4000.0);
        let mut voice = VoiceOver { start: 500.0, duration: 500.0, ..Default::default() };
        super::move_voiceover(&map, &mut voice, 600.0, 500.0, 1600.0);
        assert_eq!(voice.start, 2500.0);
        assert_eq!(map.to_playback_nearest(voice.start), 1500.0);
        super::move_voiceover(&map, &mut voice, 600.0, 500.0, 9000.0);
        assert_eq!(map.to_playback_nearest(voice.start), 3500.0);
        assert!(map.to_playback_nearest(voice.start) + voice.playback_ms() <= map.duration());
        super::move_voiceover(&map, &mut voice, 9000.0, 500.0, 9000.0);
        assert_eq!(voice.start, 500.0, "an out-of-range grab must not jump");

        let slices = [
            Slice { start: 0.0, end: 1000.0, speed: 2.0, ..Default::default() },
            Slice { start: 1000.0, end: 5000.0, ..Default::default() },
        ];
        let map = TimeMap::new(&slices, 5000.0);
        let mut voice = VoiceOver { start: 500.0, duration: 400.0, ..Default::default() };
        super::move_voiceover(&map, &mut voice, 300.0, 250.0, 800.0);
        assert_eq!(voice.start, 1250.0);
        assert_eq!(map.to_playback_nearest(voice.start), 750.0);
    }

    #[test]
    fn overlapping_ranges_get_separate_lanes() {
        assert_eq!(super::lanes(&[(0.0, 5.0), (1.0, 2.0), (5.0, 6.0), (1.5, 7.0)]), vec![0, 1, 0, 2]);
    }
}
