//! Speech cleanup and cut review in the Audio inspector.
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::JoinHandle;

use egui::{Align, Sense, Ui, vec2};

use super::editor::{Deferred, Editor, Selection, Tab};
use super::theme::{self, pal};
use super::widgets::{self, fmt_time};
use crate::engine::cleanup::review;
use crate::fillers::{self, Draft};
use crate::project::model::Timeline;

struct Job {
    cancel: Arc<AtomicBool>,
    base: Timeline,
    handle: JoinHandle<Result<Draft, String>>,
}

#[derive(Default)]
pub struct State {
    job: Option<Job>,
    pub focus: Option<usize>,
    pub stop_at: Option<f64>,
    pub scroll_timeline: bool,
    scroll_list: bool,
    pub(super) notice: Option<String>,
    pub(super) clean: bool,
    pub(super) copied_until: f64,
    key_missing: Option<bool>,
}

impl State {
    pub(super) fn key_missing(&mut self) -> bool {
        // Check only item metadata, once per project or Settings change.
        *self.key_missing.get_or_insert_with(|| {
            std::env::var_os("MISTRAL_API_KEY").is_none()
                && matches!(crate::mistral_key::STORE.present(), Ok(false))
        })
    }

    pub(super) fn key_changed(&mut self) {
        self.key_missing = None;
        if self
            .notice
            .as_deref()
            .is_some_and(|s| s.contains("Mistral") || s.contains("MISTRAL_API_KEY"))
        {
            self.notice = None;
        }
    }
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn reset_review(&mut self) {
        self.focus = None;
        self.stop_at = None;
        self.notice = None;
        self.scroll_list = false;
        self.scroll_timeline = false;
    }
}

impl Drop for State {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Start,
    LoadTranscript,
    Reanalyze,
    Remove(usize, usize),
    Cancel,
    Restore(usize),
    RestoreAll,
    Listen(usize),
}

pub fn perform(ed: &mut Editor, action: Action) {
    if action == Action::Cancel {
        // The worker owns a snapshot and can only populate the response cache.
        if let Some(job) = ed.speech.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
        ed.speech.notice = Some("Canceled. No edits applied.".into());
        return;
    }
    if ed.speech.busy() || ed.voice.is_some() || ed.export.running.is_some() {
        return;
    }
    let duration = ed.rec.meta.duration_ms;
    match action {
        Action::Remove(track, phrase) => {
            let mut draft = ed.project.clone();
            if crate::engine::cleanup::transcript::remove(
                &mut draft.timeline,
                duration,
                track,
                phrase,
            ) {
                ed.commit(draft);
            } else {
                ed.speech.notice =
                    Some("This phrase overlaps another edit. Undo that edit first.".into());
            }
        }
        Action::Start | Action::LoadTranscript | Action::Reanalyze => {
            let load = action == Action::LoadTranscript;
            let re = action == Action::Reanalyze;
            if !load && !re && !ed.project.timeline.speech.is_empty() {
                return;
            }
            if !load && !re && crate::engine::cleanup::transcript::covers_narration(&ed.project.timeline) {
                let mut draft = ed.project.clone();
                let count =
                    crate::engine::cleanup::transcript::reapply(&mut draft.timeline, duration);
                if count > 0 {
                    ed.commit(draft);
                } else {
                    ed.speech.notice = Some("No saved cuts available.".into());
                }
                return;
            }
            ed.pause();
            ed.speech.reset_review();
            ed.fresh = false;
            let pkg = ed.package.clone();
            let snapshot = ed.project.clone();
            let cancel = Arc::new(AtomicBool::new(false));
            ed.speech.job = Some(Job {
                cancel: cancel.clone(),
                base: snapshot.timeline.clone(),
                handle: std::thread::spawn(move || {
                    objc2::rc::autoreleasepool(|_| {
                        if load {
                            return fillers::load_transcript(&pkg, &snapshot, &|| {
                                cancel.load(Ordering::Relaxed)
                            });
                        }
                        if re {
                            return fillers::reanalyze(&pkg, &snapshot, fillers::DEFAULT_SELECTOR, &|| {
                                cancel.load(Ordering::Relaxed)
                            });
                        }
                        fillers::prepare_until(&pkg, &snapshot, fillers::DEFAULT_SELECTOR, &|| {
                            cancel.load(Ordering::Relaxed)
                        })
                    })
                    .map_err(|err| format!("{err:#}"))
                }),
            });
        }
        Action::Restore(i) => {
            let mut draft = ed.project.clone();
            if review::restore(&mut draft.timeline, duration, i) {
                ed.commit(draft);
            } else {
                ed.speech.notice = Some("This join has moved. Undo the trim to restore it.".into());
            }
        }
        Action::RestoreAll => {
            let mut draft = ed.project.clone();
            match review::restore_all(&mut draft.timeline, duration) {
                Ok(()) => ed.commit(draft),
                Err(e) => ed.speech.notice = Some(e.to_string()),
            }
        }
        Action::Listen(i) => {
            let tl = &ed.project.timeline;
            let Some(mark) = tl.speech.get(i) else { return };
            let at = mark.playback(tl, &ed.preview.scene.map);
            let stop = ed.speech.focus == Some(i) && ed.speech.stop_at.is_some();
            ed.pause();
            ed.selection = Selection::None;
            if ed.tab != Tab::Transcript {
                ed.tab = Tab::Audio;
            }
            ed.speech.focus = Some(i);
            ed.speech.scroll_list = true;
            ed.speech.scroll_timeline = true;
            if !stop {
                ed.seek(at - 1100.);
                ed.toggle_play();
                ed.speech.stop_at = Some((at + 1100.).min(ed.duration()));
            }
        }
        Action::Cancel => unreachable!(),
    }
}

