//! Controls shared by recording setup and the editor inspectors.
use super::{
    theme::{self, pal},
    widgets,
};
use egui::{Align2, Color32, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use std::ops::RangeInclusive;

const ROW: f32 = theme::CONTROL_H;
const GAP: f32 = theme::ROW_GAP;
pub const WIDTH: f32 = theme::PANEL_W - 41.;

pub fn begin(ui: &mut Ui) {
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    ui.set_max_width(ui.available_width().min(WIDTH));
}

fn block(ui: &mut Ui, height: f32) -> Rect {
    ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover()).0
}

fn text(ui: &Ui, rect: Rect, align: Align2, label: &str, font: FontId, color: Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(label.into(), font.clone(), color);
    job.sections[0].format.extra_letter_spacing = if font.size == 11. {
        0.
    } else if matches!(font.family, egui::FontFamily::Name(_)) && label.starts_with(|c: char| c.is_ascii_digit()) {
        0.125
    } else if font == theme::semibold(13.) {
        0.
    } else {
        0.045
    };
    if let Some(raw) = label.strip_suffix('×') {
        let split = egui::text::ByteIndex(raw.len());
        job.sections[0].byte_range.end = split;
        job.sections.push(egui::text::LayoutSection {
            leading_space: 0.,
            byte_range: split..egui::text::ByteIndex(label.len()),
            format: egui::TextFormat::simple(FontId::proportional(13.), color),
        });
    }
    job.wrap.max_width = rect.width().max(1.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let at = align.align_size_within_rect(galley.size(), rect);
    ui.painter().galley(at.min, galley, color);
}

fn label(ui: &Ui, rect: Rect, title: &str, bold: bool) {
    text(ui, rect, Align2::LEFT_CENTER, title, if bold { theme::semibold(13.) } else { FontId::proportional(13.) }, pal(ui).text);
}

pub fn heading(ui: &mut Ui, title: &str) {
    let rect = block(ui, 15.);
    label(ui, rect, title, true);
}

pub fn title(ui: &mut Ui, name: &str) {
    let row = block(ui, 18.);
    label(ui, row, name, true);
}

pub fn section(ui: &mut Ui, name: &str) {
    divider(ui);
    title(ui, name);
}

pub fn action(ui: &mut Ui, name: &str) -> Response {
    ui.add_sized(
        [ui.available_width(), ROW],
        egui::Button::new(egui::RichText::new(name).size(13.)).fill(pal(ui).control).stroke(Stroke::NONE).corner_radius(7),
    )
}

fn row_icon(ui: &mut Ui, row: Rect, name: &str, icon: widgets::Icon, size: egui::Vec2, icon_size: f32) -> Response {
    let rect = Rect::from_center_size(row.right_center() - vec2(size.x / 2., 0.), size);
    let response = ui.interact(rect, ui.id().with(name), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if response.hovered() {
        ui.painter().rect_filled(rect, 5, pal(ui).hover);
    }
    icon.paint(ui, rect.center(), icon_size, pal(ui).text);
    focus(ui, &response);
    response.on_hover_text(name)
}

pub fn reset_heading(ui: &mut Ui, name: &str) -> bool {
    let row = block(ui, 18.);
    label(ui, row, name, true);
    row_icon(ui, row, "Reset crop", widgets::Icon::ArrowRotateLeft, vec2(18., 18.), 12.).clicked()
}

pub fn timing(ui: &mut Ui, start: f64, end: f64, delete: &str) -> Response {
    let row = block(ui, ROW);
    label(ui, row.with_max_x(row.right() - 28.), &format!("{} – {}", widgets::fmt_time(start), widgets::fmt_time(end)), false);
    row_icon(ui, row, delete, widgets::Icon::Trash, vec2(22., row.height()), 16.)
}

pub fn divider(ui: &mut Ui) {
    ui.add_space(16. - GAP);
    let rect = block(ui, 1.);
    ui.painter().rect_filled(rect, 0, pal(ui).separator);
    ui.add_space(16. - GAP);
}

fn focus(ui: &Ui, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(response.rect, 6, Stroke::new(1.5, pal(ui).accent_line), StrokeKind::Inside);
    }
}

pub fn switch(ui: &mut Ui, title: &str, value: &mut bool, bold: bool) -> Response {
    let (row, mut response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, title));
    label(ui, row.with_max_x(row.right() - 42.), title, bold);
    let pill = Rect::from_center_size(row.right_center() - vec2(18., 0.), vec2(34., 20.));
    let (fill, edge, thumb) = if *value {
        (theme::accent(), Color32::from_rgb(255, 221, 68), Color32::from_rgb(33, 28, 9))
    } else {
        (Color32::from_rgb(74, 74, 77), Color32::from_rgb(89, 89, 92), Color32::WHITE)
    };
    ui.painter().rect(pill, 10, fill, Stroke::new(1., edge), StrokeKind::Inside);
    if response.hovered() {
        ui.painter().rect_filled(pill, 10, pal(ui).hover);
    }
    ui.painter().circle_filled(pill.center() + vec2(if *value { 7. } else { -7. }, 0.), 8., thumb);
    focus(ui, &response);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn toggle_row(ui: &mut Ui, title: &str, value: &mut bool) -> bool {
    switch(ui, title, value, false).changed()
}

pub fn trailing(ui: &mut Ui, title: &str, width: f32) -> Rect {
    let row = block(ui, ROW);
    let x = row.right() - width;
    label(ui, row.with_max_x(x - GAP), title, false);
    row.with_min_x(x)
}

pub fn segments<T: Copy + PartialEq>(ui: &mut Ui, title: &str, value: &mut T, options: &[(T, &str)]) {
    icon_segments(ui, title, value, options, |ui, center, _, name| icon(ui, center, name));
}

pub fn icon_segments<T: Copy + PartialEq>(
    ui: &mut Ui,
    title: &str,
    value: &mut T,
    options: &[(T, &str)],
    paint: impl Fn(&Ui, egui::Pos2, T, &str),
) {
    let tall = title.is_empty();
    let track = if tall { block(ui, 66.) } else { trailing(ui, title, 128.) };
    let p = pal(ui);
    ui.painter().rect_filled(track, 8, p.field);
    let pitch = (track.width() - 2.) / options.len() as f32;
    let responses: Vec<_> = options
        .iter()
        .enumerate()
        .map(|(i, &(v, name))| {
            let rect = Rect::from_min_size(track.min + vec2(2. + pitch * i as f32, 2.), vec2(pitch - 2., track.height() - 4.));
            let response = ui.interact(rect, ui.id().with((title, name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.clicked() {
                *value = v;
            }
            response
        })
        .collect();
    for (&(v, name), response) in options.iter().zip(responses) {
        let rect = response.rect;
        let active = *value == v;
        response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, active, name));
        if active {
            let (fill, edge) = if ui.visuals().dark_mode {
                (Color32::from_rgb(92, 92, 96), Color32::from_rgb(108, 108, 112))
            } else {
                (p.separator, p.control_border)
            };
            ui.painter().rect(rect, 6, fill, Stroke::new(0.5, edge), StrokeKind::Inside);
        } else if response.hovered() {
            ui.painter().rect_filled(rect, 6, p.hover);
        }
        focus(ui, &response);
        if tall {
            paint(ui, rect.center() - vec2(0., 9.), v, name);
        }
        text(
            ui,
            rect.translate(vec2(0., if tall { 13. } else { 0. })),
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(if tall { 11. } else { 13. }),
            p.text,
        );
    }
}

fn icon(ui: &Ui, center: egui::Pos2, name: &str) {
    use widgets::Icon;
    let glyph = match name {
        "Display" | "Screen" => Some(Icon::Desktop),
        "Window" => Some(Icon::Window),
        "Area" => Some(Icon::Crop),
        "iPhone/iPad" => Some(Icon::Mobile),
        "Camera" => Some(Icon::VideoCamera),
        "Both" => Some(Icon::Images),
        "Auto" => Some(Icon::Robot),
        "Manual" => Some(Icon::Hand),
        "Cursor" => Some(Icon::Cursor),
        _ => None,
    };
    if let Some(glyph) = glyph {
        glyph.paint(ui, center, 16., pal(ui).text);
        return;
    }
    let painter = ui.painter();
    let stroke = Stroke::new(1.5, pal(ui).text);
    let size = match name {
        "Custom" => vec2(28., 16.),
        "Circle" | "Squircle" => vec2(16., 16.),
        _ => vec2(14., 8.),
    };
    let rect = Rect::from_center_size(center, size);
    let radius = match name {
        "Circle" => 8,
        "Squircle" => 5,
        "Custom" => 3,
        _ => 0,
    };
    painter.rect_stroke(rect, radius, stroke, StrokeKind::Middle);
}

pub fn dropdown<T: Clone + PartialEq, S: AsRef<str>>(ui: &mut Ui, title: &str, value: &mut T, options: &[(T, S)]) -> bool {
    let current = options.iter().find(|(v, _)| v == value).map_or("Unavailable", |(_, s)| s.as_ref());
    let rect = if title.is_empty() { block(ui, ROW) } else { trailing(ui, title, 172.) };
    menu(ui, rect, title, current, |ui| {
        egui::ScrollArea::vertical()
            .max_height(320.)
            .show(ui, |ui| {
                for (v, name) in options {
                    if widgets::menu_item(ui, name.as_ref(), v == value).on_hover_text(name.as_ref()).clicked() {
                        *value = v.clone();
                        ui.close();
                        return true;
                    }
                }
                false
            })
            .inner
    })
}

fn field_surface(ui: &Ui, rect: Rect, outlined: bool) {
    let p = pal(ui);
    let edge = if ui.visuals().dark_mode { Color32::from_rgb(56, 56, 58) } else { p.control_border };
    let stroke = if outlined { Stroke::new(1., edge) } else { Stroke::NONE };
    ui.painter().rect(rect, 7, p.control, stroke, StrokeKind::Inside);
}

fn menu(ui: &mut Ui, rect: Rect, title: &str, current: &str, contents: impl FnOnce(&mut Ui) -> bool) -> bool {
    let p = pal(ui);
    let response = ui.interact(rect, ui.next_auto_id(), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    ui.skip_ahead_auto_ids(1);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, format!("{title} {current}")));
    field_surface(ui, rect, true);
    if response.hovered() {
        ui.painter().rect_filled(rect, 7, p.hover);
    }
    focus(ui, &response);
    label(ui, rect.with_min_x(rect.left() + 8.).with_max_x(rect.right() - 28.), current, false);
    let c = rect.right_center() - vec2(16., 0.);
    let width = rect.width().max(172.);
    let popup = widgets::menu_popup_sized(ui, &response, width);
    widgets::chevron(ui, c, 12., p.text, popup.is_open() != response.clicked());
    let changed = popup
        .show(|ui| {
            widgets::menu_contents(ui, width);
            contents(ui)
        })
        .is_some_and(|r| r.inner);
    response.on_hover_text(current);
    changed
}

pub fn pair(ui: &mut Ui) -> [Rect; 2] {
    let row = block(ui, ROW);
    [row.with_max_x(row.center().x - 4.), row.with_min_x(row.center().x + 4.)]
}

pub fn number(ui: &mut Ui, rect: Rect, title: &str, v: &mut f64, range: RangeInclusive<f64>, step: f64, unit: &str) -> bool {
    number_field(ui, rect, (title, title), v, range, step, unit)
}

pub fn number_field(
    ui: &mut Ui,
    rect: Rect,
    (title, name): (&str, &str),
    v: &mut f64,
    range: RangeInclusive<f64>,
    step: f64,
    unit: &str,
) -> bool {
    let p = pal(ui);
    let centered = title.is_empty();
    field_surface(ui, rect, centered);
    let font = if centered { FontId::proportional(13.) } else { FontId::new(13., egui::FontFamily::Name("medium".into())) };
    let old = *v;
    let id = ui.auto_id_with((name, unit));
    ui.skip_ahead_auto_ids(1);
    let edit_id = id.with("edit");
    let snap = |n: f64| {
        if n <= *range.start() || n >= *range.end() { n.clamp(*range.start(), *range.end()) }
        else { ((n / step).round() * step).clamp(*range.start(), *range.end()) }
    };
    let draft = ui.data_mut(|d| d.remove_temp::<(String, String)>(edit_id));
    let response = if let Some((initial, mut draft)) = draft {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        let edit = egui::TextEdit::singleline(&mut draft)
            .id(edit_id)
            .font(font)
            .desired_width(rect.width())
            .min_size(rect.size())
            .vertical_align(egui::Align::Center)
            .horizontal_align(egui::Align::Center)
            .frame(egui::Frame::NONE);
        let response = child.add(edit);
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::text_edit(true, old, &draft, "");
            info.label = Some(name.to_owned());
            info
        });
        if response.lost_focus() || !response.has_focus() {
            if draft != initial && !ui.input(|i| i.key_pressed(egui::Key::Escape))
                && let Ok(n) = draft.trim().parse::<f64>()
                && n.is_finite()
            {
                *v = snap(n);
            }
        } else {
            ui.data_mut(|d| d.insert_temp(edit_id, (initial, draft)));
        }
        response
    } else {
        let response = ui.interact(rect, id, Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::slider(true, *v, name));
        if response.drag_started() {
            ui.data_mut(|d| d.insert_temp(id, old));
        }
        if let Some(delta) = response.total_drag_delta() {
            let origin = ui.data(|d| d.get_temp::<f64>(id)).unwrap_or(old);
            *v = snap(origin + (delta.x - delta.y) as f64 * step);
        }
        if response.has_focus() {
            let delta = ui.input(|i| i.num_presses(egui::Key::ArrowUp) as f64 - i.num_presses(egui::Key::ArrowDown) as f64);
            if delta != 0. {
                *v = snap(*v + step * delta);
            }
        }
        let n = format!("{:.2}", *v);
        let raw = n.trim_end_matches('0').trim_end_matches('.');
        if response.clicked() {
            use egui::text::{CCursor, CCursorRange};
            ui.data_mut(|d| d.insert_temp(edit_id, (raw.to_owned(), raw.to_owned())));
            ui.memory_mut(|m| m.request_focus(edit_id));
            let mut state = egui::text_edit::TextEditState::default();
            state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(raw.len()))));
            state.store(ui.ctx(), edit_id);
        }
        let value = format!("{raw}{unit}");
        let inner = rect.shrink2(vec2(8., 0.));
        let width = ui.painter().layout_no_wrap(value.clone(), font.clone(), p.text).size().x;
        if !centered {
            widgets::field_scale(ui, rect, *v, &range, unit, 7.);
            text(ui, inner.with_max_x(inner.right() - width - 3.), Align2::LEFT_CENTER, title, FontId::proportional(13.), p.secondary);
        }
        text(
            ui,
            if centered { rect } else { inner },
            if centered { Align2::CENTER_CENTER } else { Align2::RIGHT_CENTER },
            &value,
            font,
            p.text,
        );
        response.on_hover_cursor(egui::CursorIcon::ResizeHorizontal)
    };
    focus(ui, &response);
    *v != old
}

