//! Inspector: style sections, and properties of the selected timeline item.

use egui::{Color32, CornerRadius, Sense, Stroke, Ui, vec2};

use super::editor::{Deferred, Editor, Selection, Tab};
use super::theme::{self, pal};
use super::widgets::{self, caption, divided_section, percent, row, section, slider, toggle_row};
use crate::engine::geom::v2;
use crate::engine::spring::SpringConfig;
use crate::project::model::*;

pub fn ui(ui: &mut Ui, ed: &mut Editor) {
    ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
    if ed.selection == Selection::None && ed.tab == Tab::Transcript {
        super::transcript::panel(ui,ed);
        return;
    }
    let panel = (ed.selection == Selection::None).then_some(ed.tab);
    egui::ScrollArea::vertical().id_salt(("inspector", panel, std::mem::discriminant(&ed.selection))).auto_shrink(false).show(ui, |ui| {
        let mut draft = ed.project.clone();
        match ed.selection {
            Selection::Zoom(id) => zoom_panel(ui, &mut draft, id),
            Selection::Slice(id) => slice_panel(ui, &mut draft, id),
            Selection::Layout(id) => layout_panel(ui, &mut draft, id),
            Selection::Mask(id) => mask_panel(ui, &mut draft, id),
            Selection::None => {
                match ed.tab {
                    Tab::Background => background(ui, ed, &mut draft),
                    Tab::Cursor => cursor(ui, &mut draft, ed.rec.mouse.is_empty()),
                    Tab::Camera => camera(ui, &mut draft, ed.rec.meta.camera.is_some()),
                    Tab::Captions => captions(ui, ed, &mut draft),
                    Tab::Audio => audio(ui, ed, &mut draft),
                    Tab::Transcript | Tab::Teleprompter => (),
                    Tab::Shortcuts => shortcuts(ui, &mut draft, ed.rec.keys.len()),
                    Tab::Animation => animation(ui, ed, &mut draft),
                }
            }
        }
        ed.commit(draft);
        selection_actions(ui, ed);
        // Actions that edit the project themselves run after the draft lands.
        match ed.deferred.take() {
            Some(Deferred::StartVoice) => ed.start_voiceover(),
            Some(Deferred::StopVoice) => ed.stop_voiceover(),
            Some(Deferred::Speech(action)) => super::speech::perform(ed, action),
            None => {}
        }
    });
}

fn selection_actions(ui: &mut Ui, ed: &mut Editor) {
    if ed.selection == Selection::None { return; }
    widgets::gap(ui, theme::GROUP_GAP);
    if panel_action(ui, "Done") {
        ed.selection = Selection::None;
        return;
    }
    widgets::panel_divider(ui);
    delete_action(ui, ed);
}

pub(super) fn delete_action(ui: &mut Ui, ed: &mut Editor) -> bool {
    let label = match ed.selection {
        Selection::None => return false,
        Selection::Slice(_) => "Delete clip",
        Selection::Zoom(_) => "Delete zoom",
        Selection::Mask(_) => "Delete mask",
        Selection::Layout(_) => "Delete camera layout",
    };
    let last_clip = matches!(ed.selection, Selection::Slice(_)) && ed.project.timeline.slices.len() <= 1;
    let delete = ui.add_enabled_ui(!last_clip, |ui| {
        widgets::icon_text_button(ui, widgets::Icon::Trash, label, None)
    }).inner;
    if delete.on_hover_text(format!("{label} (⌫)")).on_disabled_hover_text("Keep at least one clip in the timeline.").clicked() {
        ed.delete_selection();
        return true;
    }
    false
}

