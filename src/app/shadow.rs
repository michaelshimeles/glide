//! Interactive shadow direction, distance, intensity and blur controls.

use egui::{Color32, CornerRadius, EventFilter, Key, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, vec2};

use super::theme::{self, pal};
use super::{panel, widgets};
use crate::project::model::Shadow;

const STAGE: f32 = 288.0;
const DIRECTIONS: [(&str, f64, f32, f32); 8] = [
    ("Top left", 225.0, 0., 0.),
    ("Top", 270.0, 0.5, 0.),
    ("Top right", 315.0, 1., 0.),
    ("Left", 180.0, 0., 0.5),
    ("Right", 0.0, 1., 0.5),
    ("Bottom left", 135.0, 0., 1.),
    ("Bottom", 90.0, 0.5, 1.),
    ("Bottom right", 45.0, 1., 1.),
];

#[derive(Clone, Copy)]
enum DragMode {
    Handle,
    Torch,
}

#[derive(Clone, Copy)]
struct StageDrag {
    mode: DragMode,
    start: Pos2,
    initial: Shadow,
}

#[derive(Clone, Copy, Debug)]
struct Geometry {
    ux: f32,
    uy: f32,
    torch: Vec2,
    handle: Vec2,
}

fn normalize_angle(angle: f64) -> f64 {
    angle.rem_euclid(360.0)
}

/// Where the drag handle sits for a distance, in the scaled units `map_point`
/// and `pointer_offset` use. Zero sits on the subject's edge and 100 on the
/// stage's edge along the current angle, so full distance reaches the corner
/// on a diagonal.
fn handle_radius(rect: Rect, angle: f64, distance: f64) -> f32 {
    let (uy, ux) = (normalize_angle(angle).to_radians() as f32).sin_cos();
    let scale = STAGE / rect.height();
    let half = (rect.size() - vec2(36.0, 36.0)) / 2.0 * scale;
    // How far the stage edge is from the centre along this angle: the first
    // edge the ray meets, which is the corner on a diagonal.
    let edge = if ux == 0.0 {
        half.y
    } else if uy == 0.0 {
        half.x
    } else {
        (half.x / ux.abs()).min(half.y / uy.abs())
    };
    // Walk back from the corner to the subject, and add the subject's half size.
    24.0 + (edge - 24.0) * (distance.clamp(0.0, 100.0) as f32 / 100.0)
}

fn geometry(rect: Rect, shadow: &Shadow) -> Geometry {
    let angle = normalize_angle(shadow.angle).to_radians() as f32;
    let (uy, ux) = angle.sin_cos();
    let u = vec2(ux, uy);
    let radius = handle_radius(rect, shadow.angle, shadow.distance);
    Geometry {
        ux,
        uy,
        torch: u * -100.0,
        handle: u * radius,
    }
}

/// The stage the paint code and tests measure against: the widget's own size.
fn stage_rect() -> Rect {
    Rect::from_center_size(Pos2::ZERO, vec2(277.0, 172.0))
}

fn map_point(rect: Rect, offset: Vec2) -> Pos2 {
    rect.center() + offset * (rect.height() / STAGE)
}

fn pointer_offset(rect: Rect, pointer: Pos2) -> Vec2 {
    (pointer - rect.center()) * (STAGE / rect.height())
}

/// Distance for a handle position, the inverse of `handle_radius`.
fn pointer_distance(rect: Rect, offset: Vec2) -> f64 {
    let angle = offset.angle().to_degrees() as f64;
    let edge = handle_radius(rect, angle, 100.0);
    let inner = handle_radius(rect, angle, 0.0);
    ((offset.length() - inner) / (edge - inner) * 100.0).round().clamp(0.0, 100.0) as f64
}

fn update_from_pointer(shadow: &mut Shadow, mode: DragMode, offset: Vec2) {
    if offset == Vec2::ZERO {
        if matches!(mode, DragMode::Handle) {
            shadow.distance = 0.0;
        }
        return;
    }
    let pointer_angle = offset.y.atan2(offset.x).to_degrees() as f64;
    match mode {
        DragMode::Handle => {
            shadow.angle = pointer_angle.round().rem_euclid(360.0);
            shadow.distance = pointer_distance(stage_rect(), offset);
        }
        DragMode::Torch => {
            shadow.angle = (pointer_angle + 180.0).round().rem_euclid(360.0);
        }
    }
}

fn nudge(shadow: &mut Shadow, angle_delta: i32, distance_delta: f64) {
    shadow.angle = (normalize_angle(shadow.angle) + angle_delta as f64).rem_euclid(360.0);
    shadow.distance = (shadow.distance + distance_delta).clamp(0.0, 100.0);
}

