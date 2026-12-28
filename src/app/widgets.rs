//! Small UI building blocks in the macOS/paper-rs style.

use egui::{Color32, CornerRadius, Response, RichText, Sense, Stroke, Ui, vec2};

use super::theme::{self, pal};

/// egui already advances by item_spacing after each widget.
pub fn gap(ui: &mut Ui, points: f32) {
    ui.add_space((points - ui.spacing().item_spacing.y).max(0.0));
}

pub fn heading(ui: &mut Ui, title: &str) {
    gap(ui, theme::SECTION_GAP);
    heading_text(ui, title);
}

pub fn heading_text(ui: &mut Ui, title: &str) {
    ui.heading(RichText::new(title).font(theme::semibold(theme::BODY)).color(pal(ui).text));
    gap(ui, theme::HEADING_GAP);
}

/// A titled inspector section.
pub fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    if ui.min_rect().height() > 0.0 {
        gap(ui, theme::SECTION_GAP);
    }
    heading_text(ui, title);
    add(ui);
}

/// Center the line between widget bounds, accounting for egui's automatic row spacing.
pub fn panel_divider(ui: &mut Ui) {
    let inset = theme::TASK_GAP / 2.0;
    gap(ui, inset);
    let y = ui.cursor().top();
    ui.painter().hline(ui.available_rect_before_wrap().x_range(), y, Stroke::new(1.0, pal(ui).separator));
    ui.add_space(inset);
}

pub fn divided_section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    panel_divider(ui);
    heading_text(ui, title);
    add(ui);
}

pub fn disclosure(title: impl Into<egui::WidgetText>) -> egui::CollapsingHeader {
    egui::CollapsingHeader::new(title).icon(|ui, openness, response| {
        let center = response.rect.center();
        let rotation = egui::emath::Rot2::from_angle(openness * std::f32::consts::FRAC_PI_2);
        let points = [vec2(-2.0, -4.0), vec2(2.0, 0.0), vec2(-2.0, 4.0)]
            .map(|offset| center + rotation * offset);
        let color = if response.hovered() || response.has_focus() { pal(ui).text } else { pal(ui).secondary };
        ui.painter().add(egui::Shape::line(points.to_vec(), Stroke::new(1.7, color)));
    })
}

/// Label on the left, control on the right.
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    control_row(ui, label, theme::CONTROL_H, |ui| {
        ui.spacing_mut().interact_size.y = theme::CONTROL_H;
        add(ui);
    });
}

pub fn control_row(ui: &mut Ui, label: &str, height: f32, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.label(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
}

/// A labelled slider; returns true when changed.
pub fn slider(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, suffix: &str) -> bool {
    stepped_slider(ui, label, v, range, suffix, 0.)
}

pub fn stepped_slider(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, suffix: &str, step: f64) -> bool {
    let mut changed = false;
    let label_width = ui.painter().layout_no_wrap(label.to_owned(), egui::FontId::proportional(theme::BODY), pal(ui).text).size().x;
    let available = ui.available_width() - label_width - theme::ROW_GAP;
    let width = available.clamp(126.0, theme::PROPERTY_W);
    control_row(ui, label, theme::PROPERTY_H, |ui| {
        let spacing = ui.spacing_mut();
        spacing.interact_size = vec2(theme::VALUE_W, theme::PROPERTY_H);
        spacing.item_spacing.x = theme::ROW_GAP;
        spacing.slider_width = width - theme::VALUE_W - theme::ROW_GAP;
        spacing.button_padding.x = theme::DETAIL_GAP;
        // Opening a panel must preserve values between slider increments.
        let line = pal(ui).accent_line;
        let selection = &mut ui.visuals_mut().selection;
        selection.bg_fill = line;
        if line != theme::YELLOW {
            selection.stroke.color = Color32::WHITE;
        }
        let slider = egui::Slider::new(v, range).clamping(egui::SliderClamping::Edits);
        let r = ui.add(
            (if step > 0. { slider.step_by(step) } else { slider })
                .suffix(suffix)
                .max_decimals(2)
                .custom_formatter(|n, _| format!("{n:.2}").trim_end_matches('0').trim_end_matches('.').to_owned())
                .trailing_fill(true),
        );
        changed = r.changed();
    });
    changed
}

/// Keep the track compact while giving the switch a full-height target.
pub fn switch(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    let (target, mut resp) = ui.allocate_exact_size(vec2(36.0, theme::CONTROL_H), Sense::click());
    let rect = egui::Rect::from_center_size(target.center(), vec2(34.0, 20.0));
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, label));
    let t = ui.ctx().animate_bool(resp.id, *on);
    let p = pal(ui);
    let off = if ui.visuals().dark_mode { Color32::from_rgb(0x4a, 0x4a, 0x4d) } else { Color32::from_rgb(0xd9, 0xd9, 0xdc) };
    let bg = lerp_color(off, theme::accent(), t);
    ui.painter().rect_filled(rect, 10, bg);
    let edge = if *on && !ui.visuals().dark_mode { p.accent_line } else { p.control_border };
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), 12, Stroke::new(1.5, p.text), egui::StrokeKind::Outside);
    }
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    ui.painter().circle(egui::pos2(x, rect.center().y), 8.0, lerp_color(Color32::WHITE, theme::ON_YELLOW, t), Stroke::new(0.5, p.control_border));
    resp
}