/// The same delete command as a full-width row for the timeline context menu.
pub(super) fn menu_delete_action(ui: &mut Ui, ed: &mut Editor) -> bool {
    let label = match ed.selection {
        Selection::None => return false,
        Selection::Slice(_) => "Delete clip",
        Selection::Zoom(_) => "Delete zoom",
        Selection::Mask(_) => "Delete mask",
        Selection::Layout(_) => "Delete camera layout",
    };
    let last_clip = matches!(ed.selection, Selection::Slice(_)) && ed.project.timeline.slices.len() <= 1;
    let delete = widgets::menu_icon_item_enabled(ui, label, widgets::Icon::Trash, !last_clip)
        .on_hover_text(format!("{label} (⌫)"))
        .on_disabled_hover_text("Keep at least one clip in the timeline.");
    if delete.clicked() {
        ed.delete_selection();
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, PointerButton, Pos2, RawInput, Rect};

    #[test]
    fn inspector_deletes_are_undoable_and_protect_the_last_clip() {
        let dir = std::env::temp_dir().join(format!("glide-selection-{}", std::process::id()));
        let path = dir.join("Selection.glide");
        crate::synth::write_package(&path, 2.0, 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        let ctx = Context::default();
        theme::apply(&ctx);
        let render = |ed: &mut Editor, events| {
            crate::app::test_frame(&ctx, RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 900.0))),
                events,
                ..Default::default()
            }, |panel| ui(panel, ed))
        };
        let click = |ed: &mut Editor, name: &str| {
            let out = render(ed, vec![]);
            let pos = out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == name => Some(t.pos + t.galley.size() / 2.0),
                _ => None,
            }).expect("delete action");
            let event = |pressed| Event::PointerButton {
                pos, pressed, button: PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            render(ed, vec![Event::PointerMoved(pos), event(true)]);
            render(ed, vec![event(false)]);
        };
        ed.selection = Selection::Slice(ed.project.timeline.slices[0].id);
        click(&mut ed, "Delete clip");
        assert_eq!(ed.project.timeline.slices.len(), 1);
        assert!(matches!(ed.selection, Selection::Slice(_)));
        ed.seek(1000.0);
        ed.split();
        ed.selection = Selection::Slice(ed.project.timeline.slices[0].id);
        for name in ["Delete clip", "Delete zoom", "Delete mask", "Delete camera layout"] {
            match name {
                "Delete zoom" => ed.add_zoom(),
                "Delete mask" => ed.add_mask(),
                "Delete camera layout" => ed.add_camera_layout(),
                _ => {}
            }
            let before = ed.project.timeline.clone();
            click(&mut ed, name);
            assert_eq!(ed.selection, Selection::None, "{name}");
            assert_ne!(ed.project.timeline, before, "{name}");
            ed.undo();
            assert_eq!(ed.project.timeline, before, "{name}");
        }
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn render_background(ctx: &Context, ed: &mut Editor, events: Vec<Event>) -> egui::FullOutput {
        let mut draft = ed.project.clone();
        let output = crate::app::test_frame(ctx,
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 800.0))),
                events,
                ..Default::default()
            },
            |ui| {
                ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
                background(ui, ed, &mut draft);
            },
        );
        ed.commit(draft);
        output
    }

    #[test]
    fn icon_rail_selects_every_panel() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let width = super::super::rail::WIDTH;
        let render = |tab: &mut Tab, events| {
            crate::app::test_frame(&ctx, RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0))),
                events,
                ..Default::default()
            }, |ui| {
                if let Some(next) = super::super::rail::editor(ui, Some(*tab)) {
                    *tab = next;
                }
                assert!(ui.min_rect().width() <= width + 0.5);
            })
        };
        let mut tab = Tab::Animation;
        for (i, (expected, label)) in Tab::ALL.iter().enumerate() {
            render(&mut tab, vec![]);
            let pos = Pos2::new(width / 2., 30. + i as f32 * 44.);
            let click = |pressed| Event::PointerButton {
                pos, button: PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
            };
            render(&mut tab, vec![Event::PointerMoved(pos), click(true)]);
            render(&mut tab, vec![click(false)]);
            assert_eq!(tab, *expected, "{label}");
        }
    }

    #[test]
    fn motion_blur_rows_have_uniform_spacing_and_alignment() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let output = crate::app::test_frame(&ctx,
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 240.0))),
                ..Default::default()
            },
            |ui| {
                ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
                motion_blur(ui, &mut MotionBlur::default());
            },
        );
        let mut rows = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if ["Amount", "Cursor", "Panning", "Zoom"].contains(&text.galley.text()) => {
                    Some((text.galley.text(), text.pos))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        rows.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
        assert_eq!(rows.iter().map(|row| row.0).collect::<Vec<_>>(), ["Amount", "Cursor", "Panning", "Zoom"]);
        let left = rows[0].1.x;
        assert!(rows.iter().all(|row| row.1.x == left), "rows are not left-aligned: {rows:?}");
        let expected = theme::PROPERTY_H + theme::ROW_GAP;
        for pair in rows.windows(2) {
            let actual = pair[1].1.y - pair[0].1.y;
            assert!((actual - expected).abs() < 0.01, "uneven row gap: {actual} instead of {expected}");
        }
    }

    #[test]
    fn legacy_wallpaper_is_context_not_a_picker() {
        let wallpaper = Background::Wallpaper { id: "aurora".into() };
        assert_eq!(background_title(&wallpaper), "Background · Wallpaper");
        assert!(BACKGROUND_OPTIONS.iter().all(|(kind, _)| *kind != K::Wall));
        let color = Background::Color { color: Color::rgb(52, 120, 246) };
        assert_eq!(background_title(&color), "Background");
    }

    #[test]
    fn gradient_presets_have_identical_rounded_geometry() {
        let dir = std::env::temp_dir().join(format!("glide-swatches-{}", std::process::id()));
        let path = dir.join("Swatches.glide");
        crate::synth::write_package(&path, 1.0, 1280, 800).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        let ctx = Context::default();
        theme::apply(&ctx);
        let output = render_background(&ctx, &mut ed, vec![]);
        let swatches: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == egui::TextureId::default() && mesh.vertices.len() > 10 => {
                let rect = egui::Rect::from_points(&mesh.vertices.iter().map(|v| v.pos).collect::<Vec<_>>());
                let sharp = mesh.vertices.iter().any(|v| [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()].contains(&v.pos));
                Some((rect, !sharp))
            }
            _ => None,
        }).collect();
        assert_eq!(swatches.len(), GRADIENTS.len());
        let side = (280. - 6. * theme::ROW_GAP) / 7. - 2.;
        assert!(swatches.iter().all(|(rect, rounded)| (rect.size() - vec2(side, side)).length() < 0.1 && *rounded), "{swatches:?}");
        let first = swatches.first().unwrap().0;
        assert!((first.left() - 1.0).abs() < 0.01);
        assert!(swatches.iter().all(|(rect, _)| (rect.center().y - first.center().y).abs() < 0.01), "tiles wrapped: {swatches:?}");
        // Seven fractional tile widths accumulate a fraction of a pixel of layout rounding.
        assert!((swatches.last().unwrap().0.right() - 279.0).abs() < 0.125, "tiles do not fill the 280 pt row: {swatches:?}");
        for pair in swatches.windows(2) {
            assert!((pair[1].0.left() - pair[0].0.right() - theme::ROW_GAP - 2.0).abs() < 0.01);
        }
        for ((rect, _), &(_, stops)) in swatches.iter().zip(GRADIENTS) {
            let pos = rect.center();
            let button = |pressed| Event::PointerButton {
                pos, pressed, button: PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            render_background(&ctx, &mut ed, vec![Event::PointerMoved(pos), button(true)]);
            render_background(&ctx, &mut ed, vec![button(false)]);
            assert_eq!(ed.project.style.background, Background::Gradient { angle: 90., stops: stops.to_vec() });
        }
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn legacy_wallpaper_has_no_thumbnails_and_changes_only_on_explicit_choice() {
        let dir = std::env::temp_dir().join(format!("glide-wallpaper-option-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Wallpaper.glide");
        crate::synth::write_package(&path, 1.0, 1280, 800).unwrap();
        let gpu = crate::render::Gpu::headless().unwrap();
        let mut ed = Editor::open(&path, gpu).unwrap();
        ed.project.style.background = Background::Wallpaper { id: "aurora".into() };
        let ctx = Context::default();
        theme::apply(&ctx);
        let output = render_background(&ctx, &mut ed, vec![]);
        assert!(matches!(&ed.project.style.background, Background::Wallpaper { .. }));
        fn thumbnail(shape: &egui::Shape) -> bool {
            match shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                    let points = mesh.vertices.iter().map(|v| v.pos).collect::<Vec<_>>();
                    let rect = egui::Rect::from_points(&points);
                    rect.width() > 20.0 && rect.height() > 20.0
                }
                egui::Shape::Vec(shapes) => shapes.iter().any(thumbnail),
                _ => false,
            }
        }
        assert!(!output.shapes.iter().any(|shape| thumbnail(&shape.shape)), "legacy wallpaper picker is still visible");
        let pos = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "Gradient" => Some(text.pos + text.galley.size() * 0.5),
                _ => None,
            })
            .expect("Gradient option");
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        render_background(&ctx, &mut ed, vec![Event::PointerMoved(pos), button(true)]);
        render_background(&ctx, &mut ed, vec![button(false)]);
        assert!(matches!(&ed.project.style.background, Background::Gradient { .. }));
        ed.undo();
        assert!(matches!(&ed.project.style.background, Background::Wallpaper { id } if id == "aurora"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Ask for a PNG or JPEG, check it decodes, and copy it into the package.
fn choose_image(ed: &mut Editor) -> Option<String> {
    let f = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file()?;
    match crate::render::Image::from_png(&f).and_then(|_| ed.package.import_asset(&f, "background")) {
        Ok(rel) => Some(rel),
        Err(e) => {
            ed.status = Some(format!("Couldn't use that image: {e:#}"));
            None
        }
    }
}

const SWATCH_RADIUS: u8 = 6;

fn gradient_tile_side(ui: &Ui) -> f32 {
    let columns = GRADIENTS.len() as f32;
    (ui.available_width() - (columns - 1.0) * theme::ROW_GAP) / columns
}

fn swatch(ui: &mut Ui, side: f32, selected: bool, name: &str, paint: impl FnOnce(&egui::Painter, egui::Rect)) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::Vec2::splat(side), Sense::click());
    paint(ui.painter(), rect);
    let stroke = if selected { Stroke::new(2.0, pal(ui).accent_line) } else { Stroke::new(1.0, pal(ui).control_border) };
    ui.painter().rect_stroke(rect.shrink(1.0), CornerRadius::same(SWATCH_RADIUS), stroke, egui::StrokeKind::Inside);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    resp.clicked()
}

