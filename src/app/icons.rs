//! Chunk 16px Thick Interface Icons, embedded as 64×64 alpha masks.
//!
//! The base set comes from SVG Repo (public domain). The Shadow flashlight
//! is a custom icon drawn on the same 16 px grid.

use egui::{Color32, ColorImage, Id, Mesh, Pos2, Rect, TextureHandle, TextureOptions, Ui, Vec2, pos2, vec2};

/// One variant per icon file in `assets/icons/chunk/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Ban,
    Bolt,
    Camera,
    CardStack,
    CursorClick,
    Palette,
    GaugeHigh,
    Activity,
    AlignTextLeft,
    AlignTextJustify,
    AngleDown,
    AngleLeft,
    AngleRight,
    ArrowDownLeft,
    ArrowDownRight,
    ArrowRotateLeft,
    ArrowRotateRight,
    ArrowsRepeat,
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
    Crop,
    Layers,
    Cursor,
    Desktop,
    EyeSlash,
    Flashlight,
    Hand,
    Image,
    Images,
    Keyboard,
    Mobile,
    Moon,
    Pause,
    Play,
    Robot,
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
    Window,
    X,
    ZoomIn,
    ZoomOut,
}

impl Icon {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Activity => "activity",
            Self::Ban => "ban",
            Self::Bolt => "bolt",
            Self::Camera => "camera",
            Self::CardStack => "card-stack",
            Self::CursorClick => "cursor-click",
            Self::Palette => "palette",
            Self::GaugeHigh => "gauge-high",
            Self::AlignTextLeft => "align-text-left",
            Self::AlignTextJustify => "align-text-justify",
            Self::AngleDown => "angle-down",
            Self::AngleLeft => "angle-left",
            Self::AngleRight => "angle-right",
            Self::ArrowDownLeft => "arrow-down-left",
            Self::ArrowDownRight => "arrow-down-right",
            Self::ArrowRotateLeft => "arrow-rotate-left",
            Self::ArrowRotateRight => "arrow-rotate-right",
            Self::ArrowsRepeat => "arrows-repeat",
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
            Self::Crop => "crop",
            Self::Layers => "layers",
            Self::Cursor => "cursor",
            Self::Desktop => "desktop",
            Self::EyeSlash => "eye-slash",
            Self::Flashlight => "flashlight",
            Self::Hand => "hand",
            Self::Image => "image",
            Self::Images => "images",
            Self::Keyboard => "keyboard",
            Self::Mobile => "mobile",
            Self::Moon => "moon",
            Self::Pause => "pause",
            Self::Play => "play",
            Self::Robot => "robot",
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
            Self::Window => "window",
            Self::X => "x",
            Self::ZoomIn => "zoom-in",
            Self::ZoomOut => "zoom-out",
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
            Bolt => "bolt",
            Camera => "camera",
            CardStack => "card-stack",
            CursorClick => "cursor-click",
            Palette => "palette",
            GaugeHigh => "gauge-high",
            AlignTextLeft => "align-text-left",
            AlignTextJustify => "align-text-justify",
            AngleDown => "angle-down",
            AngleLeft => "angle-left",
            AngleRight => "angle-right",
            ArrowDownLeft => "arrow-down-left",
            ArrowDownRight => "arrow-down-right",
            ArrowRotateLeft => "arrow-rotate-left",
            ArrowRotateRight => "arrow-rotate-right",
            ArrowsRepeat => "arrows-repeat",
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
            Crop => "crop",
            Layers => "layers",
            Cursor => "cursor",
            Desktop => "desktop",
            EyeSlash => "eye-slash",
            Flashlight => "flashlight",
            Hand => "hand",
            Image => "image",
            Images => "images",
            Keyboard => "keyboard",
            Mobile => "mobile",
            Moon => "moon",
            Pause => "pause",
            Play => "play",
            Robot => "robot",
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
            Window => "window",
            X => "x",
            ZoomIn => "zoom-in",
            ZoomOut => "zoom-out",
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

/// Magnifier with a plus or minus, used only for timeline view scale.
pub fn zoom_icon(ui: &Ui, center: Pos2, size: f32, tint: Color32, increase: bool) {
    let icon = if increase { Icon::ZoomIn } else { Icon::ZoomOut };
    icon.paint(ui, center, size, tint);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_rotate_left_matches_svg_repo_535162() {
        // FNV-1a over the RGBA pixels from the white 64px resvg 2.6.2 render
        // of https://www.svgrepo.com/show/535162/arrow-rotate-left.svg.
        let img = image::load_from_memory(Icon::ArrowRotateLeft.png()).unwrap().to_rgba8();
        let hash = img.as_raw().iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        });
        assert_eq!(hash, 0x032bbd0628073ba8);
    }

    fn fnv1a_rgba(icon: Icon) -> u64 {
        let img = image::load_from_memory(icon.png()).unwrap().to_rgba8();
        img.as_raw().iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        })
    }

    #[test]
    fn navigation_rail_masks_match_their_svg_repo_sources() {
        // FNV-1a over the RGBA pixels of the white 64px resvg renders of the
        // SVG Repo assets chosen for the navigation rail:
        assert_eq!(fnv1a_rgba(Icon::AlignTextJustify), 0x9be96fe30f390d25, "https://www.svgrepo.com/show/535128/align-text-justify.svg");
        assert_eq!(fnv1a_rgba(Icon::Video), 0x8bc696756c04cd05, "https://www.svgrepo.com/svg/535719/video");
        assert_eq!(fnv1a_rgba(Icon::VolumeHigh), 0xf5f4858da9cae65b, "https://www.svgrepo.com/show/535722/volume-high.svg");
        assert_eq!(fnv1a_rgba(Icon::Camera), 0xc2c6396999875fe5, "https://www.svgrepo.com/show/535246/camera.svg");
        assert_eq!(fnv1a_rgba(Icon::Cursor), 0xdaa555030d6384dc, "https://www.svgrepo.com/show/535338/cursor.svg");
        assert_eq!(fnv1a_rgba(Icon::Bolt), 0xe12c8629dc452205, "https://www.svgrepo.com/show/535218/bolt.svg");
        assert_eq!(fnv1a_rgba(Icon::CardStack), 0x5028ca88c790d6a5, "https://www.svgrepo.com/show/535248/card-stack.svg");
    }

    #[test]
    fn every_icon_decodes_to_a_64_pixel_mask() {
        for icon in [
            Icon::Ban, Icon::Bolt, Icon::Camera, Icon::CardStack, Icon::CursorClick, Icon::Palette, Icon::GaugeHigh,
            Icon::Activity, Icon::AlignTextLeft, Icon::AlignTextJustify, Icon::AngleDown, Icon::AngleLeft, Icon::AngleRight,
            Icon::ArrowDownLeft, Icon::ArrowDownRight, Icon::ArrowRotateLeft, Icon::ArrowRotateRight,
            Icon::ArrowsRepeat, Icon::ArrowsRotateClockwise, Icon::ArrowULeftUp, Icon::ArrowURightUp, Icon::ArrowUpLeft, Icon::ArrowUpRight, Icon::Checkmark,
            Icon::Circle, Icon::CirclePause, Icon::CircleStop, Icon::ClosedCaptioning, Icon::Cog, Icon::Crop,
            Icon::Layers, Icon::Cursor, Icon::Desktop, Icon::EyeSlash, Icon::Flashlight, Icon::Hand, Icon::Image, Icon::Images,
            Icon::Keyboard, Icon::Mobile, Icon::Moon, Icon::Pause, Icon::Play, Icon::Robot, Icon::Scissors, Icon::Screencast,
            Icon::SkipBackward, Icon::SquarePlus, Icon::Stop, Icon::Stopwatch, Icon::Sun, Icon::Text,
            Icon::TriangleExclamation, Icon::Trash, Icon::Video, Icon::VideoCamera, Icon::VolumeHigh,
            Icon::VolumeX, Icon::Waveform, Icon::Window, Icon::X, Icon::ZoomIn, Icon::ZoomOut,
        ] {
            let img = image::load_from_memory(icon.png()).unwrap_or_else(|e| panic!("{}: {e}", icon.slug()));
            assert_eq!((img.width(), img.height()), (64, 64), "{}", icon.slug());
        }
    }
}