pub fn slider(ui: &mut Ui, title: &str, v: &mut f64, range: RangeInclusive<f64>, step: f64, unit: &str) -> bool {
    let old = *v;
    let row = block(ui, ROW);
    let field = row.with_min_x(row.right() - 68.);
    let right = field.left() - GAP;
    let width = if title.is_empty() {
        right - row.left()
    } else {
        (row.width() - 99. - 2. * GAP - field.width()).clamp(36., 96.)
    };
    let track = row.with_min_x(right - width).with_max_x(right);
    if !title.is_empty() {
        label(ui, row.with_max_x(track.left() - GAP), title, false);
    }
    let title = if title.is_empty() { "Custom size" } else { title };
    let r = ui.interact(track, ui.auto_id_with(("slider", title)), Sense::click_and_drag());
    let (lo, hi) = (*range.start(), *range.end());
    let (rail, travel) = widgets::slider_geometry(track);
    if let Some(pt) = r.interact_pointer_pos() && hi > lo {
        let raw = egui::remap_clamp(pt.x, travel, 0. ..=1.) as f64;
        *v = if raw >= 1. { hi } else { (lo + (raw * (hi - lo) / step).round() * step).clamp(lo, hi) };
    }
    if r.has_focus() {
        ui.memory_mut(|m| m.set_focus_lock_filter(r.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() }));
        let delta = ui.input(|i| i.num_presses(egui::Key::ArrowRight) as f64 - i.num_presses(egui::Key::ArrowLeft) as f64);
        if ui.input(|i| i.key_pressed(egui::Key::Home)) {
            *v = lo;
        } else if ui.input(|i| i.key_pressed(egui::Key::End)) {
            *v = hi;
        } else if delta != 0. {
            *v = (*v + step * delta).clamp(lo, hi);
        }
    }
    number_field(ui, field, ("", title), v, range, step, unit);
    r.widget_info(|| egui::WidgetInfo::slider(true, *v, title));
    let t = if hi > lo { ((*v - lo) / (hi - lo)).clamp(0., 1.) as f32 } else { 0. };
    let center = pos2(egui::lerp(travel, t), track.center().y);
    ui.painter().rect_filled(rail, 2, pal(ui).control);
    if t > 0. {
        ui.painter().rect_filled(rail.with_max_x(center.x), 2, theme::accent());
    }
    let thumb = Rect::from_center_size(center, vec2(theme::SLIDER_KNOB_W, theme::SLIDER_KNOB_H));
    ui.painter().rect_filled(thumb, 6, Color32::from_rgb(242, 242, 244));
    if !ui.visuals().dark_mode {
        ui.painter().rect_stroke(thumb, 6, Stroke::new(1., pal(ui).control_border), StrokeKind::Inside);
    }
    focus(ui, &r);
    *v != old
}