fn gradient_swatch(painter: &egui::Painter, rect: egui::Rect, stops: &[(Color, f64)]) {
    let rect = rect.shrink(1.0);
    let outline = widgets::bubble_outline(rect, SWATCH_RADIUS.into(), 0.0);
    let rgb = |(Color([r, g, b, _]), _): (Color, f64)| Color32::from_rgb(r, g, b);
    let left = rgb(stops[0]);
    let right = rgb(stops[stops.len() - 1]);
    let middle = if stops.len() == 3 { rgb(stops[1]) } else { widgets::lerp_color(left, right, 0.5) };
    let mut mesh = egui::Mesh::default();
    for (i, &point) in outline.iter().enumerate() {
        let t = (point.x - rect.left()) / rect.width();
        let color = if t < 0.5 { widgets::lerp_color(left, middle, t * 2.) } else { widgets::lerp_color(middle, right, t * 2. - 1.) };
        mesh.colored_vertex(point, color);
        // Split both horizontal edges so the 50% stop spans the full height.
        let next = outline[(i + 1) % outline.len()];
        if (point.x < rect.center().x) != (next.x < rect.center().x) {
            mesh.colored_vertex(egui::pos2(rect.center().x, point.y), middle);
        }
    }
    let center = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.center(), middle);
    for i in 0..center {
        mesh.add_triangle(center, i, (i + 1) % center);
    }
    painter.add(mesh);
}

#[derive(Clone, Copy, PartialEq)]
enum K {
    Wall,
    Grad,
    Col,
    Img,
}

const BACKGROUND_OPTIONS: [(K, &str); 3] = [(K::Grad, "Gradient"), (K::Col, "Color"), (K::Img, "Image")];

fn background_title(background: &Background) -> &'static str {
    if matches!(background, Background::Wallpaper { .. }) { "Background · Wallpaper" } else { "Background" }
}