pub(super) fn controls(ui: &mut Ui, shadow: &mut Shadow) {
    ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
    stage(ui, shadow);
    let [a, b] = panel::pair(ui);
    panel::percent(ui, a, "Intensity", &mut shadow.intensity, 0. ..=150., 1.);
    panel::number(ui, b, "Angle", &mut shadow.angle, 0. ..=360., 1., "°");
    let [a, b] = panel::pair(ui);
    panel::number(ui, a, "Distance", &mut shadow.distance, 0. ..=100., 1., "px");
    panel::number(ui, b, "Blur", &mut shadow.blur, 0. ..=100., 1., "px");
}

fn snap_point(rect: Rect, x: f32, y: f32) -> Pos2 {
    rect.shrink(18.).lerp_inside(vec2(x, y))
}

fn stage(ui: &mut Ui, shadow: &mut Shadow) -> Response {
    let available = ui.available_rect_before_wrap();
    let width = available.width().min(277.);
    let rect = Rect::from_min_size(
        egui::pos2(available.left() + (available.width() - width) / 2.0, available.top()),
        vec2(width, 172.),
    );
    let mut response = ui.allocate_rect(rect, Sense::click_and_drag());
    let before = *shadow;
    let pressed = ui.input(|input| input.pointer.primary_pressed()) && response.is_pointer_button_down_on();
    if pressed {
        response.request_focus();
        if let Some(pointer) = response.interact_pointer_pos() {
            let handle = map_point(rect, geometry(rect, shadow).handle);
            let mode = if pointer.distance(handle) < 18.0 {
                DragMode::Handle
            } else {
                DragMode::Torch
            };
            ui.data_mut(|data| data.insert_temp(response.id, StageDrag { mode, start: pointer, initial: before }));
        }
    }
    if response.drag_stopped()
        || ui.input(|input| !input.pointer.primary_down() || input.key_pressed(Key::Escape))
    {
        ui.data_mut(|data| data.remove::<StageDrag>(response.id));
    } else if response.is_pointer_button_down_on()
        && let Some(pointer) = response.interact_pointer_pos()
        && let Some(drag) = ui.data(|data| data.get_temp::<StageDrag>(response.id))
    {
        match drag.mode {
            DragMode::Handle if pointer == drag.start => {
                shadow.angle = drag.initial.angle;
                shadow.distance = drag.initial.distance;
            }
            DragMode::Handle => {
                let delta = (pointer - drag.start) * (STAGE / rect.height());
                update_from_pointer(shadow, drag.mode, geometry(rect, &drag.initial).handle + delta);
            }
            DragMode::Torch => update_from_pointer(shadow, drag.mode, pointer_offset(rect, pointer)),
        }
    }

    if response.has_focus() {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
        let (left, right, up, down) = ui.input(|input| {
            (
                input.num_presses(Key::ArrowLeft),
                input.num_presses(Key::ArrowRight),
                input.num_presses(Key::ArrowUp),
                input.num_presses(Key::ArrowDown),
            )
        });
        if left + right + up + down > 0 {
            nudge(shadow, right as i32 - left as i32, up as f64 - down as f64);
        }
    }

    let scale = rect.height() / STAGE;
    let initial = geometry(rect, shadow);
    let object_rect = Rect::from_center_size(map_point(rect, Vec2::ZERO), vec2(48.0 * scale, 48.0 * scale));
    let object_hit = Rect::from_center_size(object_rect.center(), vec2(32.0, 32.0));
    let object = ui.interact(
        object_hit,
        ui.make_persistent_id("shadow-object"),
        Sense::click_and_drag(),
    );
    if ui.input(|input| input.pointer.any_pressed()) && object.is_pointer_button_down_on() {
        object.request_focus();
    }
    if object.clicked() {
        shadow.distance = 0.0;
    }
    object.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            ui.is_enabled(),
            shadow.distance == 0.0,
            "No offset",
        )
    });
    let object = object.on_hover_text("No offset");

    let mut dots = Vec::with_capacity(DIRECTIONS.len());
    for (index, &(name, angle, x, y)) in DIRECTIONS.iter().enumerate() {
        let center = snap_point(rect, x, y);
        let offset = pointer_offset(rect, center);
        // Keep the light and the drag handle reachable at the edge of the stage.
        if (offset - initial.torch).length() < 34.0 || (offset - initial.handle).length() < 34.0 {
            continue;
        }
        let hit = Rect::from_center_size(center, vec2(32.0, 32.0));
        let dot = ui.interact(
            hit,
            ui.make_persistent_id(("shadow-snap", index)),
            Sense::click_and_drag(),
        );
        if ui.input(|input| input.pointer.any_pressed()) && dot.is_pointer_button_down_on() {
            dot.request_focus();
        }
        if dot.clicked() {
            shadow.angle = angle;
            if shadow.distance == 0.0 {
                shadow.distance = Shadow::default().distance;
            }
        }
        let selected = shadow.distance > 0.0 && normalize_angle(shadow.angle) == angle;
        dot.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, ui.is_enabled(), selected, name)
        });
        let dot = dot
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(name);
        dots.push((center, dot));
    }

    let geometry = geometry(rect, shadow);
    let canvas = widgets::ControlCanvas::new(rect);
    let painter = ui.painter_at(rect);
    let p = pal(ui);
    canvas.fill(&painter, p);
    paint_beam(&painter, rect, shadow, geometry, p.accent_line);
    paint_shadow(&painter, rect, shadow, geometry);
    paint_object(ui, &object, object_rect, shadow, geometry, scale);
    let drag_mode = ui.data(|data| data.get_temp::<StageDrag>(response.id)).map(|drag| drag.mode);
    let over_torch = ui
        .input(|input| input.pointer.hover_pos().or(input.pointer.interact_pos()))
        .is_some_and(|pointer| pointer.distance(map_point(rect, geometry.torch)) <= 16.0);
    let over_child = object.hovered()
        || object.is_pointer_button_down_on()
        || over_torch
        || dots.iter().any(|(_, dot)| dot.hovered() || dot.is_pointer_button_down_on());
    paint_handle(
        &painter,
        rect,
        geometry,
        p,
        ui.visuals().dark_mode,
        response.hovered() && !over_child,
        response.is_pointer_button_down_on() && !over_child && !matches!(drag_mode, Some(DragMode::Torch)),
    );
    paint_torch(ui, rect, geometry, p);
    for (center, dot) in &dots {
        widgets::radio_dot(ui, dot, *center, false);
    }
    paint_corner_masks(&painter, rect, p.inspector);

    let painter = ui.painter();
    canvas.chrome(painter, p, response.has_focus());
    if *shadow != before {
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Other,
            ui.is_enabled(),
            format!("Shadow angle {}°, distance {} px. Left and right arrows change angle. Up and down arrows change distance.", normalize_angle(shadow.angle), shadow.distance),
        )
    });
    let cursor = if response.is_pointer_button_down_on() {
        egui::CursorIcon::Grabbing
    } else {
        egui::CursorIcon::Grab
    };
    response.on_hover_cursor(cursor).on_hover_text(
        "Drag the handle to set angle and distance. Drag elsewhere to move the flashlight. Use the arrow keys for fine adjustments.",
    )
}

