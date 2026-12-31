//! Chunk 16px Thick Interface Icons, embedded as 64×64 alpha masks.
//!
//! The base set comes from SVG Repo (public domain). The Shadow flashlight
//! is a custom icon drawn on the same 16 px grid.

use egui::{Color32, ColorImage, Id, Mesh, Pos2, Rect, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2};

/// One variant per icon file in `assets/icons/chunk/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Ban,
    CursorClick,
    Palette,
    GaugeHigh,
    Activity,
    AlignTextLeft,
    AngleDown,
    AngleLeft,
    AngleRight,
    ArrowDownLeft,
    ArrowDownRight,
    ArrowRotateLeft,
    ArrowRotateRight,
    ArrowsRotateClockwise,
    ArrowULeftUp,
    ArrowURightUp,
    ArrowUpLeft,
    ArrowUpRight,
    Checkmark,
    Circle,
    CirclePause,
    CircleStop,
    ClosedCaptioning,
    Cog,
    Layers,
    Cursor,
    Desktop,
    EyeSlash,
    Flashlight,
    Hand,
    Image,
    Keyboard,
    Moon,
    Pause,
    Play,
    Scissors,
    Screencast,
    SkipBackward,
    SquarePlus,
    Stop,
    Stopwatch,
    Sun,
    Text,
    TriangleExclamation,
    Trash,
    Video,
    VideoCamera,
    VolumeHigh,
    VolumeX,
    Waveform,
    X,
    ZoomIn,
}

