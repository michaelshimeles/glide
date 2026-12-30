//! Camera bubble placement and layout switching.

use super::geom::{Rect, Vec2, v2};
use crate::project::model::{CameraAspect, CameraShape, CameraStyle, LayoutKind, LayoutRange};

/// Safe margin around the bubble, as a fraction of the output's short side.
pub const SAFE_MARGIN: f64 = 0.05;

/// Layout in effect at source time `t`.
pub fn layout_at(layouts: &[LayoutRange], t: f64) -> Option<&LayoutRange> {
    layouts.iter().filter(|l| t >= l.start && t <= l.end).max_by(|a, b| a.start.total_cmp(&b.start))
}

pub fn kind_at(layouts: &[LayoutRange], t: f64) -> LayoutKind {
    layout_at(layouts, t).map_or(LayoutKind::Both, |l| l.kind)
}

fn dimension_multiplier(value: f64) -> f64 {
    if value.is_finite() { value.clamp(0.02, 4.0) } else { 1.0 }
}

/// Aspect ratio (w/h) before the rounded rectangle's dimension multipliers.
/// Keeping this separate preserves the saved aspect choice for every shape.
pub fn base_aspect(style: &CameraStyle, video: Vec2) -> f64 {
    if style.shape.is_square() {
        return 1.0;
    }
    match style.aspect {
        CameraAspect::Square => 1.0,
        CameraAspect::Vertical => 9.0 / 16.0,
        CameraAspect::Horizontal => 16.0 / 9.0,
        CameraAspect::Original => {
            if video.y > 0.0 {
                video.x / video.y
            } else {
                16.0 / 9.0
            }
        }
    }
}

/// Target aspect ratio (w/h) of the bubble. Width and height affect only the
/// rounded rectangle; all other shapes retain their original aspect data.
pub fn aspect(style: &CameraStyle, video: Vec2) -> f64 {
    let base = base_aspect(style, video);
    if style.legacy_dimensions {
        let scale = legacy_scale(style);
        base * scale.x / scale.y
    } else if style.shape == CameraShape::Rounded {
        base * dimension_multiplier(style.width) / dimension_multiplier(style.height)
    } else {
        base
    }
}

fn legacy_scale(style: &CameraStyle) -> Vec2 {
    if style.shape.is_square() {
        v2(1.0, 1.0)
    } else {
        v2(
            dimension_multiplier(style.width).clamp(0.1, 2.0),
            dimension_multiplier(style.height).clamp(0.1, 2.0),
        )
    }
}

fn safe_frame(output: Vec2) -> Rect {
    let m = output.min_elem() * SAFE_MARGIN;
    Rect::new(m, m, output.x - 2.0 * m, output.y - 2.0 * m)
}

/// Bubble rect in design pixels for a given size fraction and position.
pub fn bubble_rect(output: Vec2, aspect: f64, size: f64, position: Vec2) -> Rect {
    let frame = safe_frame(output);
    let fit = frame.size().shrink_to_aspect(aspect) * size.clamp(0.02, 1.0);
    let room = frame.size() - fit;
    let p = position.clamp(0.0, 1.0);
    Rect::new(frame.x + p.x * room.x, frame.y + p.y * room.y, fit.x, fit.y)
}

/// Bubble rect with the style's independent rounded-rectangle dimensions.
/// The position remains relative to the safe frame after either dimension
/// changes, and oversized bubbles are kept inside that frame.
pub fn bubble_rect_for_style(output: Vec2, style: &CameraStyle, video: Vec2, size: f64, position: Vec2) -> Rect {
    if style.legacy_dimensions {
        let frame = safe_frame(output);
        let fit = frame.size().shrink_to_aspect(base_aspect(style, video)).mul(legacy_scale(style)) * size.clamp(0.02, 1.0);
        let fit = fit * (frame.w / fit.x).min(frame.h / fit.y).min(1.0);
        let room = frame.size() - fit;
        let p = position.clamp(0.0, 1.0);
        return Rect::new(frame.x + p.x * room.x, frame.y + p.y * room.y, fit.x, fit.y);
    }
    let base = bubble_rect(output, base_aspect(style, video), size, position);
    let width = dimension_multiplier(style.width);
    let height = dimension_multiplier(style.height);
    if style.shape != CameraShape::Rounded || (width == 1.0 && height == 1.0) {
        return base;
    }
    let frame = safe_frame(output);
    let fit = v2((base.w * width).min(frame.w), (base.h * height).min(frame.h));
    let room = frame.size() - fit;
    let p = position.clamp(0.0, 1.0);
    Rect::new(frame.x + p.x * room.x, frame.y + p.y * room.y, fit.x, fit.y)
}

