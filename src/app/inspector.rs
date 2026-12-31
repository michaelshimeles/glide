//! Inspector: style sections, and properties of the selected timeline item.

use egui::{Color32, CornerRadius, Sense, Stroke, Ui, vec2};

use super::editor::{Deferred, Editor, Selection, Tab};
use super::panel;
use super::theme::{self, pal};
use super::widgets::{self, caption, divided_section, percent, row, section, slider, toggle_row};
use crate::engine::geom::v2;
use crate::engine::spring::SpringConfig;
use crate::project::model::*;

pub fn ui(ui: &mut Ui, ed: &mut Editor) {
    widgets::panel_spacing(ui);
    widgets::inspector_scroll_style(ui);
    if ed.selection == Selection::None && ed.tab == Tab::Transcript {
        let mut draft = ed.project.clone();
        egui::ScrollArea::vertical()
            .id_salt("caption-options")
            .max_height(260.0)
            .auto_shrink([false, true])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| { widgets::inspector_content(ui); captions(ui, ed, &mut draft); });
        ed.commit(draft);
        widgets::gap(ui, theme::GROUP_GAP);
        super::transcript::panel(ui, ed);
        return;
    }
    let panel = (ed.selection == Selection::None).then_some(ed.tab);
    egui::ScrollArea::vertical()
        .id_salt(("inspector", panel, std::mem::discriminant(&ed.selection)))
        .auto_shrink(false)
        // Long panels fade at their edges instead of showing a scrollbar handle.
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
        widgets::inspector_content(ui);
        let mut draft = ed.project.clone();
        if !matches!(ed.selection, Selection::Slice(_) | Selection::Mask(_)) {
            panel::begin(ui);
        }
        match ed.selection {
            Selection::Zoom(id) => zoom_panel(ui, ed, &mut draft, id),
            Selection::Slice(id) => slice_panel(ui, &mut draft, id),
            Selection::Layout(id) => layout_panel(ui, &mut draft, id),
            Selection::VoiceOver(id) => voice_panel(ui, &mut draft, id),
            Selection::Mask(id) => mask_panel(ui, &mut draft, id),
            Selection::None => {
                match ed.tab {
                    Tab::Background => background(ui, ed, &mut draft),
                    Tab::Cursor => cursor(ui, ed, &mut draft),
                    Tab::Camera => camera(ui, &mut draft, ed.rec.meta.camera.is_some()),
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
    let timeline = &ed.project.timeline;
    let at = |src| ed.preview.scene.map.to_playback_nearest(src);
    let segment = match ed.selection {
        Selection::Zoom(id) => timeline.zooms.iter().find(|z|z.id==id).map(|z|(at(z.start),at(z.end),"Delete zoom")),
        Selection::Layout(id) => timeline.layouts.iter().find(|l|l.id==id).map(|l|(at(l.start),at(l.end),"Delete camera layout")),
        Selection::VoiceOver(id) => timeline.voiceovers.iter().find(|v|v.id==id).map(|v|(at(v.start),at(v.start)+v.playback_ms(),"Delete voice-over")),
        _ => None,
    };
    if let Some((start,end,name))=segment {
        panel::section(ui,"Segment");
        ui.add_space(8.);
        if panel::timing(ui,start,end,name).clicked() { ed.delete_selection(); }
        return;
    }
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
        Selection::VoiceOver(_) => "Delete voice-over",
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
        Selection::VoiceOver(_) => "Delete voice-over",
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
            }).or_else(|| out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text().contains(" – ") => Some(egui::pos2(panel::WIDTH - 11., t.pos.y + t.galley.size().y / 2.)),
                _ => None,
            })).expect("delete action");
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

    fn render_crop(ctx: &Context, crop: &mut crate::engine::geom::Rect, events: Vec<Event>) -> egui::FullOutput {
        crate::app::test_frame(ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 210.0))),
            events,
            ..Default::default()
        }, |ui| {
            crop_box_model(ui, v2(960.0, 600.0), crop);
        })
    }

    #[test]
    fn crop_box_model_shows_dimensions_and_edits_edges() {
        let ctx = Context::default();
        theme::apply(&ctx);
        for (mut crop, dimensions) in [
            (crate::engine::geom::Rect::new(0.08, 0.12, 0.76, 0.68), "730 × 408"),
            (crate::engine::geom::Rect::new(0.45, 0.45, 0.1, 0.1), "96 × 60"),
        ] {
            let output = render_crop(&ctx, &mut crop, vec![]);
            for label in [dimensions] {
                assert!(output.shapes.iter().any(|shape| matches!(
                    &shape.shape,
                    egui::Shape::Text(text) if text.galley.text() == label
                )), "missing {label}");
            }
        }

        let mut crop = crate::engine::geom::Rect::UNIT;
        let output = render_crop(&ctx, &mut crop, vec![]);
        let pos = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "0%" => Some(text.pos + text.galley.size() / 2.0),
            _ => None,
        }).min_by(|a, b| a.y.total_cmp(&b.y)).expect("top crop value");
        let button = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        render_crop(&ctx, &mut crop, vec![Event::PointerMoved(pos), button(true)]);
        let dragged = pos + vec2(24.0, 0.0);
        render_crop(&ctx, &mut crop, vec![Event::PointerMoved(dragged)]);
        render_crop(&ctx, &mut crop, vec![Event::PointerButton {
            pos: dragged,
            pressed: false,
            button: PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        }]);
        assert!(crop.y > 0.0, "top editor did not change the crop: {crop:?}");
        assert!(crop.h < 1.0);
        assert_eq!(crop.x, 0.0);
        assert_eq!(crop.w, 1.0);
    }

    #[test]
    fn crop_box_nests_corner_radii_on_a_single_cropped_edge() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut crop = crate::engine::geom::Rect::new(0.22, 0.0, 0.78, 1.0);
        let output = render_crop(&ctx, &mut crop, vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect)
                if rect.corner_radius == CornerRadius::same(4)
                    && (rect.rect.size() - vec2(272.0, 168.0)).length() < 0.1
        )), "missing rounded crop surface");
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect)
                if rect.corner_radius.nw == 6 && rect.corner_radius.ne == 4
                    && rect.corner_radius.sw == 6 && rect.corner_radius.se == 4
        )), "inner corners do not follow the cropped and uncropped edges");
    }

    #[test]
    fn crop_box_model_preserves_the_inspector_spacing_rhythm() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut crop = crate::engine::geom::Rect::UNIT;
        let mut end = 0.0;
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 240.0))),
            ..Default::default()
        }, |ui| {
            ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
            crop_box_header(ui, v2(960.0, 600.0));
            crop_box_model(ui, v2(960.0, 600.0), &mut crop);
            end = ui.cursor().top();
        });
        // 30 pt heading row + 8 pt above the card + 176 pt card + 8 pt below.
        assert!((end - 222.0).abs() < 0.01, "component ended at {end}");
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Text(text) if text.galley.text() == "Source · 960 × 600"
        )));
    }

    #[test]
    fn inspector_content_keeps_the_panel_gutter_and_fades_instead_of_a_scrollbar() {
        let dir = std::env::temp_dir().join(format!("glide-scroll-gutter-{}", std::process::id()));
        let path = dir.join("Scroll.glide");
        crate::synth::write_package(&path, 2.0, 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        ed.tab = Tab::Background;
        let ctx = Context::default();
        theme::apply(&ctx);
        // Match the app: a framed inspector fills the window, so the fold sits at its bottom edge.
        let render = |ed: &mut Editor, frame: u64| crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 420.0))),
            time: Some(frame as f64 * 0.1),
            ..Default::default()
        }, |root| {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(pal(root).inspector).inner_margin(egui::Margin::same(0)))
                .show(root, |panel| ui(panel, ed));
        });
        let mut output = None;
        for frame in 0..8 {
            output = Some(render(&mut ed, frame));
        }
        let output = output.unwrap();
        // The panel keeps a quiet right gutter so content never sits under its edge.
        const CONTENT_RIGHT: f32 = 280.0 - 11.0;
        for shape in &output.shapes {
            if let egui::Shape::Text(text) = &shape.shape {
                let right = text.pos.x + text.galley.rect.max.x;
                assert!(right <= CONTENT_RIGHT + 1.0, "text enters the panel gutter: {} at {right}", text.galley.text());
            }
        }
        // Long panels fade at the fold instead of painting a scrollbar block.
        assert!(!output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.fill.a() > 0 && rect.rect.width() <= 12.0
                && rect.rect.height() > 24.0 && rect.rect.min.x >= CONTENT_RIGHT
        )), "the inspector paints a scrollbar block");
        assert!(fades_at_an_edge(&output), "the inspector paints no scrim at its folded edge");
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A scroll scrim: a 20-point gradient from the panel colour to transparent.
    fn fades_at_an_edge(output: &egui::FullOutput) -> bool {
        output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Mesh(mesh) if mesh.vertices.len() == 4
                && mesh.vertices.iter().any(|v| v.color.a() > 0)
                && mesh.vertices.iter().any(|v| v.color.a() == 0)
                && (mesh.calc_bounds().height() - 20.0).abs() < 0.5
        ))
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
        assert_eq!(Tab::ALL.map(|(_, label)| label), [
            "Canvas", "Camera", "Audio", "Teleprompter", "Transcript",
            "Cursor", "Motion", "Keystrokes",
        ]);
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
            let pos = Pos2::new(width / 2., 30. + i as f32 * 38.);
            let click = |pressed| Event::PointerButton {
                pos, button: PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
            };
            render(&mut tab, vec![Event::PointerMoved(pos), click(true)]);
            render(&mut tab, vec![click(false)]);
            assert_eq!(tab, *expected, "{label}");
        }
    }

    #[test]
    fn audio_controls_follow_effective_mute_state_without_clearing_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Audio.glide");
        crate::synth::write_package(&path, 2.0, 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        ed.rec.meta.mic = Some(crate::project::recording::AudioTrack { file: "mic.wav".into(), track: 0 });
        ed.rec.meta.system_audio = Some(crate::project::recording::AudioTrack { file: "system.wav".into(), track: 0 });
        let ctx = Context::default();
        theme::apply(&ctx);
        let render = |ed: &mut Editor, project: &Project| {
            let mut draft = project.clone();
            let output = crate::app::test_frame(&ctx, RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 1000.0))),
                ..Default::default()
            }, |panel| audio(panel, ed, &mut draft));
            (output, draft)
        };
        let has = |output: &egui::FullOutput, label: &str| output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == label)
        });
        let mut project = ed.project.clone();
        project.style.audio.mute_mic = true;
        project.style.audio.mute_system = true;
        project.style.audio.enhance_mic = true;
        let (output, draft) = render(&mut ed, &project);
        assert!(!has(&output, "Enhance voice"));
        assert!(!has(&output, "Voice modulation"));
        assert!(draft.style.audio.enhance_mic);

        project.style.audio.mute_mic = false;
        let (output, _) = render(&mut ed, &project);
        assert!(has(&output, "Enhance voice"), "an unmuted microphone needs no narration");
        assert!(has(&output, "Voice modulation"));
        project.style.audio.mute_mic = true;

        project.timeline.voiceovers.push(VoiceOver { duration: 1000.0, ..Default::default() });
        project.style.audio.duck_under_voiceover = true;
        project.style.audio.duck_level = 0.15;
        project.style.audio.voice_pitch = 2.0;
        project.style.audio.voice_warmth = 0.4;
        let (output, draft) = render(&mut ed, &project);
        assert!(has(&output, "Enhance voice"));
        assert!(has(&output, "Voice modulation"));
        assert!(!has(&output, "Lower recorded audio"));
        assert!(draft.style.audio.duck_under_voiceover);
        assert_eq!(draft.style.audio.duck_level, 0.15);
        assert_eq!(draft.style.audio.voice_pitch, 2.0);
        assert_eq!(draft.style.audio.voice_warmth, 0.4);

        project.style.audio.mute_mic = false;
        project.style.audio.mute_system = false;
        let (output, _) = render(&mut ed, &project);
        assert!(has(&output, "Lower recorded audio"));
    }

    #[test]
    fn voice_modulation_type_dropdown_selects_presets_and_keeps_custom_pitch() {
        /// A synthetic recording whose Audio inspector is rendered headlessly.
        struct Rig {
            ed: Editor,
            ctx: Context,
            /// A pitch to apply on the next frame, between presets.
            pitch: Option<f64>,
        }

        impl Rig {
            fn frame(&mut self, events: Vec<Event>) -> (egui::FullOutput, f64) {
                let mut draft = self.ed.project.clone();
                if let Some(pitch) = self.pitch.take() {
                    draft.style.audio.voice_pitch = pitch;
                }
                let output = crate::app::test_frame(&self.ctx, RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 1000.0))),
                    events,
                    ..Default::default()
                }, |panel| audio(panel, &mut self.ed, &mut draft));
                // The inspector commits its draft after each frame; so does the rig.
                self.ed.commit(draft.clone());
                (output, draft.style.audio.voice_pitch)
            }

            fn click(&mut self, pos: Pos2) {
                let button = |pressed| Event::PointerButton {
                    pos, pressed, button: PointerButton::Primary, modifiers: egui::Modifiers::NONE,
                };
                self.frame(vec![Event::PointerMoved(pos), button(true)]);
                self.frame(vec![button(false)]);
            }
        }

        let text = |output: &egui::FullOutput, label: &str| output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == label => Some(t.pos + t.galley.size() / 2.0),
            _ => None,
        });
        // The closed dropdown shows one name: the current preset, or Custom between presets.
        let shown = |output: &egui::FullOutput| ["Masculine", "Natural", "Feminine", "Custom"]
            .into_iter().find(|name| text(output, name).is_some());

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Modulation.glide");
        crate::synth::write_package(&path, 2.0, 640, 400).unwrap();
        let mut rig = Rig {
            ed: Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap(),
            ctx: Context::default(),
            pitch: None,
        };
        rig.ed.rec.meta.mic = Some(crate::project::recording::AudioTrack { file: "mic.wav".into(), track: 0 });
        theme::apply(&rig.ctx);

        let (output, _) = rig.frame(vec![]);
        assert!(text(&output, "Type").is_some(), "Voice modulation has no Type row");
        assert_eq!(shown(&output), Some("Natural"), "the closed menu does not show the current preset");

        for (name, expected) in [("Masculine", -3.0), ("Feminine", 3.0), ("Natural", 0.0)] {
            let (output, _) = rig.frame(vec![]);
            let current = shown(&output).expect("current preset");
            rig.click(text(&output, current).unwrap());
            let (menu, _) = rig.frame(vec![]);
            let option = text(&menu, name).unwrap_or_else(|| panic!("{name} missing from the open menu"));
            rig.click(option);
            let (_, value) = rig.frame(vec![]);
            assert_eq!(value, expected, "{name} sets the pitch");
        }

        rig.pitch = Some(1.5);
        let (output, value) = rig.frame(vec![]);
        assert_eq!(value, 1.5, "a pitch between presets keeps its value");
        assert_eq!(shown(&output), Some("Custom"), "a pitch between presets reads as Custom");
        rig.click(text(&output, "Custom").unwrap());
        let (menu, _) = rig.frame(vec![]);
        for name in ["Masculine", "Natural", "Feminine"] {
            assert!(text(&menu, name).is_some(), "{name} missing while the pitch is custom");
        }
    }

    #[test]
    fn cursor_style_cards_show_undistorted_images_and_select_each_skin() {
        let dir = std::env::temp_dir().join(format!("glide-cursor-cards-{}", std::process::id()));
        let path = dir.join("Cursor.glide");
        crate::synth::write_package(&path, 1.0, 640, 400).unwrap();
        let ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut skin = CursorSkin::System;
        let render = |skin: &mut CursorSkin, events| crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 140.0))),
            events,
            ..Default::default()
        }, |ui| {
            ui.set_width(280.0);
            cursor_style_picker(ui, &ed, skin);
        });
        let output = render(&mut skin, vec![]);
        let image_id = ed.preview.scene.cursor_image_at(ed.source_at_playhead());
        let previews = [CursorSkin::System, CursorSkin::Touch].into_iter().filter(|skin| {
            let id = cursor_preview_id(&ed, *skin, image_id);
            ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)).is_some()
        }).count();
        assert_eq!(previews, 2, "missing cursor preview textures");
        let original_id = cursor_preview_id(&ed, CursorSkin::System, image_id);
        let original = ctx.data(|d| d.get_temp::<egui::TextureHandle>(original_id)).unwrap();
        let bounds = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == original.id() => Some(mesh.calc_bounds()),
            _ => None,
        }).expect("missing Original cursor preview mesh");
        let [width, height] = original.size();
        let expected = width as f32 / height as f32;
        let actual = bounds.width() / bounds.height();
        assert!((actual - expected).abs() < 0.01, "Original cursor aspect ratio changed from {expected} to {actual}");
        assert!(ctx.data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::new(("chunk-icon", "cursor")))).is_some());
        for (label, expected) in [
            ("Vector", CursorSkin::Vector),
            ("Touch", CursorSkin::Touch),
            ("Original", CursorSkin::System),
        ] {
            let output = render(&mut skin, vec![]);
            let pos = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos + text.galley.rect.center().to_vec2()),
                _ => None,
            }).unwrap_or_else(|| panic!("missing {label} card"));
            let button = |pressed| Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            render(&mut skin, vec![Event::PointerMoved(pos), button(true)]);
            render(&mut skin, vec![button(false)]);
            assert_eq!(skin, expected, "{label} card did not select its skin");
        }
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn click_effect_cards_select_each_effect() {
        let ctx = Context::default();
        theme::apply(&ctx);
        let mut effect = ClickEffect::None;
        let render = |effect: &mut ClickEffect, events| crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 100.0))),
            events,
            ..Default::default()
        }, |ui| {
            ui.set_width(280.0);
            click_effect_picker(ui, effect);
        });
        for (label, expected) in [
            ("Circle", ClickEffect::Circle),
            ("Ripple", ClickEffect::Ripple { strength: 2.0 }),
            ("None", ClickEffect::None),
        ] {
            let output = render(&mut effect, vec![]);
            let pos = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text.pos + text.galley.rect.center().to_vec2()),
                _ => None,
            }).unwrap_or_else(|| panic!("missing {label} card"));
            let button = |pressed| Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            render(&mut effect, vec![Event::PointerMoved(pos), button(true)]);
            render(&mut effect, vec![button(false)]);
            assert_eq!(effect, expected, "{label} card did not select its effect");
        }
    }

    #[test]
    fn transcription_controls_are_quiet_and_keep_the_action() {
        let dir = std::env::temp_dir().join(format!("glide-transcribe-simple-{}", std::process::id()));
        let path = dir.join("Captions.glide");
        crate::synth::write_package(&path, 1.0, 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        let ctx = Context::default();
        theme::apply(&ctx);
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 160.0))),
            ..Default::default()
        }, |ui| transcribe_controls(ui, &mut ed));
        let texts: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        }).collect();
        assert!(!texts.contains(&"Engine") && !texts.contains(&"Model"));
        assert!(texts.iter().any(|text| text.starts_with("On-device · ")));
        assert!(texts.contains(&"Transcribe microphone"));
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn transcript_tab_contains_the_caption_panel() {
        let dir = std::env::temp_dir().join(format!("glide-merged-captions-{}", std::process::id()));
        let path = dir.join("Transcript.glide");
        crate::synth::write_package(&path, 1.0, 640, 400).unwrap();
        let mut ed = Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        ed.tab = Tab::Transcript;
        let ctx = Context::default();
        theme::apply(&ctx);
        let output = crate::app::test_frame(&ctx, RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(280.0, 900.0))),
            ..Default::default()
        }, |panel| ui(panel, &mut ed));
        let texts: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        }).collect();
        for expected in ["Show captions", "Text size", "Transcript"] {
            assert!(texts.contains(&expected), "merged Transcript tab is missing {expected}");
        }
        drop(ed);
        std::fs::remove_dir_all(dir).unwrap();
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