pub fn poll(ed: &mut Editor) {
    if !ed
        .speech
        .job
        .as_ref()
        .is_some_and(|j| j.handle.is_finished())
    {
        return;
    }
    let job = ed.speech.job.take().unwrap();
    let result = job
        .handle
        .join()
        .unwrap_or_else(|_| Err("Speech analysis stopped unexpectedly.".into()));
    match result {
        Err(message) => ed.speech.notice = Some(message),
        Ok(_)
            if job.base != ed.project.timeline
                || ed.voice.is_some()
                || ed.export.running.is_some() =>
        {
            ed.speech.notice =
                Some("Timeline changed or busy. Try again when editing is finished.".into());
        }
        Ok(draft) => {
            let skipped = draft.skipped.len();
            let n = draft.cuts.len();
            if !draft.project.timeline.speech_tracks.is_empty() {
                // Keep unrelated changes (e.g. background) made during analysis.
                ed.edit(|p| p.timeline = draft.project.timeline);
                ed.selection = Selection::None;
                ed.tab = Tab::Transcript;
                ed.speech.notice = None;
            }
            if skipped > 0 {
                ed.speech.notice = Some(format!("{skipped} skipped. {}", draft.skipped[0]));
            } else if n == 0 && ed.project.timeline.speech.is_empty() {
                ed.speech.notice = Some("No fillers found. Transcript saved.".into());
            }
        }
    }
}

const ACTION_W: f32 = 88.;
const RESTORE_W: f32 = theme::CONTROL_H;
const CUT_INSET: i8 = theme::ROW_GAP as i8;

fn detail_row(ui: &mut Ui, number: Option<usize>, title: egui::WidgetText, wrap: bool, detail: &str, controls: impl FnOnce(&mut Ui, egui::Response)) -> egui::Rect {
    let detail = number.map_or_else(|| detail.to_owned(), |n| format!("{n} · {detail}"));
    let action_width = if number.is_some() { RESTORE_W } else { ACTION_W };
    let width = (ui.available_width() - action_width - theme::ROW_GAP).max(0.0);
    let wrap_mode = if wrap { egui::TextWrapMode::Wrap } else { egui::TextWrapMode::Truncate };
    // Use the same galleys for measurement and painting so their leading stays identical.
    let title = title.into_galley(ui, Some(wrap_mode), width, egui::FontSelection::Default);
    let detail_text = theme::text(theme::TypeRole::Caption, detail.as_str(), pal(ui).secondary);
    let detail = egui::WidgetText::from(detail_text)
        .into_galley(ui, Some(egui::TextWrapMode::Wrap), width, egui::FontSelection::Default);
    let height = title.size().y + theme::DETAIL_GAP + detail.size().y;
    let row = ui.allocate_ui_with_layout(vec2(ui.available_width(), height), egui::Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
        let full_rect = egui::Rect::from_min_size(ui.available_rect_before_wrap().min, vec2(width, height));
        let details = ui.allocate_ui_with_layout(vec2(width, height), egui::Layout::top_down(Align::Min), |ui| {
            ui.set_width(width);
            ui.set_min_height(height);
            ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
            ui.add(
                egui::Label::new(title.clone())
                    .selectable(false)
                    .show_tooltip_when_elided(false)
                    .wrap_mode(wrap_mode),
            );
            ui.add(egui::Label::new(detail.clone()));
        });
        let mut response = details.response;
        response.rect = full_rect;
        response.interact_rect = full_rect;
        controls(ui, response);
    });
    row.response.rect
}

