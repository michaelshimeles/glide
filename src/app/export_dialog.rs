//! Task-focused export dialog: aligned fields, quiet labels, grouped notes,
//! and distinct settings, progress, success and failure states.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use egui::{Align, Color32, CornerRadius, Layout, Sense, Ui, vec2};

use super::editor::{Editor, res_label};
use super::theme::{self, pal};
use super::widgets::{self, Icon};
use crate::export::Stats;
use crate::project::model::{Codec, ExportFormat, ExportSettings, Quality};

const WIDTH: f32 = 384.0; // Content width, inside the 24 pt margins.
const FIELD_H: f32 = theme::CAPTION_LINE_H + theme::DETAIL_GAP + theme::CONTROL_H;
const CODEC_ERROR: &str = "Choose HEVC or reduce resolution (H.264 max: 4096×2304).";

type ExportResult = Result<(PathBuf, Stats), String>;

pub fn show(ctx: &egui::Context, ed: &mut Editor) {
    let style = ctx.global_style();
    let modal = egui::Modal::new("export-dialog".into())
        .backdrop_color(Color32::from_black_alpha(96))
        .frame(
            egui::Frame::window(&style)
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::same(24))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 16],
                    blur: 48,
                    spread: 0,
                    color: Color32::from_black_alpha(80),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(WIDTH);
            ui.spacing_mut().item_spacing = vec2(theme::GROUP_GAP, theme::GROUP_GAP);
            let title = match (&ed.export.running, &ed.export.result) {
                (Some(_), _) => "Exporting",
                (_, Some(Ok(_))) => "Export complete",
                (_, Some(Err(_))) => "Export failed",
                _ => "Export",
            };
            ui.label(theme::text(theme::TypeRole::Title, title, pal(ui).text));
            let max_content_h = (ctx.content_rect().height() - 220.0).clamp(120.0, 480.0);
            egui::ScrollArea::vertical()
                .id_salt("export-content")
                .max_height(max_content_h)
                .auto_shrink([false, true])
                .show(ui, |ui| content(ui, ed));
            footer(ui, ed);
        });
    if ed.export.running.is_none() && !modal.any_popup_open && modal.should_close() {
        ed.export.open = false;
        ed.export.result = None;
    }
}

fn content(ui: &mut Ui, ed: &mut Editor) {
    if ed.export.running.is_some() {
        progress(ui, ed);
    } else if let Some(result) = ed.export.result.clone() {
        result_panel(ui, &result);
    } else {
        settings(ui, ed);
    }
}

#[derive(Clone, Copy)]
enum Field {
    Codec,
    Loop,
    Resolution,
    FrameRate,
    Quality,
    TargetSize,
    KeyframeInterval,
    AudioBitrate,
}

fn shows_encoder_controls(s: &ExportSettings) -> bool {
    s.format == ExportFormat::Mp4 && matches!(s.codec, Codec::H264 | Codec::Hevc)
}

fn settings(ui: &mut Ui, ed: &mut Editor) {
    let mut s = ed.project.export;
    if widgets::choice(ui, &mut s.format, &[(ExportFormat::Mp4, "Video"), (ExportFormat::Gif, "GIF")]) {
        s = if s.format == ExportFormat::Gif { ExportSettings::gif_default() } else { ExportSettings::default() };
    }
    field_pair(ui, &mut s, Field::Resolution, Field::FrameRate);
    if s.format == ExportFormat::Mp4 {
        if s.codec == Codec::Prores {
            field(ui, &mut s, Field::Codec, ui.available_width());
        } else {
            let right = if s.target_mb.is_some() { Field::TargetSize } else { Field::Quality };
            field_pair(ui, &mut s, Field::Codec, right);
        }
        if let Some(error) = codec_error(ed, &s) {
            note(ui, error);
        }
        if s.fits_size() {
            let mut fit = s.target_mb.is_some();
            if widgets::toggle_row(ui, "Fit to file size", &mut fit) {
                s.target_mb = fit.then_some(10);
            }
        }
        if shows_encoder_controls(&s) {
            field_pair(ui, &mut s, Field::KeyframeInterval, Field::AudioBitrate);
        }
    } else {
        field_pair(ui, &mut s, Field::Quality, Field::Loop);
    }
    widgets::panel_divider(ui);
    summary(ui, ed, &s);
    widgets::panel_divider(ui);
    if s != ed.project.export {
        let mut draft = ed.project.clone();
        draft.export = s;
        ed.commit(draft);
    }
}

