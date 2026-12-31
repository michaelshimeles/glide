//! Render the real UI headlessly to a PNG (no window, no display access):
//! used to check layouts in CI and on machines where the app can't be shown.

use std::path::Path;

use anyhow::Result;

use super::editor::{Editor, Selection, Tab};
use super::home::{self, Devices, Settings, Thumbs};
use super::theme;
use crate::render::Gpu;
use crate::render::gpu::read_texture;

/// Right-click positions used by the `--menu` review snapshots.
fn menu_click_pos(name: &str) -> Option<egui::Pos2> {
    match name {
        "recent-context" => Some(egui::pos2(300.0, 118.0)),
        "timeline-context" => Some(egui::pos2(220.0, 738.0)),
        _ => None,
    }
}

pub struct Shot<'a> {
    /// Editor for this project, or the home view when None.
    pub project: Option<&'a Path>,
    pub tab: Option<Tab>,
    /// Select the first "zoom", "mask", "slice" or "voiceover".
    pub select: Option<String>,
    pub export_sheet: bool,
    /// Preview export settings, progress, success or failure without running a job.
    pub export_state: Option<String>,
    /// Preview a credential-free Mistral key dialog state.
    pub key_settings: Option<String>,
    /// Show the just-recorded banner.
    pub fresh: bool,
    pub dark: bool,
    pub playhead_ms: f64,
    pub size: (f32, f32),
    /// Home: show the Window source with the first window chosen.
    pub window: bool,
    /// Draw the recordings menu under its toolbar button.
    pub recents: bool,
    /// Draw the recording source and capture menu.
    pub record_options: bool,
    /// Open one menu, submenu, context menu, picker or combo list for review.
    pub menu: Option<String>,
    /// Render one transport state without the rest of the editor.
    pub transport_state: Option<String>,
    /// Render the interactive crop box-model prototype.
    pub crop_box: Option<String>,
    /// Render the interactive shadow control.
    pub shadow_control: Option<String>,
    /// Start view: show a live preview, of the main display ("display") or
    /// of Glide's synthetic demo screen ("synthetic").
    pub live: Option<String>,
}