fn background(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    let before = d.style.clone();
    let s = &mut d.style;
    let title = background_title(&s.background);
    section(ui, title, |ui| {
        if s.padding <= 0.0 && s.device == DeviceFrame::None {
            caption(ui, "Choose a background or increase padding to make it visible.");
        }
        let mut k = match s.background {
            Background::Wallpaper { .. } => K::Wall,
            Background::Gradient { .. } => K::Grad,
            Background::Color { .. } => K::Col,
            Background::Image { .. } => K::Img,
        };
        if widgets::choice(ui, &mut k, &BACKGROUND_OPTIONS) {
            s.background = match k {
                K::Wall => s.background.clone(),
                K::Grad => Background::default(),
                K::Col => Background::Color { color: Color::rgb(52, 120, 246) },
                // Ask for the image straight away; cancelling keeps the old background.
                K::Img => choose_image(ed).map_or_else(|| s.background.clone(), |path| Background::Image { path }),
            };
        }
        widgets::gap(ui, theme::ROW_GAP);
        match &mut s.background {
            // Legacy wallpaper projects keep rendering their saved background.
            // There is intentionally no picker for replacing one wallpaper with another.
            Background::Wallpaper { .. } => {}
            Background::Gradient { angle, stops } => {
                let side = gradient_tile_side(ui);
                ui.horizontal(|ui| {
                    // Explicit gaps keep the swatches in a single row.
                    ui.spacing_mut().item_spacing = vec2(0.0, theme::ROW_GAP);
                    for (index, &(name, preset)) in GRADIENTS.iter().enumerate() {
                        if index > 0 {
                            ui.add_space(theme::ROW_GAP);
                        }
                        if swatch(ui, side, stops == preset, name, |p, r| gradient_swatch(p, r, preset)) {
                            *angle = 90.;
                            *stops = preset.to_vec();
                        }
                    }
                });
                slider(ui, "Angle", angle, 0.0..=360.0, "°");
                let count = stops.len();
                for (i, (c, _)) in stops.iter_mut().enumerate() {
                    let label = if i == 0 { "From" } else if i + 1 == count { "To" } else { "Middle" };
                    widgets::control_row(ui, label, theme::COLOR_TILE_SIDE, |ui| {
                        widgets::color_edit(ui, c);
                    });
                }
            }
            Background::Color { color } => {
                widgets::control_row(ui, "Color", theme::COLOR_TILE_SIDE, |ui| {
                    widgets::color_edit(ui, color);
                });
            }
            Background::Image { path } => {
                ui.horizontal(|ui| {
                    if ui.button("Choose image…").clicked()
                        && let Some(rel) = choose_image(ed)
                    {
                        *path = rel;
                    }
                    if ui.button("Desktop wallpaper").on_hover_text("Use your current macOS desktop picture").clicked() {
                        let tmp = std::env::temp_dir().join(format!("glide-wallpaper-{}.png", std::process::id()));
                        match super::macos::save_desktop_wallpaper(&tmp).and_then(|_| ed.package.import_asset(&tmp, "wallpaper")) {
                            Ok(rel) => *path = rel,
                            Err(e) => ed.status = Some(format!("Couldn't use the desktop wallpaper: {e:#}")),
                        }
                        let _ = std::fs::remove_file(&tmp);
                    }
                });
                caption(ui, &std::path::Path::new(path.as_str()).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "No image".into()));
            }
        }
        // Blurring a flat colour or a gradient changes nothing.
        if matches!(s.background, Background::Wallpaper { .. } | Background::Image { .. }) {
            slider(ui, "Blur", &mut s.background_blur, 0.0..=60.0, " px");
        }
    });
    divided_section(ui, "Frame", |ui| {
        row(ui, "Aspect ratio", |ui| {
            let label = Aspect::PRESETS.iter().find(|(_, a)| *a == s.aspect).map_or("Custom", |(n, _)| n);
            widgets::combo_box(ui, "aspect", theme::PROPERTY_W, label).show_ui(ui, |ui| {
                for (n, a) in Aspect::PRESETS {
                    widgets::selectable_value(ui, &mut s.aspect, a, n);
                }
            });
        });
        row(ui, "Device", |ui| {
            use crate::project::model::DeviceFrame as D;
            let options = [(D::None, "None"), (D::Laptop, "Laptop"), (D::Phone, "Phone"), (D::Tablet, "Tablet")];
            let name = options.iter().find(|(d, _)| *d == s.device).unwrap().1;
            widgets::combo_box(ui, "device-frame", theme::PROPERTY_W, name).show_ui(ui, |ui| {
                for (value, label) in options { widgets::selectable_value(ui, &mut s.device, value, label); }
            });
        });
        slider(ui, "Padding", &mut s.padding, 0.0..=40.0, "%");
        if s.device == DeviceFrame::None {
            slider(ui, "Roundness", &mut s.corner_radius, 0.0..=60.0, " px");
        }
        slider(ui, "Inset", &mut s.inset.padding, 0.0..=60.0, " px");
        if s.inset.padding > 0.0 {
            widgets::control_row(ui, "Inset color", theme::COLOR_TILE_SIDE, |ui| {
                widgets::color_edit(ui, &mut s.inset.color);
            });
            percent(ui, "Inset opacity", &mut s.inset.alpha, 0.0..=1.0);
        }
    });
    divided_section(ui, "Shadow", |ui| {
        percent(ui, "Intensity", &mut s.shadow.intensity, 0.0..=1.0);
        slider(ui, "Angle", &mut s.shadow.angle, 0.0..=360.0, "°");
        slider(ui, "Distance", &mut s.shadow.distance, 0.0..=100.0, " px");
        slider(ui, "Blur", &mut s.shadow.blur, 0.0..=100.0, " px");
    });
    if s.reveal_background(&before) {
        ed.status = Some(format!("Padding was 0 %, which hides the background, so it's now {} %.", Style::REVEAL_PADDING));
    }
    divided_section(ui, "Crop", |ui| {
        let c = &mut s.crop;
        let (mut l, mut t, mut r, mut b) = (c.x, c.y, 1.0 - c.x - c.w, 1.0 - c.y - c.h);
        let mut ch = false;
        ch |= percent(ui, "Left", &mut l, 0.0..=0.45);
        ch |= percent(ui, "Right", &mut r, 0.0..=0.45);
        ch |= percent(ui, "Top", &mut t, 0.0..=0.45);
        ch |= percent(ui, "Bottom", &mut b, 0.0..=0.45);
        if ch {
            *c = crate::engine::geom::Rect::new(l, t, (1.0 - l - r).max(0.1), (1.0 - t - b).max(0.1));
        }
        if panel_action(ui, "Reset crop") {
            *c = crate::engine::geom::Rect::UNIT;
        }
    });
}

fn panel_action(ui: &mut Ui, label: &str) -> bool {
    ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new(label)).clicked()
}

fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) {
    let width = if options.len() > 3 { ui.available_width() } else { theme::PROPERTY_W.min(ui.available_width()) };
    ui.allocate_ui(vec2(width, theme::CONTROL_H), |ui| widgets::choice(ui, value, options));
}