const BACKGROUND_OPTIONS: [(K, &str); 3] = [(K::Grad, "Gradient"), (K::Col, "Solid"), (K::Img, "Image")];

fn background_title(background: &Background) -> &'static str {
    if matches!(background, Background::Wallpaper { .. }) { "Background · Wallpaper" } else { "Background" }
}

fn background(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    let before = d.style.clone();
    let s = &mut d.style;
    let title = background_title(&s.background);
    panel::title(ui, title);
    {
        if s.padding <= 0.0 && s.device == DeviceFrame::None {
            caption(ui, "Choose a background or increase padding to make it visible.");
        }
        let mut k = match s.background {
            Background::Wallpaper { .. } => K::Wall,
            Background::Gradient { .. } => K::Grad,
            Background::Color { .. } => K::Col,
            Background::Image { .. } => K::Img,
        };
        let changed = if k == K::Wall {
            widgets::choice(ui, &mut k, &BACKGROUND_OPTIONS)
        } else {
            panel::dropdown(ui, "Type", &mut k, &BACKGROUND_OPTIONS)
        };
        if changed {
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
                let side = widgets::color_tile_side(ui);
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
                panel::slider(ui, "Angle", angle, 0.0..=360.0, 1., "°");
                let count = stops.len();
                for (i, (c, _)) in stops.iter_mut().enumerate() {
                    let label = if i == 0 { "From" } else if i + 1 == count { "To" } else { "Middle" };
                    let rect = panel::trailing(ui, label, 172.);
                    panel::color_field(ui, rect, &format!("Stop {i}"), c);
                }
            }
            Background::Color { color } => {
                let rect = panel::trailing(ui, "Color", 172.);
                panel::color_field(ui, rect, "Background", color);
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
            panel::slider(ui, "Blur", &mut s.background_blur, 0.0..=60.0, 1., "px");
        }
    }
    panel::section(ui, "Frame");
    use crate::project::model::DeviceFrame as D;
    let mut aspects = Aspect::PRESETS.map(|(name, value)| (value, name)).to_vec();
    if !aspects.iter().any(|(value, _)| *value == s.aspect) {
        aspects.push((s.aspect, "Custom"));
    }
    panel::dropdown(ui, "Aspect ratio", &mut s.aspect, &aspects);
    panel::dropdown(ui, "Device", &mut s.device, &[(D::None, "None"), (D::Laptop, "Laptop"), (D::Phone, "Phone"), (D::Tablet, "Tablet")]);
    panel::section(ui, "Style");
    let [padding, inset] = panel::pair(ui);
    panel::number(ui, padding, "Padding", &mut s.padding, 0.0..=40., 1., "%");
    panel::number(ui, inset, "Inset", &mut s.inset.padding, 0.0..=60., 1., " px");
    let color = if s.device == D::None {
        let [radius, color] = panel::pair(ui);
        panel::number(ui, radius, "Radius", &mut s.corner_radius, 0.0..=60., 1., "px");
        color
    } else {
        panel::trailing(ui, "Inset color", 172.)
    };
    // The renderer multiplies the two alpha channels. Only combine them on edit.
    let mut tint = s.inset.color;
    tint.0[3] = (tint.0[3] as f64 * s.inset.alpha).round() as u8;
    let original = tint;
    panel::color_field(ui, color, "Inset", &mut tint);
    if tint != original {
        s.inset.alpha = f64::from(tint.0[3]) / 255.;
        tint.0[3] = 255;
        s.inset.color = tint;
    }
    panel::divider(ui);
    let mut enabled = s.shadow.intensity > 0.;
    let id = ui.id().with(("canvas-shadow", &ed.package.root));
    if panel::switch(ui, "Shadow", &mut enabled, true).changed() {
        if enabled {
            s.shadow.intensity = ui.data(|d| d.get_temp(id)).unwrap_or(Shadow::default().intensity);
        } else {
            ui.data_mut(|d| d.insert_temp(id, s.shadow.intensity));
            s.shadow.intensity = 0.;
        }
    }
    if enabled { panel::shadow(ui, &mut s.shadow); }
    if s.reveal_background(&before) {
        ed.status = Some(format!("Padding was 0 %, which hides the background, so it's now {} %.", Style::REVEAL_PADDING));
    }
    panel::divider(ui);
    let recording = v2(ed.rec.meta.screen.width as f64, ed.rec.meta.screen.height as f64);
    if panel::reset_heading(ui, "Crop") {
        s.crop = crate::engine::geom::Rect::UNIT;
    }
    crop_box_model(ui, recording, &mut s.crop);
    caption(ui, &format!("Source resolution · {} × {}", recording.x, recording.y));
}

