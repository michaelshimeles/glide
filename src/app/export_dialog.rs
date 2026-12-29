//! Task-focused export dialog: aligned fields, quiet labels, grouped notes,
//! and distinct settings, progress, success and failure states.

use std::path::PathBuf;
use std::sync::atomic::Ordering;

use egui::{Align, Color32, CornerRadius, Layout, RichText, Sense, Ui, vec2};

use super::editor::{Editor, res_label};
use super::theme::{self, pal};
use super::widgets::{self, Icon};
use crate::export::Stats;
use crate::project::model::{Codec, ExportFormat, ExportSettings, Quality};

const WIDTH: f32 = 420.0;
const FIELD_H: f32 = theme::CAPTION_LINE_H + theme::DETAIL_GAP + theme::CONTROL_H;
const CODEC_ERROR: &str = "Choose HEVC or reduce resolution (H.264 max: 4096×2304).";

type ExportResult = Result<(PathBuf, Stats), String>;

pub fn show(ctx: &egui::Context, ed: &mut Editor) {
    let mut open = true;
    let mut close = false;
    let style = ctx.global_style();
    egui::Window::new("Export")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .fixed_size(vec2(WIDTH, 0.0))
        .open(&mut open)
        .frame(
            egui::Frame::window(&style)
                .corner_radius(CornerRadius::same(14))
                .inner_margin(egui::Margin::ZERO)
                .shadow(egui::epaint::Shadow {
                    offset: [0, 16],
                    blur: 48,
                    spread: 0,
                    color: Color32::from_black_alpha(80),
                }),
        )
        .show(ctx, |ui| {
            header(ui, ed, &mut close);
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: theme::PANEL_INSET,
                    right: theme::PANEL_INSET,
                    top: theme::GROUP_GAP as i8,
                    bottom: theme::PANEL_INSET,
                })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(theme::GROUP_GAP, theme::GROUP_GAP);
                    content(ui, ed);
                    footer(ui, ed, &mut close);
                });
        });
    if close {
        open = false;
    }
    if !open && ed.export.running.is_none() {
        ed.export.open = false;
    }
}

fn header(ui: &mut Ui, ed: &Editor, open: &mut bool) {
    let running = ed.export.running.is_some();
    let p = pal(ui);
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: theme::PANEL_INSET,
            right: theme::GROUP_GAP as i8,
            top: theme::ROW_GAP as i8,
            bottom: theme::ROW_GAP as i8,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Export").font(theme::semibold(theme::TITLE)).color(p.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let close = ui
                        .add_enabled_ui(!running, |ui| widgets::flat_button_quiet(ui, "Close", None, false))
                        .inner;
                    if close.clicked() {
                        *open = false;
                    }
                    if running {
                        close.on_hover_text("Cancel the export before closing");
                    }
                    widgets::gap_x(ui, theme::ROW_GAP);
                    widgets::caption(ui, format_name(ed.project.export.format));
                });
            });
        });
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
    Format,
    Resolution,
    FrameRate,
    Quality,
    TargetSize,
}

