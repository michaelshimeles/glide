//! Chunk 16px Thick Interface Icons, embedded as 64×64 alpha masks.
//!
//! Every icon in the interface comes from the same pack (SVG Repo, public
//! domain) so rail, toolbar, transport, chevrons and floating AppKit bars
//! share one shape language. `site/src/lib/ui/icons.ts` mirrors the same set.

use egui::{Color32, ColorImage, Id, Mesh, Pos2, Rect, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2};

/// One variant per icon file in `assets/icons/chunk/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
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
    Columns,
    Cursor,
    Desktop,
    EyeSlash,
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
            Self::Columns => "columns",
            Self::Cursor => "cursor",
            Self::Desktop => "desktop",
            Self::EyeSlash => "eye-slash",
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
            Columns => "columns",
            Cursor => "cursor",
            Desktop => "desktop",
            EyeSlash => "eye-slash",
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
        let id = Id::new(("chunk-icon", self.slug()));
        if let Some(tex) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
            return tex;
        }
        let img = image::load_from_memory(self.png()).expect("embedded Chunk icon").to_rgba8();
        let data = ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
        let tex = ctx.load_texture(format!("chunk-icon/{}", self.slug()), data, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
        tex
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_decodes_to_a_64_pixel_mask() {
        for icon in [
            Icon::Activity, Icon::AlignTextLeft, Icon::AngleDown, Icon::AngleLeft, Icon::AngleRight,
            Icon::ArrowDownLeft, Icon::ArrowDownRight, Icon::ArrowRotateLeft, Icon::ArrowRotateRight,
            Icon::ArrowsRotateClockwise, Icon::ArrowULeftUp, Icon::ArrowURightUp, Icon::ArrowUpLeft, Icon::ArrowUpRight, Icon::Checkmark,
            Icon::Circle, Icon::CirclePause, Icon::CircleStop, Icon::ClosedCaptioning, Icon::Cog,
            Icon::Columns, Icon::Cursor, Icon::Desktop, Icon::EyeSlash, Icon::Hand, Icon::Image,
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
