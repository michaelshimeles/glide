//! Navigation shared by recording setup and the editor.
use super::{editor::Tab, theme::pal};
use egui::{Rect, Sense, Shape, Stroke, StrokeKind, Ui, vec2};

pub const WIDTH: f32 = 52.;

fn panel(ui: &mut Ui, id: &'static str, contents: impl FnOnce(&mut Ui)) {
    egui::Panel::right(id)
        .exact_size(WIDTH)
        .resizable(false)
        .frame(egui::Frame::new().fill(pal(ui).window).inner_margin(egui::Margin::symmetric(8, 12)))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.;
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
    let stroke = Stroke::new(1.65, color);
    let at = |x, y| rect.center() + vec2(x, y);
    let line = |points: &[(f32, f32)]| {
        painter.add(Shape::line(points.iter().map(|&(x,y)| at(x,y)).collect(), stroke));
    };
    let frame = |x, y, w, h| {
        painter.rect_stroke(Rect::from_min_size(at(x, y), vec2(w, h)), 2, stroke, StrokeKind::Middle);
    };
    match tab {
        None => {
            frame(-9., -8., 18., 13.);
            painter.circle_filled(at(0., -1.5), 3., color);
            line(&[(0.,5.), (0.,8.)]);
            line(&[(-5.,8.), (5.,8.)]);
        }
        Some(Tab::Background) => {
            frame(-9., -8., 18., 16.);
            painter.circle_filled(at(-4., -3.), 1.7, color);
            line(&[(-8.,6.), (-3.,1.), (0.,4.), (5.,-2.), (9.,2.)]);
        }
        Some(Tab::Cursor) => line(&[(-7.,-9.), (8.,-1.), (2.,1.), (6.,7.), (2.,9.), (-2.,3.), (-6.,7.), (-7.,-9.)]),
        Some(Tab::Camera) => {
            frame(-9., -6., 12., 12.);
            line(&[(3.,-2.), (9.,-6.), (9.,6.), (3.,2.)]);
        }
        Some(Tab::Animation) => {
            painter.circle_stroke(at(3.,0.), 6., stroke);
            for y in [-4.,0.,4.] {
                line(&[(-9.,y), (if y == 0. { -6. } else { -5. },y)]);
            }
        }
        Some(Tab::Audio) => {
            for (x,h) in [(-8.,2.),(-4.,6.),(0.,9.),(4.,4.),(8.,2.)] {
                line(&[(x,-h),(x,h)]);
            }
        }
        Some(Tab::Captions) => {
            frame(-10., -7., 20., 14.);
            for x in [-6., 2.] {
                line(&[(x+4.,-3.),(x+1.,-3.),(x,-2.),(x,2.),(x+1.,3.),(x+4.,3.)]);
            }
        }
        Some(Tab::Transcript) => {
            frame(-7., -9., 14., 18.);
            for y in [-4.,0.,4.] {
                line(&[(-4.,y),(if y == 4. { 1. } else { 4. },y)]);
            }
        }
        Some(Tab::Shortcuts) => {
            frame(-10., -7., 20., 14.);
            for y in [-3.,0.] {
                for x in [-6.,-2.,2.,6.] {
                    painter.circle_filled(at(x,y), 0.95, color);
                }
            }
            line(&[(-4.,3.5),(4.,3.5)]);
        }
        Some(Tab::Teleprompter) => {
            frame(-9., -8., 18., 14.);
            for y in [-4.,-1.,2.] {
                line(&[(-5.,y),(5.,y)]);
            }
            line(&[(-5.,9.),(5.,9.)]);
        }
    }
    if response.clicked() {
        ui.ctx().request_repaint();
    }
    response.on_hover_text(label).clicked()
}
