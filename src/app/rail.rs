//! Navigation shared by recording setup and the editor.
use super::{editor::Tab, icons::Icon, theme::pal};
use egui::{Sense, Stroke, StrokeKind, Ui, vec2};

pub const WIDTH: f32 = 52.;
pub(super) const ICON_SIZE: f32 = 16.;

pub(super) fn canvas(ui: &Ui) -> egui::Color32 {
    if ui.visuals().dark_mode { egui::Color32::from_rgb(28, 28, 30) } else { egui::Color32::from_rgb(228, 228, 231) }
}

fn panel(ui: &mut Ui, id: &'static str, contents: impl FnOnce(&mut Ui)) {
    let p = pal(ui);
    egui::Panel::right(id)
        .exact_size(WIDTH)
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(if id == "capture-rail" { p.window } else { canvas(ui) }).inner_margin(4))
        .show(ui, |ui| {
            let height = ui.available_height();
            egui::Frame::new().fill(p.inspector).corner_radius(22).inner_margin(3).stroke(Stroke::new(1., p.separator)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                egui::ScrollArea::vertical().max_height((height - 8.).max(36.))
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, contents);
            });
        });
}

pub fn setup(ui: &mut Ui, script: &mut bool) {
    panel(ui, "capture-rail", |ui| {
        let capture = button(ui, None, "Capture", !*script);
        let prompter = button(ui, Some(Tab::Teleprompter), "Teleprompter", *script);
        if capture || prompter {
            *script = prompter;
        }
    });
}

pub fn editor(ui: &mut Ui, selected: Option<Tab>) -> Option<Tab> {
    let mut next = None;
    panel(ui, "editor-rail", |ui| {
        for (tab, label) in Tab::ALL {
            if button(ui, Some(tab), label, selected == Some(tab)) {
                next = Some(tab);
            }
        }
    });
    next
}

pub(super) const fn icon(tab: Option<Tab>) -> Icon {
    match tab {
        None => Icon::Screencast,
        Some(Tab::Background) => Icon::Video,
        Some(Tab::Cursor) => Icon::Cursor,
        Some(Tab::Camera) => Icon::Camera,
        Some(Tab::Animation) => Icon::Bolt,
        Some(Tab::Audio) => Icon::VolumeHigh,
        Some(Tab::Transcript) => Icon::AlignTextJustify,
        Some(Tab::Shortcuts) => Icon::Keyboard,
        Some(Tab::Teleprompter) => Icon::CardStack,
    }
}

fn button(ui: &mut Ui, tab: Option<Tab>, label: &str, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(36., 36.), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
    let p = pal(ui);
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 18, super::theme::YELLOW);
    } else if response.is_pointer_button_down_on() {
        painter.rect_filled(rect, 18, p.pressed);
    } else if response.hovered() {
        painter.rect_filled(rect, 18, p.hover);
    }
    if response.has_focus() {
        painter.rect_stroke(rect, 18, Stroke::new(1.5, p.text), StrokeKind::Inside);
    }
    let color = if selected { super::theme::ON_YELLOW } else if response.hovered() { p.text } else { p.secondary };
    icon(tab).paint(ui, rect.center(), ICON_SIZE, color);
    if response.clicked() {
        ui.ctx().request_repaint();
    }
    if response.hovered() && !response.is_pointer_button_down_on() {
        super::widgets::left_tooltip(ui, &response, 12., label);
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcript_tooltip_has_compact_balanced_padding() {
        let ctx = egui::Context::default();
        super::super::theme::apply(&ctx);
        let render = |events| crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.))),
            events,
            ..Default::default()
        }, |ui| { editor(ui, None); });
        render(vec![]);
        render(vec![egui::Event::PointerMoved(egui::pos2(774., 178.))]);
        let out = render(vec![]);
        let text = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "Transcript" => Some(egui::Rect::from_min_size(t.pos, t.galley.size())),
            _ => None,
        }).unwrap();
        let frame = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.rect.contains_rect(text) && r.rect.height() < 50. => Some(r.rect),
            _ => None,
        }).unwrap();
        assert!((frame.center() - text.center()).length() <= 1.);
        assert!((frame.width() - text.width() - 16.).abs() <= 1., "{frame:?} {text:?}");
        assert!((frame.height() - text.height() - 10.).abs() <= 1., "{frame:?} {text:?}");
    }

    #[test]
    fn rail_has_equal_top_and_right_insets() {
        for capture in [true, false] {
            let ctx = egui::Context::default();
            let out = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.))),
                ..Default::default()
            }, |ui| {
                if capture { setup(ui, &mut false); } else { editor(ui, None); }
            });
            let rail = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.corner_radius == egui::CornerRadius::same(22) => Some(r.rect),
                _ => None,
            }).unwrap();
            assert_eq!(rail.top(), 800. - rail.right());
        }
    }

    #[test]
    fn editor_rail_paints_the_svg_repo_navigation_glyphs() {
        let ctx = egui::Context::default();
        super::super::theme::apply(&ctx);
        let out = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.))),
            ..Default::default()
        }, |ui| { editor(ui, None); });
        let painted: std::collections::BTreeSet<_> = out.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Mesh(m) if m.texture_id != egui::TextureId::default() => Some(m.texture_id),
            _ => None,
        }).collect();
        let expected: std::collections::BTreeSet<_> = [
            "video", "camera", "volume-high", "card-stack",
            "align-text-justify", "cursor", "bolt", "keyboard",
        ].iter().map(|slug| {
            ctx.data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new(("chunk-icon", *slug))))
                .unwrap_or_else(|| panic!("rail did not load the {slug} mask")).id()
        }).collect();
        assert_eq!(painted, expected);
    }

    #[test]
    fn hover_shows_panel_name_on_the_left_without_a_delay() {
        let ctx = egui::Context::default();
        super::super::theme::apply(&ctx);
        let render = |events| {
            crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.))),
                events,
                ..Default::default()
            }, |ui| { editor(ui, None); })
        };
        render(vec![]);
        render(vec![egui::Event::PointerMoved(egui::pos2(774., 74.))]);
        let out = render(vec![]);
        assert_eq!(out.platform_output.cursor_icon, egui::CursorIcon::PointingHand);
        assert!(out.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Text(t) if t.galley.text() == "Camera"
                && t.pos.x + t.galley.size().x < 800. - WIDTH)));
    }
}