fn spring_picker(ui: &mut Ui, id: &str, cfg: &mut Option<SpringConfig>, presets: &[(&str, Option<SpringConfig>)]) {
    let options: Vec<_> = presets.iter().map(|(name, preset)| (*preset, *name)).collect();
    widgets::choice(ui, cfg, &options);
    spring_controls(ui, id, cfg, "Customize");
}

fn spring_controls(ui: &mut Ui, id: &str, cfg: &mut Option<SpringConfig>, title: &str) {
    if let Some(c) = cfg {
        widgets::disclosure(title).id_salt(id).show(ui, |ui| {
            slider(ui, "Rigidity", &mut c.stiffness, 5.0..=1500.0, "");
            slider(ui, "Smoothness", &mut c.damping, 5.0..=200.0, "");
            slider(ui, "Momentum", &mut c.mass, 0.1..=15.0, "");
        });
    }
}

fn cursor_picker<T: Copy + PartialEq>(ui: &mut Ui, id: &'static str, label: &str, value: &mut T, choices: &[(T, &str)]) {
    let selected = choices.iter().find(|(v, _)| v == value).map_or("Custom", |(_, name)| *name);
    widgets::control_row(ui, label, theme::CONTROL_H, |ui| {
        widgets::combo_box(ui, id, theme::PROPERTY_W, selected).show_ui(ui, |ui| {
            for &(option, name) in choices {
                widgets::selectable_value(ui, value, option, name);
            }
        });
    });
}

fn cursor(ui: &mut Ui, d: &mut Project, no_data: bool) {
    let c = &mut d.style.cursor;
    if no_data {
        caption(ui, "This recording has no cursor data.");
    }
    section(ui, "Cursor", |ui| {
        let mut show = !c.hide;
        if toggle_row(ui, "Show cursor", &mut show) { c.hide = !show; }
        slider(ui, "Size", &mut c.size, 0.5..=4.0, "×");
        cursor_picker(ui, "cursor-style", "Style", &mut c.skin, &[
            (CursorSkin::System, "Original cursor"),
            (CursorSkin::Vector, "Vector cursor"),
            (CursorSkin::Touch, "Touch circle"),
        ]);
    });
    divided_section(ui, "Movement", |ui| {
        cursor_picker(ui, "cursor-motion", "Smoothing", &mut c.smoothing, &[
            (None, "Off"),
            (Some(SpringConfig::CURSOR_RAPID), "Responsive"),
            (Some(SpringConfig::CURSOR_SMOOTH), "Balanced"),
            (Some(SpringConfig::CURSOR_MEDIUM), "Gentle"),
        ]);
        spring_controls(ui, "Smoothing", &mut c.smoothing, "Adjust smoothing");
        percent(ui, "Tilt", &mut c.tilt, 0.0..=1.0);
    });
    divided_section(ui, "Visibility and looping", |ui| {
        let mut idle = c.hide_idle_ms.is_some();
        if toggle_row(ui, "Hide when idle", &mut idle) {
            c.hide_idle_ms = idle.then_some(2000.0);
        }
        if let Some(ms) = &mut c.hide_idle_ms {
            slider(ui, "Hide after", ms, 500.0..=10_000.0, " ms");
        }
        let mut lp = c.loop_ms.is_some();
        if toggle_row(ui, "Loop position at end", &mut lp) {
            c.loop_ms = lp.then_some(1000.0);
        }
        if let Some(ms) = &mut c.loop_ms {
            slider(ui, "Loop over", ms, 300.0..=5000.0, " ms");
        }
        let mut freeze = c.freeze_ms > 0.0;
        if toggle_row(ui, "Freeze at end", &mut freeze) {
            c.freeze_ms = if freeze { 1000.0 } else { 0.0 };
        }
        if c.freeze_ms > 0.0 {
            slider(ui, "Freeze for", &mut c.freeze_ms, 200.0..=5000.0, " ms");
        }
    });
    divided_section(ui, "Clicks", |ui| {
        let mut kind = match c.click_effect {
            ClickEffect::None => 0,
            ClickEffect::Circle => 1,
            ClickEffect::Ripple { .. } => 2,
        };
        if widgets::choice(ui, &mut kind, &[(0, "None"), (1, "Circle"), (2, "Ripple")]) {
            c.click_effect = match kind {
                1 => ClickEffect::Circle,
                2 => ClickEffect::Ripple { strength: 2.0 },
                _ => ClickEffect::None,
            };
        }
        if let ClickEffect::Ripple { strength } = &mut c.click_effect {
            slider(ui, "Strength", strength, 0.5..=5.0, "");
        }
        toggle_row(ui, "Click sounds", &mut d.style.audio.click_sounds);
        if d.style.audio.click_sounds {
            percent(ui, "Volume", &mut d.style.audio.click_volume, 0.0..=1.0);
        }
    });
}

fn camera(ui: &mut Ui, d: &mut Project, has: bool) {
    widgets::heading_text(ui, "Camera");
    if !has {
        caption(ui, "This recording has no camera track. Turn on Camera in Capture before your next recording.");
        return;
    }
    let c = &mut d.style.camera;
    let mut show = !c.hide;
    if toggle_row(ui, "Show camera", &mut show) { c.hide = !show; }
    widgets::panel_divider(ui);
    widgets::camera_look(ui, c);
}

