//! Preview playback and the separate timeline editing toolbar.
use egui::{FontId, Sense, Stroke, Ui, vec2};

use super::editor::Editor;
use super::icons::{self, Icon};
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
    (Command::Mask, Icon::EyeSlash, "Add mask", "Blur, pixelate or highlight a region (M)"),
    (Command::Camera, Icon::VideoCamera, "Add camera layout", "Add a camera layout at the playhead"),
];

pub(super) fn playback(ui: &mut Ui, ed: &mut Editor) {
    let clock = format!("{} / {}", fmt_time(ed.playhead), fmt_time(ed.duration()));
    let command = transport(ui, &clock, ed.is_playing(), ed.looping);
    dispatch(ed, command);
}

pub(super) fn edits(ui: &mut Ui, ed: &mut Editor) {
    let command = tools(ui, ed.rec.meta.camera.is_some(), &mut ed.px_per_sec);
    dispatch(ed, command);
}

fn dispatch(ed: &mut Editor, command: Option<Command>) {
    match command {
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
        transport(ui, "0:00.0 / 0:00.0", false, false);
        widgets::gap(ui, theme::GROUP_GAP);
        tools(ui, false, &mut 20.0);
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

fn transport(ui: &mut Ui, clock: &str, playing: bool, looping: bool) -> Option<Command> {
    let mut command = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::DETAIL_GAP;
        let bar = ui.available_rect_before_wrap();
        // Anchor the button to the preview, independent of clock digits and tracks.
        let play_x = bar.center().x - theme::CONTROL_H / 2.0;
        let time = ui.painter().layout_no_wrap(clock.into(), FontId::proportional(theme::BODY), pal(ui).secondary);
        ui.add_space(play_x - bar.left() - theme::GROUP_GAP - time.size().x);
        ui.label(time);
        ui.add_space(play_x - ui.cursor().left());
        if playback_button(ui, playing).clicked() {
            command = Some(Command::PlayPause);
        }
        widgets::gap_x(ui, theme::ROW_GAP);
        if widgets::icon_text_button(ui, Icon::ArrowsRotateClockwise, "Loop", Some(looping)).on_hover_text("Loop playback (L)").clicked() {
            command = Some(Command::Loop);
        }

    });
    command
}

