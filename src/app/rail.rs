//! Navigation shared by recording setup and the editor.
use super::{editor::Tab, icons::Icon, theme::pal};
use egui::{Sense, Stroke, StrokeKind, Ui, vec2};

pub const WIDTH: f32 = 52.;

fn panel(ui: &mut Ui, id: &'static str, contents: impl FnOnce(&mut Ui)) {
    egui::Panel::right(id)
        .exact_size(WIDTH)
        .resizable(false)
        .frame(egui::Frame::new().fill(pal(ui).window).inner_margin(egui::Margin::symmetric(8, 12)))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = super::theme::ROW_GAP;
            contents(ui);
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

fn icon(tab: Option<Tab>) -> Icon {
    match tab {
        None => Icon::Screencast,
        Some(Tab::Background) => Icon::Image,
        Some(Tab::Cursor) => Icon::Cursor,
        Some(Tab::Camera) => Icon::VideoCamera,
        Some(Tab::Animation) => Icon::Activity,
        Some(Tab::Audio) => Icon::Waveform,
        Some(Tab::Captions) => Icon::ClosedCaptioning,
        Some(Tab::Transcript) => Icon::AlignTextLeft,
        Some(Tab::Shortcuts) => Icon::Keyboard,
        Some(Tab::Teleprompter) => Icon::Text,
    }
}

fn button(ui: &mut Ui, tab: Option<Tab>, label: &str, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(36., 36.), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label));
    let p = pal(ui);
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 9, super::theme::YELLOW);
    } else if response.is_pointer_button_down_on() {
        painter.rect_filled(rect, 9, p.pressed);
    } else if response.hovered() {
        painter.rect_filled(rect, 9, p.hover);
    }
    if response.has_focus() {
        painter.rect_stroke(rect, 9, Stroke::new(1.5, p.text), StrokeKind::Inside);
    }
    let color = if selected { super::theme::ON_YELLOW } else if response.hovered() { p.text } else { p.secondary };
    icon(tab).paint(ui, rect.center(), 16.0, color);
    if response.clicked() {
        ui.ctx().request_repaint();
    }
    if response.hovered() && !response.is_pointer_button_down_on() {
        let frame = egui::Frame::popup(ui.style())
            .inner_margin(egui::Margin::symmetric(12, 8))
            .shadow(egui::epaint::Shadow::NONE);
        egui::Popup::from_response(&response)
            .kind(egui::PopupKind::Tooltip)
            .frame(frame)
            .align(egui::RectAlign::LEFT)
            .gap(super::theme::ROW_GAP)
            .interactable(false)
            .show(|ui| { ui.label(label); });
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(out.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Text(t) if t.galley.text() == "Cursor"
                && t.pos.x + t.galley.size().x < 800. - WIDTH)));
    }
}