impl Icon {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Activity => "activity",
            Self::Ban => "ban",
            Self::CursorClick => "cursor-click",
            Self::Palette => "palette",
            Self::GaugeHigh => "gauge-high",
            Self::AlignTextLeft => "align-text-left",
            Self::AngleDown => "angle-down",
            Self::AngleLeft => "angle-left",
            Self::AngleRight => "angle-right",
            Self::ArrowDownLeft => "arrow-down-left",
            Self::ArrowDownRight => "arrow-down-right",
            Self::ArrowRotateLeft => "arrow-rotate-left",
            Self::ArrowRotateRight => "arrow-rotate-right",
            Self::ArrowsRotateClockwise => "arrows-rotate-clockwise",
            Self::ArrowULeftUp => "arrow-u-left-up",
            Self::ArrowURightUp => "arrow-u-right-up",
            Self::ArrowUpLeft => "arrow-up-left",
            Self::ArrowUpRight => "arrow-up-right",
            Self::Checkmark => "checkmark",
            Self::Circle => "circle",
            Self::CirclePause => "circle-pause",
            Self::CircleStop => "circle-stop",
            Self::ClosedCaptioning => "closed-captioning",
            Self::Cog => "cog",
            Self::Layers => "layers",
            Self::Cursor => "cursor",
            Self::Desktop => "desktop",
            Self::EyeSlash => "eye-slash",
            Self::Flashlight => "flashlight",
            Self::Hand => "hand",
            Self::Image => "image",
            Self::Keyboard => "keyboard",
            Self::Moon => "moon",
            Self::Pause => "pause",
            Self::Play => "play",
            Self::Scissors => "scissors",
            Self::Screencast => "screencast",
            Self::SkipBackward => "skip-backward",
            Self::SquarePlus => "square-plus",
            Self::Stop => "stop",
            Self::Stopwatch => "stopwatch",
            Self::Sun => "sun",
            Self::Text => "text",
            Self::TriangleExclamation => "triangle-exclamation",
            Self::Trash => "trash",
            Self::Video => "video",
            Self::VideoCamera => "video-camera",
            Self::VolumeHigh => "volume-high",
            Self::VolumeX => "volume-x",
            Self::Waveform => "waveform",
            Self::X => "x",
            Self::ZoomIn => "zoom-in",
        }
    }

    /// Embedded PNG mask for this icon (also used by the AppKit panels).
    pub fn png(self) -> &'static [u8] {
        macro_rules! icons {
            ($($variant:ident => $file:literal),* $(,)?) => {
                match self {
                    $(Self::$variant => include_bytes!(concat!("../../assets/icons/chunk/", $file, ".png")),)*
                }
            };
        }
        icons!(
            Activity => "activity",
            Ban => "ban",
            CursorClick => "cursor-click",
            Palette => "palette",
            GaugeHigh => "gauge-high",
            AlignTextLeft => "align-text-left",
            AngleDown => "angle-down",
            AngleLeft => "angle-left",
            AngleRight => "angle-right",
            ArrowDownLeft => "arrow-down-left",
            ArrowDownRight => "arrow-down-right",
            ArrowRotateLeft => "arrow-rotate-left",
            ArrowRotateRight => "arrow-rotate-right",
            ArrowsRotateClockwise => "arrows-rotate-clockwise",
            ArrowULeftUp => "arrow-u-left-up",
            ArrowURightUp => "arrow-u-right-up",
            ArrowUpLeft => "arrow-up-left",
            ArrowUpRight => "arrow-up-right",
            Checkmark => "checkmark",
            Circle => "circle",
            CirclePause => "circle-pause",
            CircleStop => "circle-stop",
            ClosedCaptioning => "closed-captioning",
            Cog => "cog",
            Layers => "layers",
            Cursor => "cursor",
            Desktop => "desktop",
            EyeSlash => "eye-slash",
            Flashlight => "flashlight",
            Hand => "hand",
            Image => "image",
            Keyboard => "keyboard",
            Moon => "moon",
            Pause => "pause",
            Play => "play",
            Scissors => "scissors",
            Screencast => "screencast",
            SkipBackward => "skip-backward",
            SquarePlus => "square-plus",
            Stop => "stop",
            Stopwatch => "stopwatch",
            Sun => "sun",
            Text => "text",
            TriangleExclamation => "triangle-exclamation",
            Trash => "trash",
            Video => "video",
            VideoCamera => "video-camera",
            VolumeHigh => "volume-high",
            VolumeX => "volume-x",
            Waveform => "waveform",
            X => "x",
            ZoomIn => "zoom-in",
        )
    }

    fn texture(self, ctx: &egui::Context) -> TextureHandle {
        cached_texture(ctx, self.slug(), || {
            image::load_from_memory(self.png()).expect("embedded Chunk icon").to_rgba8()
        })
    }

    /// Paint the icon centred in `rect` at `size` points.
    pub fn paint(self, ui: &Ui, center: Pos2, size: f32, tint: Color32) {
        self.paint_rect(ui, Rect::from_center_size(center, Vec2::splat(size)), tint);
    }

    /// Paint the icon stretched to `rect`.
    pub fn paint_rect(self, ui: &Ui, rect: Rect, tint: Color32) {
        let tex = self.texture(ui.ctx());
        ui.painter().image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
    }

    /// Paint the icon rotated clockwise by `angle` radians around `center`.
    pub fn paint_rotated(self, ui: &Ui, center: Pos2, size: f32, tint: Color32, angle: f32) {
        let tex = self.texture(ui.ctx());
        let h = size / 2.0;
        let (s, c) = angle.sin_cos();
        let corner = |x: f32, y: f32| center + vec2(x * c - y * s, x * s + y * c);
        let mut mesh = Mesh::with_texture(tex.id());
        for (pos, uv) in [
            (corner(-h, -h), pos2(0.0, 0.0)),
            (corner(h, -h), pos2(1.0, 0.0)),
            (corner(h, h), pos2(1.0, 1.0)),
            (corner(-h, h), pos2(0.0, 1.0)),
        ] {
            mesh.vertices.push(egui::epaint::Vertex { pos, uv, color: tint });
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        ui.painter().add(mesh);
    }
}

