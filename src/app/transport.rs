//! Preview clock and timeline playback/editing toolbar.
use egui::{Color32, FontId, Id, Pos2, Sense, Stroke, Ui, vec2, pos2};

use super::editor::Editor;
use super::icons::{self, Icon};
use super::theme::{self, pal};
use super::widgets::{self, fmt_time};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Command {
    PlayPause,
    FromBeginning,
    Loop,
    Split,
    Zoom,
    Mask,
    Camera,
}

// Use the same commands, names and shortcuts in the row and its compact menu.
const ADD: &[(Command, Icon, &str, &str)] = &[
    (Command::Zoom, Icon::ZoomIn, "Add zoom", "Add a zoom effect at the playhead (Z)"),
    (Command::Mask, Icon::EyeSlash, "Add mask", "Blur, pixelate or highlight a region (M)"),
    (Command::Camera, Icon::VideoCamera, "Add camera", "Add a camera layout at the playhead"),
];

pub(super) fn playback(ui: &mut Ui, ed: &mut Editor) {
    let elapsed = fmt_time(ed.playhead);
    let total = fmt_time(ed.duration());
    let status = if ed.speech.busy() { Some("Analyzing speech…") } else { ed.status.as_deref() };
    clock(ui, &elapsed, &total, status);
}

pub(super) fn edits(ui: &mut Ui, ed: &mut Editor) {
    let fit = super::timeline::fit_scale(ui.available_width(), ed.duration());
    let mut scale = if ed.px_per_sec == 0. { fit } else { ed.px_per_sec };
    let before = scale;
    let command = tools(ui, ed.rec.meta.camera.is_some(), ed.is_playing(), ed.looping, &mut scale, fit / 2.5..=(fit * 8.).max(400.));
    if before != scale {
        ed.px_per_sec = if (scale / fit - 1.).abs() < 0.001 { 0. } else { scale };
        ed.speech.scroll_timeline = true;
    }
    dispatch(ed, command);
}

fn dispatch(ed: &mut Editor, command: Option<Command>) {
    match command {
        Some(Command::PlayPause) => ed.toggle_play(),
        Some(Command::FromBeginning) => {
            ed.seek(0.0);
            ed.speech.scroll_timeline = true;
        }
        Some(Command::Loop) => ed.looping = !ed.looping,
        Some(Command::Split) => ed.split(),
        Some(Command::Zoom) => ed.add_zoom(),
        Some(Command::Mask) => ed.add_mask(),
        Some(Command::Camera) => ed.add_camera_layout(),
        None => {}
    }
}

pub(super) fn empty(ui: &mut Ui) {
    ui.add_enabled_ui(false, |ui| {
        clock(ui, "0:00.0", "0:00.0", None);
        widgets::gap(ui, theme::GROUP_GAP);
        tools(ui, false, false, false, &mut 20.0, 20.0..=400.0);
    });
}

pub(super) const CLOCK_H: f32 = 24.0;
const PLAY_W: f32 = 80.0;

#[derive(Clone, Copy, PartialEq)]
enum Preview {
    Hover,
    Pressed,
    Focus,
    Disabled,
}

fn state_override(ui: &Ui) -> Option<Preview> {
    ui.data(|data| data.get_temp(Id::new("transport-preview")))
}

/// Set a deterministic state for native snapshot review.
pub(super) fn set_preview(ui: &mut Ui, state: &str) {
    let preview = match state {
        "hover" => Some(Preview::Hover),
        "pressed" => Some(Preview::Pressed),
        "focus" => Some(Preview::Focus),
        "disabled" => Some(Preview::Disabled),
        _ => None,
    };
    ui.data_mut(|data| {
        if let Some(preview) = preview {
            data.insert_temp(Id::new("transport-preview"), preview);
        } else {
            data.remove::<Preview>(Id::new("transport-preview"));
        }
    });
}

fn digit_width(ui: &Ui, font: &FontId) -> f32 {
    let id = Id::new(("transport-digit-width", font.size.to_bits()));
    if let Some(width) = ui.data(|data| data.get_temp::<f32>(id)) {
        return width;
    }
    let width = ('0'..='9')
        .map(|digit| {
            ui.painter()
                .layout_no_wrap(digit.to_string(), font.clone(), Color32::WHITE)
                .size()
                .x
        })
        .fold(0.0, f32::max);
    ui.data_mut(|data| data.insert_temp(id, width));
    width
}

