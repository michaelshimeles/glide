//! Timeline status, playback, edits and view scale.
use egui::{FontId, RichText, Sense, Stroke, Ui, vec2};

use super::editor::Editor;
use super::icons::Icon;
use super::theme::{self, pal};
use super::widgets::{self, button_width, fmt_time};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Command {
    PlayPause,
    Loop,
    Split,
    Zoom,
    Mask,
    Camera,
}

// Use the same commands, names and shortcuts in the row and its compact menu.
const ADD: &[(Command, Icon, &str, &str)] = &[
    (Command::Zoom, Icon::ZoomIn, "Add zoom effect", "Add a zoom effect at the playhead (Z)"),
    (Command::Mask, Icon::SquarePlus, "Add mask", "Blur, pixelate or highlight a region (M)"),
    (Command::Camera, Icon::Columns, "Add camera layout", "Add a camera layout at the playhead"),
];

pub(super) fn editor(ui: &mut Ui, ed: &mut Editor) {
    let clock = format!("{} / {}", fmt_time(ed.playhead), fmt_time(ed.duration()));
    match controls(ui, &clock, ed.is_playing(), ed.looping, ed.rec.meta.camera.is_some(), &mut ed.px_per_sec) {
        Some(Command::PlayPause) => ed.toggle_play(),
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
        controls(ui, "0:00.0 / 0:00.0", false, false, false, &mut 20.0);
    });
}

