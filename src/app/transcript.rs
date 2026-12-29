//! The header stays put while the transcript follows playback.
use super::{
    editor::Editor,
    speech::{self, Action},
    theme::{self, pal},
    widgets,
};
use crate::engine::cleanup::transcript;
use egui::{Align, Color32, RichText, Sense, Ui, vec2};

fn key_banner(ui: &mut Ui, enabled: bool) {
    let p = pal(ui);
    egui::Frame::new()
        .fill(theme::YELLOW.gamma_multiply(0.10))
        .corner_radius(8)
        .inner_margin(theme::GROUP_GAP as i8)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
            ui.label(RichText::new("Mistral API key required").font(theme::semibold(theme::BODY)).color(p.accent_text));
            widgets::caption(ui, "Add a key to transcribe new audio and remove filler words.");
            widgets::gap(ui, theme::ROW_GAP);
            if !enabled {
                ui.disable();
            }
            if ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new("Add API key")).clicked() {
                super::key_settings::request(ui.ctx());
            }
        });
}

pub fn panel(ui: &mut Ui, ed: &mut Editor) {
    let tl = &ed.project.timeline;
    let colors = pal(ui);
    let enabled = ed.voice.is_none() && ed.export.running.is_none();
    if tl.speech_tracks.is_empty() {
        widgets::heading_text(ui, "Transcript");
        if !tl.speech.is_empty() && !ed.speech.busy() {
            widgets::caption(
                ui,
                "Match saved cuts to the cached transcript on this Mac. No audio is uploaded.",
            );
            if ui
                .add_enabled(enabled, egui::Button::new("Load saved transcript").min_size(vec2(ui.available_width(), theme::CONTROL_H)))
                .clicked()
            {
                speech::perform(ed, Action::LoadTranscript);
            }
            if let Some(note) = &ed.speech.notice {
                widgets::caption(ui, note);
            }
        } else {
            widgets::caption(
                ui,
                "Remove fillers to review the full transcript and copy the cleaned text.",
            );
            widgets::gap(ui, theme::GROUP_GAP);
            if !ed.speech.busy() && ed.speech.key_missing() {
                key_banner(ui, ed.voice.is_none());
                widgets::gap(ui, theme::GROUP_GAP);
            }
            speech::panel(ui, ed);
            if let Some(super::editor::Deferred::Speech(action)) = ed.deferred.take() {
                speech::perform(ed, action);
            }
        }
        return;
    }
    let tracks: Vec<_> = tl
        .speech_tracks
        .iter()
        .map(|t| transcript::visible(tl, t, &ed.preview.scene.map))
        .collect();
    let count = tracks
        .iter()
        .flatten()
        .filter(|w| w.removed.is_none())
        .count();
    ui.allocate_ui_with_layout(vec2(ui.available_width(), theme::BODY_LINE_H), egui::Layout::left_to_right(Align::Center), |ui| {
        ui.heading(RichText::new("Transcript").font(theme::semibold(theme::BODY)).color(colors.text));
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let unit = if count == 1 { "word" } else { "words" };
            widgets::caption(ui, &format!("{count} {unit}"));
        });
    });
    // Keep the text in place when the last cut is restored.
    let summary = if tl.speech.is_empty() { "No cuts applied".to_owned() } else { speech::summary(tl) };
    widgets::caption(ui, &summary);
    widgets::gap(ui, theme::GROUP_GAP);
    widgets::choice(ui, &mut ed.speech.clean, &[(false, "Review cuts"), (true, "Final text")]);
    let clean = ed.speech.clean;
    if !transcript::covers_narration(tl) {
        widgets::caption(
            ui,
            "To include new voice-overs, select Analyse in Audio.",
        );
    }
    if let Some(note) = &ed.speech.notice {
        widgets::caption(ui, note);
    }
    widgets::gap(ui, theme::SECTION_GAP);
    let mut action = None;
    let mut seek = None;
    let red = if ui.visuals().dark_mode {
        Color32::from_rgb(255, 147, 137)
    } else {
        Color32::from_rgb(176, 56, 49)
    };
    let mut followed = false;
    let text_height = (ui.available_height() - theme::TASK_GAP - theme::CONTROL_H).max(0.);
    egui::ScrollArea::vertical()
        .id_salt("transcript-text")
        .max_height(text_height)
        .auto_shrink(false)
        .show(ui, |ui| {
            for (track, words) in tracks.iter().enumerate() {
                if tracks.len() > 1 {
                    if track > 0 {
                        widgets::gap(ui, theme::GROUP_GAP);
                    }
                    ui.label(
                        RichText::new(format!("Voice-over {}", track + 1))
                            .font(theme::semibold(theme::BODY)),
                    );
                }
                let shown: Vec<_> = words
                    .iter()
                    .filter(|w| !clean || w.removed.is_none())
                    .collect();
                let mut first = 0;
                while first < shown.len() {
                    let mut last = first + 1;
                    while last < shown.len() {
                        let prev = shown[last - 1];
                        if prev.phrase.is_none() || prev.phrase != shown[last].phrase {
                            if prev.text.ends_with(['.', '?', '!'])
                                || shown[last].start - prev.end > 850.
                                || last - first >= 36
                            {
                                break;
                            }
                        }
                        last += 1;
                    }
                    if first > 0 {
                        widgets::gap(ui, theme::GROUP_GAP);
                    } else if tracks.len() > 1 {
                        widgets::gap(ui, theme::HEADING_GAP);
                    }
                    let paragraph = &shown[first..last];
                    let at = paragraph[0].start;
                    let label = RichText::new(widgets::fmt_time(at))
                        .font(theme::semibold(theme::CAPTION))
                        .color(colors.secondary);
                    if ui
                        .add(egui::Label::new(label).sense(Sense::click()))
                        .clicked()
                    {
                        seek = Some(at);
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().interact_size.y = theme::BODY_LINE_H;
                        ui.spacing_mut().item_spacing = vec2(theme::DETAIL_GAP, theme::DETAIL_GAP);
                        for (i, w) in paragraph.iter().enumerate() {
                            let next = paragraph[i + 1..].iter().find(|v| v.removed.is_none());
                            let until = next.map_or(w.end, |v| v.start.min(w.end + 220.));
                            let active = w.removed.is_none()
                                && w.start <= ed.playhead
                                && ed.playhead < until;
                            let mut text = RichText::new(w.text).size(theme::BODY).line_height(Some(theme::BODY_LINE_H)).color(colors.text);
                            let mut edit = None;
                            if let Some(index) = w.removed {
                                text = text.strikethrough().color(red);
                                edit = Some(Action::Restore(index));
                            } else if !clean && let Some(index) = w.phrase {
                                text = text.underline().color(colors.accent_text);
                                edit = Some(Action::Remove(track, index));
                            }
                            if active {
                                text = text.background_color(theme::YELLOW).color(theme::ON_YELLOW);
                            }
                            let resp = ui
                                .add(
                                    egui::Label::new(text)
                                        .selectable(false)
                                        .sense(Sense::click()),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            if active && ed.is_playing() && !followed {
                                followed = true;
                                if !ui.clip_rect().shrink(6.).contains(resp.rect.center()) {
                                    resp.scroll_to_me(Some(Align::Center));
                                }
                            }
                            if resp.clicked() && enabled {
                                if edit.is_some() {
                                    action = edit;
                                } else {
                                    seek = Some(w.start);
                                }
                            }
                            if resp.secondary_clicked() && enabled {
                                seek = Some(w.start);
                            }
                            resp.on_hover_text(if w.removed.is_some() {
                                "Restore this phrase · Right-click to jump here"
                            } else if edit.is_some() {
                                "Cut this phrase · Right-click to jump here"
                            } else {
                                "Jump to this word"
                            });
                        }
                    });
                    first = last;
                }
            }
            widgets::gap(ui, theme::GROUP_GAP);
        });
    widgets::panel_divider(ui);
    let now = ui.input(|i| i.time);
    let label = if now < ed.speech.copied_until { "Copied" } else { "Copy final text" };
    if ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new(label)).clicked() {
        ui.ctx().copy_text(
            tracks.iter().map(|words| transcript::clean_text(words)).collect::<Vec<_>>().join("\n\n"),
        );
        ed.speech.copied_until = now + 1.5;
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(1510));
    }
    if let Some(action) = action {
        speech::perform(ed, action);
    }
    if enabled && let Some(at) = seek {
        ed.seek(at);
        ed.speech.scroll_timeline = true;
    }
}