pub fn render(shot: &Shot, out_file: &Path) -> Result<()> {
    let gpu = Gpu::headless()?;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = egui_wgpu::Renderer::new(&gpu.device, format, egui_wgpu::RendererOptions::default());
    let ctx = egui::Context::default();
    ctx.set_theme(if shot.dark { egui::Theme::Dark } else { egui::Theme::Light });
    theme::apply(&ctx);
    let ppp = 2.0f32;
    let compact_add = shot.menu.as_deref() == Some("id:add-menu");
    let (w, h) = if compact_add {
        (640., 320.)
    } else if shot.transport_state.is_some() {
        (640.0, 192.0)
    } else if shot.crop_box.is_some() {
        (320.0, 320.0)
    } else if shot.shadow_control.is_some() {
        (320.0, 500.0)
    } else {
        shot.size
    };

    let mut editor = match shot.project {
        Some(p) => Some(Editor::open(p, gpu.clone())?),
        None => None,
    };
    if let Some(ed) = &mut editor {
        if let Some(t) = shot.tab {
            ed.tab = t;
        }
        let tl = &ed.project.timeline;
        ed.selection = match shot.select.as_deref() {
            Some("zoom") => tl.zooms.first().map_or(Selection::None, |z| Selection::Zoom(z.id)),
            Some("mask") => tl.masks.first().map_or(Selection::None, |m| Selection::Mask(m.id)),
            Some("slice") => tl.slices.first().map_or(Selection::None, |s| Selection::Slice(s.id)),
            Some("voiceover") => tl.voiceovers.first().map_or(Selection::None, |v| Selection::VoiceOver(v.id)),
            _ => Selection::None,
        };
        ed.export.open = shot.export_sheet || shot.export_state.is_some();
        if let Some(state) = &shot.export_state {
            ed.preview_export(state);
        }
        ed.fresh = shot.fresh;
        ed.seek(shot.playhead_ms);
        if shot.select.as_deref() == Some("cut") && !ed.project.timeline.speech.is_empty() {
            ed.speech.focus = Some(0);
        }
    }
    let mut settings = Settings::default();
    if shot.menu.as_deref() == Some("id:clear-script-menu") {
        settings.teleprompter.script = "Welcome to the recording.".into();
    }
    if let Some(dir) = std::env::var_os("GLIDE_OUTPUT_DIR") {
        settings.projects_dir = Some(dir.into());
    }
    let mut devices = Devices::load();
    if shot.window {
        settings.source = home::SourceKind::Window;
        // Without Screen Recording access no windows are listed: a stand-in
        // with a long title (long titles once pushed the sidebar off screen).
        if devices.windows.is_empty() {
            devices.windows.push(home::WindowEntry {
                id: 1,
                label: "Google Chrome — Kampe launch strategy - Claude — a very long window title that keeps going".into(),
                size: (1280.0, 800.0),
                display: (2560.0, 1440.0),
            });
        }
        settings.window = devices.windows.first().map(|w| w.id);
    }
    let projects = home::scan_projects(&settings.dir());
    let mut thumbs = Thumbs::default();
    // A real frame from the live preview stream (main display).
    let live_tex = match shot.live.as_deref().filter(|_| editor.is_none()) {
        Some("synthetic") => {
            let (w, h) = (1440u32, 900u32);
            let mut px = crate::synth::screen_bgra(w, h, 0.0);
            for p in px.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            Some(ctx.load_texture("live-preview", egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &px), egui::TextureOptions::LINEAR))
        }
        Some(_) => {
            let p = crate::capture::preview::LivePreview::start(&crate::capture::preview::Source::Display { id: 0 }, 1280, 10, false, || {})?;
            let t0 = std::time::Instant::now();
            let frame = loop {
                if let Some(f) = p.take_frame() {
                    break f;
                }
                anyhow::ensure!(t0.elapsed().as_secs() < 5, "no live preview frame");
                std::thread::sleep(std::time::Duration::from_millis(50));
            };
            let img = egui::ColorImage::from_rgba_unmultiplied([frame.width as usize, frame.height as usize], &frame.rgba);
            Some(ctx.load_texture("live-preview", img, egui::TextureOptions::LINEAR))
        }
        None => None,
    };
    // With a synthetic preview, show a camera bubble and meters too.
    let synthetic = shot.live.as_deref() == Some("synthetic") && editor.is_none();
    let cam_tex = synthetic.then(|| {
        let (w, h) = (640usize, 480usize);
        let mut px = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let (dx, dy) = (x as f32 - 320.0, y as f32 - 200.0);
                let face = dx * dx / 1.0 + dy * dy / 1.4 < 110.0 * 110.0;
                let c = if face { [224, 182, 150] } else { [60 + (y / 8) as u8, 80, 110] };
                px.extend_from_slice(&[c[0], c[1], c[2], 255]);
            }
        }
        ctx.load_texture("camera-preview", egui::ColorImage::from_rgba_unmultiplied([w, h], &px), egui::TextureOptions::LINEAR)
    });
    if synthetic {
        settings.camera = true;
        settings.mic = true;
    }
    let live = home::LiveView {
        screen: live_tex.as_ref().map(|t| (t.id(), t.size_vec2())),
        camera: cam_tex.as_ref().map(|t| (t.id(), t.size_vec2())),
        system_level: synthetic.then_some(0.3),
        mic_level: synthetic.then_some(0.6),
        note: None,
        covered: None,
    };

    let mut key_dialog = shot
        .key_settings
        .as_deref()
        .map(super::key_settings::Dialog::preview)
        .transpose()?;
    let crop_recording = editor.as_ref().map_or_else(
        || crate::engine::geom::v2(960.0, 600.0),
        |ed| crate::engine::geom::v2(ed.rec.meta.screen.width as f64, ed.rec.meta.screen.height as f64),
    );
    let mut last = None;
    for i in 0..8 {
        let mut input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))),
            time: Some(i as f64 * 0.1),
            system_theme: Some(if shot.dark { egui::Theme::Dark } else { egui::Theme::Light }),
            ..Default::default()
        };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        if shot.menu.as_deref() == Some("hover-transcript") {
            let x = w - theme::PANEL_W - super::rail::WIDTH / 2.;
            let y = theme::TOOLBAR_H + super::rail::WIDTH / 2. + 4. * 38.;
            input.events.push(egui::Event::PointerMoved(egui::pos2(x, y)));
        }
        if shot.menu.as_deref() == Some("hover-loop") {
            // Loop is the third transport tool, after Play and From the beginning.
            // The tools sit at the top of the timeline panel, below its 12-point inset.
            let panel = editor.as_ref().map_or(0.0, |ed| super::timeline::panel_height(ed, 12.0));
            let x = theme::GROUP_GAP + 80.0 + 30.0 + 2.0 * theme::ROW_GAP + 15.0;
            let y = h - panel + 12.0 + theme::CONTROL_H / 2.;
            input.events.push(egui::Event::PointerMoved(egui::pos2(x, y)));
        }
        if let Some(pos) = shot.menu.as_deref().and_then(menu_click_pos) {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Secondary,
                modifiers: egui::Modifiers::NONE,
            };
            match i {
                2 => input.events.extend([egui::Event::PointerMoved(pos), button(true)]),
                3 => input.events.push(button(false)),
                _ => {}
            }
        }
        if let Some(menu) = &shot.menu {
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("snapshot-menu-request"), menu.clone());
                d.insert_temp(egui::Id::new("snapshot-menu-used"), false);
            });
        }
        // Thumbnails load on background threads.
        let wait = match (i, editor.is_some()) {
            (4, _) if shot.recents => 5000,
            (4, true) => 600,
            (4, false) => 300,
            _ => 20,
        };
        std::thread::sleep(std::time::Duration::from_millis(wait));
        // Let background mask checks finish so their warnings show.
        if i == 4
            && let Some(ed) = &mut editor
        {
            let t0 = std::time::Instant::now();
            ed.tick();
            while ed.mask_watch.busy() && t0.elapsed().as_secs() < 30 {
                std::thread::sleep(std::time::Duration::from_millis(50));
                ed.tick();
            }
        }
        let mut out = ctx.run_ui(input, |ui| {
            if let Some(menu) = shot.menu.as_deref() {
                if let Some(id) = menu.strip_prefix("id:") {
                    egui::Popup::open_id(ui.ctx(), egui::Id::new(id));
                } else if menu.starts_with("submenu:") {
                    egui::Popup::open_id(ui.ctx(), egui::Id::new(if shot.window { "resize-menu" } else { "presets-menu" }));
                }
            }
            if let Some(state) = shot.shadow_control.as_deref() {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(theme::pal(ui).inspector).inner_margin(egui::Margin::same(20)))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
                        super::widgets::set_slider_background(ui, theme::pal(ui).inspector);
                        let mut shadow = match state {
                            "zero" => crate::project::model::Shadow { distance: 0.0, ..Default::default() },
                            "custom" => crate::project::model::Shadow {
                                intensity: 0.45,
                                angle: 225.0,
                                distance: 70.0,
                                blur: 60.0,
                            },
                            "far" => crate::project::model::Shadow { angle: 315.0, distance: 100.0, blur: 30.0, ..Default::default() },
                            _ => crate::project::model::Shadow::default(),
                        };
                        super::widgets::divided_section(ui, "Shadow", |ui| {
                            super::shadow::controls(ui, &mut shadow);
                        });
                    });
            } else if let Some(state) = shot.crop_box.as_deref() {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(theme::pal(ui).inspector).inner_margin(egui::Margin::same(20)))
                    .show(ui, |ui| {
                        super::inspector::crop_box_header(ui, crop_recording);
                        let mut crop = match state {
                            "custom" => crate::engine::geom::Rect::new(0.08, 0.12, 0.76, 0.68),
                            "extreme" => crate::engine::geom::Rect::new(0.45, 0.45, 0.1, 0.1),
                            "left" => crate::engine::geom::Rect::new(0.22, 0.0, 0.78, 1.0),
                            _ => crate::engine::geom::Rect::UNIT,
                        };
                        super::inspector::crop_box_model(ui, crop_recording, &mut crop);
                        super::widgets::gap(ui, theme::ROW_GAP);
                        ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new("Reset crop"));
                    });
            } else if let Some(state) = shot.transport_state.as_deref().or(compact_add.then_some("idle")) {
                let background = if ui.visuals().dark_mode {
                    egui::Color32::from_rgb(0x1c, 0x1c, 0x1e)
                } else {
                    egui::Color32::from_rgb(0xe4, 0xe4, 0xe7)
                };
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(background).inner_margin(egui::Margin::same(32)))
                    .show(ui, |ui| {
                        super::transport::set_preview(ui, state);
                        super::transport::clock(ui, "0:00.0", "0:48.7", None);
                        super::widgets::gap(ui, theme::GROUP_GAP);
                        super::transport::tools(ui, compact_add, state == "playing", state == "selected", &mut 20.0, 20.0..=400.0);
                    });
            } else {
                if shot.recents {
                    egui::Popup::open_id(ui.ctx(), home::recordings_menu_id());
                }
                if shot.record_options {
                    egui::Popup::open_id(ui.ctx(), home::record_options_menu_id());
                }
                match &mut editor {
                    Some(ed) => {
                        let mut chrome = home::Chrome { settings: &mut settings, devices: &mut devices, projects: &projects, thumbs: &mut thumbs, action: home::Action::None };
                        ed.ui(ui, &mut renderer, &mut chrome);
                    }
                    None => {
                        let mut script = shot.tab == Some(super::editor::Tab::Teleprompter);
                        home::start_view(ui, &mut settings, &mut devices, &projects, &mut thumbs, None, &live, &mut script);
                    }
                }
                if key_dialog.is_some() {
                    super::key_settings::show(ui, &mut key_dialog, true);
                }
            }
        });

        for (id, deltas) in &out.textures_delta.set {
            for d in deltas {
                renderer.update_texture(&gpu.device, &gpu.queue, *id, d);
            }
        }
        out.textures_delta.clear();
        last = Some(out);
    }
    let out = last.unwrap();
    save_frame(&gpu, &mut renderer, &ctx, out, (w, h), shot.dark, out_file)
}