fn tools(ui: &mut Ui, camera: bool, scale: &mut f32) -> Option<Command> {
    let mut command = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
        let bar = ui.available_rect_before_wrap();
        let additions = if camera { ADD } else { &ADD[..2] };
        let split = button_width(ui, "Split", true) + theme::ROW_GAP;
        let full = additions.iter().map(|(_, _, label, _)| button_width(ui, label, true) + theme::ROW_GAP).sum::<f32>();
        let zoom_width = 2.0 * theme::CONTROL_H + theme::DETAIL_GAP;
        let room = bar.width() - split - theme::SECTION_GAP - zoom_width;
        let compact = room < full + theme::TASK_GAP;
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

        ui.spacing_mut().item_spacing.x = theme::DETAIL_GAP;
        ui.add_space((ui.available_width() - zoom_width).max(0.0));
        let size = vec2(theme::CONTROL_H, theme::CONTROL_H);
        let symbol = |ui: &mut Ui, name: &str, increase: bool, enabled: bool| {
            widgets::symbol_button(ui, name, enabled, size, true, |ui, center, color| {
                icons::zoom_icon(ui, center, 16.0, color, increase);
            })
        };
        if symbol(ui, "Zoom out timeline view", false, *scale > 20.0)
            .on_hover_text("Zoom out the timeline view").clicked()
        {
            *scale = (*scale / 1.25).max(20.0);
        }
        widgets::gap_x(ui, theme::DETAIL_GAP);
        if symbol(ui, "Zoom in timeline view", true, *scale < 400.0)
            .on_hover_text("Zoom in the timeline view").clicked()
        {
            *scale = (*scale * 1.25).min(400.0);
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
            let playback = transport(ui, "125:34.5 / 167:12.0", false, false);
            widgets::gap(ui, theme::GROUP_GAP);
            command = tools(ui, camera, &mut scale).or(playback);
            assert!(ui.min_rect().width() <= width + 1.0, "{width} {:?}", ui.min_rect());
            assert_eq!(ui.min_rect().height(), 2.0 * theme::CONTROL_H + theme::GROUP_GAP);
        });
        (output, command)
    }

    fn label(out: &FullOutput, name: &str) -> Option<Pos2> {
        out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == name && !t.galley.elided => Some(t.pos + t.galley.size() / 2.0),
            _ => None,
        })
    }

    fn command_edge(out: &FullOutput, name: &str, left: bool) -> Option<f32> {
        out.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == name && !text.galley.elided => {
                let button_left = text.pos.x - 28.0;
                Some(if left { button_left } else { button_left + text.galley.size().x + 36.0 })
            }
            _ => None,
        })
    }

    fn zoom_icons(out: &FullOutput, width: f32) -> Vec<Pos2> {
        let mut centers: Vec<_> = out.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                let rect = Rect::from_points(&mesh.vertices.iter().map(|v| v.pos).collect::<Vec<_>>());
                (rect.width() == 16.0 && rect.height() == 16.0 && rect.center().x > width - 80.0).then_some(rect.center())
            }
            _ => None,
        }).collect();
        centers.sort_by(|a, b| a.x.total_cmp(&b.x));
        centers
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
                let icons = zoom_icons(&out, width);
                assert_eq!(icons.len(), 2, "missing timeline zoom icons at {width}");
                let (minus, plus) = (icons[0], icons[1]);
                assert!(clock.x < width / 2.0 && looping.x > width / 2.0);
                assert!(split.x < 80.0 && minus.x > width - 80.0 && plus.x > width - 40.0);
                assert!((clock.y - looping.y).abs() < 2.0);
                assert!((split.y - minus.y).abs() < 2.0 && (minus.y - plus.y).abs() < 2.0);
                assert!(split.y - looping.y >= theme::CONTROL_H + theme::GROUP_GAP - 1.0);
                let compact = label(&out, "Add").is_some();
                if width == 584.0 && camera { assert!(compact); }
                if width >= 760.0 || !camera { assert!(!compact); }
                assert_eq!(label(&out, "Add zoom effect").is_some(), !compact);
                assert_eq!(label(&out, "Add mask").is_some(), !compact);
                assert_eq!(label(&out, "Add camera layout").is_some(), camera && !compact);
            }
        }
    }

    #[test]
    fn editing_commands_have_eight_point_gaps_and_zoom_icons_stay_compact() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let (out, _) = render(&ctx, 1280.0, true, vec![]);
        let labels = ["Split", "Add zoom effect", "Add mask", "Add camera layout"];
        for pair in labels.windows(2) {
            let right = command_edge(&out, pair[0], false).unwrap();
            let next = command_edge(&out, pair[1], true).unwrap();
            // Galley bounds can differ fractionally from the allocated button width.
            assert!((next - right - theme::ROW_GAP).abs() < 0.25, "{} to {}: {}", pair[0], pair[1], next - right);
        }
        let icons = zoom_icons(&out, 1280.0);
        assert_eq!(icons.len(), 2);
        assert!((icons[1].x - icons[0].x - theme::CONTROL_H - theme::DETAIL_GAP).abs() < 0.01);
    }

    #[test]
    fn play_stays_centered_above_edits() {
        for (width, camera) in [(584., true), (924., false), (1280., true)] {
            let ctx = Context::default();
            theme::apply(&ctx);
            let frame = |events| render(&ctx, width, camera, events);
            let (out, _) = frame(vec![]);
            let center = egui::pos2(width / 2., theme::CONTROL_H / 2.);
            for (pos, expected) in [
                (center, Command::PlayPause),
                (label(&out, "Loop").unwrap(), Command::Loop),
                (label(&out, "Split").unwrap(), Command::Split),
            ] {
                let button = |pressed| Event::PointerButton {
                    pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
                };
                frame(vec![Event::PointerMoved(pos), button(true)]);
                assert_eq!(frame(vec![button(false)]).1, Some(expected));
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
            }, |ui| { tools(ui, false, scale); })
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