fn field_pair(ui: &mut Ui, s: &mut ExportSettings, left: Field, right: Field) {
    ui.horizontal(|ui| {
        let width = (ui.available_width() - theme::GROUP_GAP) / 2.0;
        field(ui, s, left, width);
        field(ui, s, right, width);
    });
}

/// A secondary label above a full-width control. The fixed row height keeps
/// the 16 pt caption, 4 pt detail gap and 30 pt control in a strict ratio.
fn field(ui: &mut Ui, s: &mut ExportSettings, kind: Field, width: f32) {
    ui.allocate_ui_with_layout(vec2(width, FIELD_H), Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
        let p = pal(ui);
        let label = match kind {
            Field::Codec => "Codec",
            Field::Loop => "Playback",
            Field::Resolution => "Resolution",
            Field::FrameRate => "Frame rate",
            Field::Quality => "Quality",
            Field::TargetSize => "Target size",
            Field::KeyframeInterval => "Keyframe interval",
            Field::AudioBitrate => "Audio bitrate",
        };
        ui.label(theme::text(theme::TypeRole::Caption, label, p.secondary));
        match kind {
            Field::Loop => {
                widgets::toggle_row(ui, "Loop GIF", &mut s.gif_loop);
            }
            Field::Codec => {
                let options = [(Codec::H264, "H.264"), (Codec::Hevc, "HEVC"), (Codec::Prores, "ProRes")];
                let selected = options.iter().find(|(c, _)| *c == s.codec).unwrap().1;
                widgets::combo_box(ui, "codec", width, selected).show_ui(ui, |ui| {
                    for (codec, label) in options {
                        widgets::selectable_value(ui, &mut s.codec, codec, label);
                    }
                });
            }
            Field::Resolution => {
                let heights: &[u32] = match s.format {
                    ExportFormat::Mp4 => &ExportSettings::MP4_HEIGHTS,
                    ExportFormat::Gif => &ExportSettings::GIF_HEIGHTS,
                };
                let width = ui.available_width();
                widgets::combo_box(ui, "res", width, res_label(s.height)).show_ui(ui, |ui| {
                    for h in heights {
                        widgets::selectable_value(ui, &mut s.height, *h, &res_label(*h));
                    }
                });
            }
            Field::FrameRate => {
                let rates: &[u32] = match s.format {
                    ExportFormat::Mp4 => &ExportSettings::MP4_FPS,
                    ExportFormat::Gif => &ExportSettings::GIF_FPS,
                };
                let width = ui.available_width();
                widgets::combo_box(ui, "fps", width, format!("{} fps", s.fps)).show_ui(ui, |ui| {
                    for f in rates {
                        widgets::selectable_value(ui, &mut s.fps, *f, &format!("{f} fps"));
                    }
                });
            }
            Field::Quality => {
                let width = ui.available_width();
                widgets::combo_box(ui, "q", width, s.quality.label()).show_ui(ui, |ui| {
                    let options: &[Quality] = if s.format == ExportFormat::Gif { &[Quality::Studio, Quality::Social] } else { &Quality::ALL };
                    for q in options {
                        widgets::selectable_value(ui, &mut s.quality, *q, q.label());
                    }
                });
            }
            Field::TargetSize => {
                if let Some(mb) = s.target_mb.as_mut() {
                    let width = ui.available_width();
                    ui.add_sized([width, theme::CONTROL_H], egui::DragValue::new(mb).range(1..=4000).suffix(" MB"));
                }
            }
            Field::KeyframeInterval => {
                let width = ui.available_width();
                ui.add_sized(
                    [width, theme::CONTROL_H],
                    egui::DragValue::new(&mut s.keyframe_interval_secs).range(1..=60).suffix(" s"),
                );
            }
            Field::AudioBitrate => {
                let mut kbps = s.encoder_audio_bitrate() / 1000;
                let width = ui.available_width();
                let response = ui.add_sized(
                    [width, theme::CONTROL_H],
                    egui::DragValue::new(&mut kbps).range(ExportSettings::AAC_KBPS).suffix(" kbps"),
                );
                if response.changed() {
                    s.audio_bitrate = kbps * 1000;
                }
            }
        }
    });
}

pub(crate) fn codec_error(ed: &Editor, s: &ExportSettings) -> Option<&'static str> {
    if s.format != ExportFormat::Mp4 {
        return None;
    }
    let (w, h) = ed.preview.scene.sizes.render_size(s.height);
    (s.codec_for(w, h) != s.codec).then_some(CODEC_ERROR)
}