pub fn pad(ui: &Ui, rect: Rect) {
    let p = pal(ui);
    let edge = if ui.visuals().dark_mode { Color32::from_rgb(50, 50, 52) } else { p.control_border };
    ui.painter().rect(rect, 8, p.field, Stroke::new(1., edge), StrokeKind::Inside);
}

pub(super) fn percent(ui: &mut Ui, rect: Rect, title: &str, v: &mut f64, range: RangeInclusive<f64>, step: f64) -> bool {
    let mut n = *v * 100.;
    if number(ui, rect, title, &mut n, range, step, "%") {
        *v = n / 100.;
        true
    } else {
        false
    }
}

pub fn position(ui: &mut Ui, x: &mut f64, y: &mut f64, anchors_only: bool) -> bool {
    heading(ui, "Position");
    coordinates(ui, x, y, anchors_only)
}

pub fn coordinates(ui: &mut Ui, x: &mut f64, y: &mut f64, anchors_only: bool) -> bool {
    bounded_coordinates(ui, x, y, anchors_only, (1., 1.))
}

pub(super) fn bounded_coordinates(ui: &mut Ui, x: &mut f64, y: &mut f64, anchors_only: bool, room: (f64, f64)) -> bool {
    let rect = block(ui, super::shadow::PAD_HEIGHT);
    pad(ui, rect);
    let mut changed = false;
    let dots = rect.shrink(18.);
    let drag = ui.interact(rect, ui.id().with("position-drag"), Sense::drag());
    if drag.dragged()
        && let Some(pt) = drag.interact_pointer_pos()
    {
        let unit = (pt - dots.min) / dots.size();
        let normalize = |n: f32| {
            let v = f64::from(n.clamp(0., 1.));
            if anchors_only { (v * 2.).round() / 2. } else { v }
        };
        *x = normalize(unit.x) * room.0;
        *y = normalize(unit.y) * room.1;
        changed = true;
    }
    let anchors = std::array::from_fn::<_, 9, _>(|i| {
        let (a, b) = ((i % 3) as f64 / 2., (i / 3) as f64 / 2.);
        let c = dots.lerp_inside(vec2(a as f32, b as f32));
        let (a, b) = (a * room.0, b * room.1);
        let hit = Rect::from_center_size(c, vec2(30., 30.));
        let response = ui.interact(hit, ui.id().with(("anchor", i)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.clicked() {
            *x = a;
            *y = b;
            changed = true;
        }
        (a, b, c, response)
    });
    for (a, b, c, response) in anchors {
        let selected = *x == a && *y == b && (room.0 > 0. || c.x == dots.left()) && (room.1 > 0. || c.y == dots.top());
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::SelectableLabel,
                true,
                selected,
                format!("Position {}%, {}%", a * 100., b * 100.),
            )
        });
        if selected || response.hovered() {
            ui.painter().circle_filled(c, 9., if selected { theme::accent() } else { pal(ui).hover });
        }
        ui.painter().circle_filled(c, 2.5, if selected { theme::ON_YELLOW } else { pal(ui).secondary });
        focus(ui, &response);
    }
    let nx = *x / room.0.max(f64::EPSILON);
    let ny = *y / room.1.max(f64::EPSILON);
    if !anchors_only && (![0., 0.5, 1.].contains(&nx) || ![0., 0.5, 1.].contains(&ny)) {
        let center = dots.lerp_inside(vec2(nx as f32, ny as f32));
        ui.painter().circle_filled(center, 9., theme::accent());
        ui.painter().circle_filled(center, 2.5, theme::ON_YELLOW);
    }
    let [left, right] = pair(ui);
    let step = if anchors_only { 50. } else { 1. };
    changed |= percent(ui, left, "X", x, 0. ..=room.0 * 100., step);
    changed |= percent(ui, right, "Y", y, 0. ..=room.1 * 100., step);
    changed
}