fn cached_texture(ctx: &egui::Context, slug: &str, image: impl FnOnce() -> image::RgbaImage) -> TextureHandle {
    let id = Id::new(("chunk-icon", slug));
    if let Some(tex) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return tex;
    }
    let img = image();
    let data = ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    let tex = ctx.load_texture(format!("chunk-icon/{slug}"), data, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    tex
}

/// The source magnifier has a transparent plus cut into a solid 64px mask.
/// Fill only its vertical stem to derive a matching minus without adding a
/// 48th source icon or introducing a different shape language.
fn zoom_out_image() -> image::RgbaImage {
    let mut img = image::load_from_memory(Icon::ZoomIn.png()).expect("embedded Chunk zoom icon").to_rgba8();
    for y in 16..40 {
        if (24..32).contains(&y) {
            continue; // Preserve the horizontal stroke of the plus.
        }
        for x in 24..32 {
            img.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
        }
    }
    img
}

/// Magnifier with a plus or minus, used only for timeline view scale.
pub fn zoom_icon(ui: &Ui, center: Pos2, size: f32, tint: Color32, increase: bool) {
    let tex = if increase {
        Icon::ZoomIn.texture(ui.ctx())
    } else {
        cached_texture(ui.ctx(), "zoom-out-derived", zoom_out_image)
    };
    let rect = Rect::from_center_size(center, Vec2::splat(size));
    ui.painter().image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_zoom_out_preserves_the_magnifier_and_horizontal_stroke() {
        let plus = image::load_from_memory(Icon::ZoomIn.png()).unwrap().to_rgba8();
        let minus = zoom_out_image();
        assert_eq!(minus.dimensions(), plus.dimensions());
        for (x, y, pixel) in minus.enumerate_pixels() {
            let vertical_stem = (24..32).contains(&x) && (16..40).contains(&y) && !(24..32).contains(&y);
            if vertical_stem {
                assert_eq!(*pixel, image::Rgba([255, 255, 255, 255]), "vertical stem was not filled at {x},{y}");
            } else {
                assert_eq!(*pixel, *plus.get_pixel(x, y), "unexpected change at {x},{y}");
            }
        }
        assert_eq!(minus.get_pixel(24, 16).0[3], 255);
        assert_eq!(minus.get_pixel(16, 24).0[3], 0);
    }

    #[test]
    fn every_icon_decodes_to_a_64_pixel_mask() {
        for icon in [
            Icon::Ban, Icon::CursorClick, Icon::Palette, Icon::GaugeHigh,
            Icon::Activity, Icon::AlignTextLeft, Icon::AngleDown, Icon::AngleLeft, Icon::AngleRight,
            Icon::ArrowDownLeft, Icon::ArrowDownRight, Icon::ArrowRotateLeft, Icon::ArrowRotateRight,
            Icon::ArrowsRotateClockwise, Icon::ArrowULeftUp, Icon::ArrowURightUp, Icon::ArrowUpLeft, Icon::ArrowUpRight, Icon::Checkmark,
            Icon::Circle, Icon::CirclePause, Icon::CircleStop, Icon::ClosedCaptioning, Icon::Cog,
            Icon::Layers, Icon::Cursor, Icon::Desktop, Icon::EyeSlash, Icon::Flashlight, Icon::Hand, Icon::Image,
            Icon::Keyboard, Icon::Moon, Icon::Pause, Icon::Play, Icon::Scissors, Icon::Screencast,
            Icon::SkipBackward, Icon::SquarePlus, Icon::Stop, Icon::Stopwatch, Icon::Sun, Icon::Text,
            Icon::TriangleExclamation, Icon::Trash, Icon::Video, Icon::VideoCamera, Icon::VolumeHigh,
            Icon::VolumeX, Icon::Waveform, Icon::X, Icon::ZoomIn,
        ] {
            let img = image::load_from_memory(icon.png()).unwrap_or_else(|e| panic!("{}: {e}", icon.slug()));
            assert_eq!((img.width(), img.height()), (64, 64), "{}", icon.slug());
        }
    }
}