fn cut_separator(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    let inset = CUT_INSET as f32;
    ui.painter().hline((rect.left() + inset)..=(rect.right() - inset), rect.top(), egui::Stroke::new(1., pal(ui).separator));
    ui.add_space(1.);
}

pub(super) fn summary(tl: &Timeline) -> String {
    let count = tl.speech.len();
    let seconds = tl.speech.iter().map(|m| m.saved_ms(tl)).sum::<f64>() / 1000.;
    let unit = if count == 1 { "cut" } else { "cuts" };
    let result = if tl.speech.iter().any(|m| m.voice_id.is_some()) { "of narration" } else { "saved" };
    format!("{count} {unit} · {seconds:.1} s {result}")
}

pub fn panel(ui: &mut Ui, ed: &mut Editor) {
    let tl = &ed.project.timeline;
    let active = !tl.speech.is_empty();
    let has_voice = !tl.voiceovers.is_empty();
    let available = has_voice || ed.rec.meta.mic.is_some();
    let busy = ed.speech.busy();
    let saved = crate::engine::cleanup::transcript::covers_narration(tl);
    let enabled = ed.voice.is_none() && ed.export.running.is_none();
    let mut action = None;
    ui.scope(|ui| {
        let (label, command, tip) = if busy {
            ("Cancel", Action::Cancel, "Cancel speech analysis")
        } else if active {
            ("Analyse", Action::Reanalyze, "Replace current cuts. Uncached narration is sent to Mistral.")
        } else if saved {
            ("Analyse", Action::Start, "Reapply saved cuts offline")
        } else {
            ("Analyse", Action::Start, "Find and remove filler words")
        };
        let mut button = |ui: &mut Ui| {
            let button = egui::Button::new(label).min_size(vec2(ACTION_W, theme::CONTROL_H));
            if ui.add_enabled(busy || (enabled && (available || saved || active)), button).on_hover_text(tip).clicked() {
                action = Some(command);
            }
        };
        let title = theme::text(theme::TypeRole::Heading, "Remove fillers", pal(ui).text);
        if busy || active {
            let detail = if busy { "Analysing speech…".to_owned() } else { summary(tl) };
            detail_row(ui, None, title.into(), false, &detail, |ui, _| button(ui));
        } else {
            super::panel::title(ui, "Remove fillers");
            ui.add_enabled_ui(enabled && (available || saved), |ui| {
                if super::panel::action(ui, label).on_hover_text(tip).clicked() {
                    action = Some(command);
                }
            });
            widgets::description(ui, if saved {
                "Saved cuts can be reapplied offline."
            } else if !available {
                "Record a voice-over or use a recording with microphone audio."
            } else if has_voice {
                "Sends full voice-overs to Mistral. Only narration is shortened."
            } else {
                "Sends the full microphone track to Mistral. Cuts shorten video and audio together."
            });
        }
        if active && !busy {
            widgets::gap(ui, theme::GROUP_GAP);
            egui::ScrollArea::vertical().id_salt("speech-joins").max_height(272.).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.;
                for (i, mark) in tl.speech.iter().enumerate() {
                    if i > 0 {
                        cut_separator(ui);
                    }
                    let selected = ed.speech.focus == Some(i);
                    let playing = selected && ed.speech.stop_at.is_some();
                    let at = mark.playback(tl, &ed.preview.scene.map);
                    let timing = format!("{} · −{:.1} s", fmt_time(at), mark.saved_ms(tl) / 1000.);
                    let words = if mark.words == "(hesitation)" { "Hesitation" } else { &mark.words };
                    let mut frame = egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(CUT_INSET, theme::DETAIL_GAP as i8))
                        .corner_radius(8.)
                        .begin(ui);
                    frame.content_ui.add_enabled_ui(enabled, |ui| {
                        if let Some(edit) = cut_row(ui, i, words, &timing, selected, playing) {
                            action = Some(edit);
                        }
                    });
                    let row = frame.allocate_space(ui);
                    if selected {
                        frame.frame.fill = pal(ui).pressed;
                    } else if enabled && row.contains_pointer() {
                        frame.frame.fill = pal(ui).hover;
                    }
                    frame.paint(ui);
                    if selected && ed.speech.scroll_list {
                        row.scroll_to_me(Some(Align::Center));
                        ed.speech.scroll_list = false;
                    }
                }
            });
        }
        if let Some(note) = &ed.speech.notice {
            widgets::gap(ui, theme::ROW_GAP);
            ui.label(theme::text(theme::TypeRole::Caption, note, pal(ui).text));
            if note.contains("MISTRAL_API_KEY") || note.contains("HTTP 401") || note.contains("Keychain") {
                super::key_settings::button(ui);
            }
        }
    });
    if let Some(act) = action {
        ed.deferred = Some(Deferred::Speech(act));
    }
}