fn file_details(ui: &mut Ui, path: &std::path::Path, size: &str, details: &str) {
    let p = pal(ui);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        ui.add(egui::Label::new(theme::text(theme::TypeRole::Heading, name, p.text)).truncate())
            .on_hover_text(path.to_string_lossy());
        widgets::caption(ui, &format!("{size}  ·  {details}"));
    });
}

fn summary(ui: &mut Ui, ed: &Editor, s: &ExportSettings) {
    let (rw, rh) = ed.preview.scene.sizes.render_size(s.height);
    let (w, h) = crate::export::output_size(&ed.preview.scene.sizes, s);
    let seconds = ed.duration() / 1000.0;
    let mb = s.estimate_mb(w, h, seconds);
    let path = crate::export::default_output(&ed.package.root, s);
    let size = if mb < 1.0 { format!("≈ {:.0} KB", (mb * 1000.0).max(1.0)) } else { format!("≈ {mb:.1} MB") };
    let mut details = format!("{w} × {h}  ·  {seconds:.1} s");
    let count = ed.project.timeline.speech.len();
    if count > 0 {
        details.push_str(&format!("  ·  {count} speech cut{}", if count == 1 { "" } else { "s" }));
    }
    file_details(ui, &path, &size, &details);
    if s.fits_size() && s.target_mb.is_some_and(|target| mb > target as f64) {
        note(ui, "The estimated size exceeds your target. Raise the target or lower the audio bitrate.");
    }
    if (w, h) != (rw, rh) {
        note(ui, &format!("This Mac’s encoder reduces {rw} × {rh} to {w} × {h}."));
    }
}

fn note(ui: &mut Ui, text: &str) {
    let p = pal(ui);
    let width = ui.available_width();
    let text_width = (width - 16.0 - theme::ROW_GAP).max(1.0);
    let mut job = theme::layout_job(theme::TypeRole::Caption, text, p.text, text_width);
    job.wrap.break_anywhere = true;
    let text_h = ui.fonts_mut(|fonts| fonts.layout_job(job.clone())).size().y;
    ui.allocate_ui_with_layout(
        vec2(width, text_h.max(16.0)),
        Layout::left_to_right(Align::Min),
        |ui| {
            ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
            let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
            Icon::TriangleExclamation.paint(ui, rect.center(), 16.0, p.accent_text);
            // Horizontal layouts default to Extend, which discards the job's wrap width.
            ui.add(egui::Label::new(job).wrap());
        },
    );
}

fn progress(ui: &mut Ui, ed: &Editor) {
    let s = ed.project.export;
    summary(ui, ed, &s);
    let Some(run) = &ed.export.running else { return };
    let fraction = run.progress();
    let p = pal(ui);
    ui.horizontal(|ui| {
        let elapsed = run.started.elapsed().as_secs_f64();
        if run.cancel.load(Ordering::Relaxed) {
            widgets::caption(ui, "Cancelling…");
        } else if fraction > 0.02 {
            widgets::caption(ui, &format!("About {:.0} s left", elapsed / fraction - elapsed));
        } else {
            widgets::caption(ui, "Preparing the encoder…");
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            widgets::caption(ui, &format!("{:.0}%", fraction * 100.0));
        });
    });
    ui.add(
        egui::ProgressBar::new(fraction as f32)
            .fill(p.accent_line)
            .desired_width(ui.available_width())
            .desired_height(theme::ROW_GAP),
    );
}

fn result_panel(ui: &mut Ui, result: &ExportResult) {
    match result {
        Ok((path, stats)) => {
            file_details(ui, path, &format!("{:.1} MB", stats.bytes as f64 / 1e6),
                &format!("{} × {}  ·  {:.1} s  ·  {:.1}× real time", stats.width, stats.height, stats.video_seconds, stats.speed()));
            let old_spacing = ui.spacing().item_spacing.x;
            ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
            ui.columns(3, |cols| {
                let size = vec2(cols[0].available_width(), theme::CONTROL_H);
                if cols[0].add_sized(size, egui::Button::new("Show in Finder")).clicked() {
                    super::macos::reveal(path);
                }
                let size = vec2(cols[1].available_width(), theme::CONTROL_H);
                if cols[1].add_sized(size, egui::Button::new("Copy")).on_hover_text("Copy the file to the clipboard").clicked() {
                    super::macos::copy_file(path);
                }
                let size = vec2(cols[2].available_width(), theme::CONTROL_H);
                if cols[2].add_sized(size, egui::Button::new("Open")).clicked() {
                    super::macos::open(path);
                }
            });
            ui.spacing_mut().item_spacing.x = old_spacing;
        }
        Err(error) => {
            note(ui, error);
        }
    }
}