fn panel_action(ui: &mut Ui, label: &str) -> bool {
    ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new(label)).clicked()
}

pub(super) fn crop_box_header(ui: &mut Ui, recording: crate::engine::geom::Vec2) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Crop").font(theme::semibold(theme::BODY)).color(pal(ui).text));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            widgets::caption(ui, &format!("Source · {} × {}", recording.x.round() as u32, recording.y.round() as u32));
        });
    });
    widgets::gap(ui, theme::HEADING_GAP);
}

/// A small, editable box model: the outer rectangle is the source and the
/// quiet center is the portion that remains after cropping.
pub(super) fn crop_box_model(ui: &mut Ui, recording: crate::engine::geom::Vec2, crop: &mut crate::engine::geom::Rect) -> bool {
    let (mut l, mut t, mut r, mut b) = (
        crop.x * 100.0,
        crop.y * 100.0,
        (1.0 - crop.x - crop.w) * 100.0,
        (1.0 - crop.y - crop.h) * 100.0,
    );
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), 176.0), Sense::hover());
    // Nested radii stay concentric: 8 pt outside, 4 pt after this moat.
    let canvas = outer.shrink(4.0);
    // Preserve a readable center even when both opposing edges are at 45%.
    let max_x = ((canvas.width() - 120.0) / 2.0).max(24.0);
    let max_y = ((canvas.height() - 72.0) / 2.0).max(24.0);
    let inset = |value: f64, max: f32| max * (value as f32 / 45.0).clamp(0.0, 1.0);
    let inner = egui::Rect::from_min_max(
        canvas.min + vec2(inset(l, max_x), inset(t, max_y)),
        canvas.max - vec2(inset(r, max_x), inset(b, max_y)),
    );
    let p = pal(ui);
    let painter = ui.painter();
    painter.rect_filled(outer, CornerRadius::same(8), p.field);
    let accent = |alpha| Color32::from_rgba_unmultiplied(p.accent_line.r(), p.accent_line.g(), p.accent_line.b(), alpha);
    let strength = l.max(r).max(t).max(b);
    if strength > 0.001 {
        painter.rect_filled(canvas, CornerRadius::same(4), accent(14 + (strength as f32 * 0.2) as u8));
    }
    // Uncropped edges inherit the outer radius; cropped inner corners use 6 pt.
    let radius = |value: f64| if value > 0.001 { 6 } else { 4 };
    let corners = CornerRadius {
        nw: radius(l).max(radius(t)),
        ne: radius(r).max(radius(t)),
        sw: radius(l).max(radius(b)),
        se: radius(r).max(radius(b)),
    };
    painter.rect_filled(inner, corners, p.inspector);
    if strength > 0.001 {
        painter.rect_stroke(inner, corners, Stroke::new(1.0, accent(96)), egui::StrokeKind::Inside);
    }
    let kept_w = (100.0 - l - r).max(10.0) / 100.0;
    let kept_h = (100.0 - t - b).max(10.0) / 100.0;
    let dimensions = format!("{} × {}", (recording.x * kept_w).round() as u32, (recording.y * kept_h).round() as u32);
    painter.text(
        outer.center(),
        egui::Align2::CENTER_CENTER,
        dimensions,
        theme::semibold(if outer.width() < 255. { 11. } else { theme::BODY }),
        p.text,
    );

    let mut changed = false;
    changed |= crop_value(ui, egui::pos2(outer.left() + 40.0, outer.center().y), "left", &mut l);
    changed |= crop_value(ui, egui::pos2(outer.right() - 40.0, outer.center().y), "right", &mut r);
    changed |= crop_value(ui, egui::pos2(outer.center().x, outer.top() + 23.0), "top", &mut t);
    changed |= crop_value(ui, egui::pos2(outer.center().x, outer.bottom() - 23.0), "bottom", &mut b);
    if changed {
        l /= 100.0;
        r /= 100.0;
        t /= 100.0;
        b /= 100.0;
        *crop = crate::engine::geom::Rect::new(l, t, (1.0 - l - r).max(0.1), (1.0 - t - b).max(0.1));
    }
    changed
}

