use super::*;
use egui::{Context, Event, FullOutput, PointerButton, Pos2, Shape};

fn render(ctx: &Context, dialog: &mut Option<Dialog>, events: Vec<Event>) -> FullOutput {
    crate::app::test_frame(ctx,
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(800.0, 700.0))),
            events,
            ..Default::default()
        },
        |ui| {
            show(ui, dialog, true);
        },
    )
}

fn text_pos(output: &FullOutput, label: &str) -> Pos2 {
    output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            Shape::Text(text) if text.galley.text() == label => {
                Some(text.pos + text.galley.mesh_bounds.center().to_vec2())
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing text {label:?}"))
}

fn click(ctx: &Context, dialog: &mut Option<Dialog>, label: &str) -> FullOutput {
    // Allow the modal to recenter after changing modes.
    render(ctx, dialog, vec![]);
    let pos = text_pos(&render(ctx, dialog, vec![]), label);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    render(ctx, dialog, vec![Event::PointerMoved(pos), button(true)]);
    render(ctx, dialog, vec![button(false)])
}

fn contains_text(output: &FullOutput, needle: &str) -> bool {
    output.shapes.iter().any(
        |shape| matches!(&shape.shape, Shape::Text(text) if text.galley.text().contains(needle)),
    )
}

fn context() -> Context {
    let ctx = Context::default();
    theme::install_fonts(&ctx);
    ctx
}

#[test]
fn password_is_masked_and_escape_discards_input() {
    let ctx = context();
    let mut dialog = Some(Dialog::preview("empty").unwrap());
    render(&ctx, &mut dialog, vec![]);
    render(&ctx, &mut dialog, vec![]);
    let dummy = "example-test-value";
    render(&ctx, &mut dialog, vec![Event::Paste(dummy.into())]);
    assert_eq!(dialog.as_ref().unwrap().input.as_str(), dummy);
    let output = render(&ctx, &mut dialog, vec![]);
    assert!(!contains_text(&output, dummy));
    assert!(contains_text(&output, "Cancel"));
    render(
        &ctx,
        &mut dialog,
        vec![Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );
    assert!(dialog.is_none());
}

#[test]
fn revealing_a_key_is_opt_in() {
    let ctx = context();
    let mut dialog = Some(Dialog::preview("empty").unwrap());
    render(&ctx, &mut dialog, vec![]);
    render(&ctx, &mut dialog, vec![]);
    let dummy = "example-test-value";
    render(&ctx, &mut dialog, vec![Event::Paste(dummy.into())]);
    click(&ctx, &mut dialog, "Show");
    assert!(dialog.as_ref().unwrap().reveal);
    assert!(contains_text(&render(&ctx, &mut dialog, vec![]), dummy));
    click(&ctx, &mut dialog, "Hide");
    assert!(!dialog.as_ref().unwrap().reveal);
    assert!(!contains_text(&render(&ctx, &mut dialog, vec![]), dummy));
    click(&ctx, &mut dialog, "Cancel");
    assert!(dialog.is_none());
}

#[test]
fn cancel_replacement_discards_input_and_keeps_saved_status() {
    let ctx = context();
    let mut dialog = Some(Dialog::preview("saved").unwrap());
    click(&ctx, &mut dialog, "Replace…");
    render(&ctx, &mut dialog, vec![]);
    render(&ctx, &mut dialog, vec![Event::Paste("disposable".into())]);
    click(&ctx, &mut dialog, "Show");
    assert!(dialog.as_ref().unwrap().reveal);
    click(&ctx, &mut dialog, "Cancel");
    let state = dialog.as_ref().unwrap();
    assert!(state.saved && state.input.is_empty() && !state.reveal && state.mode == Mode::View);
}

#[test]
fn every_preview_state_renders_without_panicking() {
    for state in ["empty", "saved", "success", "override", "remove", "error"] {
        let ctx = context();
        let mut dialog = Some(Dialog::preview(state).unwrap());
        for _ in 0..2 {
            assert!(
                !render(&ctx, &mut dialog, vec![]).shapes.is_empty(),
                "{state}"
            );
        }
    }
}

#[test]
#[ignore = "uses a disposable macOS Keychain item"]
fn save_replace_back_and_remove_through_the_dialog() {
    struct Cleanup(Store<'static>);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = self.0.remove();
        }
    }

    let service = Box::leak(format!("{}.ui-test.{}", STORE.0, std::process::id()).into_boxed_str());
    let store = Store(service);
    let _cleanup = Cleanup(store);
    store.remove().unwrap();
    let ctx = context();
    let mut dialog = Some(Dialog::preview("empty").unwrap());
    dialog.as_mut().unwrap().store = store;
    render(&ctx, &mut dialog, vec![]);
    render(&ctx, &mut dialog, vec![]);

    let first = "first-disposable-test-key";
    render(&ctx, &mut dialog, vec![Event::Paste(first.into())]);
    click(&ctx, &mut dialog, "Save key");
    assert_eq!(
        security_framework::passwords::get_generic_password(service, "Mistral API key").unwrap(),
        first.as_bytes()
    );
    assert!(dialog.as_ref().unwrap().saved);
    assert!(dialog.as_ref().unwrap().input.is_empty());

    click(&ctx, &mut dialog, "Replace…");
    render(&ctx, &mut dialog, vec![]);
    let second = "second-disposable-test-key";
    render(&ctx, &mut dialog, vec![Event::Paste(second.into())]);
    assert_eq!(dialog.as_ref().unwrap().input.as_str(), second);
    click(&ctx, &mut dialog, "Replace key");
    assert_eq!(
        security_framework::passwords::get_generic_password(service, "Mistral API key").unwrap(),
        second.as_bytes()
    );

    click(&ctx, &mut dialog, "Remove…");
    assert!(dialog.as_ref().unwrap().mode == Mode::Remove);
    click(&ctx, &mut dialog, "Cancel");
    assert!(dialog.as_ref().unwrap().mode == Mode::View);
    assert!(dialog.as_ref().unwrap().saved);
    click(&ctx, &mut dialog, "Remove…");
    click(&ctx, &mut dialog, "Remove key");
    assert!(!dialog.as_ref().unwrap().saved);
    assert!(
        security_framework::passwords::get_generic_password(service, "Mistral API key").is_err()
    );
}