fn footer(ui: &mut Ui, ed: &mut Editor) {
    if ed.export.running.is_some() {
        ui.horizontal(|ui| ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add_sized([120.0, theme::CONTROL_H], egui::Button::new("Cancel export")).clicked()
                && let Some(run) = &ed.export.running
            {
                run.cancel.store(true, Ordering::SeqCst);
            }
        }));
        return;
    }

    let result = ed.export.result.clone();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if matches!(result, Some(Ok(_))) {
                if widgets::primary_sized(ui, "Done", vec2(96.0, theme::CONTROL_H)).clicked() {
                    ui.close();
                }
                if widgets::flat_button_quiet(ui, "Export again", None, false).clicked() {
                    ed.export.result = None;
                }
                return;
            }
            let label = match &result {
                Some(_) => "Retry".to_string(),
                None => format!("Export {}", format_name(&ed.project.export)),
            };
            let validation = codec_error(ed, &ed.project.export);
            let speech_busy = ed.speech.busy();
            let enabled = validation.is_none() && !speech_busy;
            let response = ui
                .add_enabled_ui(enabled, |ui| widgets::primary_sized(ui, &label, vec2(128.0, theme::CONTROL_H)))
                .inner;
            let response = if let Some(error) = validation {
                response.on_hover_text(error)
            } else if speech_busy {
                response.on_hover_text("Analyzing speech… Export will be available when cleanup finishes.")
            } else {
                response
            };
            if response.clicked() {
                ed.start_export();
            }
            if widgets::flat_button_quiet(ui, if result.is_some() { "Close" } else { "Cancel" }, None, false).clicked() {
                ui.close();
            }
        });
    });
}