fn crop_value(ui: &mut Ui, center: egui::Pos2, label: &'static str, value: &mut f64) -> bool {
    let rect = egui::Rect::from_center_size(center, vec2(64.0, theme::CONTROL_H));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt(label));
    panel::number_field(&mut child, rect, ("", label), value, 0.0..=45., 0.5, "%")
}

fn spring_controls(ui: &mut Ui, c: &mut SpringConfig) {
    panel::slider(ui, "Rigidity", &mut c.stiffness, 5.0..=1500., 1., "");
    panel::slider(ui, "Smoothness", &mut c.damping, 5.0..=200., 1., "");
    let mut momentum = c.mass * 100. / 15.;
    if panel::slider(ui, "Momentum", &mut momentum, (0.1 * 100. / 15.)..=100., 0.01, "%") {
        c.mass = (momentum * 15. / 100.).clamp(0.1, 15.);
    }
}

fn percentage(ui: &mut Ui, label: &str, value: &mut f64, min: f64, max: f64) -> bool {
    let mut n = *value * 100.;
    if panel::slider(ui, label, &mut n, min..=max, 1., "%") {
        *value = n / 100.;
        return true;
    }
    false
}

fn cursor_preview_id(ed: &Editor, skin: CursorSkin, image_id: u32) -> egui::Id {
    egui::Id::new(("cursor-style-preview", &ed.package.root, std::mem::discriminant(&skin), image_id))
}