/// Label + switch on one row.
pub fn toggle_row(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
    let mut changed = false;
    control_row(ui, label, theme::CONTROL_H, |ui| changed = switch(ui, label, on).changed());
    changed
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_shapes_fit_without_changing_project_values() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for shape in crate::project::model::CameraShape::ALL {
            let mut c = crate::project::model::CameraStyle { shape, size: 0.333, border: 2.5, ..Default::default() };
            let _ = ctx.run_ui(egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 800.))),
                ..Default::default()
            }, |ui| {
                assert!(!camera_look(ui, &mut c));
                assert!(ui.min_rect().width() <= 281.);
            });
        }
    }

    #[test]
    fn divider_keeps_sixteen_points_on_both_sides() {
        let ctx = egui::Context::default();
        for spacing in [4., 8.] {
            let mut bounds = (0., 0.);
            let output = ctx.run_ui(Default::default(), |ui| {
                ui.spacing_mut().item_spacing.y = spacing;
                bounds.0 = ui.label("Above").rect.bottom();
                panel_divider(ui);
                bounds.1 = ui.label("Below").rect.top();
            });
            let y = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::LineSegment { points, .. } => Some(points[0].y),
                _ => None,
            }).expect("panel divider");
            assert_eq!((y - bounds.0, bounds.1 - y), (16., 16.));
        }
    }

    #[test]
    fn panel_text_contrast() {
        fn luminance(c: Color32) -> f32 {
            let [r, g, b, _] = egui::Rgba::from(c).to_array();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        }
        for dark in [false, true] {
            let p = theme::palette(dark);
            if !dark {
                assert!(1.05 / (luminance(p.accent_line) + 0.05) >= 4.5);
            }
            for background in [p.sidebar, p.inspector, p.popover, p.window, p.field] {
                for text in [p.text, p.secondary, p.accent_text] {
                    let a = luminance(text);
                    let b = luminance(background);
                    assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
                }
                let (a, b) = (luminance(p.accent_line), luminance(background));
                assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 3.);
            }
        }
        assert!((luminance(theme::YELLOW) + 0.05) / (luminance(theme::ON_YELLOW) + 0.05) >= 7.);
    }

    #[test]
    fn focused_switch_responds_to_space() {
        let ctx = egui::Context::default();
        let mut on = false;
        for pressed in [false, true] {
            let mut input = egui::RawInput::default();
            if pressed {
                input.events.push(egui::Event::Key {
                    key: egui::Key::Space,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let _ = ctx.run_ui(input, |ui| {
                let response = switch(ui, "Camera", &mut on);
                assert!(response.rect.height() >= theme::CONTROL_H);
                response.request_focus();
            });
            assert_eq!(on, pressed);
        }
    }
}

/// Segmented control. Returns true when the selection changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    segments(ui, value, options, false)
}

pub fn choice<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    segments(ui, value, options, true)
}