pub fn key_size(ui: &mut Ui, value: &mut f64) {
    size_menu(ui, "Key size", value, 2.);
}

pub fn size_menu(ui: &mut Ui, title: &str, value: &mut f64, max: f64) {
    let options = [(0.5, "Half"), (1., "Normal"), (1.5, "Large"), (2., "Double"), (3., "Triple"), (4., "Quadruple")];
    let current = options.iter().find(|(v, _)| *v == *value).map_or_else(|| format!("{value:.2}×"), |(_, name)| name.to_string());
    let rect = trailing(ui, title, 172.);
    menu(ui, rect, title, &current, |ui| {
        for (v, title) in options {
            if v > max {
                continue;
            }
            if widgets::menu_item(ui, title, *value == v).clicked() {
                *value = v;
                ui.close();
                return true;
            }
        }
        slider(ui, "", value, 0.5..=max, 0.01, "×")
    });
}

pub fn camera_look(ui: &mut Ui, c: &mut crate::project::model::CameraStyle) {
    use crate::project::model::{CameraAspect as A, CameraShape as S};
    toggle_row(ui, "Mirrored", &mut c.mirror);
    divider(ui);
    let heading_rect = block(ui, 15.);
    label(ui, heading_rect, "Shape", true);
    let presets = ui.interact(heading_rect, ui.id().with("shape-presets"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    presets.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Camera shape presets"));
    widgets::menu_popup_sized(ui, &presets, 196.).show(|ui| {
        widgets::menu_contents(ui, 196.);
        for (aspect, name) in [(A::Original, "Original"), (A::Horizontal, "16:9"), (A::Vertical, "9:16"), (A::Square, "1:1")] {
            if widgets::menu_item(ui, name, c.aspect == aspect && c.shape == S::Rounded).clicked() {
                c.shape = S::Rounded;
                c.aspect = aspect;
                c.width = 1.;
                c.height = 1.;
                ui.close();
            }
        }
        for (shape, name) in [(S::Square, "Square"), (S::Pill, "Pill")] {
            if widgets::menu_item(ui, name, c.shape == shape).clicked() {
                c.shape = shape;
                c.width = 1.;
                c.height = 1.;
                ui.close();
            }
        }
    });
    presets.on_hover_text("Choose a shape or aspect ratio preset");
    let custom = match c.shape {
        S::Circle | S::Squircle => S::Rounded,
        other => other,
    };
    segments(ui, "", &mut c.shape, &[(S::Circle, "Circle"), (S::Squircle, "Squircle"), (custom, "Custom")]);
    if !matches!(c.shape, S::Circle | S::Squircle) {
        let row = block(ui, ROW);
        let pitch = (row.width() + 8.) / 3.;
        let field = |i: f32| Rect::from_min_size(row.min + vec2(i * pitch, 0.), vec2(pitch - 8., ROW));
        let mut scale =
            if c.shape == S::Square { crate::engine::geom::v2(1., 1.) } else { crate::engine::geom::v2(c.width, c.height) };
        let min = if c.legacy_dimensions { 10. } else { 25. };
        let width_changed = percent(ui, field(0.), "W", &mut scale.x, min..=200., 1.);
        let height_changed = percent(ui, field(1.), "H", &mut scale.y, min..=200., 1.);
        if width_changed || height_changed {
            if c.shape == S::Square {
                c.aspect = A::Square;
            }
            if c.shape == S::Pill {
                c.roundness = 0.5;
            }
            c.shape = S::Rounded;
            c.width = scale.x;
            c.height = scale.y;
        }
        let mut radius = if c.shape == S::Pill { 1. } else { c.roundness * 2. };
        if percent(ui, field(2.), "R", &mut radius, 0. ..=100., 1.) {
            if c.shape == S::Pill {
                c.shape = S::Rounded;
            }
            c.roundness = radius / 2.;
        }
    } else if c.shape.uses_roundness() {
        let row = block(ui, ROW);
        let mut radius = c.roundness * 2.;
        if percent(ui, row, "Roundness", &mut radius, 0. ..=100., 1.) {
            c.roundness = radius / 2.;
        }
    }
    divider(ui);
    heading(ui, "Size");
    let [normal, zoom] = pair(ui);
    percent(ui, normal, "Normal", &mut c.size, 10. ..=80., 1.);
    percent(ui, zoom, "In zoom", &mut c.zoom_scale, 30. ..=100., 1.);
    divider(ui);
    position(ui, &mut c.position.x, &mut c.position.y, false);
    divider(ui);
    heading(ui, "Border");
    let [width, color] = pair(ui);
    number(ui, width, "W", &mut c.border, 0. ..=20., 1., "px");
    color_field(ui, color, "Border", &mut c.border_color);
    divider(ui);
}

pub fn color_field(ui: &mut Ui, rect: Rect, name: &str, color: &mut crate::project::model::Color) {
    let [r, g, b, a] = color.0;
    let p = pal(ui);
    field_surface(ui, rect, false);
    let swatch = Rect::from_center_size(rect.left_center() + vec2(16., 0.), vec2(16., 16.));
    ui.painter().rect_filled(swatch, 4, Color32::GRAY);
    for pt in [swatch.min, swatch.center()] {
        ui.painter().rect_filled(Rect::from_min_size(pt, vec2(8., 8.)), 3, Color32::from_gray(40));
    }
    ui.painter().rect_filled(swatch, 4, Color32::from_rgba_unmultiplied(r, g, b, a));
    let inner = rect.shrink2(vec2(8., 0.));
    text(
        ui,
        inner.with_min_x(swatch.right() + 8.).with_max_x(inner.right() - 39.),
        Align2::LEFT_CENTER,
        &format!("#{r:02x}{g:02x}{b:02x}"),
        FontId::proportional(13.),
        p.secondary,
    );
    text(
        ui,
        inner,
        Align2::RIGHT_CENTER,
        &format!("{:.0}%", a as f32 / 2.55),
        FontId::new(13., egui::FontFamily::Name("medium".into())),
        p.text,
    );
    let response = ui.interact(rect, ui.id().with(("color", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{name} color and opacity")));
    focus(ui, &response);
    let id = response.id.with("picker");
    if widgets::snapshot_claim(ui, "color") {
        egui::Popup::open_id(ui.ctx(), id);
    }
    widgets::menu_popup_sized(ui, &response, 292.).id(id).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        widgets::menu_contents(ui, 292.);
        widgets::picker(ui, &mut color.0, egui::color_picker::Alpha::OnlyBlend);
        widgets::color_hex(ui, color, ui.available_width());
    });
}

pub fn shadow(ui: &mut Ui, s: &mut crate::project::model::Shadow) {
    super::shadow::controls(ui, s);
}

pub fn camera_shadow(
    ui: &mut Ui,
    camera: &mut crate::project::model::CameraStyle,
) {
    switch(ui, "Shadow", &mut camera.shadow, true);
    if camera.shadow {
        shadow(ui, &mut camera.shadow_settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{home, test_frame};
    use egui::{Context, Event, Key, Modifiers, Pos2};

    fn frame(ctx: &Context, events: Vec<Event>, draw: impl FnMut(&mut Ui)) -> egui::FullOutput {
        test_frame(
            ctx,
            egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, 1000.))), events, ..Default::default() },
            draw,
        )
    }

    fn click(pos: Pos2, mut render: impl FnMut(Vec<Event>)) {
        let button = |pressed| Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
        render(vec![Event::PointerMoved(pos), button(true)]);
        render(vec![button(false)]);
    }

    fn has_icon(ctx: &Context, slug: &str) -> bool {
        ctx.data(|data| data.get_temp::<egui::TextureHandle>(egui::Id::new(("chunk-icon", slug)))).is_some()
    }

    #[test]
    fn reset_crop_uses_rotate_left() {
        let ctx = Context::default();
        theme::apply(&ctx);
        frame(&ctx, vec![], |ui| {
            begin(ui);
            reset_heading(ui, "Crop");
        });
        assert!(has_icon(&ctx, "arrow-rotate-left"));
        assert!(!has_icon(&ctx, "arrow-u-left-up"));
    }

    #[test]
    fn reset_crop_button_is_square_and_icon_is_inset() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let render = |events| frame(&ctx, events, |ui| {
            begin(ui);
            reset_heading(ui, "Crop");
        });
        let icon_bounds = |output: &egui::FullOutput| {
            let texture = ctx.data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new(("chunk-icon", "arrow-rotate-left")))).unwrap();
            output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Mesh(m) if m.texture_id == texture.id() => Some(m.calc_bounds()),
                _ => None,
            }).expect("reset icon")
        };

        let output = render(vec![]);
        let center = icon_bounds(&output).center();
        let output = render(vec![Event::PointerMoved(center)]);
        let icon = icon_bounds(&output);
        let p = theme::palette(false);
        let button = output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.fill == p.hover && r.rect.contains(icon.center()) => Some(r.rect),
            _ => None,
        }).expect("reset button hover surface");

        assert_eq!(button.size(), vec2(18.0, 18.0), "reset button must be square");
        assert_eq!(icon.size(), vec2(12.0, 12.0), "icon needs proportional inset padding");
        assert_eq!(icon.center(), button.center(), "icon must be centered in the square button");

        let mut reset = false;
        let mut render_click = |events| {
            frame(&ctx, events, |ui| {
                begin(ui);
                reset = reset_heading(ui, "Crop");
            });
        };
        click(icon.center(), |events| {
            render_click(events);
        });
        assert!(reset, "the smaller square button must still reset the crop");
    }

    #[test]
    fn segment_icons_use_semantic_chunk_masks() {
        let ctx = Context::default();
        theme::apply(&ctx);
        for (name, slug) in [
            ("Display", "desktop"),
            ("Window", "window"),
            ("Area", "crop"),
            ("iPhone/iPad", "mobile"),
            ("Camera", "video-camera"),
            ("Both", "images"),
            ("Auto", "robot"),
            ("Manual", "hand"),
            ("Cursor", "cursor"),
        ] {
            frame(&ctx, vec![], |ui| icon(ui, pos2(20., 20.), name));
            assert!(has_icon(&ctx, slug), "{name} did not paint {slug}");
        }
    }

    #[test]
    fn home_layout() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let out = frame(&ctx, vec![], |ui| {
            ui.add_space(theme::TOOLBAR_H);
            home::record_settings(ui, &mut home::Settings::default(), &mut home::Devices::default(), None);
        });
        let blocks: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.rect.width() == WIDTH => Some((r.rect.top(), r.rect.height())),
                _ => None,
            })
            .collect();
        assert_eq!(blocks, [(91., 66.), (165., 30.), (211., 1.), (373., 1.), (573., 1.)]);
        assert_eq!(blocks[1].0 - (blocks[0].0 + blocks[0].1), 8.);
        for (name, top, h) in
            [("Capture", 68., 15.), ("Sources", 228., 15.), ("Camera", 251., 30.), ("Recording", 390., 15.), ("Desktop", 590., 15.)]
        {
            let center = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == name => Some(t.pos.y + t.galley.size().y / 2.),
                    _ => None,
                })
                .unwrap();
            assert!((center - top - h / 2.).abs() <= 0.5, "{name}: {center}");
        }
        assert_eq!(228. - (blocks[1].0 + blocks[1].1), 33.);
    }

    #[test]
    fn camera_custom_edits_both_dimensions_and_paints_one_selected_tab() {
        use crate::project::model::{CameraShape, CameraStyle};
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut camera = CameraStyle { shape: CameraShape::Circle, ..Default::default() };
        let mut render = |events| {
            frame(&ctx, events, |ui| {
                begin(ui);
                camera_look(ui, &mut camera);
            })
        };
        render(vec![]);
        let mut out = None;
        click(pos2(230., 112.), |events| out = Some(render(events)));
        let out = out.unwrap();
        let selected = out
            .shapes
            .iter()
            .filter(|s| {
                matches!(&s.shape, egui::Shape::Rect(r)
            if r.rect.height() == 62. && r.stroke.width > 0.)
            })
            .count();
        assert_eq!(selected, 1);
        for (x, raw) in [(40., "140"), (135., "91"), (230., "80")] {
            render(vec![]);
            click(pos2(x, 175.), |events| {
                render(events);
            });
            render(vec![]);
            render(vec![Event::Text(raw.into())]);
            render(vec![Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        }
        assert_eq!((camera.width, camera.height), (1.4, 0.91));
        assert_eq!(camera.roundness, 0.4);
    }

    #[test]
    fn nine_anchors_and_slider_endpoints() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let (mut x, mut y, mut v) = (0., 0., 50.);
        for i in 0..11 {
            let mut render = |events| {
                frame(&ctx, events, |ui| {
                    begin(ui);
                    position(ui, &mut x, &mut y, true);
                    slider(ui, "Opacity", &mut v, 25. ..=95., 1., "%");
                });
            };
            render(vec![]);
            if i < 9 {
                click(pos2(18. + (i % 3) as f32 * 121.5, 41. + (i / 3) as f32 * 68.), render);
                assert_eq!((x, y), ((i % 3) as f64 / 2., (i / 3) as f64 / 2.));
            } else {
                click(pos2(if i == 9 { 103. } else { 199. }, 256.), render);
                assert_eq!(v, if i == 9 { 25. } else { 95. });
            }
        }
    }

    #[test]
    fn dropdown_selection_and_dismissal() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut all = false;
        for select in [false, true] {
            let mut render = |events| {
                frame(&ctx, events, |ui| {
                    begin(ui);
                    dropdown(ui, "Show", &mut all, &[(false, "Shortcuts only"), (true, "All keys")]);
                    assert_eq!(ui.cursor().top(), 38.);
                })
            };
            render(vec![]);
            assert!(has_icon(&ctx, "angle-down"));
            click(pos2(145., 15.), |events| {
                render(events);
            });
            render(vec![]);
            let out = render(vec![]);
            let option = out
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == "All keys" => Some(t.pos + t.galley.size() / 2.),
                    _ => None,
                })
                .unwrap();
            click(if select { option } else { pos2(5., 300.) }, |events| {
                render(events);
            });
            assert_eq!(all, select);
        }
    }

    #[test]
    fn paste_script_without_enabling_recording() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut settings = home::TeleprompterSettings::default();
        let mut render = |events| {
            frame(&ctx, events, |ui| {
                home::script_settings(ui, &mut settings);
            });
        };
        render(vec![]);
        click(pos2(30., 255.), &mut render);
        render(vec![Event::Paste("First line\nSecond line".into())]);
        assert_eq!(settings.script, "First line\nSecond line");
        assert!(!settings.enabled);
    }

    #[test]
    fn position_dots_and_switches_show_a_pointing_hand() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let render = |events| frame(&ctx, events, |ui| {
            begin(ui);
            coordinates(ui, &mut 0.5, &mut 0.5, false);
            switch(ui, "Camera", &mut true, true);
            widgets::switch(ui, "Loop GIF", &mut false);
        });
        render(vec![]);
        let cursor = |pt| render(vec![Event::PointerMoved(pt)]).platform_output.cursor_icon;
        for y in [18., 86., 154.] {
            for x in [18., WIDTH / 2., WIDTH - 18.] {
                assert_eq!(cursor(pos2(x, y)), egui::CursorIcon::PointingHand);
            }
        }
        assert_ne!(cursor(pos2(75., 86.)), egui::CursorIcon::PointingHand);
        assert_eq!(cursor(pos2(WIDTH - 18., 233.)), egui::CursorIcon::PointingHand);
        assert_eq!(cursor(pos2(18., 271.)), egui::CursorIcon::PointingHand);
    }

    #[test]
    fn numeric_fields_show_tenths_and_clip_the_fill_to_the_value() {
        let ctx = Context::default();
        theme::apply(&ctx);
        for (value, max, unit, fraction) in [
            (0., 100., "%", 0.), (25., 40., "%", 0.25), (150., 150., "%", 1.),
            (180., 360., "°", 0.5), (15., 20., "px", 0.75),
        ] {
            let mut n = value;
            let out = frame(&ctx, vec![], |ui| {
                let rect = block(ui, ROW);
                number(ui, rect, "Amount", &mut n, 0. ..=max, 1., unit);
            });
            let input = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, ROW));
            let fill = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.rect == input && r.fill.a() < 255 => Some((r, s.clip_rect)),
                _ => None,
            });
            if fraction == 0. {
                assert!(fill.is_none());
            } else {
                let (fill, clip) = fill.unwrap();
                assert_eq!(fill.rect, input);
                assert_eq!(fill.corner_radius, egui::CornerRadius::same(7));
                assert_eq!(clip, input.with_max_x(input.left() + input.width() * fraction));
            }
            let marks: Vec<_> = out.shapes.iter().filter_map(|s| match &s.shape {
                egui::Shape::LineSegment { points, .. } => Some(points),
                _ => None,
            }).collect();
            assert_eq!(marks.len(), 9);
            for points in marks {
                assert_eq!((points[0].y + points[1].y) / 2., input.center().y);
            }
            assert_eq!(n, value);
        }
    }

    #[test]
    fn slider_thumb_stops_flush_inside_both_ends() {
        for width in [WIDTH, WIDTH - 40.] {
            let ctx = Context::default();
            theme::apply(&ctx);
            let mut value = 50.;
            let mut render = |events| frame(&ctx, events, |ui| {
                ui.set_width(width);
                begin(ui);
                slider(ui, "Opacity", &mut value, 0. ..=100., 1., "%");
            });
            let first = render(vec![]);
            let rail = first.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.rect.height() == theme::SLIDER_RAIL_H && r.rect.width() > 20. => Some(r.rect),
                _ => None,
            }).unwrap();
            assert_eq!(rail.width(), width - 107. - GAP - 68.);
            for (point, expected) in [(rail.left_center(), "0%"), (rail.right_center(), "100%")] {
                click(point + vec2(if expected == "0%" { 1. } else { -1. }, 0.), |events| { render(events); });
                let out = render(vec![]);
                assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == expected)));
                let thumb = out.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.rect.size() == vec2(16., 12.) => Some(r.rect),
                    _ => None,
                }).unwrap();
                assert!(thumb.left() >= rail.left() && thumb.right() <= rail.right(), "{thumb:?} outside {rail:?}");
                assert_eq!(if expected == "0%" { thumb.left_center() } else { thumb.right_center() }, point);
                let fill = out.shapes.iter().find_map(|s| match &s.shape {
                    egui::Shape::Rect(r) if r.fill == theme::accent() && r.rect.height() == 4. => Some(r.rect),
                    _ => None,
                });
                assert_eq!(fill, (expected == "100%").then_some(rail.with_max_x(thumb.center().x)));
            }
        }
    }

    #[test]
    fn unchanged_draft_keeps_fractional_precision() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut v = 99.125;
        let mut render = |events| {
            frame(&ctx, events, |ui| {
                let rect = block(ui, ROW);
                number(ui, rect, "Distance", &mut v, 0. ..=100., 1., "px");
            });
        };
        render(vec![]);
        click(pos2(249., 15.), &mut render);
        render(vec![]);
        render(vec![Event::Key { key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        render(vec![]);
        assert_eq!(v, 99.125);
    }

    #[test]
    fn numeric_entry_commits_or_cancels() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut v = 25.;
        for (key, expected) in [(Key::Escape, 25.), (Key::Enter, 85.)] {
            let mut render = |events| {
                frame(&ctx, events, |ui| {
                    begin(ui);
                    slider(ui, "Opacity", &mut v, 25. ..=95., 1., "%");
                });
            };
            render(vec![]);
            click(pos2(249., 15.), &mut render);
            render(vec![]);
            render(vec![Event::Text("85".into())]);
            render(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
            render(vec![]);
            assert_eq!(v, expected);
        }
    }
}