fn cut_row(ui: &mut Ui, i: usize, words: &str, timing: &str, selected: bool, playing: bool) -> Option<Action> {
    let mut action = None;
    detail_row(
        ui,
        Some(i + 1),
        theme::text(theme::TypeRole::Body, words, pal(ui).text).into(),
        selected,
        timing,
        |ui, details| {
        let preview = details.interact(Sense::click());
        let verb = if playing { "Pause" } else { "Preview" };
        preview.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), format!("{verb} cut {}", i+1)));
        if preview.has_focus() {
            ui.painter().rect_stroke(preview.rect, 5, egui::Stroke::new(1.5, pal(ui).text), egui::StrokeKind::Inside);
        }
        if preview.hovered() && !preview.is_pointer_button_down_on() {
            widgets::left_tooltip(ui, &preview, CUT_INSET as f32 + theme::ROW_GAP, &format!("{verb} cut: {words}"));
        }
        if preview.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            action = Some(Action::Listen(i));
        }
        let restore = widgets::symbol_button(ui, "Restore", true, vec2(RESTORE_W, theme::CONTROL_H), true, |ui, center, color| {
            widgets::Icon::ArrowRotateLeft.paint(ui, center, 16., color);
        });
        if restore.hovered() {
            widgets::left_tooltip(ui, &restore, theme::ROW_GAP, "Restore");
        }
        if restore.clicked() {
            action = Some(Action::Restore(i));
        }
        widgets::context_menu(ui, &restore).show(|ui| {
            widgets::menu_contents(ui, widgets::CONTEXT_MENU_W);
            if widgets::menu_item(ui, "Restore all cuts", false).clicked() {
                action = Some(Action::RestoreAll);
                ui.close();
            }
        });
    });
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, PointerButton, Pos2, RawInput, Rect};

    #[test]
    fn cut_separator_aligns_with_the_text_and_takes_one_point() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut bottom = 0.;
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280., 40.))),
            ..Default::default()
        }, |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            cut_separator(ui);
            bottom = ui.cursor().top();
        });
        let line = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, .. } => Some(points),
            _ => None,
        }).expect("missing cut separator");
        assert_eq!(line, &[Pos2::new(8., 0.), Pos2::new(272., 0.)]);
        assert_eq!(bottom, 1.);
    }

    #[test]
    fn cut_title_and_numbered_metadata_share_the_same_edge() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280., 80.))),
            ..Default::default()
        }, |ui| {
            cut_row(ui, 0, "uh", "0:01.0 · −0.1 s", false, false);
        });
        let position = |label: &str| output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos),
            _ => None,
        }).unwrap_or_else(|| panic!("missing {label}"));
        let title = position("uh");
        let metadata = position("1 · 0:01.0 · −0.1 s");
        assert_eq!(title.x, metadata.x);
    }

    #[test]
    fn restore_cut_uses_the_undo_direction() {
        let ctx = Context::default();
        theme::apply(&ctx);
        crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(280., 80.))),
            ..Default::default()
        }, |ui| {
            cut_row(ui, 0, "uh", "0:01.0 · −0.1 s", false, false);
        });
        let has_icon = |slug| ctx.data(|data| {
            data.get_temp::<egui::TextureHandle>(egui::Id::new(("chunk-icon", slug))).is_some()
        });
        assert!(has_icon("arrow-rotate-left"));
        assert!(!has_icon("arrow-rotate-right"));
    }

    #[test]
    fn long_cut_keeps_preview_and_restore_in_their_columns() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let width = theme::PANEL_W - 2. * f32::from(theme::PANEL_INSET);
        let words = "a long repeated phrase ".repeat(6);
        let timing = "12:30.0 · −2.3 s · wrapped metadata ".repeat(3);
        let metadata = format!("12 · {timing}");
        let render = |events: Vec<Event>, selected| {
            let mut action = None;
            let mut row = Rect::NOTHING;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 400.))),
                events,
                ..Default::default()
            };
            let output = crate::app::test_frame(&ctx, input, |ui| {
                action = cut_row(ui, 11, &words, &timing, selected, false);
                assert!(ui.min_rect().width() <= width + 0.5);
                row = ui.min_rect();
            });
            let mut title_rows = None;
            let mut metadata_rows = None;
            let mut title_height = 0.;
            let mut metadata_height = 0.;
            for shape in &output.shapes {
                let egui::Shape::Text(text) = &shape.shape else { continue };
                let is_title = text.galley.text() == words;
                let is_metadata = text.galley.text() == metadata;
                if !is_title && !is_metadata {
                    continue;
                }
                let role = if is_title { theme::TypeRole::Body } else { theme::TypeRole::Caption };
                let bounds = text.galley.rect.translate(text.pos.to_vec2());
                assert!(
                    row.contains_rect(bounds),
                    "row text {:?} escapes the cut: text bounds {bounds:?}, row {row:?}",
                    text.galley.text(),
                );
                for placed in &text.galley.rows {
                    assert!(
                        (placed.rect().height() - role.line_height()).abs() < 0.5,
                        "row text {:?} does not use its role leading",
                        text.galley.text(),
                    );
                }
                if is_title {
                    title_rows = Some(text.galley.rows.len());
                    title_height = text.galley.size().y;
                } else {
                    metadata_rows = Some(text.galley.rows.len());
                    metadata_height = text.galley.size().y;
                }
            }
            let title_rows = title_rows.expect("missing cut title");
            assert!(metadata_rows.is_some_and(|rows| rows > 1), "metadata should wrap");
            let expected_height = title_height + theme::DETAIL_GAP + metadata_height;
            assert!(
                (row.height() - expected_height).abs() < 0.5,
                "row height {} does not match text height {expected_height}",
                row.height(),
            );
            if selected {
                assert!(title_rows > 1, "selected cut title should wrap");
            }
            (action, row)
        };
        let click = |pos: Pos2, pressed: bool| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        for selected in [false, true] {
            let (_, row) = render(vec![], selected);
            for (x, expected) in [
                (13., Action::Listen(11)),
                (width - RESTORE_W / 2., Action::Restore(11)),
            ] {
                let pos = egui::pos2(x, row.center().y);
                render(vec![], selected);
                render(vec![Event::PointerMoved(pos), click(pos, true)], selected);
                assert_eq!(render(vec![click(pos, false)], selected).0, Some(expected));
            }
        }
        let (_, row) = render(vec![], true);
        let pos = egui::pos2(13., row.bottom() - 2.);
        render(vec![Event::PointerMoved(pos), click(pos, true)], true);
        assert_eq!(render(vec![click(pos, false)], true).0, Some(Action::Listen(11)));
    }
}