fn settings(ui: &mut Ui, ed: &mut Editor) {
    let mut s = ed.project.export;
    field_pair(ui, &mut s, Field::Format, Field::Resolution);
    field_pair(ui, &mut s, Field::FrameRate, Field::Quality);
    let width = ui.available_width();
    if s.format == ExportFormat::Mp4 {
        codec_field(ui, ed, &mut s, width);
        if s.fits_size() {
            widgets::panel_divider(ui);
            let mut fit = s.target_mb.is_some();
            if widgets::toggle_row(ui, "Fit to file size", &mut fit) {
                s.target_mb = fit.then_some(10);
            }
            if s.target_mb.is_some() {
                field(ui, &mut s, Field::TargetSize, width);
            }
        }
    } else {
        widgets::panel_divider(ui);
        widgets::toggle_row(ui, "Loop GIF", &mut s.gif_loop);
    }
    summary(ui, ed, &s);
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
            Field::Format => "Format",
            Field::Resolution => "Resolution",
            Field::FrameRate => "Frame rate",
            Field::Quality => "Quality",
            Field::TargetSize => "Target size",
        };
        ui.label(
            RichText::new(label)
                .size(theme::CAPTION)
                .line_height(Some(theme::CAPTION_LINE_H))
                .color(p.secondary),
        );
        match kind {
            Field::Format => {
                let before = s.format;
                widgets::choice(ui, &mut s.format, &[(ExportFormat::Gif, "GIF"), (ExportFormat::Mp4, "MP4")]);
                if s.format != before {
                    *s = if s.format == ExportFormat::Gif { ExportSettings::gif_default() } else { ExportSettings::default() };
                }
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

fn codec_field(ui: &mut Ui, ed: &Editor, s: &mut ExportSettings, width: f32) {
    let error = codec_error(ed, s);
    let height = FIELD_H + if error.is_some() { theme::CAPTION_LINE_H + theme::DETAIL_GAP } else { 0.0 };
    ui.allocate_ui_with_layout(vec2(width, height), Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
        let p = pal(ui);
        ui.label(
            RichText::new("Codec")
                .size(theme::CAPTION)
                .line_height(Some(theme::CAPTION_LINE_H))
                .color(p.secondary),
        );
        widgets::choice(ui, &mut s.codec, &[(Codec::H264, "H.264"), (Codec::Hevc, "HEVC"), (Codec::Prores, "ProRes")]);
        if let Some(error) = error {
            let color = if ui.visuals().dark_mode { Color32::from_rgb(255, 112, 105) } else { Color32::from_rgb(185, 36, 32) };
            ui.add(
                egui::Label::new(
                    RichText::new(error)
                        .size(theme::CAPTION)
                        .line_height(Some(theme::CAPTION_LINE_H))
                        .color(color),
                )
                .wrap(),
            );
        }
    });
}

fn summary(ui: &mut Ui, ed: &Editor, s: &ExportSettings) {
    let (rw, rh) = ed.preview.scene.sizes.render_size(s.height);
    let (w, h) = crate::export::output_size(&ed.preview.scene.sizes, s);
    let seconds = ed.duration() / 1000.0;
    let mb = s.estimate_mb(w, h, seconds);
    let p = pal(ui);
    egui::Frame::new()
        .fill(p.field)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(theme::GROUP_GAP as i8))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
            ui.label(
                RichText::new(format!("{w}×{h}  ·  {seconds:.1} s  ·  about {:.0} MB", mb.max(0.1)))
                    .size(theme::BODY)
                    .color(p.text),
            );
            if !ed.project.timeline.speech.is_empty() {
                let count = ed.project.timeline.speech.len();
                widgets::caption(ui, &format!("Includes {count} speech {} from the timeline.", if count == 1 { "cut" } else { "cuts" }));
            }
            if (w, h) != (rw, rh) {
                note(ui, &format!("This Mac's encoder is limited to {rw}×{rh}; export will be {w}×{h}."));
            }
        });
}

fn note(ui: &mut Ui, text: &str) {
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
        let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
        Icon::TriangleExclamation.paint(ui, rect.center(), 16.0, p.accent_text);
        ui.add(
            egui::Label::new(
                RichText::new(text)
                    .size(theme::CAPTION)
                    .line_height(Some(theme::CAPTION_LINE_H))
                    .color(p.text),
            )
            .wrap(),
        );
    });
}

fn progress(ui: &mut Ui, ed: &Editor) {
    let s = ed.project.export;
    summary(ui, ed, &s);
    let Some(run) = &ed.export.running else { return };
    let fraction = run.progress();
    let p = pal(ui);
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Exporting {}", format_name(s.format))).font(theme::semibold(theme::BODY)).color(p.text));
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
    let elapsed = run.started.elapsed().as_secs_f64();
    if fraction > 0.02 {
        widgets::caption(ui, &format!("About {:.0} s left", elapsed / fraction - elapsed));
    } else {
        widgets::caption(ui, "Preparing the encoder…");
    }
}