fn captions(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    widgets::heading_text(ui, "Captions");
    toggle_row(ui, "Show captions", &mut d.style.captions.show);
    slider(ui, "Text size", &mut d.style.captions.size, 0.5..=2.0, "×");
    let title = if ed.rec.transcript.is_empty() { "Transcription" } else { "Edit captions" };
    divided_section(ui, title, |ui| {
        if ed.rec.transcript.is_empty() {
            if ed.rec.meta.mic.is_some() {
                transcribe_controls(ui, ed);
            } else {
                caption(ui, "Record with the microphone to generate captions.");
            }
        } else {
            caption(ui, &format!("{} words · Click a line to edit", ed.rec.transcript.len()));
            widgets::disclosure("Transcribe again").show(ui, |ui| {
                caption(ui, "Replaces the current captions, including your edits.");
                transcribe_controls(ui, ed);
            });
            let lines = crate::engine::captions::lines(&ed.rec.transcript);
            let mut edited = None;
            for (i, line) in lines.iter().enumerate() {
                let id = ui.id().with(("caption-line", i, line.start.to_bits()));
                let mut buf = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_else(|| line.text());
                ui.horizontal(|ui| {
                    caption(ui, &widgets::fmt_time(line.start));
                    let r = ui.add(egui::TextEdit::multiline(&mut buf).desired_rows(1).margin(8).desired_width(f32::INFINITY).font(egui::FontId::proportional(theme::BODY)));
                    if r.changed() {
                        ui.data_mut(|d| d.insert_temp(id, buf.clone()));
                    }
                    if r.lost_focus() {
                        ui.data_mut(|d| d.remove::<String>(id));
                        let buf = buf.replace(['\r', '\n'], " ");
                        if buf != line.text() {
                            edited = Some((line.clone(), buf.clone()));
                        }
                    }
                });
            }
            if let Some((line, text)) = edited {
                let mut words = ed.rec.transcript.clone();
                crate::engine::captions::edit_line(&mut words, &line, &text);
                match crate::project::write_json(&crate::transcribe::transcript_path(&ed.package), &words) {
                    Ok(()) => {
                        ed.rec.transcript = words;
                        ed.preview.set_project(&ed.project, &ed.rec);
                    }
                    Err(e) => ed.status = Some(format!("Couldn't save captions: {e:#}")),
                }
            }
        }
    });
}

/// Engine picker and the Transcribe button (or progress while running).
fn transcribe_controls(ui: &mut Ui, ed: &mut Editor) {
    use crate::transcribe::Engine;
    use crate::whisper::Model;
    use std::sync::atomic::Ordering;
    if ed.transcribing.is_some() {
        let p = &ed.transcribe_progress;
        let pct = p.permille.load(Ordering::Relaxed) as f32 / 10.0;
        let text = match (ed.caption_engine, p.phase.load(Ordering::Relaxed)) {
            (Engine::Whisper(m), 0) if !m.is_downloaded() => format!("Downloading Whisper {}… {pct:.0}%", m.name()),
            (Engine::Whisper(_), _) => format!("Transcribing on device… {pct:.0}%"),
            (Engine::Apple, _) => "Transcribing on device…".into(),
        };
        ui.horizontal(|ui| {
            ui.spinner();
            caption(ui, &text);
        });
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        return;
    }
    let mut whisper = matches!(ed.caption_engine, Engine::Whisper(_));
    widgets::control_row(ui, "Engine", theme::CONTROL_H, |ui| {
        segmented(ui, &mut whisper, &[(true, "Whisper"), (false, "Apple")]);
    });
    match (whisper, ed.caption_engine) {
        (true, Engine::Apple) => ed.caption_engine = Engine::Whisper(crate::whisper::best_downloaded().unwrap_or(Model::Base)),
        (false, Engine::Whisper(_)) => ed.caption_engine = Engine::Apple,
        _ => {}
    }
    if let Engine::Whisper(mut model) = ed.caption_engine {
        let label = |m: Model| {
            if m.is_downloaded() { format!("{} (downloaded)", m.name()) } else { format!("{} ({} MB download)", m.name(), m.size_mb()) }
        };
        row(ui, "Model", |ui| {
            widgets::combo_box(ui, "whisper-model", theme::PROPERTY_W, label(model)).show_ui(ui, |ui| {
                for m in Model::ALL {
                    widgets::selectable_value(ui, &mut model, m, &label(m));
                }
            });
        });
        ed.caption_engine = Engine::Whisper(model);
        caption(ui, "Runs on this Mac with Whisper. Larger models are more accurate but slower.");
    } else {
        caption(ui, "Uses Apple's on-device speech recognition (asks for Speech Recognition access).");
    }
    if panel_action(ui, "Transcribe microphone") {
        ed.start_transcription();
    }
}

fn volume(ui: &mut Ui, label: &str, gain: &mut f64, max: f64) {
    let mut percent = *gain * 100.;
    if slider(ui, label, &mut percent, 0.0..=max * 100., "%") {
        *gain = percent / 100.;
    }
}