fn playback_button(ui: &mut Ui, playing: bool) -> egui::Response {
    let (icon, label) = if playing { (Icon::Pause, "Pause") } else { (Icon::Play, "Play") };
    let (rect, response) = ui.allocate_exact_size(vec2(theme::CONTROL_H, theme::CONTROL_H), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    let p = pal(ui);
    let fill = if response.is_pointer_button_down_on() {
        p.secondary
    } else if response.hovered() {
        p.text.gamma_multiply(0.85)
    } else {
        p.text
    };
    ui.painter().circle_filled(rect.center(), rect.width() / 2.0, fill);
    if response.has_focus() {
        ui.painter().circle_stroke(rect.center(), rect.width() / 2.0 + 2.5, Stroke::new(1.5, p.accent_line));
    }
    icon.paint(ui, rect.center(), 16.0, p.sidebar);
    response.on_hover_text(format!("{label} (Space)"))
}

fn controls(ui: &mut Ui, clock: &str, playing: bool, looping: bool, camera: bool, scale: &mut f32) -> Option<Command> {
    let mut command = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::DETAIL_GAP;
        let bar = ui.available_rect_before_wrap();
        let p = pal(ui);
        let caption = |text: &str| RichText::new(text).size(theme::CAPTION).line_height(Some(theme::CAPTION_LINE_H)).color(p.secondary);
        ui.label(caption(clock));

        let additions = if camera { ADD } else { &ADD[..2] };
        let playback = theme::CONTROL_H + theme::ROW_GAP + button_width(ui, "Loop", true);
        let split = button_width(ui, "Split", true) + theme::DETAIL_GAP;
        let full: f32 = additions.iter().map(|(_, _, label, _)| button_width(ui, label, true) + theme::DETAIL_GAP).sum::<f32>() - theme::DETAIL_GAP;
        let zoom_label = ui.painter().layout_no_wrap("View zoom".into(), FontId::proportional(theme::CAPTION), p.secondary).size().x;
        let fixed = split + theme::SECTION_GAP + zoom_label + theme::ROW_GAP;
        // Keep the playback group centered when possible. Collapse the Add
        // commands together before they push playback into the time display.
        let room = bar.width() - fixed - playback / 2.0 - theme::TASK_GAP;
        let compact = room - full - 88.0 < bar.width() / 3.0;
        let add = if compact { button_width(ui, "Add", true) } else { full };
        let track = (room - add - bar.width() / 2.0).clamp(88.0, 120.0);
        let edit_x = bar.right() - fixed - add - track;
        let play_x = (bar.center().x - playback / 2.0).min(edit_x - theme::TASK_GAP - playback);
        ui.add_space((play_x - ui.cursor().left()).max(0.0));
        if playback_button(ui, playing).clicked() {
            command = Some(Command::PlayPause);
        }
        widgets::gap_x(ui, theme::ROW_GAP);
        if widgets::icon_text_button(ui, Icon::ArrowsRotateClockwise, "Loop", Some(looping)).on_hover_text("Loop playback (L)").clicked() {
            command = Some(Command::Loop);
        }

        ui.add_space((edit_x - ui.cursor().left()).max(0.0));
        if widgets::icon_text_button(ui, Icon::Scissors, "Split", None).on_hover_text("Split at playhead (S)").clicked() {
            command = Some(Command::Split);
        }
        let mut add_buttons = |ui: &mut Ui| {
            for &(action, icon, label, tip) in additions {
                if widgets::icon_text_button(ui, icon, label, None).on_hover_text(tip).clicked() {
                    command = Some(action);
                    if compact {
                        ui.close();
                    }
                }
            }
        };
        if compact {
            let button = widgets::flat_button_quiet(ui, "Add", Some(Icon::AngleDown), false);
            egui::Popup::menu(&button).show(add_buttons);
        } else {
            add_buttons(ui);
        }

        widgets::gap_x(ui, theme::SECTION_GAP);
        let label = ui.label(caption("View zoom"));
        widgets::gap_x(ui, theme::ROW_GAP);
        ui.visuals_mut().selection.bg_fill = p.accent_line;
        ui.spacing_mut().slider_width = track;
        ui.spacing_mut().slider_rail_height = theme::SLIDER_RAIL_H;
        let response = ui.add(
            egui::Slider::new(scale, 20.0..=400.0)
                .logarithmic(true)
                .show_value(false)
                .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: theme::SLIDER_KNOB_ASPECT }),
        ).labelled_by(label.id).on_hover_text("Zoom the timeline view");
        widgets::repaint_compact_slider(ui, &response, f64::from(*scale), 20.0..=400.0, true, track);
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
            command = controls(ui, "125:34.5 / 167:12.0", false, false, camera, &mut scale);
            assert!(ui.min_rect().width() <= width + 1.0, "{width} {:?}", ui.min_rect());
            assert_eq!(ui.min_rect().height(), theme::CONTROL_H);
        });
        (output, command)
    }

    fn label(out: &FullOutput, name: &str) -> Option<Pos2> {
        out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == name && !t.galley.elided => Some(t.pos + t.galley.size() / 2.0),
            _ => None,
        })
    }

    #[test]
    fn transport_preserves_labels_and_fits_the_timeline() {
        let ctx = Context::default();
        theme::apply(&ctx);
        for camera in [false, true] {
            for width in [584.0, 640.0, 760.0, 824.0, 924.0, 1024.0, 1280.0, 1550.0] {
                let (out, _) = render(&ctx, width, camera, vec![]);
                let clock = label(&out, "125:34.5 / 167:12.0").unwrap();
                let looping = label(&out, "Loop").unwrap();
                let split = label(&out, "Split").unwrap();
                let view = label(&out, "View zoom").unwrap();
                assert!(clock.x < looping.x && looping.x < split.x && split.x < view.x);
                let compact = label(&out, "Add").is_some();
                if width == 584.0 { assert!(compact); }
                if width >= 1280.0 || (width == 924.0 && !camera) { assert!(!compact); }
                assert_eq!(label(&out, "Add zoom effect").is_some(), !compact);
                assert_eq!(label(&out, "Add mask").is_some(), !compact);
                assert_eq!(label(&out, "Add camera layout").is_some(), camera && !compact);
            }
        }
    }

    #[test]
    fn compact_add_menu_dispatches_the_same_commands() {
        for &(expected, _, name, _) in ADD {
            let ctx = Context::default();
            theme::apply(&ctx);
            let frame = |events| render(&ctx, 584.0, true, events);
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
