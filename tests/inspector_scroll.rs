use egui::{Event, MouseWheelUnit, Pos2, RawInput, Rect, TouchPhase, Vec2};
use glide::app::editor::{Editor, Tab};
use glide::app::{inspector, theme};
use glide::render::Gpu;

/// A point inside the inspector's content, away from its controls.
const POINTER: Pos2 = Pos2::new(150.0, 120.0);
/// Right edge of the scroll viewport the test panel paints in.
const OUT_RIGHT: f32 = 300.0;

fn scrolled_inspector(events: Vec<Vec<Event>>) -> egui::FullOutput {
    let dir = std::env::temp_dir().join(format!("glide-inspector-scroll-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("Scroll.glide");
    glide::synth::write_package(&path, 2.0, 640, 400).unwrap();
    let mut ed = Editor::open(&path, Gpu::headless().unwrap()).unwrap();
    ed.tab = Tab::Background;
    let ctx = egui::Context::default();
    theme::apply(&ctx);
    let mut time = 0.0;
    let mut output = None;
    // Idle frames let any scroll indicator finish appearing before the last frame,
    // which keeps the pointer over the panel the way a user does while scrolling.
    let mut frames: Vec<Vec<Event>> = vec![vec![], vec![], vec![Event::PointerMoved(POINTER)]];
    frames.extend(events);
    frames.extend(vec![vec![Event::PointerMoved(POINTER)]; 12]);
    for events in frames {
        time += 0.1;
        let mut out = ctx.run_ui(RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320.0, 240.0))),
            time: Some(time),
            events,
            ..Default::default()
        }, |ui| {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::pal(ui).inspector).inner_margin(egui::Margin::same(20)))
                .show(ui, |ui| inspector::ui(ui, &mut ed));
        });
        out.textures_delta.clear();
        output = Some(out);
    }
    drop(ed);
    std::fs::remove_dir_all(dir).unwrap();
    output.unwrap()
}

/// The gradient a scroll scrim paints at the top and bottom of the panel.
fn scrim(out: &egui::FullOutput) -> [Option<(f32, f32, f32)>; 2] {
    let mut result = [None, None];
    for clipped in &out.shapes {
        let egui::Shape::Mesh(mesh) = &clipped.shape else { continue };
        if mesh.vertices.len() != 4 || mesh.vertices.iter().any(|v| v.color.is_opaque()) {
            continue;
        }
        let bounds = mesh.calc_bounds();
        let x = (bounds.left() - 20.0).abs() < 0.5 && (bounds.right() - 300.0).abs() < 0.5;
        if !x || (bounds.height() - 20.0).abs() > 0.5 || (bounds.width() - 280.0).abs() > 0.5 {
            continue;
        }
        let alphas: Vec<u8> = mesh.vertices.iter().map(|v| v.color.a()).collect();
        if (bounds.top() - 20.0).abs() < 0.5 {
            result[0] = Some((bounds.height(), alphas[0] as f32, alphas[3] as f32));
        } else if (bounds.bottom() - 220.0).abs() < 0.5 {
            result[1] = Some((bounds.height(), alphas[0] as f32, alphas[2] as f32));
        }
    }
    result
}

#[test]
fn inspector_scrolls_under_a_scrim_without_a_scrollbar_block() {
    let wheel = |delta: f32| vec![
        Event::MouseWheel { unit: MouseWheelUnit::Point, delta: Vec2::new(0.0, delta), phase: TouchPhase::Move, modifiers: Default::default() },
    ];

    let top = scrolled_inspector(vec![]);
    let label = |out: &egui::FullOutput, text: &str| out.shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text() == text => Some(t.pos.y),
        _ => None,
    });
    let before = label(&top, "Aspect ratio").expect("Aspect ratio row");
    assert_eq!(scrim(&top)[0], None, "the top edge is already visible");
    assert!(scrim(&top)[1].is_some(), "the panel ends below the fold without a bottom scrim");

    let scrolled = scrolled_inspector(vec![wheel(-180.0)]);
    let after = label(&scrolled, "Aspect ratio").expect("Aspect ratio row after scrolling");
    assert!(after < before - 100.0, "wheel scrolling moved the row by {} points", after - before);
    let fades = scrim(&scrolled);
    assert!(fades[0].is_some() && fades[1].is_some(), "scrolled content needs scrims at both edges: {fades:?}");

    let end = scrolled_inspector((0..6).map(|_| wheel(-400.0)).collect());
    assert!(scrim(&end)[1].is_none(), "the bottom edge is fully visible");

    let block = |out: &egui::FullOutput| out.shapes.iter().find_map(|clipped| match &clipped.shape {
        egui::Shape::Rect(rect) if rect.fill.a() > 0
            && rect.rect.width() <= 12.0
            && rect.rect.height() >= 24.0
            && rect.rect.left() >= OUT_RIGHT - 12.0 => Some((rect.rect, rect.fill)),
        _ => None,
    });
    for out in [&top, &scrolled, &end] {
        assert!(block(out).is_none(), "a scrollbar block is painted: {:?}", block(out));
    }
}