fn audio(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    let mic = ed.rec.meta.mic.is_some();
    let system = ed.rec.meta.system_audio.is_some();
    let narration = !d.timeline.voiceovers.is_empty();
    let a = &mut d.style.audio;
    section(ui, "Audio mix", |ui| {
        let peaks = *ed.peaks.lock().unwrap_or_else(|e| e.into_inner());
        let silent = |p: Option<f32>| peaks.is_some() && super::editor::TrackPeaks::silent(p);
        if mic {
            let mut on = !a.mute_mic;
            if toggle_row(ui, "Microphone", &mut on) {
                a.mute_mic = !on;
            }
            if silent(peaks.and_then(|p| p.mic)) {
                caption(ui, "The microphone track is silent.");
            }
        }
        volume(ui, "Master volume", &mut a.volume, 2.);
        if system {
            let mut on = !a.mute_system;
            if toggle_row(ui, "System audio", &mut on) {
                a.mute_system = !on;
            }
            if silent(peaks.and_then(|p| p.system)) {
                caption(ui, "The system audio track is silent.");
            }
        }
    });
    if mic || narration || !d.timeline.speech.is_empty() || ed.speech.busy() || ed.speech.notice.is_some() {
        divided_section(ui, "Speech cleanup", |ui| {
            if mic || narration {
                toggle_row(ui, "Enhance voice", &mut a.enhance_mic);
            }
            super::speech::panel(ui, ed);
        });
    }
    divided_section(ui, "Voice-over", |ui| {
        match ed.voice.as_ref().map(|v| v.elapsed()) {
            Some(elapsed) => {
                widgets::control_row(ui, &format!("Recording · {}", widgets::fmt_time(elapsed * 1000.)), theme::CONTROL_H, |ui| {
                    if ui.add_sized(vec2(88., theme::CONTROL_H), egui::Button::new("Stop")).clicked() {
                        ed.deferred = Some(Deferred::StopVoice);
                    }
                });
            }
            None => {
                if ui.add_sized(vec2(ui.available_width(), theme::CONTROL_H), egui::Button::new("Record from playhead"))
                    .on_hover_text("Record narration while the preview plays silently").clicked() {
                    ed.deferred = Some(Deferred::StartVoice);
                }
                if crate::capture::camera::builtin_mic_off(None) {
                    caption(ui, "Open the lid or choose another microphone in System Settings › Sound.");
                }
            }
        }
        if narration {
            if mic || system {
                widgets::gap(ui, theme::ROW_GAP);
                toggle_row(ui, "Lower recorded audio", &mut a.duck_under_voiceover);
                if a.duck_under_voiceover {
                    volume(ui, "Reduced level", &mut a.duck_level, 1.);
                }
            }
            let mut remove = None;
            for vo in &mut d.timeline.voiceovers {
                widgets::gap(ui, theme::GROUP_GAP);
                ui.push_id(vo.id, |ui| {
                    let at = ed.preview.scene.map.to_playback_nearest(vo.start);
                    let timing = format!("{} · {:.1} s", widgets::fmt_time(at), vo.playback_ms() / 1000.);
                    widgets::control_row(ui, &timing, theme::PROPERTY_H, |ui| {
                        if ui.add_sized(vec2(88., theme::PROPERTY_H), egui::Button::new("Delete"))
                            .on_hover_text("Delete this voice-over").clicked() {
                            remove = Some(vo.id);
                        }
                    });
                    volume(ui, "Volume", &mut vo.volume, 2.);
                });
            }
            if let Some(id) = remove {
                d.timeline.voiceovers.retain(|v| v.id != id);
            }
        }
    });
    divided_section(ui, "Background music", |ui| {
        let choose = if let Some(path) = &a.music {
            let file = std::path::Path::new(path).file_name().unwrap_or_default().to_string_lossy();
            ui.add(egui::Label::new(file.as_ref()).truncate()).on_hover_text(path);
            volume(ui, "Volume", &mut a.music_volume, 1.);
            widgets::gap(ui, theme::ROW_GAP);
            ui.columns(2, |cols| {
                let size = vec2(cols[0].available_width(), theme::CONTROL_H);
                let replace = cols[0].add_sized(size, egui::Button::new("Replace…")).clicked();
                if cols[1].add_sized(size, egui::Button::new("Remove")).clicked() {
                    a.music = None;
                }
                replace
            })
        } else {
            ui.add_sized(vec2(ui.available_width(), theme::CONTROL_H), egui::Button::new("Choose music…")).clicked()
        };
        if choose && let Some(f) = rfd::FileDialog::new().add_filter("Audio", &["mp3", "m4a", "wav", "aac", "aiff"]).pick_file() {
            a.music = Some(f.to_string_lossy().into_owned());
        }
    });
}

fn shortcuts(ui: &mut Ui, d: &mut Project, keys: usize) {
    let s = &mut d.style.shortcuts;
    widgets::heading_text(ui, "Keystrokes");
    if keys == 0 {
        caption(ui, "No keystrokes were recorded. For your next recording, enable Record keystrokes and allow Input Monitoring in System Settings.");
    } else {
        caption(ui, &format!("{keys} key events recorded"));
    }
    widgets::gap(ui, theme::GROUP_GAP);
    toggle_row(ui, "Show keystrokes", &mut s.show);
    widgets::choice(ui, &mut s.single_keys, &[(false, "Shortcuts only"), (true, "All keys")]);
    slider(ui, "Key size", &mut s.size, 0.5..=2.0, "×");
}

fn motion_blur(ui: &mut Ui, m: &mut MotionBlur) {
    percent(ui, "Amount", &mut m.amount, 0.0..=1.0);
    percent(ui, "Cursor", &mut m.cursor, 0.0..=1.0);
    percent(ui, "Panning", &mut m.screen_move, 0.0..=1.0);
    percent(ui, "Zoom", &mut m.screen_zoom, 0.0..=1.0);
}

fn animation(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    section(ui, "Zoom animation", |ui| {
        let mut cfg = Some(d.style.screen_spring);
        spring_picker(ui, "Style", &mut cfg, &[("Focused", Some(SpringConfig::SCREEN_FOCUSED)), ("Smooth", Some(SpringConfig::SCREEN_SMOOTH))]);
        if let Some(c) = cfg {
            d.style.screen_spring = c;
        }
    });
    divided_section(ui, "Motion blur", |ui| {
        motion_blur(ui, &mut d.style.motion_blur);
    });
    divided_section(ui, "Automatic zooms", |ui| {
        slider(ui, "Default level", &mut d.style.default_zoom, 1.2..=4.0, "×");
        if panel_action(ui, "Rebuild zooms from clicks") {
            let events = crate::engine::events::Events::new(ed.rec.mouse.clone());
            let zooms = crate::engine::zoom::auto_zooms(&events.downs, ed.rec.meta.duration_ms, d.style.default_zoom, &mut d.timeline);
            d.timeline.zooms = zooms;
        }
        let n = d.timeline.zooms.len();
        caption(ui, &format!("{n} zoom{}", if n == 1 { "" } else { "s" }));
    });
    divided_section(ui, "Typing", |ui| {
        let runs = crate::engine::typing::ranges(&ed.rec.keys);
        if runs.is_empty() {
            caption(ui, if ed.rec.keys.is_empty() { "No key presses were recorded." } else { "No typing sections found." });
            return;
        }
        let secs: f64 = runs.iter().map(|(s, e)| e - s).sum::<f64>() / 1000.0;
        caption(ui, &format!("{} typing section{} ({secs:.1} s). Speed them up:", runs.len(), if runs.len() == 1 { "" } else { "s" }));
        ui.horizontal(|ui| {
            for speed in [2.0, 3.0, 4.0] {
                if ui.button(format!("{speed}×")).clicked() {
                    let n = crate::engine::typing::speed_up(&mut d.timeline, &runs, speed);
                    ed.status = Some(format!("Sped up {n} typing section{} to {speed}×", if n == 1 { "" } else { "s" }));
                }
            }
        });
    });
}