fn advance(ui: &Ui, c: char, font: &FontId, digit_w: f32) -> f32 {
    if c.is_ascii_digit() {
        digit_w
    } else {
        ui.painter()
            .layout_no_wrap(c.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
    }
}

fn tabular_width(ui: &Ui, text: &str, font: &FontId, digit_w: f32) -> f32 {
    text.chars().map(|c| advance(ui, c, font, digit_w)).sum()
}

/// Inter uses proportional digits by default. Fixed digit cells keep the clock
/// stable without introducing a second interface typeface.
fn paint_tabular(ui: &Ui, text: &str, right: Pos2, font: &FontId, color: Color32, digit_w: f32) {
    let mut x = right.x - tabular_width(ui, text, font, digit_w);
    for c in text.chars() {
        let advance = advance(ui, c, font, digit_w);
        if c.is_ascii_digit() {
            let glyph_w = ui
                .painter()
                .layout_no_wrap(c.to_string(), font.clone(), color)
                .size()
                .x;
            ui.painter().text(
                pos2(x + (digit_w - glyph_w) / 2.0, right.y),
                egui::Align2::LEFT_CENTER,
                c.to_string(),
                font.clone(),
                color,
            );
        } else {
            ui.painter()
                .text(pos2(x, right.y), egui::Align2::LEFT_CENTER, c.to_string(), font.clone(), color);
        }
        x += advance;
    }
}

fn playback_button(ui: &mut Ui, playing: bool) -> egui::Response {
    let (icon, label) = if playing { (Icon::Pause, "Pause") } else { (Icon::Play, "Play") };
    let preview = state_override(ui);
    let enabled = ui.is_enabled() && preview != Some(Preview::Disabled);
    let (rect, response) = ui.allocate_exact_size(
        vec2(PLAY_W, theme::CONTROL_H),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let pressed = response.is_pointer_button_down_on() || preview == Some(Preview::Pressed);
    let hovered = response.hovered() || preview == Some(Preview::Hover);
    let focused = response.has_focus() || preview == Some(Preview::Focus);
    let p = pal(ui);
    let fill = if !enabled {
        p.control
    } else if pressed {
        theme::blend(p.text, p.pressed)
    } else if hovered {
        theme::blend(p.text, p.hover)
    } else {
        p.text
    };
    ui.painter().rect_filled(rect, 6, fill);
    ui.painter().rect_stroke(rect, 6, Stroke::new(1.0, p.control_border), egui::StrokeKind::Inside);
    if focused && enabled {
        ui.painter().rect_stroke(rect.expand(2.0), 8, Stroke::new(1.5, p.accent_line), egui::StrokeKind::Outside);
    }
    let ink = if enabled { p.inspector } else { p.secondary };
    let text = ui.painter().layout_no_wrap(label.into(), theme::TypeRole::PrimaryButton.font(), ink);
    let start = rect.center() - vec2((text.size().x + 20.0) / 2.0, 0.0);
    icon.paint(ui, start + vec2(8.0, 0.0), 16.0, ink);
    ui.painter().galley(start + vec2(20.0, -text.size().y / 2.0), text, ink);
    response
}

fn loop_button(ui: &mut Ui, looping: bool) -> egui::Response {
    let preview = state_override(ui);
    let enabled = ui.is_enabled() && preview != Some(Preview::Disabled);
    let width = theme::CONTROL_H;
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, theme::CONTROL_H),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, looping, "Loop playback"));
    widgets::toolbar_tooltip(
        ui,
        &response,
        if enabled { "Loop playback (L)" } else { "Record a clip to enable looping" },
    );
    let pressed = response.is_pointer_button_down_on() || preview == Some(Preview::Pressed);
    let hovered = response.hovered() || preview == Some(Preview::Hover);
    let focused = response.has_focus() || preview == Some(Preview::Focus);
    let p = pal(ui);
    let fill = if !enabled {
        Color32::TRANSPARENT
    } else if pressed {
        theme::accent()
    } else if looping {
        if hovered { theme::blend(p.pressed, p.hover) } else { p.pressed }
    } else if hovered {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, 6, fill);
    }
    if focused && enabled {
        ui.painter()
            .rect_stroke(rect, 6, Stroke::new(1.5, p.accent_line), egui::StrokeKind::Inside);
    }
    let ink = if !enabled {
        p.tertiary
    } else if pressed {
        theme::ON_YELLOW
    } else if looping || hovered {
        p.text
    } else {
        p.secondary
    };
    Icon::ArrowsRepeat.paint(ui, rect.center(), 16.0, ink);
    response
}