fn segments<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)], fill: bool) -> bool {
    let mut changed = false;
    let p = pal(ui);
    egui::Frame::new()
        .fill(if ui.visuals().dark_mode { Color32::from_rgb(0x1f, 0x1f, 0x21) } else { Color32::from_rgb(0xe3, 0xe3, 0xe6) })
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.spacing_mut().interact_size.y = theme::CONTROL_H - 4.0;
            // Inside right-aligned rows items flow right to left; add them in
            // reverse so they still read left to right.
            let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
            ui.horizontal(|ui| {
                let count = options.len().max(1) as f32;
                let width = if fill { (ui.available_width() - 2.0 * (count - 1.0)) / count } else { 0.0 };
                let compact = fill && (count >= 4.0 || width < 60.0);
                // Share the spare room evenly around labels of different lengths.
                let mut widths = vec![width; options.len()];
                if compact {
                    for (w, (_, label)) in widths.iter_mut().zip(options) {
                        *w = ui.painter().layout_no_wrap((*label).to_owned(), egui::FontId::proportional(theme::CAPTION), p.text).size().x;
                    }
                    let padding = width - widths.iter().sum::<f32>() / count;
                    for w in &mut widths {
                        *w += padding;
                    }
                }
                ui.spacing_mut().button_padding.x = if compact { 4.0 } else { 6.0 };
                for i in 0..options.len() {
                    let index = if rtl { options.len() - 1 - i } else { i };
                    let (v, label) = &options[index];
                    let width = widths[index];
                    let sel = *value == *v;
                    let text = RichText::new(*label).size(if fill && !compact { theme::BODY } else { theme::CAPTION }).color(p.text);
                    let b = egui::Button::selectable(sel, text)
                        .fill(if sel { if ui.visuals().dark_mode { Color32::from_rgb(0x5c, 0x5c, 0x60) } else { Color32::WHITE } } else { Color32::TRANSPARENT })
                        .stroke(if sel { Stroke::new(0.5, p.control_border) } else { Stroke::NONE })
                        .corner_radius(CornerRadius::same(5))
                        .min_size(vec2(width, theme::CONTROL_H - 4.0));
                    let response = ui.add(b);
                    if response.has_focus() {
                        ui.painter().rect_stroke(response.rect, 5, Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
                    } else if response.hovered() && !sel {
                        ui.painter().rect_filled(response.rect, 5, p.hover);
                    }
                    if response.clicked() && !sel {
                        *value = *v;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Primary (accent) button.
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    primary_sized(ui, text, vec2(0., 26.))
}

pub fn primary_sized(ui: &mut Ui, text: &str, size: egui::Vec2) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(theme::ON_YELLOW).font(theme::semibold(theme::BODY)))
            .fill(theme::accent())
            .stroke(Stroke::new(1., pal(ui).accent_line))
            .corner_radius(CornerRadius::same(7))
            .min_size(size),
    )
}

/// Big round record button.
pub fn record_button(ui: &mut Ui, size: f32, recording: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let hover = resp.hovered();
    let c = rect.center();
    ui.painter().circle_filled(c, size / 2.0, if hover { Color32::from_rgb(255, 80, 70) } else { Color32::from_rgb(255, 59, 48) });
    if recording {
        let s = size * 0.28;
        ui.painter().rect_filled(egui::Rect::from_center_size(c, vec2(s, s)), CornerRadius::same(3), Color32::WHITE);
    } else {
        ui.painter().circle_filled(c, size * 0.18, Color32::WHITE);
    }
    resp
}

/// sRGB colour picker on a project colour.
pub fn color_edit(ui: &mut Ui, c: &mut crate::project::model::Color) -> bool {
    let mut col = Color32::from_rgba_unmultiplied(c.0[0], c.0[1], c.0[2], c.0[3]);
    let changed = egui::color_picker::color_edit_button_srgba(ui, &mut col, egui::color_picker::Alpha::Opaque).changed();
    if changed {
        let [r, g, b, a] = col.to_srgba_unmultiplied();
        c.0 = [r, g, b, a];
    }
    changed
}

/// Small secondary caption text.
pub fn caption(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(theme::CAPTION).color(pal(ui).secondary));
}

/// Format milliseconds as m:ss.t
pub fn fmt_time(ms: f64) -> String {
    let s = (ms / 1000.0).max(0.0);
    format!("{}:{:04.1}", (s / 60.0) as u64, s % 60.0)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    Back,
    Settings,
    Undo,
    Redo,
    Restart,
    Close,
    Pause,
    Play,
}

/// Small borderless toolbar button with a vector icon (Inter has no arrows).
pub fn icon_button(ui: &mut Ui, icon: Icon, enabled: bool) -> Response {
    let toolbar = matches!(icon, Icon::Back | Icon::Settings | Icon::Undo | Icon::Redo);
    let size = if toolbar { vec2(theme::CONTROL_H, theme::CONTROL_H) } else { vec2(26.0, 22.0) };
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let p = pal(ui);
    if toolbar {
        let label = match icon { Icon::Back => "Back to recording setup", Icon::Settings => "Settings", Icon::Undo => "Undo", _ => "Redo" };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled && ui.is_enabled(), label));
        if resp.has_focus() {
            ui.painter().rect_stroke(rect, 6, Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
        }
    }
    if enabled && resp.hovered() {
        let fill = if resp.is_pointer_button_down_on() { p.pressed } else { p.hover };
        ui.painter().rect_filled(rect, CornerRadius::same(5), fill);
    }
    let color = if enabled { p.text } else { p.tertiary };
    let stroke = Stroke::new(1.5, color);
    let c = rect.center();
    let painter = ui.painter();
    let arc = |from: f32, to: f32, r: f32, cy: f32| -> Vec<egui::Pos2> {
        (0..=16)
            .map(|i| {
                let a = from + (to - from) * i as f32 / 16.0;
                egui::pos2(c.x + r * a.cos(), cy - r * a.sin())
            })
            .collect()
    };
    use std::f32::consts::PI;
    match icon {
        Icon::Back => {
            painter.add(egui::Shape::line(vec![c + vec2(3., -6.), c + vec2(-3., 0.), c + vec2(3., 6.)], Stroke::new(2., color)));
        }
        Icon::Settings => {
            let teeth = (0..8).flat_map(|i| {
                [(-0.25, 6.), (-0.16, 8.), (0.16, 8.), (0.25, 6.)].map(|(offset, radius)| {
                    c + egui::Vec2::angled((i as f32 + offset) * PI / 4.) * radius
                })
            }).collect();
            painter.add(egui::Shape::closed_line(teeth, stroke));
            painter.circle_stroke(c, 2.5, stroke);
        }
        Icon::Undo | Icon::Redo => {
            let flip = if icon == Icon::Redo { -1.0 } else { 1.0 };
            let mut pts = vec![egui::pos2(c.x + flip * 5.5, c.y + 5.0)];
            pts.extend(arc(0.0, PI, 5.5, c.y + 1.5).into_iter().map(|q| egui::pos2(c.x + (q.x - c.x) * flip, q.y)));
            let end = *pts.last().unwrap();
            painter.add(egui::Shape::line(pts, stroke));
            painter.line_segment([end, egui::pos2(end.x - 3.0, end.y - 3.0)], stroke);
            painter.line_segment([end, egui::pos2(end.x + 3.0, end.y - 3.0)], stroke);
        }
        Icon::Restart => {
            let pts = arc(PI * 0.35, PI * 2.15, 6.0, c.y);
            let end = pts[0];
            painter.add(egui::Shape::line(pts, stroke));
            painter.line_segment([end, egui::pos2(end.x - 3.5, end.y - 0.5)], stroke);
            painter.line_segment([end, egui::pos2(end.x + 0.5, end.y + 3.5)], stroke);
        }
        Icon::Close => {
            let d = 4.5;
            painter.line_segment([c + vec2(-d, -d), c + vec2(d, d)], stroke);
            painter.line_segment([c + vec2(-d, d), c + vec2(d, -d)], stroke);
        }
        Icon::Pause => {
            for dx in [-3.0, 3.0] {
                painter.rect_filled(egui::Rect::from_center_size(c + vec2(dx, 0.0), vec2(3.0, 11.0)), CornerRadius::same(1), color);
            }
        }
        Icon::Play => {
            let pts = vec![c + vec2(-4.0, -6.0), c + vec2(6.0, 0.0), c + vec2(-4.0, 6.0)];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
    }
    resp
}

/// Outline of a camera bubble filling `rect`, clockwise: a rounded rect with
/// corner radius `radius`, or a superellipse when `n` > 0.
pub fn bubble_outline(rect: egui::Rect, radius: f32, n: f32) -> Vec<egui::Pos2> {
    let c = rect.center();
    let (hw, hh) = (rect.width() / 2.0, rect.height() / 2.0);
    if n > 0.0 {
        return (0..128)
            .map(|i| {
                let t = i as f32 / 128.0 * std::f32::consts::TAU;
                let (ct, st) = (t.cos(), t.sin());
                c + vec2(ct.signum() * ct.abs().powf(2.0 / n) * hw, st.signum() * st.abs().powf(2.0 / n) * hh)
            })
            .collect();
    }
    let r = radius.clamp(0.0, hw.min(hh));
    let mut pts = Vec::with_capacity(4 * 17);
    // Corner centres, starting top right and going clockwise (y down).
    for (k, (sx, sy)) in [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].into_iter().enumerate() {
        let cc = c + vec2(sx * (hw - r), sy * (hh - r));
        let a0 = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::FRAC_PI_2;
        for j in 0..=16 {
            let a = a0 + j as f32 / 16.0 * std::f32::consts::FRAC_PI_2;
            pts.push(cc + vec2(a.cos(), a.sin()) * r);
        }
    }
    pts
}

/// A small icon of a camera shape (with the current roundness).
fn shape_icon(ui: &Ui, rect: egui::Rect, c: &crate::project::model::CameraStyle, color: Color32) {
    let (w, h) = if c.shape.is_square() { (16.0, 16.0) } else { (22.0, 13.0) };
    let r = egui::Rect::from_center_size(rect.center(), vec2(w, h));
    let pts = bubble_outline(r, c.radius(w as f64, h as f64) as f32, c.squircle_exponent() as f32);
    ui.painter().add(egui::Shape::closed_line(pts, Stroke::new(1.5, color)));
}

/// Show a normalized value as a percentage without rounding untouched values.
pub fn percent(ui: &mut Ui, label: &str, value: &mut f64, limits: std::ops::RangeInclusive<f64>) -> bool {
    let mut pct = *value * 100.;
    if stepped_slider(ui, label, &mut pct, *limits.start() * 100.0..=*limits.end() * 100.0, "%", 1.) {
        *value = pct / 100.;
        return true;
    }
    false
}

pub fn camera_look(ui: &mut Ui, c: &mut crate::project::model::CameraStyle) -> bool {
    use crate::project::model::{CameraAspect, CameraShape, CameraStyle};
    let before = *c;
    let p = pal(ui);
    ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
    heading_text(ui, "Shape");
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let bw = ((ui.available_width() - 16.0) / 5.0).max(30.0);
        for shape in CameraShape::ALL {
            let sel = c.shape == shape;
            let (rect, resp) = ui.allocate_exact_size(vec2(bw, 30.0), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, sel, shape.label()));
            let fill = if sel { theme::accent() } else if resp.hovered() { p.hover } else { p.control };
            ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
            shape_icon(ui, rect, &CameraStyle { shape, ..*c }, if sel { theme::ON_YELLOW } else { p.text });
            if resp.has_focus() {
                ui.painter().rect_stroke(rect, 6, Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
            }
            if resp.on_hover_text(shape.label()).clicked() {
                c.shape = shape;
            }
        }
    });
    if !c.shape.is_square() {
        row(ui, "Aspect ratio", |ui| {
            egui::ComboBox::from_id_salt("camera-aspect").width(theme::PROPERTY_W)
                .selected_text(match c.aspect {
                    CameraAspect::Original => "Original", CameraAspect::Vertical => "9:16",
                    CameraAspect::Horizontal => "16:9", CameraAspect::Square => "1:1",
                }).show_ui(ui, |ui| {
                    for (value, name) in [(CameraAspect::Original, "Original"), (CameraAspect::Horizontal, "16:9"), (CameraAspect::Vertical, "9:16"), (CameraAspect::Square, "1:1")] {
                        ui.selectable_value(&mut c.aspect, value, name);
                    }
                });
        });
    }
    if c.shape.uses_roundness() {
        let mut radius = c.roundness * 2.;
        if percent(ui, "Roundness", &mut radius, 0.0..=1.0) {
            c.roundness = radius / 2.;
        }
    }
    divided_section(ui, "Size and position", |ui| {
        percent(ui, "Size", &mut c.size, 0.1..=0.8);
        percent(ui, "During zoom", &mut c.zoom_scale, 0.3..=1.0);
        gap(ui, theme::GROUP_GAP);
        row(ui, "Corner", |ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            for (label, tip, pos) in [("↘", "Bottom right", (1.,1.)), ("↙", "Bottom left", (0.,1.)), ("↗", "Top right", (1.,0.)), ("↖", "Top left", (0.,0.))] {
                let sel = (c.position.x, c.position.y) == pos;
                let r = ui.add_sized([40., theme::CONTROL_H], egui::Button::selectable(sel, label));
                r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, sel, tip));
                if r.on_hover_text(tip).clicked() {
                    c.position = crate::engine::geom::v2(pos.0, pos.1);
                }
            }
        });
        percent(ui, "Horizontal", &mut c.position.x, 0.0..=1.0);
        percent(ui, "Vertical", &mut c.position.y, 0.0..=1.0);
    });
    divided_section(ui, "Effects", |ui| {
        stepped_slider(ui, "Border width", &mut c.border, 0.0..=20.0, " px", 1.);
        if c.border > 0. {
            row(ui, "Border color", |ui| {
                color_edit(ui, &mut c.border_color);
            });
        }
        toggle_row(ui, "Shadow", &mut c.shadow);
        toggle_row(ui, "Mirror camera", &mut c.mirror);
    });
    *c != before
}