fn cursor_preview_texture(ui: &Ui, ed: &Editor, skin: CursorSkin) -> egui::TextureHandle {
    let image_id = ed.preview.scene.cursor_image_at(ed.source_at_playhead());
    let id = cursor_preview_id(ed, skin, image_id);
    if let Some(texture) = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let recorded = ed.rec.cursors.iter().find(|c| c.id == image_id);
    let image = crate::render::cursor_artwork(skin, recorded, Some(&ed.package.root)).0;
    let pixels = egui::ColorImage::from_rgba_premultiplied(
        [image.width as usize, image.height as usize],
        &image.rgba,
    );
    let texture = ui.ctx().load_texture(format!("cursor-preview-{skin:?}-{image_id}"), pixels, egui::TextureOptions::LINEAR);
    ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

fn cursor_style_picker(ui: &mut Ui, ed: &Editor, selected: &mut CursorSkin) {
    let options = [(CursorSkin::System, "Original"), (CursorSkin::Vector, "Vector"), (CursorSkin::Touch, "Touch")];
    panel::icon_segments(ui, "", selected, &options, |ui, center, skin, _| {
        if skin == CursorSkin::Vector {
            widgets::Icon::Cursor.paint(ui, center, 14., pal(ui).text);
            return;
        }
        let texture = cursor_preview_texture(ui, ed, skin);
        let size = if skin == CursorSkin::Touch { 21. } else { 16. };
        let [width, height] = texture.size();
        let scale = size / width.max(height).max(1) as f32;
        let rect = egui::Rect::from_center_size(center, vec2(width as f32 * scale, height as f32 * scale));
        ui.painter().image(texture.id(), rect, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.,1.)), Color32::WHITE);
    });
}