pub(super) fn clock(ui: &mut Ui, elapsed: &str, total: &str, status: Option<&str>) {
    ui.scope(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), CLOCK_H), Sense::hover());
        let font = theme::TypeRole::Body.font();
        let digit_w = digit_width(ui, &font);
        let clock_w = tabular_width(ui, &format!("{total} / {total}"), &font, digit_w);
        let right = rect.center().x + clock_w / 2.0;
        let clock_rect = egui::Rect::from_center_size(rect.center(), vec2(clock_w + 24., CLOCK_H));
        let p = pal(ui);
        ui.painter().rect_filled(clock_rect, CLOCK_H / 2., p.popover);
        ui.painter().rect_stroke(clock_rect, CLOCK_H / 2., Stroke::new(1., p.control_border), egui::StrokeKind::Inside);
        let response = ui.interact(clock_rect, ui.id().with("time"), Sense::hover());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Label,
                ui.is_enabled(),
                format!("Elapsed {elapsed}, total {total}"),
            )
        });
        let suffix = format!(" / {total}");
        let suffix_w = tabular_width(ui, &suffix, &font, digit_w);
        paint_tabular(ui, elapsed, pos2(right - suffix_w, rect.center().y), &font, p.text, digit_w);
        paint_tabular(ui, &suffix, pos2(right, rect.center().y), &font, p.secondary, digit_w);
        if let Some(message) = status {
            let mut bounds = rect.shrink2(vec2(theme::GROUP_GAP, 0.0));
            bounds.max.x = clock_rect.left() - theme::GROUP_GAP;
            if bounds.is_positive() {
                ui.scope_builder(egui::UiBuilder::new().max_rect(bounds)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                    let text = theme::text(theme::TypeRole::Caption, message, p.secondary);
                    ui.add(egui::Label::new(text).truncate()).on_hover_text(message);
                });
            }
        }
        response.on_hover_text("Elapsed / total duration");
    });
}

const SCALE_WIDTH: f32 = 144.;
const FROM_BEGINNING: &str = "From the beginning";