fn result_panel(ui: &mut Ui, result: &ExportResult) {
    match result {
        Ok((path, stats)) => {
            let p = pal(ui);
            egui::Frame::new()
                .fill(p.field)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(theme::GROUP_GAP as i8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
                        let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        Icon::Checkmark.paint(ui, rect.center(), 16.0, Color32::from_rgb(52, 199, 89));
                        ui.label(RichText::new("Export complete").font(theme::semibold(theme::BODY)).color(p.text));
                    });
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    ui.add(egui::Label::new(RichText::new(&name).size(theme::CAPTION).color(p.secondary))).on_hover_text(path.to_string_lossy());
                    widgets::caption(
                        ui,
                        &format!(
                            "{}×{}  ·  {:.1} MB  ·  {:.1}× real time",
                            stats.width,
                            stats.height,
                            stats.bytes as f64 / 1e6,
                            stats.speed()
                        ),
                    );
                });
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
            let p = pal(ui);
            egui::Frame::new()
                .fill(p.field)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::same(theme::GROUP_GAP as i8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
                        let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                        Icon::TriangleExclamation.paint(ui, rect.center(), 16.0, Color32::from_rgb(255, 69, 58));
                        ui.label(RichText::new("Export failed").font(theme::semibold(theme::BODY)).color(p.text));
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(error)
                                .size(theme::CAPTION)
                                .line_height(Some(theme::CAPTION_LINE_H))
                                .color(p.text),
                        )
                        .wrap(),
                    );
                });
        }
    }
}

fn footer(ui: &mut Ui, ed: &mut Editor, open: &mut bool) {
    widgets::panel_divider(ui);
    if ed.export.running.is_some() {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.add_sized([96.0, theme::CONTROL_H], egui::Button::new("Cancel")).clicked()
                && let Some(run) = &ed.export.running
            {
                run.cancel.store(true, Ordering::SeqCst);
            }
        });
        return;
    }

    let result = ed.export.result.clone();
    ui.horizontal(|ui| {
        let close_label = if result.is_some() { "Close" } else { "Cancel" };
        if ui.add_sized([96.0, theme::CONTROL_H], egui::Button::new(close_label)).clicked() {
            *open = false;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = match &result {
                Some(Ok(_)) => "Export again".to_string(),
                Some(Err(_)) => "Retry".to_string(),
                None => format!("Export {}", format_name(ed.project.export.format)),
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
        });
    });
}

fn format_name(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Gif => "GIF",
        ExportFormat::Mp4 => "MP4",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_pairs_keep_their_ratio_and_alignment() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut settings = ExportSettings::default();
        let output = crate::app::test_frame(&ctx,
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(WIDTH - 2.0 * theme::PANEL_INSET as f32, 200.0))),
                ..Default::default()
            },
            |ui| {
                ui.spacing_mut().item_spacing = vec2(theme::GROUP_GAP, theme::GROUP_GAP);
                field_pair(ui, &mut settings, Field::Format, Field::Resolution);
                field_pair(ui, &mut settings, Field::FrameRate, Field::Quality);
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
        let format = position("Format");
        let resolution = position("Resolution");
        let rate = position("Frame rate");
        let quality = position("Quality");
        assert_eq!(format.y, resolution.y);
        assert_eq!(rate.y, quality.y);
        assert_eq!(format.x, rate.x);
        assert_eq!(resolution.x, quality.x);
        assert_eq!(rate.y - format.y, FIELD_H + theme::GROUP_GAP);
        assert_eq!(resolution.x - format.x, (WIDTH - 2.0 * theme::PANEL_INSET as f32 + theme::GROUP_GAP) / 2.0);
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
    fn every_export_state_renders_without_panicking() {
        let dir = std::env::temp_dir().join(format!("glide-export-dialog-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Dialog.glide");
        crate::synth::write_package(&path, 1.0, 1280, 800).unwrap();
        let gpu = crate::render::Gpu::headless().unwrap();
        let mut ed = Editor::open(&path, gpu).unwrap();
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for state in ["settings", "gif", "fit", "prores", "progress", "done", "error"] {
            ed.preview_export(state);
            let _ = crate::app::test_frame(&ctx,
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1320.0, 840.0))),
                    ..Default::default()
                },
                |ui| show(ui.ctx(), &mut ed),
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