fn save_frame(gpu: &Gpu, renderer: &mut egui_wgpu::Renderer, ctx: &egui::Context, out: egui::FullOutput,
              (w, h): (f32, f32), dark: bool, out_file: &Path) -> Result<()> {
    let ppp = out.pixels_per_point;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
    let (pw, ph) = ((w * ppp) as u32, (h * ppp) as u32);
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("snapshot"),
        size: wgpu::Extent3d { width: pw, height: ph, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    let sd = egui_wgpu::ScreenDescriptor { size_in_pixels: [pw, ph], pixels_per_point: out.pixels_per_point };
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    let extra = renderer.update_buffers(&gpu.device, &gpu.queue, &mut enc, &prims, &sd);
    gpu.queue.submit(extra);
    {
        let bg = theme::palette(dark).window;
        let [r, g, b, _] = bg.to_normalized_gamma_f32();
        let mut pass = enc
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("snapshot"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color { r: r as f64, g: g as f64, b: b as f64, a: 1.0 }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime();
        renderer.render(&mut pass, &prims, &sd);
    }
    let rgba = read_texture(gpu, &target, pw, ph, enc);
    image::save_buffer(out_file, &rgba, pw, ph, image::ExtendedColorType::Rgba8)?;
    Ok(())
}

#[test]
#[ignore = "writes the inspector comparison images using Metal"]
fn inspector_crops() -> Result<()> {
    use crate::project::model::{Background, Color, CursorSkin, LayoutKind, LayoutRange, VoiceOver, Zoom};
    let gpu = Gpu::headless()?;
    std::fs::create_dir_all(".artifacts")?;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("Inspectors.glide");
    crate::synth::write_package(&path, 2., 640, 400)?;
    let mut ed = Editor::open(&path, gpu.clone())?;
    ed.rec.meta.screen.width = 3840;
    ed.rec.meta.screen.height = 2100;
    let style = &mut ed.project.style;
    style.background = Background::Color { color: Color([52, 120, 246, 189]) };
    style.inset.padding = 6.;
    style.inset.alpha = 0.74;
    style.inset.color = Color::WHITE;
    style.shadow.angle = 102.;
    style.cursor.skin = CursorSkin::Touch;
    style.cursor.size = 2.;
    style.motion_blur.amount = 0.5;
    style.screen_spring = crate::engine::spring::SpringConfig::SCREEN_SMOOTH;
    let tl = &mut ed.project.timeline;
    tl.layouts = vec![LayoutRange { id: 11, start: 600., end: 1800., kind: LayoutKind::CameraOnly, ..Default::default() }];
    tl.zooms = vec![Zoom { id: 12, start: 600., end: 1800., ..Default::default() }];
    tl.voiceovers = vec![VoiceOver { id: 13, start: 600., duration: 1200., ..Default::default() }];
    for (name, height) in [
        ("home", 840.), ("camera", 989.), ("keystrokes", 840.), ("teleprompter", 929.),
        ("canvas", 1001.), ("camera-layout", 840.), ("cursor", 816.), ("zoom", 840.),
        ("motion", 840.), ("audio", 840.), ("voice-over", 840.),
    ] {
        for (width, scale) in [(320., 2.), (320., 1.), (280., 2.)] {
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            let mut renderer = egui_wgpu::Renderer::new(&gpu.device, wgpu::TextureFormat::Rgba8Unorm, Default::default());
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, height))),
                system_theme: Some(egui::Theme::Dark),
                ..Default::default()
            };
            input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point = Some(scale);
            let mut out = ctx.run_ui(input, |ui| {
                let p = theme::pal(ui);
                let rect = ui.max_rect().with_min_y(theme::TOOLBAR_H);
                ui.painter().rect_filled(rect, 0, if name == "home" { p.sidebar } else { p.inspector });
                ui.painter().rect_filled(rect.with_max_x(1.), 0, p.separator);
                ui.painter().rect_filled(rect.with_min_y(theme::TOOLBAR_H - 1.).with_max_y(theme::TOOLBAR_H), 0, p.separator);
                let mut settings = Settings { fps: 60, ..Default::default() };
                let mut project = crate::project::model::Project::default();
                let style = &mut project.style;
                style.camera.border = 3.;
                style.camera.border_color.0[3] = 189;
                style.camera.roundness = 0.455;
                style.camera.width = 1.4;
                style.camera.height = 0.91;
                style.camera.shadow_settings.angle = 102.;
                style.shadow.angle = 102.;
                style.shortcuts.show = true;
                style.shortcuts.size = 2.;
                settings.teleprompter.opacity = 0.7;
                settings.teleprompter.set_placement(crate::engine::prompter::Placement::BottomRight);
                let right = match name {
                    "home" | "camera" | "keystrokes" | "teleprompter" => 20,
                    _ => 20 - super::widgets::SCROLL_GUTTER,
                };
                let margin = egui::Margin { left: 21, right, top: if name == "home" { 40 } else { 60 }, bottom: 0 };
                egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    match name {
                        "home" => { home::record_settings(ui, &mut settings, &mut Devices::default(), None); }
                        "camera" => super::inspector::camera(ui, &mut project, true),
                        "keystrokes" => super::inspector::shortcuts(ui, &mut project, 2),
                        "teleprompter" => { home::script_settings(ui, &mut settings.teleprompter); }
                        _ => {
                            (ed.tab, ed.selection) = match name {
                                "canvas" => (Tab::Background, Selection::None),
                                "camera-layout" => (Tab::Camera, Selection::Layout(11)),
                                "cursor" => (Tab::Cursor, Selection::None),
                                "zoom" => (Tab::Animation, Selection::Zoom(12)),
                                "motion" => (Tab::Animation, Selection::None),
                                "audio" => (Tab::Audio, Selection::None),
                                "voice-over" => (Tab::Audio, Selection::VoiceOver(13)),
                                _ => unreachable!(),
                            };
                            let before = ed.project.clone();
                            super::inspector::ui(ui, &mut ed);
                            assert_eq!(ed.project, before, "Opening {name} changed the project");
                        }
                    }
                });
            });
            for (id, deltas) in &out.textures_delta.set {
                for d in deltas { renderer.update_texture(&gpu.device, &gpu.queue, *id, d); }
            }
            out.textures_delta.clear();
            let path = format!(".artifacts/{name}-{width}@{scale}x.png");
            save_frame(&gpu, &mut renderer, &ctx, out, (width, height), true, Path::new(&path))?;
        }
    }
    Ok(())
}

/// Time the editor preview path (decode + zero-copy upload + render) over
/// consecutive frames, as playback does. Returns frames per second.
pub fn bench_preview(project: &Path, size: (u32, u32), frames: u32) -> Result<f64> {
    let gpu = Gpu::headless()?;
    let mut renderer = egui_wgpu::Renderer::new(&gpu.device, wgpu::TextureFormat::Rgba8Unorm, egui_wgpu::RendererOptions::default());
    let mut ed = Editor::open(project, gpu.clone())?;
    let preview = &mut ed.preview;
    let step = 1000.0 / 60.0;
    // Warm up (first decode, pipeline creation).
    preview.render(&mut renderer, 0.0, size);
    let t = std::time::Instant::now();
    for i in 1..=frames {
        preview.render(&mut renderer, i as f64 * step, size);
    }
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).ok();
    Ok(frames as f64 / t.elapsed().as_secs_f64())
}
