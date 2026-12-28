//! The header stays put while the transcript follows playback.
use super::{
    editor::Editor,
    speech::{self, Action},
    theme::{self, pal},
    widgets,
};
use crate::engine::cleanup::transcript;
use egui::{Align, Color32, RichText, Sense, Ui, vec2};

pub fn panel(ui: &mut Ui, ed: &mut Editor) {
    widgets::heading_text(ui, "Transcript");
    let tl = &ed.project.timeline;
    let colors = pal(ui);
    let enabled = ed.voice.is_none() && ed.export.running.is_none();
    if tl.speech_tracks.is_empty() {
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
    let now = ui.input(|i| i.time);
    ui.horizontal(|ui| {
        widgets::segmented(
            ui,
            &mut ed.speech.clean,
            &[(false, "Review"), (true, "Clean")],
        );
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let copied = now < ed.speech.copied_until;
            if ui
                .add_sized([118., theme::CONTROL_H], egui::Button::new(if copied { "Copied" } else { "Copy clean text" }))
                .clicked()
            {
                ui.ctx().copy_text(
                    tracks
                        .iter()
                        .map(|words| transcript::clean_text(words))
                        .collect::<Vec<_>>()
                        .join("\n\n"),
                );
                ed.speech.copied_until = now + 1.5;
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(1510));
            }
        });
    });
    let clean = ed.speech.clean;
    let count = tracks
        .iter()
        .flatten()
        .filter(|w| w.removed.is_none())
        .count();
    widgets::gap(ui, theme::GROUP_GAP);
    let mut summary = format!("{count} words");
    if !tl.speech.is_empty() {
        summary.push_str(&format!(" · {}", speech::summary(tl)));
    }
    ui.label(
        RichText::new(summary)
            .font(theme::semibold(theme::BODY)),
    );
    if !transcript::covers_narration(tl) {
        widgets::caption(
            ui,
            "New voice-overs are missing here. Turn cleanup off and on in Audio to analyze them.",
        );
    }
    widgets::caption(
        ui,
        if clean {
            "Click a word to jump to it."
        } else {
            "Click crossed-out words to restore them. Click underlined words to cut them again."
        },
    );
    if let Some(note) = &ed.speech.notice {
        widgets::caption(ui, note);
    }
    widgets::panel_divider(ui);
    let mut action = None;
    let mut seek = None;
    let red = if ui.visuals().dark_mode {
        Color32::from_rgb(255, 147, 137)
    } else {
        Color32::from_rgb(176, 56, 49)
    };
    let mut followed = false;
    egui::ScrollArea::vertical()
        .id_salt("transcript-text")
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
                        ui.spacing_mut().item_spacing = vec2(theme::DETAIL_GAP, theme::DETAIL_GAP);
                        for (i, w) in paragraph.iter().enumerate() {
                            let next = paragraph[i + 1..].iter().find(|v| v.removed.is_none());
                            let until = next.map_or(w.end, |v| v.start.min(w.end + 220.));
                            let active = w.removed.is_none()
                                && w.start <= ed.playhead
                                && ed.playhead < until;
                            let mut text = RichText::new(w.text).size(theme::BODY).color(colors.text);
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
                            if edit.is_some() {
                                resp.on_hover_text(if w.removed.is_some() {
                                    "Restore phrase · Right-click to seek"
                                } else {
                                    "Remove phrase · Right-click to seek"
                                });
                            }
                        }
                    });
                    first = last;
                }
            }
            widgets::gap(ui, theme::GROUP_GAP);
        });
    if let Some(action) = action {
        speech::perform(ed, action);
    }
    if enabled && let Some(at) = seek {
        ed.seek(at);
        ed.speech.scroll_timeline = true;
    }
}