fn click_effect_preview(ui: &Ui, center: egui::Pos2, kind: u8, _: &str) {
    let p = pal(ui);
    let painter = ui.painter();
    let ink = |alpha| Color32::from_rgba_unmultiplied(p.text.r(), p.text.g(), p.text.b(), alpha);
    match kind {
        0 => widgets::Icon::Ban.paint(ui, center, 14., p.text),
        1 => {
            painter.circle_filled(center, 10.0, ink(12));
            painter.circle_filled(center, 7.0, ink(35));
            painter.circle_filled(center, 4.0, ink(160));
        }
        _ => {
            for (radius, alpha) in [(3.0, 170), (5.5, 100), (8.0, 45)] {
                painter.circle_stroke(center, radius, Stroke::new(1.2, ink(alpha)));
            }
            painter.circle_filled(center, 1.5, ink(170));
        }
    }
}

fn click_effect_picker(ui: &mut Ui, value: &mut ClickEffect) {
    let mut active = match value {
        ClickEffect::None => 0,
        ClickEffect::Circle => 1,
        ClickEffect::Ripple { .. } => 2,
    };
    let old = active;
    panel::icon_segments(ui, "", &mut active, &[(0,"None"), (1,"Circle"), (2,"Ripple")], click_effect_preview);
    if old != active {
        *value = match active {
            0 => ClickEffect::None,
            1 => ClickEffect::Circle,
            _ => ClickEffect::Ripple { strength: 2. },
        };
    }
}

fn cursor(ui: &mut Ui, ed: &Editor, d: &mut Project) {
    let c = &mut d.style.cursor;
    let mut show = !c.hide;
    if panel::switch(ui, "Cursor", &mut show, true).changed() { c.hide = !show; }
    if show { cursor_appearance(ui, ed, c); }
    panel::divider(ui);
    panel::switch(ui, "Click sounds", &mut d.style.audio.click_sounds, true);
    if d.style.audio.click_sounds { percentage(ui, "Volume", &mut d.style.audio.click_volume, 0., 100.); }
    if !show { return; }
    panel::section(ui, "Movement");
    if c.smoothing.is_some() { percentage(ui, "Tilt", &mut c.tilt, 0., 100.); }
    let mut options = vec![(None, "Off"), (Some(SpringConfig::CURSOR_RAPID), "Responsive"),
        (Some(SpringConfig::CURSOR_SMOOTH), "Balanced"), (Some(SpringConfig::CURSOR_MEDIUM), "Gentle")];
    if !options.iter().any(|(v,_)| *v == c.smoothing) { options.push((c.smoothing, "Custom")); }
    panel::dropdown(ui, "Smoothing", &mut c.smoothing, &options);
    if let Some(cfg) = &mut c.smoothing { spring_controls(ui, cfg); }
}

fn cursor_appearance(ui: &mut Ui, ed: &Editor, c: &mut CursorStyle) {
    cursor_style_picker(ui, ed, &mut c.skin);
    if ed.rec.mouse.is_empty() { caption(ui, "This recording has no cursor data."); }
    panel::section(ui, "Visibility");
    panel::size_menu(ui, "Size", &mut c.size, 4.);
    let mut idle = c.hide_idle_ms.is_some();
    if panel::toggle_row(ui, "Hide when idle", &mut idle) { c.hide_idle_ms = idle.then_some(2000.); }
    if let Some(ms) = &mut c.hide_idle_ms {
        panel::slider(ui, "Hide after", ms, 500.0..=10_000., 1., "ms");
    }
    let mut looping = c.loop_ms.is_some();
    if panel::toggle_row(ui, "Loop position at end", &mut looping) { c.loop_ms = looping.then_some(1000.); }
    if let Some(ms) = &mut c.loop_ms {
        panel::slider(ui, "Loop over", ms, 300.0..=5000., 1., "ms");
    }
    let mut freeze = c.freeze_ms > 0.;
    if panel::toggle_row(ui, "Freeze at end", &mut freeze) { c.freeze_ms = if freeze { 1000. } else { 0. }; }
    if c.freeze_ms > 0. { panel::slider(ui, "Freeze for", &mut c.freeze_ms, 200.0..=5000., 1., "ms"); }
    panel::section(ui, "Click effects");
    click_effect_picker(ui, &mut c.click_effect);
    if let ClickEffect::Ripple { strength } = &mut c.click_effect {
        panel::slider(ui, "Strength", strength, 0.5..=5., 0.01, "");
    }
}

pub(super) fn camera(ui: &mut Ui, d: &mut Project, has: bool) {
    panel::begin(ui);
    if !has {
        panel::heading(ui, "Camera");
        caption(ui, "This recording has no camera track. Turn on Camera in Capture before your next recording.");
        return;
    }
    let c = &mut d.style.camera;
    let mut show = !c.hide;
    if panel::switch(ui, "Camera", &mut show, true).changed() { c.hide = !show; }
    if !show { return; }
    panel::camera_look(ui, c);
    panel::camera_shadow(ui, c, d.style.legacy_shadows.then_some(&mut d.style.shadow));
}