fn paint_corner_masks(painter: &egui::Painter, rect: Rect, color: Color32) {
    use std::f32::consts::{FRAC_PI_2, PI};
    let radius = 8.0;
    let corners = [
        (rect.right_top(), egui::pos2(rect.right() - radius, rect.top() + radius), -FRAC_PI_2),
        (rect.right_bottom(), egui::pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (rect.left_bottom(), egui::pos2(rect.left() + radius, rect.bottom() - radius), FRAC_PI_2),
        (rect.left_top(), egui::pos2(rect.left() + radius, rect.top() + radius), PI),
    ];
    for (square, center, start) in corners {
        let arc: Vec<Pos2> = (0..=16)
            .map(|index| {
                let angle = start + index as f32 / 16.0 * FRAC_PI_2;
                center + vec2(angle.cos(), angle.sin()) * radius
            })
            .collect();
        for pair in arc.windows(2) {
            painter.add(egui::Shape::convex_polygon(
                vec![square, pair[0], pair[1]],
                color,
                Stroke::NONE,
            ));
        }
    }
}

fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        color.r(),
        color.g(),
        color.b(),
        (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn paint_beam(painter: &egui::Painter, rect: Rect, shadow: &Shadow, geometry: Geometry, accent: Color32) {
    let u = vec2(geometry.ux, geometry.uy);
    let perpendicular = vec2(-geometry.uy, geometry.ux);
    let blur = shadow.blur.clamp(0.0, 100.0) as f32;
    let intensity = shadow.intensity.clamp(0.0, 1.5) as f32;
    // Keep the far edge beyond the stage at every rotation, including its stroke.
    let reach = (rect.size().length() * 0.5 + 2.) * STAGE / rect.height();
    let spread = (225. + blur * 0.8) / 286.;
    let width = 11. + (reach + 86.) * spread;
    let points = [
        (-86.0, -11.0),
        (reach, -width),
        (reach, width),
        (-86.0, 11.0),
    ]
    .map(|(distance, offset)| map_point(rect, u * distance + perpendicular * offset));
    let glow = 0.4 + intensity / 1.66;
    widgets::gradient_polygon(
        painter,
        points,
        with_alpha(theme::YELLOW, 0.16 * glow),
        with_alpha(theme::YELLOW, 0.04 * glow),
    );
    painter.add(egui::Shape::closed_line(
        points.to_vec(),
        Stroke::new(1.0, with_alpha(accent, 0.4 * glow)),
    ));
}

fn paint_shadow(painter: &egui::Painter, rect: Rect, shadow: &Shadow, geometry: Geometry) {
    let u = vec2(geometry.ux, geometry.uy);
    let perpendicular = vec2(-geometry.uy, geometry.ux);
    let blur = shadow.blur.clamp(0.0, 100.0) as f32;
    let intensity = shadow.intensity.clamp(0.0, 1.5) as f32;
    let length = geometry.handle.length() + 76.0;
    const LAYERS: usize = 8;
    for layer in 0..LAYERS {
        let t = layer as f32 / (LAYERS - 1) as f32;
        let softness = (1.0 + blur / 8.0) * (1.0 - t);
        let points = [
            (-softness, -23.0 - softness),
            (length + softness, -38.0 - softness * 1.5),
            (length + softness, 38.0 + softness * 1.5),
            (-softness, 23.0 + softness),
        ]
        .map(|(distance, offset)| map_point(rect, u * distance + perpendicular * offset));
        let alpha = intensity * 0.6 * 0.18;
        widgets::gradient_polygon(
            painter,
            points,
            Color32::from_black_alpha((alpha * 255.0).round() as u8),
            Color32::TRANSPARENT,
        );
    }
}

fn paint_object(
    ui: &Ui,
    response: &Response,
    rect: Rect,
    shadow: &Shadow,
    geometry: Geometry,
    scale: f32,
) {
    let p = pal(ui);
    let painter = ui.painter();
    let radius = CornerRadius::same((12.0 * scale).round() as u8);
    let fill = if response.is_pointer_button_down_on() {
        theme::blend(p.control, p.pressed)
    } else if response.hovered() {
        theme::blend(p.control, p.hover)
    } else {
        p.control
    };
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, p.control_border),
        egui::StrokeKind::Inside,
    );

    let outline = widgets::bubble_outline(rect, 12.0 * scale, 0.0);
    let torch_direction = vec2(-geometry.ux, -geometry.uy);
    let lit = |point: Pos2| {
        (point - rect.center()).normalized().dot(torch_direction) > 0.15
    };
    let start = (0..outline.len()).find(|&index| !lit(outline[index])).unwrap_or(0);
    let mut run = Vec::new();
    for step in 0..=outline.len() {
        let point = outline[(start + step) % outline.len()];
        if lit(point) {
            run.push(point);
        } else if !run.is_empty() {
            if run.len() > 1 {
                painter.add(egui::Shape::line(std::mem::take(&mut run), Stroke::new(1.5, p.secondary)));
            }
            run.clear();
        }
    }
    if run.len() > 1 {
        painter.add(egui::Shape::line(run, Stroke::new(1.5, p.secondary)));
    }
    if shadow.distance == 0.0 {
        painter.circle_filled(rect.center(), 4.0 * scale, theme::accent());
        painter.circle_filled(rect.center(), 1.5 * scale, theme::ON_YELLOW);
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            CornerRadius::same((12.0 * scale + 2.0).round() as u8),
            Stroke::new(1.5, p.accent_line),
            egui::StrokeKind::Outside,
        );
    }
}

