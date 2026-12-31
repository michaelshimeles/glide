//! The editable project: style, timeline edits and export settings.
//! Stored as `project.json` inside a `.glide` package.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::engine::geom::{Rect, Vec2, v2};
use crate::engine::spring::SpringConfig;

pub const PROJECT_VERSION: u32 = 1;

/// sRGB colour with alpha, serialised as `#rrggbbaa`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color(pub [u8; 4]);

impl Color {
    pub const BLACK: Color = Color([0, 0, 0, 255]);
    pub const WHITE: Color = Color([255, 255, 255, 255]);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color([r, g, b, 255])
    }
    pub fn to_f32(self) -> [f32; 4] {
        self.0.map(|c| c as f32 / 255.0)
    }
    pub fn hex(self) -> String {
        let [r, g, b, a] = self.0;
        if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
    }
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim_start_matches('#');
        let byte = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
        match s.len() {
            6 => Some(Color([byte(0)?, byte(2)?, byte(4)?, 255])),
            8 => Some(Color([byte(0)?, byte(2)?, byte(4)?, byte(6)?])),
            _ => None,
        }
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.hex())
    }
}
impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Color::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("bad colour {s:?}")))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Background {
    /// Legacy built-in artwork, retained so existing projects render unchanged.
    Wallpaper { id: String },
    Gradient { angle: f64, stops: Vec<(Color, f64)> },
    Color { color: Color },
    Image { path: String },
}

/// Left-to-right Canvas presets, using the CSS linear-gradient HSLA stops in sRGB.
pub const GRADIENTS: &[(&str, &[(Color, f64)])] = &[
    ("Lavender", &[(Color::rgb(182, 152, 246), 0.), (Color::rgb(149, 197, 234), 1.)]),
    ("Cotton candy", &[
        (Color::rgb(200, 221, 244), 0.), (Color::rgb(245, 204, 212), 0.5), (Color::rgb(185, 165, 202), 1.),
    ]),
    ("Sunset", &[(Color::rgb(247, 186, 43), 0.), (Color::rgb(234, 83, 88), 1.)]),
    ("Peach", &[(Color::rgb(255, 203, 168), 0.), (Color::rgb(248, 99, 146), 1.)]),
    ("Slate", &[(Color::rgb(132, 141, 148), 0.), (Color::rgb(97, 105, 107), 1.)]),
    ("Lime", &[(Color::rgb(250, 250, 0), 0.), (Color::rgb(112, 151, 12), 1.)]),
    ("Citrus", &[(Color::rgb(255, 147, 15), 0.), (Color::rgb(255, 250, 92), 1.)]),
];