fn captions(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    widgets::heading_text(ui, "Captions");
    toggle_row(ui, "Show captions", &mut d.style.captions.show);
    if d.style.captions.show {
        slider(ui, "Text size", &mut d.style.captions.size, 0.5..=2.0, "×");
    }
    let title = if ed.rec.transcript.is_empty() { "Transcription" } else { "Edit captions" };
    divided_section(ui, title, |ui| {
        if ed.rec.transcript.is_empty() {
            if ed.rec.meta.mic.is_some() {
                transcribe_controls(ui, ed);
            } else {
                widgets::description(ui, "Record with the microphone to generate captions.");
            }
        } else {
            widgets::description(ui, &format!("{} words · Click a line to edit", ed.rec.transcript.len()));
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
                    widgets::small_label(ui, &widgets::fmt_time(line.start));
                    let r = widgets::with_role_leading(ui, theme::TypeRole::Body, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut buf)
                            .desired_rows(1)
                            .margin(egui::Margin::symmetric(theme::ROW_GAP as i8, theme::DETAIL_GAP as i8))
                            .min_size(vec2(0., theme::CONTROL_H))
                            .vertical_align(egui::Align::Center)
                            .desired_width(f32::INFINITY)
                            .font(theme::TypeRole::Body.font()))
                    });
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

/// Quiet engine status and the Transcribe button (or progress while running).
fn transcribe_controls(ui: &mut Ui, ed: &mut Editor) {
    use crate::transcribe::Engine;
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
    caption(ui, &format!("On-device · {}", ed.caption_engine.label()));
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

fn voice_panel(ui: &mut Ui, d: &mut Project, id: u64) {
    let Some(vo) = d.timeline.voiceovers.iter_mut().find(|vo| vo.id == id) else { return };
    panel::title(ui, "Voice-over");
    percentage(ui, "Volume", &mut vo.volume, 0., 200.);
}

fn audio(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    let mic = ed.rec.meta.mic.is_some();
    let system = ed.rec.meta.system_audio.is_some();
    let narration = !d.timeline.voiceovers.is_empty();
    let a = &mut d.style.audio;
    let mut mic_on = mic && !a.mute_mic;
    let mut system_on = system && !a.mute_system;
    panel::title(ui, "Audio mix");
    let peaks = *ed.peaks.lock().unwrap_or_else(|e| e.into_inner());
    let silent = |p: Option<f32>| peaks.is_some() && super::editor::TrackPeaks::silent(p);
    if mic {
        let mut on = mic_on;
        if panel::toggle_row(ui, "Microphone", &mut on) {
            a.mute_mic = !on;
            mic_on = on;
        }
        if mic_on && silent(peaks.and_then(|p| p.mic)) { caption(ui, "The microphone track is silent."); }
    }
    if mic_on || narration { panel::toggle_row(ui, "Enhance voice", &mut a.enhance_mic); }
    percentage(ui, "Master volume", &mut a.volume, 0., 200.);
    if system {
        let mut on = system_on;
        if panel::toggle_row(ui, "System audio", &mut on) {
            a.mute_system = !on;
            system_on = on;
        }
        if system_on && silent(peaks.and_then(|p| p.system)) { caption(ui, "The system audio track is silent."); }
    }
    if mic || narration || !d.timeline.speech.is_empty() || ed.speech.busy() || ed.speech.notice.is_some() {
        panel::divider(ui);
        super::speech::panel(ui, ed);
    }
    if mic_on || narration {
        panel::section(ui, "Voice modulation");
        // Pitch between presets keeps its exact value and reads as Custom.
        let mut preset = match a.voice_pitch {
            -3.0 => 0,
            0.0 => 1,
            3.0 => 2,
            _ => -1,
        };
        let types = [(0, "Masculine"), (1, "Natural"), (2, "Feminine")];
        let mut options = types.to_vec();
        if preset == -1 {
            options.push((-1, "Custom"));
        }
        if panel::dropdown(ui, "Type", &mut preset, &options) {
            a.voice_pitch = f64::from(preset - 1) * 3.;
        }
        panel::slider(ui, "Pitch", &mut a.voice_pitch, -3.0..=3., 0.1, " st");
        percentage(ui, "Warmth", &mut a.voice_warmth, 0., 100.);
    }
    panel::section(ui, "Voice-over");
    if narration && (mic_on || system_on) {
        panel::toggle_row(ui, "Lower recorded audio", &mut a.duck_under_voiceover);
        if a.duck_under_voiceover { percentage(ui, "Reduced level", &mut a.duck_level, 0., 100.); }
    }
    let mut remove = None;
    for vo in &mut d.timeline.voiceovers {
        ui.add_space(8.);
        ui.push_id(vo.id, |ui| {
            let at = ed.preview.scene.map.to_playback_nearest(vo.start);
            if panel::timing(ui, at, at + vo.playback_ms(), "Delete voice-over").clicked() {
                remove = Some(vo.id);
            }
            percentage(ui, "Volume", &mut vo.volume, 0., 200.);
        });
    }
    if let Some(id) = remove { d.timeline.voiceovers.retain(|v| v.id != id); }
    if let Some(voice) = &ed.voice {
        if panel::action(ui, &format!("Stop recording · {}", widgets::fmt_time(voice.elapsed() * 1000.))).clicked() {
            ed.deferred = Some(Deferred::StopVoice);
        }
    } else {
        if panel::action(ui, "Record from playhead").on_hover_text("Record narration while the preview plays silently").clicked() {
            ed.deferred = Some(Deferred::StartVoice);
        }
        if crate::capture::camera::builtin_mic_off(None) {
            caption(ui, "Open the lid or choose another microphone in System Settings › Sound.");
        }
    }
    panel::section(ui, "Background music");
    let choose = if let Some(path) = &a.music {
        let file = std::path::Path::new(path).file_name().unwrap_or_default().to_string_lossy();
        ui.add(egui::Label::new(file.as_ref()).truncate()).on_hover_text(path);
        percentage(ui, "Volume", &mut a.music_volume, 0., 100.);
        ui.columns(2, |cols| {
            let replace = panel::action(&mut cols[0], "Replace…").clicked();
            if panel::action(&mut cols[1], "Remove").clicked() { a.music = None; }
            replace
        })
    } else {
        panel::action(ui, "Choose music…").clicked()
    };
    if choose && let Some(f) = rfd::FileDialog::new().add_filter("Audio", &["mp3", "m4a", "wav", "aac", "aiff"]).pick_file() {
        a.music = Some(f.to_string_lossy().into_owned());
    }
}

pub(super) fn shortcuts(ui: &mut Ui, d: &mut Project, keys: usize) {
    let s = &mut d.style.shortcuts;
    panel::begin(ui);
    panel::switch(ui, "Keystrokes", &mut s.show, true);
    if !s.show { return; }
    panel::dropdown(ui, "Show", &mut s.single_keys, &[(false, "Shortcuts only"), (true, "All keys")]);
    panel::key_size(ui, &mut s.size);
    if keys == 0 {
        caption(ui, "No keystrokes were recorded. For your next recording, enable Record keystrokes and allow Input Monitoring in System Settings.");
    }
}

fn motion_blur(ui: &mut Ui, m: &mut MotionBlur) {
    percentage(ui, "Amount", &mut m.amount, 0., 100.);
    percentage(ui, "Cursor", &mut m.cursor, 0., 100.);
    percentage(ui, "Panning", &mut m.screen_move, 0., 100.);
    percentage(ui, "Zoom", &mut m.screen_zoom, 0., 100.);
}

fn animation(ui: &mut Ui, ed: &mut Editor, d: &mut Project) {
    panel::title(ui, "Zoom animation");
    let spring = &mut d.style.screen_spring;
    let mut options = vec![(SpringConfig::SCREEN_FOCUSED, "Focused"), (SpringConfig::SCREEN_SMOOTH, "Smooth")];
    if !options.iter().any(|(cfg,_)| cfg == spring) { options.push((*spring, "Custom")); }
    panel::dropdown(ui, "Type", spring, &options);
    spring_controls(ui, spring);
    panel::section(ui, "Motion blur");
    motion_blur(ui, &mut d.style.motion_blur);
    panel::section(ui, "Automatic zooms");
    panel::slider(ui, "Default level", &mut d.style.default_zoom, 1.2..=4., 0.01, "×");
    if panel::action(ui, "Rebuild zooms from clicks").clicked() {
        let events = crate::engine::events::Events::new(ed.rec.mouse.clone());
        d.timeline.zooms = crate::engine::zoom::auto_zooms(&events.downs, ed.rec.meta.duration_ms, d.style.default_zoom, &mut d.timeline);
    }
    let n = d.timeline.zooms.len();
    caption(ui, &format!("{n} zoom{}", if n == 1 { "" } else { "s" }));
    panel::section(ui, "Typing");
    let runs = crate::engine::typing::ranges(&ed.rec.keys);
    if runs.is_empty() {
        caption(ui, if ed.rec.keys.is_empty() { "No key presses were recorded." } else { "No typing sections found." });
        return;
    }
    let secs: f64 = runs.iter().map(|(s, e)| e - s).sum::<f64>() / 1000.0;
    caption(ui, &format!("{} typing section{} ({secs:.1} s). Speed them up:", runs.len(), if runs.len() == 1 { "" } else { "s" }));
    ui.columns(3, |cols| {
        for (col, speed) in cols.iter_mut().zip([2.0, 3.0, 4.0]) {
            if panel::action(col, &format!("{speed}×")).clicked() {
                let n = crate::engine::typing::speed_up(&mut d.timeline, &runs, speed);
                ed.status = Some(format!("Sped up {n} typing section{} to {speed}×", if n == 1 { "" } else { "s" }));
            }
        }
    });
}

fn zoom_panel(ui: &mut Ui, ed: &Editor, d: &mut Project, id: u64) {
    let Some(z) = d.timeline.zooms.iter_mut().find(|z| z.id == id) else { return };
    let mut enabled = !z.disabled;
    if panel::switch(ui, "Zoom", &mut enabled, true).changed() { z.disabled = !enabled; }
    if !enabled { return; }
    let current = match z.mode {
        ZoomMode::Auto => 0,
        ZoomMode::Manual { .. } => 1,
        ZoomMode::FollowMouse => 2,
    };
    let mut mode = current;
    panel::segments(ui, "", &mut mode, &[(0, "Auto"), (1, "Manual"), (2, "Cursor")]);
    caption(ui, "Click the preview to choose where to zoom.");
    panel::slider(ui, "Level", &mut z.scale, 1.0..=5., 0.01, "×");
    panel::section(ui, "Focus");
    let time = ed.source_at_playhead().max(z.start).min(z.end);
    let mut target = ed.preview.scene.zoom_target(z, time);
    if mode != current {
        z.mode = match mode {
            1 => ZoomMode::Manual { target },
            2 => ZoomMode::FollowMouse,
            _ => ZoomMode::Auto,
        };
    }
    if panel::coordinates(ui, &mut target.x, &mut target.y, false) {
        z.mode = ZoomMode::Manual { target };
    }
    panel::toggle_row(ui, "Instant zoom", &mut z.instant);
    if !matches!(z.mode, ZoomMode::Manual { .. }) {
        percentage(ui, "Edge snapping", &mut z.snap_edges, 0., 50.);
    }
}

fn selection_timing(ui: &mut Ui, timing: &str) {
    widgets::panel_divider(ui);
    widgets::small_label(ui, timing);
}

fn slice_panel(ui: &mut Ui, d: &mut Project, id: u64) {
    let Some(s) = d.timeline.slices.iter_mut().find(|s| s.id == id) else { return };
    section(ui, "Clip", |ui| {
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
    selection_timing(ui, &format!("Source {} – {}", widgets::fmt_time(s.start), widgets::fmt_time(s.end)));
}

fn layout_panel(ui: &mut Ui, d: &mut Project, id: u64) {
    let Some(l) = d.timeline.layouts.iter_mut().find(|l| l.id == id) else { return };
    panel::title(ui, "Camera layout");
    panel::segments(ui, "", &mut l.kind, &[(LayoutKind::Both, "Both"), (LayoutKind::ScreenOnly, "Screen"), (LayoutKind::CameraOnly, "Camera")]);
    if l.kind == LayoutKind::Both {
        let mut size = l.camera_size.unwrap_or(d.style.camera.size);
        if percentage(ui, "Camera size", &mut size, 10., 80.) { l.camera_size = Some(size); }
    }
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
        divided_section(ui, "Position and size", |ui| {
            widgets::description(ui, "Drag to draw a mask. Drag inside it to move it.");
            widgets::position_and_size_editor(
                ui,
                "Position",
                &mut m.rect.x,
                &mut m.rect.y,
                &mut m.rect.w,
                &mut m.rect.h,
                0.01,
            );
        });
        selection_timing(ui, &format!("{} – {}", widgets::fmt_time(m.start), widgets::fmt_time(m.end)));
    });
}