/// Bubble rect at a moment, given whether the screen is zoomed.
pub fn bubble_at(style: &CameraStyle, layouts: &[LayoutRange], output: Vec2, video: Vec2, t: f64, zoomed: bool) -> Rect {
    let l = layout_at(layouts, t).filter(|l| l.kind == LayoutKind::Both);
    let size = l.and_then(|l| l.camera_size).unwrap_or(style.size);
    let size = if zoomed { size * style.zoom_scale } else { size };
    let position = l.and_then(|l| l.camera_position).unwrap_or(style.position);
    bubble_rect_for_style(output, style, video, size, position)
}

/// Named corner positions for the inspector.
pub const CORNERS: [(&str, Vec2); 4] =
    [("Top left", v2(0.0, 0.0)), ("Top right", v2(1.0, 0.0)), ("Bottom left", v2(0.0, 1.0)), ("Bottom right", v2(1.0, 1.0))];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_right_bubble_respects_margin() {
        let out = v2(1920.0, 1080.0);
        let r = bubble_rect(out, 1.0, 0.35, v2(1.0, 1.0));
        let m = 1080.0 * SAFE_MARGIN;
        assert!((r.max().x - (1920.0 - m)).abs() < 1e-9);
        assert!((r.max().y - (1080.0 - m)).abs() < 1e-9);
        assert!((r.w - (1080.0 - 2.0 * m) * 0.35).abs() < 1e-9);
    }

    #[test]
    fn rounded_width_and_height_are_independent() {
        let out = v2(1920.0, 1080.0);
        let video = v2(1920.0, 1080.0);
        let plain = CameraStyle { position: v2(0.0, 0.0), ..Default::default() };
        let base = bubble_at(&plain, &[], out, video, 0.0, false);
        let legacy = bubble_rect(out, base_aspect(&plain, video), plain.size, plain.position);
        assert_eq!(base, legacy);

        let scaled = CameraStyle { width: 1.5, height: 0.75, ..plain };
        let r = bubble_at(&scaled, &[], out, video, 0.0, false);
        assert!((r.w - base.w * 1.5).abs() < 1e-9);
        assert!((r.h - base.h * 0.75).abs() < 1e-9);
        assert!((aspect(&scaled, video) - r.size().aspect()).abs() < 1e-9);
    }

    #[test]
    fn dimension_multipliers_leave_other_shapes_unchanged() {
        let out = v2(1920.0, 1080.0);
        let video = v2(1280.0, 720.0);
        for shape in [CameraShape::Circle, CameraShape::Square, CameraShape::Pill, CameraShape::Squircle] {
            let plain = CameraStyle { shape, ..Default::default() };
            let scaled = CameraStyle { width: 2.0, height: 0.5, ..plain };
            assert_eq!(bubble_at(&scaled, &[], out, video, 0.0, false), bubble_at(&plain, &[], out, video, 0.0, false));
            assert_eq!(aspect(&scaled, video), aspect(&plain, video));
        }
    }

    #[test]
    fn layouts_pick_latest() {
        let ls = [
            LayoutRange { start: 0.0, end: 5000.0, kind: LayoutKind::ScreenOnly, ..Default::default() },
            LayoutRange { start: 2000.0, end: 3000.0, kind: LayoutKind::CameraOnly, ..Default::default() },
        ];
        assert_eq!(kind_at(&ls, 1000.0), LayoutKind::ScreenOnly);
        assert_eq!(kind_at(&ls, 2500.0), LayoutKind::CameraOnly);
        assert_eq!(kind_at(&ls, 6000.0), LayoutKind::Both);
    }
}