fn format_name(s: &ExportSettings) -> &'static str {
    match (s.format, s.codec) {
        (ExportFormat::Gif, _) => "GIF",
        (_, Codec::Prores) => "MOV",
        _ => "MP4",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoder_controls_are_only_shown_for_h264_and_hevc_mp4() {
        let mut settings = ExportSettings::default();
        assert!(shows_encoder_controls(&settings));
        settings.codec = Codec::Hevc;
        assert!(shows_encoder_controls(&settings));
        settings.codec = Codec::Prores;
        assert!(!shows_encoder_controls(&settings));
        settings = ExportSettings::gif_default();
        assert!(!shows_encoder_controls(&settings));
    }

    #[test]
    fn field_pairs_keep_their_ratio_and_alignment() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut settings = ExportSettings::default();
        let output = crate::app::test_frame(&ctx,
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(WIDTH, 200.0))),
                ..Default::default()
            },
            |ui| {
                ui.spacing_mut().item_spacing = vec2(theme::GROUP_GAP, theme::GROUP_GAP);
                field_pair(ui, &mut settings, Field::Resolution, Field::FrameRate);
                field_pair(ui, &mut settings, Field::Codec, Field::Quality);
            },
        );
        let position = |label: &str| {
            output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos),
                    _ => None,
                })
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        let codec = position("Codec");
        let resolution = position("Resolution");
        let rate = position("Frame rate");
        let quality = position("Quality");
        assert_eq!(rate.y, resolution.y);
        assert_eq!(codec.y, quality.y);
        assert_eq!(codec.x, resolution.x);
        assert_eq!(rate.x, quality.x);
        assert_eq!(codec.y - rate.y, FIELD_H + theme::GROUP_GAP);
        assert_eq!(rate.x - resolution.x, (WIDTH + theme::GROUP_GAP) / 2.0);
    }

    #[test]
    fn invalid_h264_is_explicit_and_cannot_start_a_job() {
        let dir = std::env::temp_dir().join(format!("glide-export-codec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Large.glide");
        crate::synth::write_package(&path, 1.0, 5120, 2880).unwrap();
        let gpu = crate::render::Gpu::headless().unwrap();
        let mut ed = Editor::open(&path, gpu).unwrap();
        assert_eq!(codec_error(&ed, &ed.project.export), Some(CODEC_ERROR));
        let before = ed.project.export;
        ed.start_export();
        assert!(ed.export.running.is_none());
        assert_eq!(ed.status.as_deref(), Some(CODEC_ERROR));
        assert_eq!(ed.project.export, before);

        ed.project.export.codec = Codec::Hevc;
        assert_eq!(codec_error(&ed, &ed.project.export), None);
        ed.project.export.codec = Codec::H264;
        ed.project.export.height = 720;
        assert_eq!(codec_error(&ed, &ed.project.export), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_states_render_and_only_idle_dialogs_dismiss() {
        let dir = std::env::temp_dir().join(format!("glide-export-dialog-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Dialog.glide");
        crate::synth::write_package(&path, 1.0, 1280, 800).unwrap();
        let gpu = crate::render::Gpu::headless().unwrap();
        let mut ed = Editor::open(&path, gpu).unwrap();
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let frame = |ed: &mut Editor, events| {
            crate::app::test_frame(&ctx,
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1320.0, 840.0))),
                    events,
                    ..Default::default()
                },
                |ui| show(ui.ctx(), ed),
            )
        };
        for state in ["settings", "gif", "fit", "prores", "progress", "done", "error"] {
            ed.project.export = ExportSettings::default();
            ed.preview_export(state);
            let path = crate::export::default_output(&path, &ed.project.export);
            assert_eq!(format_name(&ed.project.export), path.extension().unwrap().to_string_lossy().to_uppercase());
            frame(&mut ed, vec![]);
            let output = frame(&mut ed, vec![]);
            if matches!(state, "settings" | "done" | "error") {
                let label = match state { "done" => "Done", "error" => "Close", _ => "Cancel" };
                let pos = output.shapes.iter().find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos + text.galley.size() / 2.0),
                    _ => None,
                }).unwrap();
                for pressed in [true, false] {
                    frame(&mut ed, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
                        pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
                    }]);
                }
            } else {
                frame(&mut ed, vec![egui::Event::Key {
                    key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE,
                }]);
            }
            assert_eq!(ed.export.open, state == "progress", "{state}");
            assert!(ed.export.result.is_none());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn long_notes_wrap_anywhere_and_keep_the_warning_on_the_first_line() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let error = "encoder-failure-".repeat(40);
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(240.0, 500.0))),
            ..Default::default()
        }, |ui| note(ui, &error));
        let text = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == error => Some(text),
            _ => None,
        }).expect("long export error");
        assert!(text.galley.job.wrap.break_anywhere);
        assert!(text.galley.rows.len() > 1);
        assert_eq!(text.galley.job.sections[0].format.line_height, Some(theme::TypeRole::Caption.line_height()));
        assert!(text.galley.size().x <= 240.0 - 16.0 - theme::ROW_GAP + 0.01);
        let icon_id = ctx.data(|data| data.get_temp::<egui::TextureHandle>(
            egui::Id::new(("chunk-icon", Icon::TriangleExclamation.slug())),
        )).expect("warning texture").id();
        let icon = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == icon_id => Some(mesh.calc_bounds()),
            _ => None,
        }).expect("warning icon");
        assert!((icon.center().y - text.pos.y - 8.0).abs() < 0.01, "warning was not top-aligned");
    }

    #[test]
    fn long_export_errors_scroll_without_moving_the_footer() {
        let dir = std::env::temp_dir().join(format!("glide-export-long-error-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("Long error.glide");
        crate::synth::write_package(&path, 1.0, 1280, 800).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        let error = "export-error-".repeat(600);
        ed.export.open = true;
        ed.export.result = Some(Err(error.clone()));
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let frame = |ed: &mut Editor, events| {
            crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1320.0, 320.0))),
                events,
                ..Default::default()
            }, |ui| show(ui.ctx(), ed))
        };
        let position = |output: &egui::FullOutput, label: &str| {
            output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos),
                _ => None,
            }).unwrap_or_else(|| panic!("missing {label}"))
        };
        frame(&mut ed, vec![]);
        let before = frame(&mut ed, vec![]);
        let error_before = position(&before, &error);
        let close_before = position(&before, "Close");
        assert!(close_before.y >= 0.0 && close_before.y <= 320.0, "footer was pushed off screen");
        frame(&mut ed, vec![
            egui::Event::PointerMoved(error_before + vec2(12.0, 12.0)),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -120.0),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        let after = frame(&mut ed, vec![]);
        assert!(position(&after, &error).y < error_before.y - 1.0, "error content did not scroll");
        assert!((position(&after, "Close").y - close_before.y).abs() < 0.01, "footer moved with the error content");
        drop(ed);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
