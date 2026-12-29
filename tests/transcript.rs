use glide::app::{
    editor::{Editor, Tab},
    speech::{self, Action},
};
use glide::engine::{
    cleanup::{
        review,
        transcript::{self, clean_text, visible},
    },
    timemap::TimeMap,
};
use glide::project::{
    Package,
    model::{Phrase, SpeechMark, SpeechTrack, Timeline, VoiceOver},
    recording::Word,
};
use glide::render::Gpu;

fn add_track(tl: &mut Timeline, voice_id: Option<u64>) {
    let words = ["Hello", "um", "there.", "Um", "yes."]
        .iter()
        .enumerate()
        .map(|(i, &text)| {
            let start = 100. + i as f64 * 500.;
            Word {
                text: text.into(),
                start,
                end: start + 240.,
            }
        })
        .collect();
    let phrases = [(1, 500., "um"), (3, 1500., "Um")]
        .into_iter()
        .map(|(i, start, text)| Phrase {
            range: i..i + 1,
            mark: SpeechMark {
                voice_id,
                start,
                end: start + 440.,
                words: text.into(),
            },
        })
        .collect();
    tl.speech_tracks.push(
        SpeechTrack {
            voice_id,
            file: "voice.wav".into(),
            words,
            phrases,
        }
        .into(),
    );
}

#[test]
fn edit_by_word_index_and_persist_restored_phrases() {
    let dir = tempfile::tempdir().unwrap();
    let pkg = Package::new(dir.path().join("Transcript.glide"));
    glide::synth::write_package(&pkg.root, 3., 640, 400).unwrap();
    let mut p = pkg.load_project().unwrap();
    add_track(&mut p.timeline, None);
    pkg.save_project(&p).unwrap();
    let mut ed = Editor::open(&pkg.root, Gpu::headless().unwrap()).unwrap();
    assert_eq!(ed.tab, Tab::Transcript);
    let text = |ed: &Editor| {
        let tl = &ed.project.timeline;
        clean_text(&visible(tl, &tl.speech_tracks[0], &ed.preview.scene.map))
    };
    speech::perform(&mut ed, Action::Start);
    assert_eq!(text(&ed), "Hello there. yes.");
    assert_eq!(ed.duration(), 2120.);
    speech::perform(&mut ed, Action::Restore(1));
    assert_eq!(text(&ed), "Hello there. Um yes.");
    ed.undo();
    assert_eq!(text(&ed), "Hello there. yes.");
    ed.redo();
    ed.save();
    let mut tl = pkg.load_project().unwrap().timeline;
    assert!(transcript::remove(&mut tl, 3000., 0, 1));
    assert!(!transcript::remove(&mut tl, 3000., 0, 1));
    review::restore_all(&mut tl, 3000.).unwrap();
    assert_eq!(tl.slices, p.timeline.slices);
    assert_eq!(tl.speech_tracks, p.timeline.speech_tracks);
    speech::perform(&mut ed, Action::Remove(0, 1));
    assert_eq!(text(&ed), "Hello there. yes.");
    ed.undo();
    assert_eq!(text(&ed), "Hello there. Um yes.");
}

#[test]
fn playback_positions_follow_voice_offsets_speeds_and_manual_trims() {
    let mut tl = Timeline::default();
    tl.slices.push(glide::project::model::Slice {
        start: 400.,
        end: 3000.,
        speed: 2.,
        ..Default::default()
    });
    add_track(&mut tl, None);
    let map = TimeMap::new(&tl.slices, 3000.);
    let words = visible(&tl, &tl.speech_tracks[0], &map);
    assert_eq!(clean_text(&words), "um there. Um yes.");
    assert_eq!(words[0].start, 100.);
    tl.voiceovers.push(VoiceOver {
        id: 42,
        start: 800.,
        file: "voice.wav".into(),
        duration: 3000.,
        ..Default::default()
    });
    add_track(&mut tl, Some(42));
    assert!(transcript::remove(&mut tl, 3000., 1, 0));
    let words = visible(&tl, &tl.speech_tracks[1], &map);
    assert_eq!(clean_text(&words), "Hello there.");
    assert_eq!(words[0].start, 300.);
    assert_eq!(words[1].removed, Some(0));
    assert_eq!(words[1].start, 700.);
    assert_eq!(words[2].start, 860.);
    assert_eq!(map.links, TimeMap::new(&tl.slices, 3000.).links);
    tl.voiceovers.clear();
    review::reconcile(&mut tl, 3000.);
    assert_eq!(tl.speech_tracks.len(), 1);
    assert!(tl.speech.is_empty());
}

#[test]
fn click_words_and_copy_clean_text_in_the_inspector() {
    use egui::{Event, PointerButton, Pos2, Shape};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Click.glide");
    glide::synth::write_package(&path, 3., 640, 400).unwrap();
    let mut ed = Editor::open(&path, Gpu::headless().unwrap()).unwrap();
    ed.tab = Tab::Transcript;
    add_track(&mut ed.project.timeline, None);
    speech::perform(&mut ed, Action::Start);
    let ctx = egui::Context::default();
    glide::app::theme::install_fonts(&ctx);
    let frame = |ed: &mut Editor, events| {
        let mut out = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(295., 700.),
                )),
                events,
                ..Default::default()
            },
            |ui| glide::app::inspector::ui(ui, ed),
        );
        out.textures_delta.clear();
        out
    };
    let find = |out: &egui::FullOutput, text: &str| {
        out.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text() == text => {
                Some(t.pos + t.galley.mesh_bounds.center().to_vec2())
            }
            _ => None,
        })
    };
    let click = |ed: &mut Editor, text: &str| {
        let out = frame(ed, vec![]);
        let pos = find(&out, text).unwrap_or_else(|| panic!("Missing {text}"));
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        frame(ed, vec![Event::PointerMoved(pos), button(true)]);
        frame(ed, vec![button(false)])
    };
    frame(&mut ed, vec![]);
    click(&mut ed, "um");
    assert_eq!(ed.project.timeline.speech.len(), 1);
    click(&mut ed, "um");
    assert_eq!(ed.project.timeline.speech.len(), 2);
    click(&mut ed, "there.");
    assert_eq!(ed.playhead, 660.);
    let review = frame(&mut ed, vec![]);
    let switch = find(&review, "Review cuts").unwrap();
    let copy = find(&review, "Copy final text").unwrap();
    assert!(switch.y < find(&review, "Hello").unwrap().y && copy.y > 600.);
    click(&mut ed, "Final text");
    let out = frame(&mut ed, vec![]);
    assert!(find(&out, "um").is_none());
    assert_eq!(find(&out, "Copy final text").unwrap(), copy);
    let out = click(&mut ed, "Copy final text");
    assert!(
        out.platform_output
            .commands
            .iter()
            .any(|cmd| matches!(cmd,egui::OutputCommand::CopyText(s) if s=="Hello there. yes."))
    );
}
