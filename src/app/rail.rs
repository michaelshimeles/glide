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
    response.on_hover_text(label).clicked()
}