fn paint_handle(
    painter: &egui::Painter,
    rect: Rect,
    geometry: Geometry,
    p: theme::Palette,
    dark: bool,
    hovered: bool,
    pressed: bool,
) {
    widgets::Knob::new(map_point(rect, geometry.handle), true)
        .hovered(hovered)
        .pressed(pressed)
        .paint(painter, p, dark);
}

fn paint_torch(ui: &Ui, rect: Rect, geometry: Geometry, p: theme::Palette) {
    super::icons::Icon::Flashlight.paint_rotated(
        ui,
        map_point(rect, geometry.torch),
        20.0,
        p.text,
        geometry.uy.atan2(geometry.ux),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, Modifiers, PointerButton, RawInput, Shape};

    fn render_stage(ctx: &Context, shadow: &mut Shadow, events: Vec<Event>) -> (egui::FullOutput, Rect) {
        let mut stage_rect = None;
        let output = crate::app::test_frame(
            ctx,
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 320.0))),
                events,
                ..Default::default()
            },
            |ui| {
                stage_rect = Some(stage(ui, shadow).rect);
            },
        );
        (output, stage_rect.unwrap())
    }

    fn render(ctx: &Context, shadow: &mut Shadow, events: Vec<Event>) -> egui::FullOutput {
        render_stage(ctx, shadow, events).0
    }

    fn key_event(key: Key, pressed: bool) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn pointer(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn press_key(ctx: &Context, shadow: &mut Shadow, key: Key) -> egui::FullOutput {
        let output = render(ctx, shadow, vec![key_event(key, true)]);
        render(ctx, shadow, vec![key_event(key, false)]);
        output
    }

    #[test]
    fn shadow_fields_form_an_even_grid_below_the_stage() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow { intensity: 0.99375, distance: 99.125, ..Shadow::default() };
        let before = shadow;
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280., 360.))),
            ..Default::default()
        }, |ui| {
            ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
            controls(ui, &mut shadow);
        });
        assert_eq!(before, shadow);
        let mut boxes = output.shapes.iter().filter_map(|s| match &s.shape {
            Shape::Rect(r) if r.fill.a() == 255 => Some(r.rect),
            _ => None,
        });
        let stage = boxes.find(|r| r.size() == vec2(277., 172.)).unwrap();
        let mut fields: Vec<_> = boxes.filter(|r| r.height() == theme::CONTROL_H).collect();
        fields.sort_by_key(|r| (r.top() as i32, r.left() as i32));
        let [a, b, c, d] = fields[..] else { panic!("{fields:?}") };
        assert_eq!(a.top() - stage.bottom(), theme::ROW_GAP);
        assert_eq!(b.left() - a.right(), theme::ROW_GAP);
        assert_eq!(c.top() - a.bottom(), theme::ROW_GAP);
        assert_eq!(a.union(b).center().x, stage.center().x);
        assert_eq!(c.x_range(), a.x_range());
        assert_eq!(d.x_range(), b.x_range());
    }

    #[test]
    fn legacy_shadow_extremes_are_not_clamped_by_the_widget() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow { intensity: 0.85 / 0.6, angle: 360.0, distance: 100.0, blur: 100.0 };
        let before = shadow;
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 360.0))),
            ..Default::default()
        }, |ui| controls(ui, &mut shadow));
        assert_eq!(shadow, before);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            Shape::Text(text) if text.galley.text().contains("360")
        )));
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            Shape::Text(text) if text.galley.text().contains("100")
        )));
    }

    #[test]
    fn beam_reaches_past_every_corner_as_the_light_rotates() {
        let ctx = Context::default();
        theme::apply(&ctx);
        for angle in (0..360).step_by(5).chain([344]) {
            let mut shadow = Shadow { angle: angle as f64, ..Default::default() };
            let (out, rect) = render_stage(&ctx, &mut shadow, vec![]);
            let beam = out.shapes.iter().find_map(|s| match &s.shape {
                Shape::Mesh(m) if m.vertices.len() == 4 && m.vertices[0].color.r() > 0 => Some(m),
                _ => None,
            }).unwrap();
            let direction = Vec2::angled((angle as f32).to_radians());
            let end = beam.vertices[1].pos;
            for corner in [rect.left_top(), rect.right_top(), rect.left_bottom(), rect.right_bottom()] {
                assert!((end - corner).dot(direction) > 1., "beam ends inside the stage at {angle}°");
            }
        }
    }

    #[test]
    fn stage_surface_and_handle_match_the_shared_canvas_family() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let p = theme::palette(false);
        let mut shadow = Shadow::default();
        let (idle, rect) = render_stage(&ctx, &mut shadow, vec![]);
        assert!(idle.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Rect(r)
            if (r.rect.size() - rect.size()).length() < 0.01
                && r.corner_radius == CornerRadius::same(8)
                && r.fill == p.field)));
        assert!(idle.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Rect(r)
            if (r.rect.size() - rect.size()).length() < 0.01
                && r.corner_radius == CornerRadius::same(8)
                && r.stroke.width == 1.0
                && r.stroke.color == p.control_border)));
        let handle = map_point(rect, geometry(rect, &shadow).handle);
        assert_eq!(idle.shapes.iter().filter(|s| matches!(&s.shape, Shape::Circle(c)
            if c.radius == 9. && c.fill == theme::accent())).count(), 1);
        assert!(idle.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Circle(circle)
            if (circle.center - handle).length() < 0.01
                && circle.radius == 9.0
                && circle.fill == theme::accent())));
        assert!(idle.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Circle(circle)
            if (circle.center - handle).length() < 0.01
                && circle.radius == 2.5
                && circle.fill == theme::ON_YELLOW)));

        let hovered = render(&ctx, &mut shadow, vec![Event::PointerMoved(rect.center() + vec2(30.0, 0.0))]);
        assert!(hovered.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Circle(circle)
            if (circle.center - handle).length() < 0.01
                && circle.radius == 11.0
                && circle.stroke.width == 1.5
                && circle.stroke.color == p.text)));
        let dot_center = snap_point(rect, 1., 0.5);
        let over_dot = render(&ctx, &mut shadow, vec![Event::PointerMoved(dot_center)]);
        assert!(over_dot.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Circle(circle)
            if (circle.center - dot_center).length() < 0.01
                && circle.radius == 11.0
                && circle.stroke.width == 1.5
                && circle.stroke.color == p.text)));
        assert!(!over_dot.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Circle(circle)
            if (circle.center - handle).length() < 0.01 && circle.radius == 11.0)), "handle ring duplicates a snap dot ring");
        let torch_center = map_point(rect, geometry(rect, &shadow).torch);
        let over_torch = render(&ctx, &mut shadow, vec![Event::PointerMoved(torch_center)]);
        assert!(!over_torch.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Circle(circle)
            if (circle.center - handle).length() < 0.01 && circle.radius == 11.0)), "handle ring shows over the flashlight");

        let mut stage_id = None;
        let _ = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 320.0))),
            ..Default::default()
        }, |ui| {
            stage_id = Some(stage(ui, &mut shadow).id);
        });
        ctx.memory_mut(|memory| memory.request_focus(stage_id.unwrap()));
        let focused = render(&ctx, &mut shadow, vec![]);
        assert!(focused.shapes.iter().any(|shape| matches!(&shape.shape, Shape::Rect(r)
            if (r.rect.size() - (rect.size() + vec2(4.0, 4.0))).length() < 0.01
                && r.corner_radius == CornerRadius::same(10)
                && r.stroke.width == 1.5
                && r.stroke.color == p.accent_line)));
    }

    #[test]
    fn full_distance_reaches_the_stage_edge_and_corner() {
        let rect = stage_rect();
        let inside = rect.shrink(18.0);
        // At full distance the handle sits on the stage's edge for every angle
        // and never leaves the widget.
        for angle in (0..360).step_by(15) {
            let handle = map_point(rect, geometry(rect, &Shadow { angle: angle as f64, distance: 100.0, ..Shadow::default() }).handle);
            let on_edge = (handle.x - inside.left()).abs() < 0.5
                || (handle.x - inside.right()).abs() < 0.5
                || (handle.y - inside.top()).abs() < 0.5
                || (handle.y - inside.bottom()).abs() < 0.5;
            assert!(on_edge, "{angle}°: full distance is not on the stage edge at {handle:?}");
            assert!(inside.contains(handle), "{angle}°: handle leaves the stage at {handle:?}");
        }
        // The angle that aims at each corner puts the handle on that corner.
        for (corner, sign_x, sign_y) in [
            (inside.right_bottom(), 1.0, 1.0),
            (inside.left_bottom(), -1.0, 1.0),
            (inside.left_top(), -1.0, -1.0),
            (inside.right_top(), 1.0, -1.0),
        ] {
            let aim = ((corner - rect.center()).angle().to_degrees() as f64).rem_euclid(360.0);
            let handle = map_point(rect, geometry(rect, &Shadow { angle: aim, distance: 100.0, ..Shadow::default() }).handle);
            assert!((handle - corner).length() < 0.5, "{aim}°: {handle:?} is not at {corner:?}");
        }
        // Dragging to a corner reports the full distance. Halfway between the
        // subject's edge and the stage's right edge reports half.
        let mut shadow = Shadow::default();
        update_from_pointer(&mut shadow, DragMode::Handle, pointer_offset(rect, inside.right_bottom()));
        assert_eq!(
            (shadow.angle, shadow.distance),
            (((inside.right_bottom() - rect.center()).angle().to_degrees() as f64).round(), 100.0),
        );
        let mut shadow = Shadow::default();
        let travel = geometry(stage_rect(), &Shadow { angle: 0.0, distance: 100.0, ..Shadow::default() }).handle.x
            - geometry(stage_rect(), &Shadow { angle: 0.0, distance: 0.0, ..Shadow::default() }).handle.x;
        update_from_pointer(&mut shadow, DragMode::Handle, vec2(24.0 + travel / 2.0, 0.0));
        assert_eq!((shadow.angle, shadow.distance), (0.0, 50.0));
    }

    #[test]
    fn pointer_math_clamps_distance_and_wraps_angle() {
        let mut shadow = Shadow::default();
        // Due right, halfway from the subject's edge to the stage's right edge.
        let halfway = geometry(stage_rect(), &Shadow { angle: 0.0, distance: 50.0, ..Shadow::default() }).handle;
        update_from_pointer(&mut shadow, DragMode::Handle, halfway);
        assert_eq!(shadow.angle, 0.0);
        assert_eq!(shadow.distance, 50.0);
        update_from_pointer(&mut shadow, DragMode::Handle, vec2(-1000.0, 0.0));
        assert_eq!(shadow.distance, 100.0);
        update_from_pointer(&mut shadow, DragMode::Handle, Vec2::ZERO);
        assert_eq!(shadow.distance, 0.0);
        assert_eq!(shadow.angle, 180.0);
        update_from_pointer(&mut shadow, DragMode::Torch, Vec2::ZERO);
        assert_eq!(shadow.angle, 180.0);
        update_from_pointer(&mut shadow, DragMode::Torch, vec2(0.0, -1.0));
        assert_eq!(shadow.angle, 90.0);
        update_from_pointer(&mut shadow, DragMode::Torch, vec2(-1.0, 0.01));
        assert_eq!(shadow.angle, 359.0);
        update_from_pointer(&mut shadow, DragMode::Torch, vec2(-1.0, 0.0));
        assert_eq!(shadow.angle, 0.0);
    }

    #[test]
    fn keyboard_nudging_wraps_and_clamps() {
        let mut shadow = Shadow {
            angle: 359.0,
            distance: 0.0,
            ..Shadow::default()
        };
        nudge(&mut shadow, 1, -1.0);
        assert_eq!((shadow.angle, shadow.distance), (0.0, 0.0));
        nudge(&mut shadow, -1, 101.0);
        assert_eq!((shadow.angle, shadow.distance), (359.0, 100.0));
    }

    #[test]
    fn default_torch_hides_only_the_nearby_snap_dot() {
        let geometry = geometry(stage_rect(), &Shadow::default());
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(277., 172.));
        for (name, _, x, y) in DIRECTIONS {
            let offset = pointer_offset(rect, snap_point(rect, x, y));
            assert_eq!((offset - geometry.torch).length() < 34., name == "Top");
        }
    }

    #[test]
    fn maximum_distance_handle_drags_and_escape_stops_updates() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow { distance: 100.0, ..Shadow::default() };
        let (_, rect) = render_stage(&ctx, &mut shadow, vec![]);
        let start = map_point(rect, geometry(rect, &shadow).handle);
        render(&ctx, &mut shadow, vec![Event::PointerMoved(start), pointer(start, true)]);
        let target = map_point(rect, geometry(stage_rect(), &Shadow { angle: 0.0, distance: 50.0, ..Shadow::default() }).handle);
        render(&ctx, &mut shadow, vec![Event::PointerMoved(target)]);
        assert_eq!((shadow.angle, shadow.distance), (0.0, 50.0));
        press_key(&ctx, &mut shadow, Key::Escape);
        render(&ctx, &mut shadow, vec![Event::PointerMoved(start)]);
        assert_eq!((shadow.angle, shadow.distance), (0.0, 50.0));
    }

    #[test]
    fn grabbing_the_handle_off_center_preserves_the_offset() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow { angle: 89.75, distance: 25.125, ..Shadow::default() };
        let before = shadow;
        let (_, rect) = render_stage(&ctx, &mut shadow, vec![]);
        let grip = vec2(5., 2.);
        let start = map_point(rect, geometry(rect, &shadow).handle) + grip;
        render(&ctx, &mut shadow, vec![Event::PointerMoved(start), pointer(start, true)]);
        assert_eq!(shadow, before);
        render(&ctx, &mut shadow, vec![pointer(start, false)]);
        assert_eq!(shadow, before);
        render(&ctx, &mut shadow, vec![pointer(start, true)]);
        let target = map_point(rect, geometry(stage_rect(), &Shadow { angle: 0.0, distance: 50.0, ..Shadow::default() }).handle) + grip;
        render(&ctx, &mut shadow, vec![Event::PointerMoved(target)]);
        assert_eq!((shadow.angle, shadow.distance), (0., 50.));
    }

    #[test]
    fn handle_drag_updates_angle_and_distance() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow::default();
        let (_, rect) = render_stage(&ctx, &mut shadow, vec![]);
        let handle = map_point(rect, geometry(rect, &shadow).handle);
        render(
            &ctx,
            &mut shadow,
            vec![Event::PointerMoved(handle), pointer(handle, true)],
        );
        let target = map_point(rect, geometry(stage_rect(), &Shadow { angle: 0.0, distance: 50.0, ..Shadow::default() }).handle);
        render(&ctx, &mut shadow, vec![Event::PointerMoved(target)]);
        render(&ctx, &mut shadow, vec![pointer(target, false)]);
        assert_eq!((shadow.angle, shadow.distance), (0.0, 50.0));
    }

    #[test]
    fn torch_drag_moves_the_light_without_changing_distance() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow::default();
        let (_, rect) = render_stage(&ctx, &mut shadow, vec![]);
        let start = map_point(rect, vec2(-40.0, 40.0));
        render(
            &ctx,
            &mut shadow,
            vec![Event::PointerMoved(start), pointer(start, true)],
        );
        assert_eq!((shadow.angle, shadow.distance), (315.0, 25.0));
        let target = map_point(rect, vec2(40.0, -40.0));
        render(&ctx, &mut shadow, vec![Event::PointerMoved(target)]);
        render(&ctx, &mut shadow, vec![pointer(target, false)]);
        assert_eq!((shadow.angle, shadow.distance), (135.0, 25.0));
    }

    #[test]
    fn snap_dots_and_center_stay_in_sync() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow::default();
        let (_, rect) = render_stage(&ctx, &mut shadow, vec![]);
        let top_left = snap_point(rect, 0., 0.);
        for pos in [top_left] {
            render(
                &ctx,
                &mut shadow,
                vec![Event::PointerMoved(pos), pointer(pos, true)],
            );
            render(&ctx, &mut shadow, vec![pointer(pos, false)]);
        }
        assert_eq!((shadow.angle, shadow.distance), (225.0, 25.0));

        shadow.distance = 0.0;
        render(&ctx, &mut shadow, vec![]);
        render(
            &ctx,
            &mut shadow,
            vec![Event::PointerMoved(top_left), pointer(top_left, true)],
        );
        render(&ctx, &mut shadow, vec![pointer(top_left, false)]);
        assert_eq!(shadow.distance, 25.0);

        let center = rect.center();
        render(
            &ctx,
            &mut shadow,
            vec![Event::PointerMoved(center), pointer(center, true)],
        );
        render(&ctx, &mut shadow, vec![pointer(center, false)]);
        assert_eq!(shadow.distance, 0.0);
    }

    #[test]
    fn stage_and_snap_dots_work_by_keyboard_with_focus_rings() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut shadow = Shadow {
            angle: 359.0,
            distance: 0.0,
            ..Shadow::default()
        };
        let mut stage_id = None;
        let mut stage_rect = None;
        let mut dot_id = None;
        crate::app::test_frame(
            &ctx,
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 320.0))),
                ..Default::default()
            },
            |ui| {
                let response = stage(ui, &mut shadow);
                stage_id = Some(response.id);
                stage_rect = Some(response.rect);
                dot_id = Some(ui.make_persistent_id(("shadow-snap", 0)));
            },
        );
        ctx.memory_mut(|memory| memory.request_focus(stage_id.unwrap()));
        let output = press_key(&ctx, &mut shadow, Key::ArrowRight);
        assert_eq!(shadow.angle, 0.0);
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            Shape::Rect(rect) if rect.stroke.width == 1.5
        )));
        press_key(&ctx, &mut shadow, Key::ArrowLeft);
        assert_eq!(shadow.angle, 359.0);
        press_key(&ctx, &mut shadow, Key::ArrowUp);
        assert_eq!(shadow.distance, 1.0);
        press_key(&ctx, &mut shadow, Key::ArrowDown);
        press_key(&ctx, &mut shadow, Key::ArrowDown);
        assert_eq!(shadow.distance, 0.0);

        let _ = stage_rect;
        ctx.memory_mut(|memory| memory.request_focus(dot_id.unwrap()));
        let output = press_key(&ctx, &mut shadow, Key::Space);
        assert_eq!(shadow.angle, 225.0);
        assert_eq!(shadow.distance, 25.0);
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            Shape::Circle(circle) if (circle.radius - 11.0).abs() < 0.01 && circle.stroke.width == 1.5
        )));
    }
}