fn zoom_panel(ui: &mut Ui, d: &mut Project, id: u64) {
    let Some(z) = d.timeline.zooms.iter_mut().find(|z| z.id == id) else { return };
    section(ui, "Zoom", |ui| {
        slider(ui, "Level", &mut z.scale, 1.0..=5.0, "×");
        let mut mode = match z.mode {
            ZoomMode::Auto => 0,
            ZoomMode::Manual { .. } => 1,
            ZoomMode::FollowMouse => 2,
        };
        if widgets::choice(ui, &mut mode, &[(0, "Auto"), (1, "Manual"), (2, "Follow mouse")]) {
            z.mode = match mode {
                1 => ZoomMode::Manual { target: v2(0.5, 0.5) },
                2 => ZoomMode::FollowMouse,
                _ => ZoomMode::Auto,
            };
        }
        if let ZoomMode::Manual { target } = &mut z.mode {
            caption(ui, "Click the preview to choose where to zoom.");
            percent(ui, "Horizontal", &mut target.x, 0.0..=1.0);
            percent(ui, "Vertical", &mut target.y, 0.0..=1.0);
        } else {
            percent(ui, "Edge snapping", &mut z.snap_edges, 0.0..=0.5);
        }
        toggle_row(ui, "Instant zoom", &mut z.instant);
        let mut enabled = !z.disabled;
        if toggle_row(ui, "Enable zoom", &mut enabled) { z.disabled = !enabled; }
        widgets::panel_divider(ui);
        caption(ui, &format!("{} – {}", widgets::fmt_time(z.start), widgets::fmt_time(z.end)));
    });
}

fn slice_panel(ui: &mut Ui, d: &mut Project, id: u64) {
    let Some(s) = d.timeline.slices.iter_mut().find(|s| s.id == id) else { return };
    section(ui, "Clip", |ui| {
        caption(ui, &format!("Source {} – {}", widgets::fmt_time(s.start), widgets::fmt_time(s.end)));
        row(ui, "Speed", |ui| {
            widgets::combo_box(ui, "clip-speed", theme::PROPERTY_W, format!("{}×", s.speed)).show_ui(ui, |ui| {
                for sp in [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 8.0] {
                    widgets::selectable_value(ui, &mut s.speed, sp, &format!("{sp}×"));
                }
            });
        });
    });
    divided_section(ui, "Volume", |ui| {
        volume(ui, "Microphone", &mut s.mic_volume, 2.);
        volume(ui, "System audio", &mut s.system_volume, 2.);
    });
    divided_section(ui, "Cursor", |ui| {
        toggle_row(ui, "Hide cursor", &mut s.hide_cursor);
        toggle_row(ui, "Raw cursor movement", &mut s.no_smoothing);
    });
}

fn layout_panel(ui: &mut Ui, d: &mut Project, id: u64) {
    let Some(l) = d.timeline.layouts.iter_mut().find(|l| l.id == id) else { return };
    section(ui, "Camera layout", |ui| {
        widgets::choice(ui, &mut l.kind, &[(LayoutKind::Both, "Both"), (LayoutKind::ScreenOnly, "Screen"), (LayoutKind::CameraOnly, "Camera")]);
        if l.kind == LayoutKind::Both {
            let mut size = l.camera_size.unwrap_or(0.35);
            if percent(ui, "Camera size", &mut size, 0.1..=0.8) {
                l.camera_size = Some(size);
            }
        }
    });
}

fn mask_panel(ui: &mut Ui, d: &mut Project, id: u64) {
    use crate::project::model::{Mask, MaskKind};
    let Some(m) = d.timeline.masks.iter_mut().find(|m| m.id == id) else { return };
    section(ui, "Mask", |ui| {
        let before = m.kind;
        widgets::choice(ui, &mut m.kind, &[(MaskKind::Blur, "Blur"), (MaskKind::Pixelate, "Pixelate"), (MaskKind::Highlight, "Highlight")]);
        if m.kind != before {
            m.amount = Mask::default_amount(m.kind);
        }
        match m.kind {
            MaskKind::Blur => slider(ui, "Blur", &mut m.amount, 2.0..=60.0, " px"),
            MaskKind::Pixelate => slider(ui, "Pixel size", &mut m.amount, 4.0..=60.0, " px"),
            MaskKind::Highlight => percent(ui, "Dimming", &mut m.amount, 0.1..=0.95),
        };
        slider(ui, "Roundness", &mut m.radius, 0.0..=60.0, " px");
        caption(ui, "Drag to draw a mask. Drag inside it to move it.");
        divided_section(ui, "Position and size", |ui| {
            percent(ui, "Left", &mut m.rect.x, 0.0..=1.0);
            percent(ui, "Top", &mut m.rect.y, 0.0..=1.0);
            percent(ui, "Width", &mut m.rect.w, 0.01..=1.0);
            percent(ui, "Height", &mut m.rect.h, 0.01..=1.0);
        });
        widgets::panel_divider(ui);
        caption(ui, &format!("{} – {}", widgets::fmt_time(m.start), widgets::fmt_time(m.end)));
    });
}