pub(super) fn tools(ui: &mut Ui, camera: bool, playing: bool, looping: bool, scale: &mut f32, range: std::ops::RangeInclusive<f32>) -> Option<Command> {
    let mut command = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
        let bar = ui.available_rect_before_wrap();
        let additions = if camera { ADD } else { &ADD[..2] };
        let width = |ui: &Ui, label: &str| {
            ui.painter().layout_no_wrap(label.into(), theme::TypeRole::Button.font(), pal(ui).text).size().x + 40.
        };
        let action = |ui: &mut Ui, icon: Icon, label: &str| {
            let size = vec2(width(ui, label), theme::CONTROL_H);
            widgets::symbol_button(ui, label, true, size, true, |ui, center, color| {
                let left = center - vec2(size.x / 2., 0.);
                icon.paint(ui, left + vec2(16., 0.), 16., color);
                ui.painter().text(left + vec2(32., 0.), egui::Align2::LEFT_CENTER, label, theme::TypeRole::Button.font(), color);
            })
        };
        // Every tool explains itself with the same bubble the navigation icons use.
        let action = |ui: &mut Ui, icon: Icon, label: &str, tip: &str| {
            let response = action(ui, icon, label);
            widgets::toolbar_tooltip(ui, &response, tip);
            response
        };
        let split = width(ui, "Split") + theme::ROW_GAP;
        let full = additions.iter().map(|(_, _, label, _)| width(ui, label) + theme::ROW_GAP).sum::<f32>();
        let base = 2.0 * theme::CONTROL_H + theme::DETAIL_GAP;
        let leading = PLAY_W + 3.0 * theme::ROW_GAP + 2.0 * theme::CONTROL_H;
        let free = bar.width() - leading - split - base;
        let spare = free - full - theme::GROUP_GAP;
        let slider_width = if spare >= 72. + theme::DETAIL_GAP {
            (spare - theme::DETAIL_GAP).min(SCALE_WIDTH)
        } else if spare < 0. && bar.width() >= 480. {
            (bar.width() - 440.).min(SCALE_WIDTH)
        } else { 0. };
        let zoom_width = base + if slider_width > 0. { slider_width + theme::DETAIL_GAP } else { 0. };
        let room = free - (zoom_width-base);
        let compact = room < full + theme::GROUP_GAP;
        let play = playback_button(ui, playing);
        widgets::toolbar_tooltip(
            ui,
            &play,
            if play.enabled() { "Play (Space)" } else { "Record a clip to enable playback" },
        );
        if play.clicked() {
            command = Some(Command::PlayPause);
        }
        let from_beginning = widgets::symbol_button(ui, FROM_BEGINNING, true, vec2(theme::CONTROL_H, theme::CONTROL_H), true, |ui, center, color| {
            Icon::SkipBackward.paint(ui, center, 16.0, color);
        });
        widgets::toolbar_tooltip(
            ui,
            &from_beginning,
            if from_beginning.enabled() { FROM_BEGINNING } else { "Record a clip to enable seeking" },
        );
        if from_beginning.clicked() {
            command = Some(Command::FromBeginning);
        }
        if loop_button(ui, looping).clicked() {
            command = Some(Command::Loop);
        }
        if action(ui, Icon::Scissors, "Split", "Split at playhead (S)").clicked() {
            command = Some(Command::Split);
        }
        if compact {
            let button = ui.push_id("compact-add", |ui| {
                widgets::flat_button_quiet(ui, "Add", Some(Icon::AngleDown), false)
            }).inner;
            widgets::menu_popup_sized(ui, &button, widgets::MENU_SUB_W).id(egui::Id::new("add-menu")).show(|ui| {
                widgets::menu_contents(ui, widgets::MENU_SUB_W);
                for &(action, icon, label, tip) in additions {
                    if widgets::menu_icon_item(ui, label, icon).on_hover_text(tip).clicked() {
                        command = Some(action);
                        ui.close();
                    }
                }
            });
        } else {
            ui.push_id("expanded-add", |ui| {
                for &(cmd, icon, label, tip) in additions {
                    if action(ui, icon, label, tip).clicked() {
                        command = Some(cmd);
                    }
                }
            });
        }

        ui.spacing_mut().item_spacing.x = theme::DETAIL_GAP;
        ui.add_space((ui.available_width() - zoom_width).max(0.0));
        let size = vec2(theme::CONTROL_H, theme::CONTROL_H);
        let symbol = |ui: &mut Ui, name: &str, increase: bool, enabled: bool| {
            widgets::symbol_button(ui, name, enabled, size, true, |ui, center, color| {
                icons::zoom_icon(ui, center, 16.0, color, increase);
            })
        };
        let zoom_out = symbol(ui, "Zoom out timeline view", false, *scale > *range.start());
        widgets::toolbar_tooltip(ui, &zoom_out, "Zoom out the timeline view");
        if zoom_out.clicked() {
            *scale = (*scale / 1.25).max(*range.start());
        }
        if slider_width > 0. {
            ui.scope(|ui| {
                ui.spacing_mut().slider_width = slider_width;
                if state_override(ui) == Some(Preview::Disabled) {
                    ui.disable();
                }
                ui.visuals_mut().selection.bg_fill = pal(ui).accent_line;
                let response = ui.scope(|ui| {
                    // Keep egui's input handling without drawing a second knob underneath.
                    ui.set_opacity(0.);
                    ui.add(egui::Slider::new(scale, range.clone())
                        .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: theme::SLIDER_KNOB_ASPECT })
                        .logarithmic(true).show_value(false).smart_aim(false))
                }).inner;
                widgets::toolbar_tooltip(ui, &response, "Timeline zoom · Double-click to fit");
                if response.double_clicked() { *scale = *range.start() * 2.5; }
                let limits = f64::from(*range.start())..=f64::from(*range.end());
                widgets::repaint_compact_slider(ui, &response, f64::from(*scale), limits, true, slider_width, false);
            });
        } else {
            ui.skip_ahead_auto_ids(1);
        }
        let zoom_in = symbol(ui, "Zoom in timeline view", true, *scale < *range.end());
        widgets::toolbar_tooltip(ui, &zoom_in, "Zoom in the timeline view");
        if zoom_in.clicked() {
            *scale = (*scale * 1.25).min(*range.end());
        }
    });
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, FullOutput, Pos2, RawInput, Rect};

    fn render(ctx: &Context, width: f32, camera: bool, events: Vec<Event>) -> (FullOutput, Option<Command>) {
        let mut command = None;
        let mut scale = 80.0;
        let output = crate::app::test_frame(ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 260.0))),
            events,
            ..Default::default()
        }, |ui| {
            clock(ui, "125:34.5", "167:12.0", None);
            widgets::gap(ui, theme::GROUP_GAP);
            command = tools(ui, camera, false, false, &mut scale, 20.0..=400.0);
            assert!(ui.min_rect().width() <= width + 1.0, "{width} {:?}", ui.min_rect());
            assert_eq!(ui.min_rect().height(), CLOCK_H + theme::CONTROL_H + theme::GROUP_GAP);
        });
        (output, command)
    }

    #[test]
    fn toolbar_tooltips_match_the_navigation_bubble() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut scale = 80.0;
        let mut time = 0.0;
        let mut render = |events: Vec<Event>| {
            time += 0.1;
            crate::app::test_frame(&ctx, RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(640.0, 260.0))),
                time: Some(time),
                events,
                ..Default::default()
            }, |ui| {
                clock(ui, "125:34.5", "167:12.0", None);
                widgets::gap(ui, theme::GROUP_GAP);
                let _ = tools(ui, true, false, true, &mut scale, 20.0..=400.0);
            })
        };
        render(vec![]);
        let tools_top = CLOCK_H + theme::GROUP_GAP;
        // Loop is the third control: after Play and From the beginning.
        let loop_center = Pos2::new(PLAY_W + theme::CONTROL_H + 2.0 * theme::ROW_GAP + theme::CONTROL_H / 2.0, tools_top + theme::CONTROL_H / 2.0);
        render(vec![Event::PointerMoved(loop_center)]);
        let out = render(vec![Event::PointerMoved(loop_center)]);

        let text = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "Loop playback (L)" => Some(egui::Rect::from_min_size(t.pos, t.galley.size())),
            _ => None,
        }).expect("Loop tooltip text");
        let bubble = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.rect.contains_rect(text) && r.rect.height() < 50. => Some(r.rect),
            _ => None,
        }).expect("Loop tooltip bubble");
        // Same compact padding as the navigation icons, border included.
        assert!((bubble.width() - text.width() - 16.0).abs() <= 1.0, "{bubble:?} {text:?}");
        assert!((bubble.height() - text.height() - 10.0).abs() <= 1.0, "{bubble:?} {text:?}");
        // Centered above the Loop button, not floating at the pointer.
        assert!((bubble.center().x - loop_center.x).abs() <= 1.5, "{bubble:?} {loop_center:?}");
        assert!(bubble.bottom() <= tools_top && bubble.bottom() >= tools_top - 12.0, "{bubble:?} {tools_top}");
    }

    #[test]
    fn resizing_preserves_loop_focus() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let press = |width, key| {
            let event = |pressed| Event::Key {
                key, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::NONE,
            };
            let command = render(&ctx, width, true, vec![event(true)]).1;
            render(&ctx, width, true, vec![event(false)]);
            command
        };
        render(&ctx, 640., true, vec![]);
        for _ in 0..3 {
            press(640., egui::Key::Tab);
        }
        render(&ctx, 760., true, vec![]);
        assert_eq!(press(760., egui::Key::Enter), Some(Command::Loop));
    }

    fn label(out: &FullOutput, name: &str) -> Option<Pos2> {
        out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == name && !t.galley.elided => Some(t.pos + t.galley.size() / 2.0),
            _ => None,
        })
    }

    fn clock_bounds(out: &FullOutput) -> Rect {
        let mut bounds = Rect::NOTHING;
        for shape in &out.shapes {
            if let egui::Shape::Text(text) = &shape.shape
                && text.pos.y < CLOCK_H
            {
                bounds = bounds.union(Rect::from_min_size(text.pos, text.galley.size()));
            }
        }
        bounds
    }

    fn command_edge(out: &FullOutput, name: &str, left: bool) -> Option<f32> {
        out.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == name && !text.galley.elided => {
                let button_left = text.pos.x - 32.0;
                Some(if left { button_left } else { button_left + text.galley.size().x + 40.0 })
            }
            _ => None,
        })
    }

    fn zoom_icons(out: &FullOutput, width: f32) -> Vec<Pos2> {
        let mut centers: Vec<_> = out.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                let rect = Rect::from_points(&mesh.vertices.iter().map(|v| v.pos).collect::<Vec<_>>());
                (rect.width() == 16.0 && rect.height() == 16.0 && rect.center().x > width - SCALE_WIDTH - 60.).then_some(rect.center())
            }
            _ => None,
        }).collect();
        centers.sort_by(|a, b| a.x.total_cmp(&b.x));
        // With the slider hidden, the last edit action can also be in this area.
        centers.drain(..centers.len().saturating_sub(2));
        centers
    }

    #[test]
    fn transport_preserves_labels_and_fits_the_timeline() {
        let ctx = Context::default();
        theme::apply(&ctx);
        for camera in [false, true] {
            for width in [584.0, 640.0, 760.0, 824.0, 924.0, 1024.0, 1280.0, 1550.0] {
                let (out, _) = render(&ctx, width, camera, vec![]);
                let clock = clock_bounds(&out).center();
                let play = label(&out, "Play").unwrap();
                let split = label(&out, "Split").unwrap();
                let icons = zoom_icons(&out, width);
                assert_eq!(icons.len(), 2, "missing zoom icons at {width}");
                let (minus, plus) = (icons[0], icons[1]);
                assert!((clock.x - width / 2.0).abs() < 1.0);
                assert!(play.x < split.x && (play.y - split.y).abs() < 2.0);
                assert!(minus.x > width - SCALE_WIDTH - 60. && plus.x > width - 40.0);
                assert!((split.y - minus.y).abs() < 2.0 && (minus.y - plus.y).abs() < 2.0);
                let row_center_gap = (CLOCK_H + theme::CONTROL_H) / 2.0 + theme::GROUP_GAP;
                assert!((split.y - clock.y - row_center_gap).abs() < 2.0, "split y {} clock y {} expected {}", split.y, clock.y, row_center_gap);
                let compact = label(&out, "Add").is_some();
                if width == 584.0 && camera { assert!(compact); }
                if width >= 760.0 || !camera { assert!(!compact); }
                assert_eq!(label(&out, "Add zoom").is_some(), !compact);
                assert_eq!(label(&out, "Add mask").is_some(), !compact);
                assert_eq!(label(&out, "Add camera").is_some(), camera && !compact);
            }
        }
    }

    #[test]
    fn editing_commands_have_eight_point_gaps_and_zoom_icons_stay_compact() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let (out, _) = render(&ctx, 1280.0, true, vec![]);
        let labels = ["Split", "Add zoom", "Add mask", "Add camera"];
        for pair in labels.windows(2) {
            let right = command_edge(&out, pair[0], false).unwrap();
            let next = command_edge(&out, pair[1], true).unwrap();
            // Galley bounds can differ fractionally from the allocated button width.
            assert!((next - right - theme::ROW_GAP).abs() < 0.25, "{} to {}: {}", pair[0], pair[1], next - right);
        }
        let icons = zoom_icons(&out, 1280.0);
        assert_eq!(icons.len(), 2);
        assert!((icons[1].x - icons[0].x - theme::CONTROL_H - 2.*theme::DETAIL_GAP - SCALE_WIDTH).abs() < 0.25);
    }

    #[test]
    fn transport_spacing_and_play_size_are_stable() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let (out, _) = render(&ctx, 924.0, false, vec![]);
        let clock = clock_bounds(&out);
        let play = out.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(r) if r.rect.width() == PLAY_W && r.fill != Color32::TRANSPARENT => Some(r.rect),
            _ => None,
        }).expect("play button");
        assert_eq!(play.size(), vec2(PLAY_W, theme::CONTROL_H));
        assert!((clock.center().y - CLOCK_H / 2.0).abs() < 1.0);
        assert!((command_edge(&out, "Split", true).unwrap() - play.right() - 3.0 * theme::ROW_GAP - 2.0 * theme::CONTROL_H).abs() < 0.25);
        assert_eq!(CLOCK_H, 24.0);
    }

    #[test]
    fn status_fits_beside_the_clock_at_minimum_width() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let message = "This recording has no audio: system audio and the microphone were off.";
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(584., 100.))),
            ..Default::default()
        }, |ui| {
            clock(ui, "0:00.0", "0:48.7", Some(message));
            assert_eq!(ui.min_rect().height(), CLOCK_H);
        });
        let mut digits = Rect::NOTHING;
        let mut note = Rect::NOTHING;
        for shape in output.shapes {
            if let egui::Shape::Text(text) = shape.shape {
                let bounds = Rect::from_min_size(text.pos, text.galley.size());
                if text.galley.text() == message {
                    assert!(text.galley.elided);
                    note = bounds;
                } else {
                    digits = digits.union(bounds);
                }
            }
        }
        assert!(note.is_positive() && note.right() + theme::GROUP_GAP <= digits.left() + 1., "{note:?} {digits:?}");
        assert!((digits.center().x - 292.).abs() < 1.);
    }

    #[test]
    fn clock_cells_keep_width_across_digits() {
        let ctx = Context::default();
        theme::apply(&ctx);
        crate::app::test_frame(&ctx, RawInput::default(), |ui| {
            let font = theme::TypeRole::Body.font();
            let digit_w = digit_width(ui, &font);
            for (a, b) in [("0:00.0", "1:11.1"), ("9:59.9", "0:00.0"), ("125:34.5", "888:88.8")] {
                assert_eq!(tabular_width(ui, a, &font, digit_w), tabular_width(ui, b, &font, digit_w), "{a} vs {b}");
            }
        });
    }

    #[test]
    fn transport_pressed_selected_focus_and_disabled_states_are_distinct() {
        fn render(ctx: &Context, state: &str, looping: bool) -> (FullOutput, theme::Palette) {
            let mut palette = None;
            let output = crate::app::test_frame(ctx, RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(640.0, 200.0))),
                ..Default::default()
            }, |ui| {
                palette = Some(pal(ui));
                set_preview(ui, state);
                clock(ui, "0:00.0", "0:48.7", None);
                widgets::gap(ui, theme::GROUP_GAP);
                tools(ui, false, false, looping, &mut 20.0, 20.0..=400.0);
            });
            (output, palette.unwrap())
        }
        let ctx = Context::default();
        theme::apply(&ctx);
        let (pressed, _) = render(&ctx, "pressed", false);
        assert!(pressed.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(r) if r.rect.width() == PLAY_W && r.fill != theme::accent() && r.fill != Color32::TRANSPARENT)));
        assert!(pressed.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(rect) if rect.fill == theme::accent())));

        let (selected, p) = render(&ctx, "idle", true);
        assert!(selected.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(rect) if rect.fill == p.pressed)));
        assert!(!selected.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(rect) if rect.rect.width() == theme::CONTROL_H && rect.fill == theme::accent())));

        let (focused, _) = render(&ctx, "focus", false);
        assert!(focused.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(r) if r.rect.width() > PLAY_W && r.stroke.color == p.accent_line)));

        let (disabled, _) = render(&ctx, "disabled", false);
        assert!(disabled.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(r) if r.rect.width() == PLAY_W && r.fill == p.control)));
        assert!(!disabled.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(r) if r.fill == theme::accent())));
    }

    #[test]
    fn loop_keeps_repeat_icon_in_both_states() {
        for looping in [false, true] {
            let ctx = Context::default();
            theme::apply(&ctx);
            crate::app::test_frame(&ctx, RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(100.0, 100.0))),
                ..Default::default()
            }, |ui| {
                let _ = loop_button(ui, looping);
            });
            let has_icon = |slug| ctx.data(|data| {
                data.get_temp::<egui::TextureHandle>(Id::new(("chunk-icon", slug))).is_some()
            });
            assert!(has_icon("arrows-repeat"));
            assert!(!has_icon("checkmark"));
        }
    }

    #[test]
    fn transport_buttons_dispatch_independently() {
        for (width, camera) in [(584., true), (924., false), (1280., true)] {
            let ctx = Context::default();
            theme::apply(&ctx);
            let frame = |events| render(&ctx, width, camera, events);
            let (out, _) = frame(vec![]);
            let center = label(&out, "Play").unwrap();
            let split = label(&out, "Split").unwrap();
            let loop_pos = pos2(
                command_edge(&out, "Split", true).unwrap() - theme::ROW_GAP - theme::CONTROL_H / 2.0,
                split.y,
            );
            let beginning = loop_pos - vec2(theme::CONTROL_H + theme::ROW_GAP, 0.);
            for (pos, expected) in [
                (center, Command::PlayPause),
                (beginning, Command::FromBeginning),
                (split, Command::Split),
                (loop_pos, Command::Loop),
            ] {
                let button = |pressed| Event::PointerButton {
                    pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
                };
                frame(vec![Event::PointerMoved(pos), button(true)]);
                let (out, command) = frame(vec![button(false)]);
                assert_eq!(command, Some(expected));
                if expected == Command::FromBeginning {
                    assert!(out.platform_output.events.iter().any(|event| matches!(
                        event,
                        egui::output::OutputEvent::Clicked(info) if info.label.as_deref() == Some(FROM_BEGINNING)
                    )));
                }
            }
        }
    }

    #[test]
    fn zoom_buttons_change_only_the_view_scale_and_stop_at_the_limits() {
        fn frame(ctx: &Context, scale: &mut f32, events: Vec<Event>) -> FullOutput {
            crate::app::test_frame(ctx, RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(924.0, 40.0))),
                events,
                ..Default::default()
            }, |ui| { tools(ui, false, false, false, scale, 20.0..=400.0); })
        }
        fn click(ctx: &Context, scale: &mut f32, increase: bool) {
            let icons = zoom_icons(&frame(ctx, scale, vec![]), 924.0);
            assert_eq!(icons.len(), 2);
            let pos = icons[usize::from(increase)];
            let button = |pressed| Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            frame(ctx, scale, vec![Event::PointerMoved(pos), button(true)]);
            frame(ctx, scale, vec![button(false)]);
        }
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut scale = 80.0;
        click(&ctx, &mut scale, true);
        assert_eq!(scale, 100.0);
        click(&ctx, &mut scale, false);
        assert_eq!(scale, 80.0);
        scale = 400.0;
        click(&ctx, &mut scale, true);
        assert_eq!(scale, 400.0);
        scale = 20.0;
        click(&ctx, &mut scale, false);
        assert_eq!(scale, 20.0);
    }

    #[test]
    fn compact_add_menu_dispatches_the_same_commands() {
        for &(expected, _, name, _) in ADD {
            let ctx = Context::default();
            theme::apply(&ctx);
            let frame = |events| render(&ctx, 480.0, true, events);
            let click = |pos| {
                let button = |pressed| Event::PointerButton {
                    pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
                };
                frame(vec![Event::PointerMoved(pos), button(true)]);
                frame(vec![button(false)]).1
            };
            let (out, _) = frame(vec![]);
            assert_eq!(click(label(&out, "Add").unwrap()), None);
            let (menu, _) = frame(vec![]);
            assert_eq!(click(label(&menu, name).unwrap()), Some(expected));
        }
    }
}