impl Default for Background {
    fn default() -> Self {
        Background::Gradient {
            angle: 90.0,
            stops: GRADIENTS[0].1.to_vec(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shadow {
    pub intensity: f64,
    /// Direction the shadow falls, clockwise from the right (90 = down).
    pub angle: f64,
    pub distance: f64,
    pub blur: f64,
}

impl Default for Shadow {
    fn default() -> Self {
        Shadow { intensity: 0.75, angle: 90.0, distance: 25.0, blur: 20.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inset {
    /// Inner border thickness in recording pixels.
    pub padding: f64,
    pub color: Color,
    pub alpha: f64,
}

impl Default for Inset {
    fn default() -> Self {
        Inset { padding: 0.0, color: Color::BLACK, alpha: 0.5 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Aspect {
    /// Recording plus padding.
    #[default]
    Auto,
    Ratio { w: u32, h: u32 },
}

impl Aspect {
    pub const PRESETS: [(&'static str, Aspect); 7] = [
        ("Auto", Aspect::Auto),
        ("Wide 16:9", Aspect::Ratio { w: 16, h: 9 }),
        ("Square 1:1", Aspect::Ratio { w: 1, h: 1 }),
        ("Classic 4:3", Aspect::Ratio { w: 4, h: 3 }),
        ("Vertical 9:16", Aspect::Ratio { w: 9, h: 16 }),
        ("Tall 3:4", Aspect::Ratio { w: 3, h: 4 }),
        ("Portrait 4:5", Aspect::Ratio { w: 4, h: 5 }),
    ];
    pub fn ratio(self) -> Option<f64> {
        match self {
            Aspect::Auto => None,
            Aspect::Ratio { w, h } => Some(w as f64 / h as f64),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ClickEffect {
    #[default]
    None,
    /// An expanding soft disc under the cursor.
    Circle,
    /// A shockwave that ripples the screen content.
    Ripple { strength: f64 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CursorSkin {
    /// The cursor images recorded from the system.
    #[default]
    System,
    /// Crisp vector cursors drawn by the renderer at any size.
    Vector,
    /// A soft touch-style circle.
    Touch,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CursorStyle {
    pub size: f64,
    pub hide: bool,
    pub skin: CursorSkin,
    /// None = follow the raw mouse exactly.
    pub smoothing: Option<SpringConfig>,
    /// How much horizontal motion tilts the cursor.
    pub tilt: f64,
    pub base_rotation: f64,
    /// Hide after this long without movement.
    pub hide_idle_ms: Option<f64>,
    /// Glide back to the starting position in the last N ms (seamless loops).
    pub loop_ms: Option<f64>,
    /// Freeze in the last N ms.
    pub freeze_ms: f64,
    /// Glide onto upcoming click points this early, removing jitter.
    pub click_snap_ms: f64,
    pub click_effect: ClickEffect,
}

impl Default for CursorStyle {
    fn default() -> Self {
        CursorStyle {
            size: 1.5,
            hide: false,
            skin: CursorSkin::System,
            smoothing: Some(SpringConfig::CURSOR_SMOOTH),
            tilt: 0.5,
            base_rotation: 0.0,
            hide_idle_ms: None,
            loop_ms: None,
            freeze_ms: 0.0,
            click_snap_ms: 500.0,
            click_effect: ClickEffect::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MotionBlur {
    pub amount: f64,
    pub cursor: f64,
    pub screen_move: f64,
    pub screen_zoom: f64,
}

impl Default for MotionBlur {
    fn default() -> Self {
        MotionBlur { amount: 1.0, cursor: 1.0, screen_move: 1.0, screen_zoom: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CameraAspect {
    #[default]
    Original,
    Square,
    Vertical,
    Horizontal,
}

/// The camera bubble's outline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CameraShape {
    /// Rounded rectangle in the chosen aspect (radius from roundness).
    #[default]
    Rounded,
    /// Circle (centre square crop).
    Circle,
    /// Square, rounded by roundness (centre square crop).
    Square,
    /// Capsule in the chosen aspect, fully round ends.
    Pill,
    /// Superellipse square (continuous corners); roundness sets the curve.
    Squircle,
}

impl CameraShape {
    pub const ALL: [CameraShape; 5] = [CameraShape::Circle, CameraShape::Square, CameraShape::Pill, CameraShape::Squircle, CameraShape::Rounded];

    pub fn label(self) -> &'static str {
        match self {
            CameraShape::Rounded => "Rounded",
            CameraShape::Circle => "Circle",
            CameraShape::Square => "Square",
            CameraShape::Pill => "Pill",
            CameraShape::Squircle => "Squircle",
        }
    }

    /// Crops the camera to a centred square.
    pub fn is_square(self) -> bool {
        matches!(self, CameraShape::Circle | CameraShape::Square | CameraShape::Squircle)
    }

    /// The roundness setting applies.
    pub fn uses_roundness(self) -> bool {
        matches!(self, CameraShape::Rounded | CameraShape::Square | CameraShape::Squircle)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CameraStyle {
    pub hide: bool,
    pub mirror: bool,
    pub shape: CameraShape,
    /// Border width in pixels at 1080p (scaled with the output height).
    pub border: f64,
    pub border_color: Color,
    /// Soft drop shadow under the bubble.
    pub shadow: bool,
    pub shadow_settings: Shadow,
    /// Fraction of the safe frame the bubble may occupy.
    pub size: f64,
    /// Independent horizontal multiplier for rounded-rectangle bubbles.
    pub width: f64,
    /// Independent vertical multiplier for rounded-rectangle bubbles.
    pub height: f64,
    /// Preserve the old uniform safe-frame clamp for saved custom dimensions.
    pub legacy_dimensions: bool,
    /// Corner radius as a fraction of the bubble's short side (0.5 = round).
    pub roundness: f64,
    /// Position inside the safe frame, (0,0) top-left to (1,1) bottom-right.
    pub position: Vec2,
    pub aspect: CameraAspect,
    /// Bubble scale while the screen is zoomed in.
    pub zoom_scale: f64,
}

impl CameraStyle {
    /// Read the W/H pair stored by the inspector preview before the timeline merge.
    pub fn deserialize_saved<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut value = serde_json::Value::deserialize(d)?;
        let legacy_dimensions = value.get("custom_scale").is_some()
            || value.get("legacy_dimensions").and_then(serde_json::Value::as_bool).unwrap_or(false);
        if let Some(fields) = value.as_object_mut() {
            if let Some(legacy) = fields.remove("custom_scale") {
                for (key, axis) in [("width", "x"), ("height", "y")] {
                    if let Some(n) = legacy.get(axis) {
                        fields.entry(key).or_insert_with(|| n.clone());
                    }
                }
            }
            fields.insert("legacy_dimensions".into(), serde_json::Value::Bool(legacy_dimensions));
        }
        serde_json::from_value(value).map_err(serde::de::Error::custom)
    }

    /// Corner radius in pixels for a `w`x`h` bubble.
    pub fn radius(&self, w: f64, h: f64) -> f64 {
        let short = w.min(h);
        match self.shape {
            CameraShape::Circle | CameraShape::Pill => short / 2.0,
            CameraShape::Rounded | CameraShape::Square => self.roundness.clamp(0.0, 0.5) * short,
            CameraShape::Squircle => short / 2.0,
        }
    }

    /// Superellipse exponent (0 = not a squircle): 2 (a circle) at the
    /// roundest, 4 (the classic squircle) halfway, 10 (nearly square) at 0.
    pub fn squircle_exponent(&self) -> f64 {
        if self.shape != CameraShape::Squircle {
            return 0.0;
        }
        let r = (self.roundness / 0.5).clamp(0.0, 1.0);
        2.0 + 8.0 * (1.0 - r).powi(2)
    }

    /// Keep at least half the short side visible inside the border.
    pub fn border_px(&self, out_h: f64, short_side: f64) -> f64 {
        (self.border.max(0.0) * out_h / 1080.0).round().min(short_side.max(0.0) * 0.25)
    }
}

impl Default for CameraStyle {
    fn default() -> Self {
        CameraStyle {
            hide: false,
            mirror: false,
            shape: CameraShape::Rounded,
            border: 0.0,
            border_color: Color::WHITE,
            shadow: true,
            shadow_settings: Shadow { distance: 6., blur: 32., ..Shadow::default() },
            size: 0.35,
            width: 1.0,
            height: 1.0,
            legacy_dimensions: false,
            roundness: 0.25,
            position: v2(1.0, 1.0),
            aspect: CameraAspect::Original,
            zoom_scale: 0.7,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortcutStyle {
    pub show: bool,
    pub single_keys: bool,
    pub size: f64,
}

impl Default for ShortcutStyle {
    fn default() -> Self {
        ShortcutStyle { show: false, single_keys: false, size: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CaptionStyle {
    pub show: bool,
    pub size: f64,
}

impl Default for CaptionStyle {
    fn default() -> Self {
        CaptionStyle { show: true, size: 1.0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioStyle {
    pub volume: f64,
    pub mute_mic: bool,
    pub mute_system: bool,
    /// Gentle denoise + level for the microphone track.
    pub enhance_mic: bool,
    /// Pitch for microphone and voice-over tracks, in semitones (-3..3).
    pub voice_pitch: f64,
    /// Gentle low-pass warmth for microphone and voice-over tracks (0..1).
    pub voice_warmth: f64,
    pub music: Option<String>,
    pub music_volume: f64,
    pub click_sounds: bool,
    pub click_volume: f64,
    /// Lower the recorded audio while a voice-over plays.
    pub duck_under_voiceover: bool,
    /// Level of the recorded audio under a voice-over (0..1).
    pub duck_level: f64,
}

impl Default for AudioStyle {
    fn default() -> Self {
        AudioStyle {
            volume: 1.0,
            mute_mic: false,
            mute_system: false,
            enhance_mic: true,
            voice_pitch: 0.0,
            voice_warmth: 0.0,
            music: None,
            music_volume: 0.05,
            click_sounds: false,
            click_volume: 0.25,
            duck_under_voiceover: true,
            duck_level: 0.15,
        }
    }
}

/// A device mockup drawn around the screen (generated, not artwork).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceFrame {
    #[default]
    None,
    Laptop,
    Phone,
    Tablet,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub background: Background,
    pub background_blur: f64,
    /// Space around the window, percent of the mean screen dimension.
    pub padding: f64,
    /// Window corner radius in recording pixels.
    pub corner_radius: f64,
    pub shadow: Shadow,
    /// Keep the shared canvas/camera shadow rendering used by older projects.
    pub legacy_shadows: bool,
    pub inset: Inset,
    pub aspect: Aspect,
    /// Normalised crop of the recording.
    pub crop: Rect,
    pub cursor: CursorStyle,
    pub screen_spring: SpringConfig,
    pub motion_blur: MotionBlur,
    #[serde(deserialize_with = "CameraStyle::deserialize_saved")]
    pub camera: CameraStyle,
    pub shortcuts: ShortcutStyle,
    pub captions: CaptionStyle,
    pub audio: AudioStyle,
    /// Zoom level used for new automatic zooms.
    pub default_zoom: f64,
    pub device: DeviceFrame,
}

impl Style {
    fn legacy_default() -> Self {
        Style { legacy_shadows: true, ..Default::default() }
    }

    /// Mark projects that predate independent camera shadow settings. The flag
    /// is persisted so saving cannot silently change their rendered shadows.
    pub fn deserialize_saved<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut value = serde_json::Value::deserialize(d)?;
        let legacy = value.get("legacy_shadows").and_then(serde_json::Value::as_bool).unwrap_or(false)
            || value.get("camera").and_then(|camera| camera.get("shadow_settings")).is_none();
        if legacy {
            value
                .as_object_mut()
                .ok_or_else(|| serde::de::Error::custom("style must be an object"))?
                .insert("legacy_shadows".into(), serde_json::Value::Bool(true));
        }
        serde_json::from_value(value).map_err(serde::de::Error::custom)
    }

    /// Convert shared legacy shadows for independent editing without changing the
    /// canvas appearance. The renderer normalizes shadow units at 1080 px.
    pub fn make_camera_shadow_independent(&mut self) {
        if !self.legacy_shadows {
            return;
        }
        let canvas = self.shadow;
        self.camera.shadow_settings = if canvas.intensity > 0.0 {
            Shadow {
                intensity: canvas.intensity * 0.85 / 0.6,
                angle: canvas.angle,
                distance: canvas.distance * 0.6,
                blur: canvas.blur,
            }
        } else {
            Shadow {
                intensity: 0.75,
                angle: 90.0,
                distance: 5.184,
                blur: 32.4,
            }
        };
        // The shared renderer previously used 0.85 for the canvas and now 0.6.
        self.shadow.intensity *= 0.85 / 0.6;
        self.legacy_shadows = false;
    }
}

impl Default for Style {
    fn default() -> Self {
        Style {
            background: Background::default(),
            background_blur: 0.0,
            padding: 10.0,
            corner_radius: 12.0,
            shadow: Shadow::default(),
            legacy_shadows: false,
            inset: Inset::default(),
            aspect: Aspect::Auto,
            crop: Rect::UNIT,
            cursor: CursorStyle::default(),
            screen_spring: SpringConfig::SCREEN_FOCUSED,
            motion_blur: MotionBlur::default(),
            camera: CameraStyle::default(),
            shortcuts: ShortcutStyle::default(),
            captions: CaptionStyle::default(),
            audio: AudioStyle::default(),
            default_zoom: 2.0,
            device: DeviceFrame::None,
        }
    }
}

impl Style {
    /// Padding used to bring a hidden background into view.
    pub const REVEAL_PADDING: f64 = 8.0;

    /// With 0 % padding the background (and shadow) can't be seen. If an
    /// edit since `before` changed the background, its blur or the shadow,
    /// add padding (and soft corners) so the change shows. Returns whether
    /// it did.
    pub fn reveal_background(&mut self, before: &Style) -> bool {
        let touched = self.background != before.background || self.background_blur != before.background_blur || self.shadow != before.shadow;
        if !touched || self.padding > 0.0 || self.device != DeviceFrame::None {
            return false;
        }
        self.padding = Style::REVEAL_PADDING;
        if self.corner_radius == 0.0 {
            self.corner_radius = 12.0;
        }
        true
    }
}

/// A kept piece of the recording. Gaps between slices are cuts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Slice {
    pub id: u64,
    /// Source (recording) time range, ms.
    pub start: f64,
    pub end: f64,
    pub speed: f64,
    pub mic_volume: f64,
    pub system_volume: f64,
    pub hide_cursor: bool,
    /// Follow the raw mouse in this slice.
    pub no_smoothing: bool,
    /// Source endpoints of a speech cut immediately before this slice.
    /// Only blend if both edges still match after manual trimming.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speech_join: Option<[f64; 2]>,
}

impl Default for Slice {
    fn default() -> Self {
        Slice {
            id: 0,
            start: 0.0,
            end: 0.0,
            speed: 1.0,
            mic_volume: 1.0,
            system_volume: 1.0,
            hide_cursor: false,
            no_smoothing: false,
            speech_join: None,
        }
    }
}

impl Slice {
    pub fn source_len(&self) -> f64 {
        self.end - self.start
    }
    pub fn playback_len(&self) -> f64 {
        self.source_len() / self.speed
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ZoomMode {
    /// Follow clusters of clicks and activity.
    #[default]
    Auto,
    /// Zoom on a fixed point (normalised in the cropped screen).
    Manual { target: Vec2 },
    /// Keep the live cursor in view.
    FollowMouse,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zoom {
    pub id: u64,
    /// Source time range, ms.
    pub start: f64,
    pub end: f64,
    pub scale: f64,
    pub mode: ZoomMode,
    /// How strongly targets near an edge push the view to that edge.
    pub snap_edges: f64,
    /// Cut in/out instead of animating.
    pub instant: bool,
    pub disabled: bool,
}

impl Default for Zoom {
    fn default() -> Self {
        Zoom {
            id: 0,
            start: 0.0,
            end: 0.0,
            scale: 2.0,
            mode: ZoomMode::Auto,
            snap_edges: 0.25,
            instant: false,
            disabled: false,
        }
    }
}

impl Zoom {
    pub const MIN_LEN_MS: f64 = 1000.0;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutKind {
    /// Screen with the camera bubble.
    #[default]
    Both,
    ScreenOnly,
    CameraOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutRange {
    pub id: u64,
    pub start: f64,
    pub end: f64,
    pub kind: LayoutKind,
    pub camera_size: Option<f64>,
    pub camera_position: Option<Vec2>,
}

impl Default for LayoutRange {
    fn default() -> Self {
        LayoutRange { id: 0, start: 0.0, end: 0.0, kind: LayoutKind::Both, camera_size: None, camera_position: None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MaskKind {
    /// Soft blur inside the rect (hide private details).
    #[default]
    Blur,
    /// Mosaic inside the rect.
    Pixelate,
    /// Dim everything outside the rect (spotlight).
    Highlight,
}

/// A region effect over a time range (source ms).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mask {
    pub id: u64,
    pub start: f64,
    pub end: f64,
    pub kind: MaskKind,
    /// Region normalised to the recording (0..1, top-left origin).
    pub rect: Rect,
    /// Blur/pixel size in output px at 1080p (Blur, Pixelate) or dim
    /// opacity 0..1 (Highlight).
    pub amount: f64,
    /// Corner radius in output px at 1080p.
    pub radius: f64,
}

impl Default for Mask {
    fn default() -> Self {
        Mask { id: 0, start: 0.0, end: 0.0, kind: MaskKind::Blur, rect: Rect::new(0.35, 0.35, 0.3, 0.3), amount: 16.0, radius: 10.0 }
    }
}

impl Mask {
    /// Fade in/out time at the ends of the range.
    pub const FADE_MS: f64 = 150.0;
    pub const MIN_LEN_MS: f64 = 300.0;

    pub fn default_amount(kind: MaskKind) -> f64 {
        match kind {
            MaskKind::Blur => 16.0,
            MaskKind::Pixelate => 14.0,
            MaskKind::Highlight => 0.6,
        }
    }

    /// Opacity at a source time (0 outside the range, eased at the ends).
    /// No fade where the range touches the start or end (`duration`) of the
    /// recording, so a mask covering the first frame is there from frame one.
    pub fn alpha_at(&self, t: f64, duration: f64) -> f64 {
        if t < self.start || t > self.end {
            return 0.0;
        }
        let from_start = if self.start <= 1.0 { f64::INFINITY } else { t - self.start };
        let to_end = if self.end >= duration - 1.0 { f64::INFINITY } else { self.end - t };
        let edge = (from_start.min(to_end) / Self::FADE_MS).clamp(0.0, 1.0);
        edge * edge * (3.0 - 2.0 * edge)
    }
}

/// Narration recorded in the editor, played at normal speed from a point on
/// the timeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceOver {
    pub id: u64,
    /// Audio file inside the package's recording/ folder.
    pub file: String,
    /// Where it starts (source ms).
    pub start: f64,
    pub duration: f64,
    pub volume: f64,
    /// Kept ranges in the narration file's own clock, independent of video.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slices: Vec<Slice>,
}

impl Default for VoiceOver {
    fn default() -> Self {
        VoiceOver { id: 0, file: String::new(), start: 0.0, duration: 0.0, volume: 1.0, slices: vec![] }
    }
}

impl VoiceOver {
    pub fn playback_ms(&self) -> f64 {
        if self.slices.is_empty() { self.duration } else { self.slices.iter().map(Slice::playback_len).sum() }
    }
}

/// One removable speech edit. Coordinates refer to the original track.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpeechMark {
    pub voice_id: Option<u64>,
    pub start: f64,
    pub end: f64,
    pub words: String,
}

/// The phrase stays in the transcript when its timeline cut is restored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Phrase {
    pub range: std::ops::Range<usize>,
    pub mark: SpeechMark,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpeechTrack {
    pub voice_id: Option<u64>,
    pub file: String,
    pub words: Vec<super::recording::Word>,
    pub phrases: Vec<Phrase>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Timeline {
    pub slices: Vec<Slice>,
    pub zooms: Vec<Zoom>,
    pub layouts: Vec<LayoutRange>,
    pub masks: Vec<Mask>,
    pub voiceovers: Vec<VoiceOver>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub speech: Vec<SpeechMark>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub speech_tracks: Vec<std::sync::Arc<SpeechTrack>>,
    next_id: u64,
}

impl Timeline {
    pub fn new_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExportFormat {
    #[default]
    Mp4,
    Gif,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    Studio,
    #[default]
    Social,
    Web,
    WebLow,
}

impl Quality {
    pub const ALL: [Quality; 4] = [Quality::Studio, Quality::Social, Quality::Web, Quality::WebLow];

    /// VideoToolbox constant-quality setting (0..1): the encoder spends what
    /// each frame needs, so fine text stays crisp through motion while static
    /// screens stay small.
    pub fn encoder_quality(self) -> f64 {
        match self {
            Quality::Studio => 0.95,
            Quality::Social => 0.85,
            Quality::Web => 0.7,
            Quality::WebLow => 0.55,
        }
    }

    /// Bits per pixel per frame, for size estimates (and GIF effort).
    pub fn bits_per_pixel(self) -> f64 {
        match self {
            Quality::Studio => 0.3,
            Quality::Social => 0.05,
            Quality::Web => 0.0175,
            Quality::WebLow => 0.0075,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Quality::Studio => "Studio",
            Quality::Social => "Social media",
            Quality::Web => "Web",
            Quality::WebLow => "Web (low)",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Codec {
    #[default]
    H264,
    Hevc,
    /// Apple ProRes 4444 in a .mov: visually lossless, full 4:4:4 colour,
    /// for masters and further editing (large files).
    Prores,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportSettings {
    pub format: ExportFormat,
    /// Output height in pixels; width follows the project's aspect ratio.
    /// 0 = native: the recording's own pixels, unscaled.
    pub height: u32,
    pub fps: u32,
    pub quality: Quality,
    pub codec: Codec,
    pub gif_loop: bool,
    /// MP4 H.264/HEVC only: seconds between keyframes.
    pub keyframe_interval_secs: u32,
    /// MP4 only: AAC stereo bitrate in bits per second.
    pub audio_bitrate: u32,
    /// MP4 only: pick the bitrate so the file comes out at about this many MB.
    pub target_mb: Option<u32>,
}

impl Default for ExportSettings {
    fn default() -> Self {
        ExportSettings {
            format: ExportFormat::Mp4,
            height: Self::NATIVE,
            // Light mode (older Macs): half the frames to render and encode.
            fps: if crate::hw::light() { 30 } else { 60 },
            quality: Quality::Social,
            codec: Codec::H264,
            gif_loop: true,
            keyframe_interval_secs: 2,
            audio_bitrate: 192_000,
            target_mb: None,
        }
    }
}

impl ExportSettings {
    pub const MP4_FPS: [u32; 7] = [60, 50, 30, 25, 24, 20, 10];
    pub const GIF_FPS: [u32; 6] = [50, 30, 25, 20, 15, 10];
    /// `height` for the recording's native resolution.
    pub const NATIVE: u32 = 0;
    pub const MP4_HEIGHTS: [u32; 5] = [Self::NATIVE, 2160, 1440, 1080, 720];
    pub const GIF_HEIGHTS: [u32; 3] = [480, 720, 1080];

    pub fn gif_default() -> Self {
        ExportSettings { format: ExportFormat::Gif, height: 480, fps: 15, quality: Quality::Studio, ..Default::default() }
    }

    /// Whether "fit to file size" applies (not to GIF or ProRes).
    pub fn fits_size(&self) -> bool {
        self.format == ExportFormat::Mp4 && self.codec != Codec::Prores
    }

    /// The codec actually used at a size: VideoToolbox's H.264 encoder stops
    /// at 4096x2304, so bigger (e.g. native Retina) exports use HEVC.
    pub fn codec_for(&self, width: u32, height: u32) -> Codec {
        let (long, short) = (width.max(height), width.min(height));
        if self.codec == Codec::H264 && (long > 4096 || short > 2304) { Codec::Hevc } else { self.codec }
    }

    /// Default audio bitrate assumed for size estimates (AAC stereo).
    pub const AUDIO_BPS: f64 = 192_000.0;
    pub const AAC_KBPS: std::ops::RangeInclusive<u32> = 64..=320;

    pub fn encoder_audio_bitrate(&self) -> u32 {
        if !self.fits_size() {
            return Self::AUDIO_BPS as u32;
        }
        self.audio_bitrate.clamp(Self::AAC_KBPS.start() * 1000, Self::AAC_KBPS.end() * 1000)
    }

    /// Audio bitrate used by the encoder and size estimates.
    pub fn audio_bps(&self) -> f64 {
        f64::from(self.encoder_audio_bitrate())
    }

    /// Target video bitrate (bits/s) for an output size and duration. With a
    /// target size the bitrate fills that size (minus audio and container
    /// overhead); otherwise it follows the quality preset.
    pub fn bitrate(&self, width: u32, height: u32, secs: f64) -> u64 {
        if let Some(mb) = self.target_mb.filter(|_| self.fits_size())
            && secs > 0.0
        {
            let total = mb as f64 * 8e6 * 0.96 / secs;
            return (total - self.audio_bps()).max(250_000.0) as u64;
        }
        // ProRes 4444 is fixed-quality intra-frame (~2-3 bits/pixel on screens).
        let bpp = if self.codec == Codec::Prores { 2.5 } else { self.quality.bits_per_pixel() };
        let base = width as f64 * height as f64 * self.fps as f64 * bpp;
        // HEVC reaches the same quality with ~40% fewer bits.
        let codec = if self.codec_for(width, height) == Codec::Hevc { 0.6 } else { 1.0 };
        (base * codec).max(250_000.0) as u64
    }

    /// Rough output size in MB.
    pub fn estimate_mb(&self, width: u32, height: u32, secs: f64) -> f64 {
        match self.format {
            ExportFormat::Mp4 => (self.bitrate(width, height, secs) as f64 + self.audio_bps()) * secs / 8e6,
            // Delta-frame GIFs of screen content average ~0.035 bytes per pixel per frame.
            ExportFormat::Gif => (width * height) as f64 * secs * self.fps as f64 * 0.035 / 1e6,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub version: u32,
    pub id: String,
    pub name: String,
    pub created_ms: i64,
    pub updated_ms: i64,
    #[serde(default = "Style::legacy_default", deserialize_with = "Style::deserialize_saved")]
    pub style: Style,
    pub timeline: Timeline,
    pub export: ExportSettings,
}

impl Default for Project {
    fn default() -> Self {
        Project {
            version: PROJECT_VERSION,
            id: String::new(),
            name: "Untitled".into(),
            created_ms: 0,
            updated_ms: 0,
            style: Style::default(),
            timeline: Timeline::default(),
            export: ExportSettings::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_round_trip() {
        let c = Color([1, 0xab, 0xff, 0x80]);
        assert_eq!(Color::parse(&c.hex()), Some(c));
        assert_eq!(Color::parse("#ffffff"), Some(Color::WHITE));
    }

    #[test]
    fn new_projects_start_with_the_lavender_gradient() {
        assert_eq!(
            Background::default(),
            Background::Gradient {
                angle: 90.0,
                stops: vec![(Color::rgb(182, 152, 246), 0.0), (Color::rgb(149, 197, 234), 1.0)],
            }
        );
    }

    #[test]
    fn legacy_wallpaper_json_is_not_migrated() {
        let p: Project = serde_json::from_str(
            r#"{"name":"Legacy","style":{"background":{"type":"wallpaper","id":"aurora"}}}"#,
        )
        .unwrap();
        assert_eq!(p.style.background, Background::Wallpaper { id: "aurora".into() });
    }

    #[test]
    fn project_round_trips_through_json() {
        let mut p = Project::default();
        p.style.background = Background::Gradient { angle: 135.0, stops: vec![(Color::BLACK, 0.0), (Color::WHITE, 1.0)] };
        p.timeline.zooms.push(Zoom { mode: ZoomMode::Manual { target: v2(0.2, 0.3) }, ..Default::default() });
        p.style.audio.voice_pitch = -1.25;
        p.style.audio.voice_warmth = 0.65;
        p.style.camera.width = 1.4;
        p.style.camera.height = 0.8;
        p.export.keyframe_interval_secs = 4;
        p.export.audio_bitrate = 96_000;
        let s = serde_json::to_string(&p).unwrap();
        let q: Project = serde_json::from_str(&s).unwrap();
        assert_eq!(p, q);
    }

    #[test]
    fn inspector_camera_dimensions_survive_the_timeline_upgrade() {
        let p: Project = serde_json::from_str(r#"{"style":{"camera":{"custom_scale":{"x":1.4,"y":0.91}}}}"#).unwrap();
        assert_eq!((p.style.camera.width, p.style.camera.height), (1.4, 0.91));
    }

    #[test]
    fn legacy_pill_dimensions_keep_shape_and_uniform_clamp() {
        let p: Project = serde_json::from_str(
            r#"{"style":{"camera":{"shape":"pill","size":0.8,"aspect":"horizontal","custom_scale":{"x":2.0,"y":0.5}}}}"#,
        )
        .unwrap();
        let camera = p.style.camera;
        assert_eq!(camera.shape, CameraShape::Pill);
        assert!(camera.legacy_dimensions);
        assert_eq!((camera.width, camera.height), (2.0, 0.5));
        let out = v2(1920.0, 1080.0);
        let video = v2(1280.0, 720.0);
        let rect = crate::engine::camera::bubble_at(&camera, &[], out, video, 0.0, false);
        let margin = out.y * crate::engine::camera::SAFE_MARGIN;
        let frame = Rect::new(margin, margin, out.x - 2.0 * margin, out.y - 2.0 * margin);
        let fit = frame.size().shrink_to_aspect(16.0 / 9.0).mul(v2(2.0, 0.5)) * 0.8;
        let fit = fit * (frame.w / fit.x).min(frame.h / fit.y).min(1.0);
        assert_eq!((rect.w, rect.h), (fit.x, fit.y));
        assert_eq!(camera.radius(rect.w, rect.h), rect.w.min(rect.h) / 2.0);
        let saved = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<Project>(&saved).unwrap(), p);
    }

    #[test]
    fn legacy_shadow_flag_survives_project_and_preset_loads() {
        let json = r#"{"style":{"shadow":{"intensity":1.0,"angle":360.0,"distance":40.0,"blur":100.0},"camera":{"shadow":true}}}"#;
        let p: Project = serde_json::from_str(json).unwrap();
        assert!(p.style.legacy_shadows);
        assert_eq!(p.style.shadow.intensity, 1.0);
        assert_eq!(p.style.shadow.blur, 100.0);
        assert_eq!(p.style.camera.shadow_settings, CameraStyle::default().shadow_settings);
        assert_ne!(Style::default().camera.shadow_settings, Style::default().shadow);
        let saved = serde_json::to_string(&p).unwrap();
        let loaded: Project = serde_json::from_str(&saved).unwrap();
        assert_eq!(loaded, p);
        assert!(loaded.style.legacy_shadows);
        let missing_style: Project = serde_json::from_str("{}").unwrap();
        assert!(missing_style.style.legacy_shadows);
        assert!(!Project::default().style.legacy_shadows);

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy.json");
        std::fs::write(&path, json).unwrap();
        assert!(crate::project::read_style_json(&path).unwrap().legacy_shadows);

        let independent: Project = serde_json::from_str(
            r#"{"style":{"shadow":{"intensity":1.0},"camera":{"shadow_settings":{"intensity":0.2,"angle":10.0,"distance":3.0,"blur":4.0}}}}"#,
        )
        .unwrap();
        assert!(!independent.style.legacy_shadows);
        assert_eq!(independent.style.camera.shadow_settings, Shadow { intensity: 0.2, angle: 10.0, distance: 3.0, blur: 4.0 });
    }

    #[test]
    fn independent_shadow_conversion_preserves_appearance_at_any_scale() {
        let mut p: Project = serde_json::from_str(
            r#"{"style":{"shadow":{"intensity":1.0,"angle":360.0,"distance":40.0,"blur":100.0},"camera":{"shadow":true}}}"#,
        )
        .unwrap();
        p.style.make_camera_shadow_independent();
        assert!(!p.style.legacy_shadows);
        let camera = p.style.camera.shadow_settings;
        assert!((camera.intensity - 0.85 / 0.6).abs() < 1e-9);
        assert_eq!(camera.angle, 360.0);
        assert_eq!(camera.distance, 24.0);
        assert_eq!(camera.blur, 100.0);
        assert!((p.style.shadow.intensity - 0.85 / 0.6).abs() < 1e-9);
        for scale in [0.5, 1.0, 2.0] {
            assert!((camera.distance * scale - 40.0 * scale * 0.6).abs() < 1e-9);
            assert!((camera.blur * scale - 100.0 * scale).abs() < 1e-9);
            assert!((camera.intensity * 0.6 - 0.85).abs() < 1e-9);
            assert!((p.style.shadow.intensity * 0.6 - 0.85).abs() < 1e-9);
        }

        let mut fallback: Project = serde_json::from_str(
            r#"{"style":{"shadow":{"intensity":0.0},"camera":{"shadow":true}}}"#,
        )
        .unwrap();
        fallback.style.make_camera_shadow_independent();
        let shadow = fallback.style.camera.shadow_settings;
        assert_eq!(shadow.intensity, 0.75);
        assert_eq!(shadow.angle, 90.0);
        assert_eq!(shadow.distance, 5.184);
        assert_eq!(shadow.blur, 32.4);
        for output_height in [540.0, 1300.0, 2160.0] {
            let scale = output_height / 1080.0;
            assert!((shadow.distance * scale - output_height * 0.008 * 0.6).abs() < 1e-9);
            assert!((shadow.blur * scale - output_height * 0.03).abs() < 1e-9);
            assert!((shadow.intensity * 0.6 - 0.45).abs() < 1e-9);
        }
    }

    #[test]
    fn missing_fields_take_defaults() {
        let p: Project = serde_json::from_str(r#"{"name":"x","style":{"padding":3}}"#).unwrap();
        assert_eq!(p.style.padding, 3.0);
        assert_eq!(p.style.corner_radius, 12.0);
        assert_eq!(p.export.fps, ExportSettings::default().fps);
        assert_eq!(p.export.height, ExportSettings::NATIVE);
        assert_eq!(p.style.audio.voice_pitch, 0.0);
        assert_eq!(p.style.audio.voice_warmth, 0.0);
        assert_eq!(p.style.camera.width, 1.0);
        assert_eq!(p.style.camera.height, 1.0);
        assert_eq!(p.export.keyframe_interval_secs, 2);
        assert_eq!(p.export.audio_bitrate, 192_000);
    }

    #[test]
    fn rounded_camera_shape_is_rightmost() {
        assert_eq!(CameraShape::ALL.last(), Some(&CameraShape::Rounded));
    }

    #[test]
    fn bitrate_formula() {
        let e = ExportSettings { height: 1080, fps: 60, ..Default::default() };
        assert_eq!(e.bitrate(1920, 1080, 10.0), (1920.0 * 1080.0 * 60.0 * 0.05) as u64);
        // Fit to 10 MB over 20 s: ~3.84 Mbit/s total minus audio.
        let t = ExportSettings { target_mb: Some(10), ..e };
        assert_eq!(t.bitrate(1920, 1080, 20.0), (10.0 * 8e6 * 0.96 / 20.0 - ExportSettings::AUDIO_BPS) as u64);
        assert!((t.estimate_mb(1920, 1080, 20.0) - 9.6).abs() < 0.01);

        let custom = ExportSettings { audio_bitrate: 96_000, ..t };
        let prores = ExportSettings { codec: Codec::Prores, ..custom };
        assert_eq!(prores.audio_bps(), ExportSettings::AUDIO_BPS);
        assert_eq!(custom.bitrate(1920, 1080, 20.0), (10.0 * 8e6 * 0.96 / 20.0 - 96_000.0) as u64);
        let high = ExportSettings { audio_bitrate: 384_000, ..e };
        let low = ExportSettings { audio_bitrate: 32_000, ..e };
        assert_eq!(high.encoder_audio_bitrate(), 320_000);
        assert_eq!(low.encoder_audio_bitrate(), 64_000);
        let difference = high.estimate_mb(1920, 1080, 10.0) - low.estimate_mb(1920, 1080, 10.0);
        assert!((difference - 0.32).abs() < 1e-9);
    }

    #[test]
    fn big_exports_switch_to_hevc() {
        let e = ExportSettings::default();
        assert_eq!(e.codec_for(3840, 2160), Codec::H264);
        assert_eq!(e.codec_for(4654, 3200), Codec::Hevc);
        assert_eq!(e.codec_for(2160, 3840), Codec::H264);
        assert_eq!(ExportSettings { codec: Codec::Hevc, ..e }.codec_for(1280, 720), Codec::Hevc);
    }
}
