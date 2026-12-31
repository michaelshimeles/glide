//! Glide's egui theme: Inter font, yellow accent,
//! light/dark palettes that follow the system appearance.

use egui::{
    Color32, CornerRadius, FontData, FontFamily, FontId, RichText, Shadow, Stroke,
    vec2,
};
use std::sync::Arc;

pub static INTER_REGULAR: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
pub static INTER_MEDIUM: &[u8] = include_bytes!("../../assets/fonts/Inter-Medium.ttf");
pub static INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");

/// Filled controls and highlights always use dark foregrounds.
pub const YELLOW: Color32 = Color32::from_rgb(0xff, 0xda, 0x33);
pub const ON_YELLOW: Color32 = Color32::from_rgb(0x21, 0x1c, 0x09);

/// Type is assigned by role, not by whichever size happens to fit a panel.
/// Colors remain semantic palette choices; these roles define size, weight and leading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeRole {
    Title,
    Heading,
    Body,
    Caption,
    Value,
    Metadata,
    SmallLabel,
    Button,
    PrimaryButton,
    CompactButton,
    Compact,
    Micro,
}

impl TypeRole {
    pub const fn size(self) -> f32 {
        match self {
            Self::Title => 17.0,
            Self::Heading | Self::Body | Self::Value | Self::Button | Self::PrimaryButton => 13.0,
            Self::Caption | Self::Metadata | Self::CompactButton => 11.0,
            Self::SmallLabel => 11.0,
            Self::Compact => 12.0,
            Self::Micro => 8.0,
        }
    }

    pub const fn line_height(self) -> f32 {
        match self {
            Self::Title => 20.0,
            Self::Heading | Self::Body | Self::Value | Self::Button | Self::PrimaryButton => 18.0,
            Self::Caption | Self::Metadata | Self::CompactButton | Self::Compact => 16.0,
            Self::SmallLabel => 16.0,
            Self::Micro => 12.0,
        }
    }

    pub fn font(self) -> FontId {
        match self {
            Self::Body | Self::Caption | Self::Metadata | Self::Button | Self::CompactButton => FontId::proportional(self.size()),
            Self::SmallLabel | Self::PrimaryButton => semibold(self.size()),
            _ => semibold(self.size()),
        }
    }

    pub fn rich_text(self, text: impl Into<String>) -> RichText {
        RichText::new(text)
            .font(self.font())
            .line_height(Some(self.line_height()))
    }
}

pub fn text(role: TypeRole, text: impl Into<String>, color: Color32) -> RichText {
    role.rich_text(text).color(color)
}

/// Lay out wrapped text with the same leading as its semantic role.
pub fn layout_job(role: TypeRole, text: impl Into<String>, color: Color32, wrap_width: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::simple(text.into(), role.font(), color, wrap_width);
    for section in &mut job.sections {
        section.format.line_height = Some(role.line_height());
    }
    job
}

pub fn singleline_job(role: TypeRole, text: impl Into<String>, color: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), role.font(), color);
    for section in &mut job.sections {
        section.format.line_height = Some(role.line_height());
    }
    job
}

/// Compatibility names for code that needs a metric rather than a complete role.
pub const TITLE: f32 = TypeRole::Title.size();
pub const BODY: f32 = TypeRole::Body.size();
pub const BODY_LINE_H: f32 = TypeRole::Body.line_height();
pub const CAPTION: f32 = TypeRole::Caption.size();
pub const CAPTION_LINE_H: f32 = TypeRole::Caption.line_height();
pub const SECONDARY: f32 = CAPTION;
/// Layout distances use logical points. Control sizes follow macOS metrics.
pub const GRID: f32 = 4.0;
pub const PANEL_INSET: i8 = (5. * GRID) as i8;
/// The popup border contributes one more point on each side.
pub const TOOLTIP_INSET: egui::Margin = egui::Margin::symmetric(7, 4);
pub const PANEL_W: f32 = 320.0;
pub const CONTROL_H: f32 = 30.0;
pub const PROPERTY_W: f32 = 172.0;
pub const VALUE_W: f32 = 68.0;
/// Property rows, single-line inputs and dropdowns share the standard control height.
pub const PROPERTY_H: f32 = CONTROL_H;
/// AppKit mini-slider proportions: 16×12 pt capsule on a 4 pt rail.
pub const SLIDER_KNOB_W: f32 = 16.0;
pub const SLIDER_KNOB_H: f32 = 12.0;
pub const SLIDER_RAIL_H: f32 = 4.0;
/// egui uses this aspect when mapping values to the knob centre.
pub const SLIDER_KNOB_ASPECT: f32 = SLIDER_KNOB_W / 2. / (CONTROL_H / 2.5);
pub const DETAIL_GAP: f32 = GRID;
pub const ROW_GAP: f32 = 2. * GRID;
pub const GROUP_GAP: f32 = 4. * GRID;
pub const SECTION_GAP: f32 = 6. * GRID;
pub const HEADING_GAP: f32 = ROW_GAP;
pub const TASK_GAP: f32 = 2. * GROUP_GAP;
/// Title bar controls have eight points of padding above and below.
pub const TOOLBAR_BUTTON: f32 = 8. * GRID;
pub const TOOLBAR_H: f32 = TOOLBAR_BUTTON + 2. * ROW_GAP;
pub const TOOLBAR_INSET: i8 = 16;
/// Traffic lights: left inset and the height of the bar they are centred in (points).
pub const TRAFFIC_LIGHTS: (f64, f64) = (TOOLBAR_INSET as f64, TOOLBAR_H as f64);
/// Horizontal room the traffic lights need from the window's left edge.
pub const TRAFFIC_LIGHTS_W: f32 = 88.0;

/// Whether the main window is in full screen, where AppKit hides the traffic
/// lights (set from redraw).
pub static FULLSCREEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The display the main window is full screen on (0 when it isn't).
pub static FULLSCREEN_DISPLAY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Left inset of the toolbar's content: past the traffic lights, or a plain
/// margin in full screen, where there are none.
pub fn toolbar_left() -> i8 {
    if FULLSCREEN.load(std::sync::atomic::Ordering::Relaxed) { TOOLBAR_INSET } else { TRAFFIC_LIGHTS_W as i8 }
}

pub fn accent() -> Color32 {
    YELLOW
}

/// Colours for one appearance, loosely after AppKit's semantic colours.
#[derive(Clone, Copy)]
pub struct Palette {
    pub accent_line: Color32,
    pub accent_text: Color32,
    pub window: Color32,
    pub sidebar: Color32,
    pub inspector: Color32,
    pub control: Color32,
    pub control_border: Color32,
    pub field: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub tertiary: Color32,
    pub separator: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub popover: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            accent_line: YELLOW,
            accent_text: YELLOW,
            window: Color32::from_rgb(0x2b, 0x2b, 0x2d),
            sidebar: Color32::from_rgb(0x26, 0x26, 0x28),
            inspector: Color32::from_rgb(0x25, 0x25, 0x27),
            control: Color32::from_rgb(0x3a, 0x3a, 0x3c),
            control_border: Color32::from_white_alpha(22),
            field: Color32::from_rgb(0x1f, 0x1f, 0x21),
            text: Color32::from_rgb(0xec, 0xec, 0xee),
            secondary: Color32::from_rgb(0xae, 0xae, 0xb4),
            tertiary: Color32::from_rgb(0x63, 0x63, 0x66),
            separator: Color32::from_rgb(0x3a, 0x3a, 0x3c),
            hover: Color32::from_white_alpha(16),
            pressed: Color32::from_white_alpha(30),
            popover: Color32::from_rgb(0x32, 0x32, 0x34),
        }
    } else {
        Palette {
            accent_line: Color32::from_rgb(0x92, 0x6c, 0x00),
            accent_text: Color32::from_rgb(0x76, 0x57, 0x00),
            window: Color32::from_rgb(0xf6, 0xf6, 0xf6),
            sidebar: Color32::from_rgb(0xee, 0xee, 0xf0),
            inspector: Color32::from_rgb(0xf6, 0xf6, 0xf6),
            control: Color32::WHITE,
            control_border: Color32::from_black_alpha(30),
            field: Color32::WHITE,
            text: Color32::from_rgb(0x1d, 0x1d, 0x1f),
            secondary: Color32::from_rgb(0x60, 0x60, 0x67),
            tertiary: Color32::from_rgb(0xb8, 0xb8, 0xbc),
            separator: Color32::from_rgb(0xdc, 0xdc, 0xde),
            hover: Color32::from_black_alpha(12),
            pressed: Color32::from_black_alpha(24),
            popover: Color32::from_rgb(0xfc, 0xfc, 0xfc),
        }
    }
}

pub fn pal(ui: &egui::Ui) -> Palette {
    palette(ui.visuals().dark_mode)
}

/// Inter (Regular/Medium/SemiBold) for every interface label, with symbol fallbacks.
/// egui's Hack monospace font is removed rather than kept as an unused fallback.
fn font_definitions() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.remove("Hack");
    for (name, bytes) in [
        ("Inter", INTER_REGULAR),
        ("Inter-Medium", INTER_MEDIUM),
        ("Inter-SemiBold", INTER_SEMIBOLD),
    ] {
        fonts
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(bytes)));
    }
    let fallbacks: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let with = |first: &str| {
        let mut v = vec![first.to_string()];
        v.extend(fallbacks.iter().cloned());
        v
    };
    fonts
        .families
        .insert(FontFamily::Proportional, with("Inter"));
    fonts
        .families
        .insert(FontFamily::Name("medium".into()), with("Inter-Medium"));
    fonts
        .families
        .insert(FontFamily::Name("semibold".into()), with("Inter-SemiBold"));
    // Keep egui's compatibility family, but map it to Inter too: no monospace
    // typeface is registered or embedded anywhere in Glide's interface.
    fonts
        .families
        .insert(FontFamily::Monospace, with("Inter"));
    fonts
}

pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(font_definitions());
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

fn style_for(s: &mut egui::Style, dark: bool) {
    use egui::TextStyle as T;
    let p = palette(dark);
    s.visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    s.text_styles = [
        (T::Small, TypeRole::Caption.font()),
        (T::Body, TypeRole::Body.font()),
        (T::Button, TypeRole::Button.font()),
        (T::Heading, TypeRole::Heading.font()),
        (T::Monospace, TypeRole::Caption.font()),
        (T::Name("value".into()), TypeRole::Value.font()),
    ]
    .into();
    s.drag_value_text_style = T::Name("value".into());
    s.spacing.item_spacing = vec2(DETAIL_GAP, DETAIL_GAP);
    s.spacing.button_padding = vec2(8.0, DETAIL_GAP);
    s.spacing.interact_size = vec2(24.0, CONTROL_H);
    s.spacing.icon_width = 16.0;
    s.spacing.icon_spacing = DETAIL_GAP;
    // egui's hover labels use the default popup frame. Menus set their own inset.
    s.spacing.menu_margin = TOOLTIP_INSET;
    s.spacing.window_margin = egui::Margin::same(PANEL_INSET);
    s.spacing.scroll = egui::style::ScrollStyle {
        bar_width: 7.0,
        handle_min_length: 24.0,
        ..egui::style::ScrollStyle::floating()
    };
    s.interaction.selectable_labels = false;

    let v = &mut s.visuals;
    v.override_text_color = None;
    v.weak_text_color = Some(p.secondary);
    v.hyperlink_color = p.accent_text;
    v.text_cursor.stroke.color = p.accent_line;
    v.ime_composition.active_underline_stroke.color = p.accent_line;
    v.ime_composition.inactive_underline_stroke.color = p.accent_line.linear_multiply(0.5);
    v.panel_fill = p.inspector;
    v.window_fill = p.popover;
    v.faint_bg_color = if dark {
        Color32::from_white_alpha(6)
    } else {
        Color32::from_black_alpha(6)
    };
    v.extreme_bg_color = p.field;
    v.text_edit_bg_color = Some(p.field);
    v.window_stroke = Stroke::new(1.0, p.control_border);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(10);
    v.window_shadow = Shadow {
        offset: [0, 8],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 110 } else { 40 }),
    };
    v.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 90 } else { 30 }),
    };
    v.selection.bg_fill = YELLOW;
    v.selection.stroke = Stroke::new(1.0, ON_YELLOW);
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.indent_has_left_vline = false;
    v.striped = false;
    v.interact_cursor = Some(egui::CursorIcon::PointingHand);
    v.collapsing_header_frame = false;

    let r6 = CornerRadius::same(6);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.inspector;
    w.noninteractive.weak_bg_fill = p.inspector;
    w.noninteractive.bg_stroke = Stroke::new(1.0, p.separator);
    w.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    w.noninteractive.corner_radius = r6;
    w.inactive.bg_fill = p.control;
    w.inactive.weak_bg_fill = p.control;
    w.inactive.bg_stroke = Stroke::new(1.0, p.control_border);
    w.inactive.fg_stroke = Stroke::new(1.0, p.text);
    w.inactive.corner_radius = r6;
    w.inactive.expansion = 0.0;
    w.hovered.bg_fill = p.control;
    w.hovered.weak_bg_fill = blend(p.control, p.hover);
    w.hovered.bg_stroke = Stroke::new(1.0, p.control_border);
    w.hovered.fg_stroke = Stroke::new(1.0, p.text);
    w.hovered.corner_radius = r6;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = blend(p.control, p.pressed);
    w.active.weak_bg_fill = blend(p.control, p.pressed);
    w.active.bg_stroke = Stroke::new(1.0, p.control_border);
    w.active.fg_stroke = Stroke::new(1.0, p.text);
    w.active.corner_radius = r6;
    w.active.expansion = 0.0;
    w.open = w.active;
}

/// `over` composited on `base`.
pub fn blend(base: Color32, over: Color32) -> Color32 {
    let a = over.a() as f32 / 255.0;
    let [or, og, ob, _] = over.to_srgba_unmultiplied();
    let mix = |b: u8, o: u8| (b as f32 * (1.0 - a) + o as f32 * a).round() as u8;
    Color32::from_rgb(mix(base.r(), or), mix(base.g(), og), mix(base.b(), ob))
}

/// Fonts plus light and dark styles. egui picks the one matching the system appearance
/// (reported by egui-winit); headless rendering falls back to light.
pub fn apply(ctx: &egui::Context) {
    install_fonts(ctx);
    ctx.options_mut(|o| {
        o.theme_preference = egui::ThemePreference::System;
        o.fallback_theme = egui::Theme::Light;
    });
    ctx.style_mut_of(egui::Theme::Light, |s| style_for(s, false));
    ctx.style_mut_of(egui::Theme::Dark, |s| style_for(s, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inter_is_the_only_interface_typeface() {
        let fonts = font_definitions();
        assert!(!fonts.font_data.contains_key("Hack"));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            assert_eq!(fonts.families.get(&family).and_then(|names| names.first()).map(String::as_str), Some("Inter"));
        }
        let ctx = egui::Context::default();
        apply(&ctx);
        let style = ctx.style_of(egui::Theme::Light);
        assert_eq!(style.text_styles.get(&egui::TextStyle::Monospace).map(|font| font.family.clone()), Some(FontFamily::Proportional));
    }

    #[test]
    fn type_roles_have_explicit_metrics_and_weights() {
        let cases = [
            (TypeRole::Title, 17.0, 20.0, true),
            (TypeRole::Heading, 13.0, 18.0, true),
            (TypeRole::Body, 13.0, 18.0, false),
            (TypeRole::Caption, 11.0, 16.0, false),
            (TypeRole::Value, 13.0, 18.0, true),
            (TypeRole::Metadata, 11.0, 16.0, false),
            (TypeRole::SmallLabel, 11.0, 16.0, true),
            (TypeRole::Button, 13.0, 18.0, false),
            (TypeRole::PrimaryButton, 13.0, 18.0, true),
            (TypeRole::CompactButton, 11.0, 16.0, false),
            (TypeRole::Compact, 12.0, 16.0, true),
            (TypeRole::Micro, 8.0, 12.0, true),
        ];
        for (role, size, leading, strong) in cases {
            let font = role.font();
            assert_eq!(font.size, size, "{role:?} size");
            assert_eq!(role.line_height(), leading, "{role:?} leading");
            let expected = if strong { FontFamily::Name("semibold".into()) } else { FontFamily::Proportional };
            assert_eq!(font.family, expected, "{role:?} family");
        }
        let job = layout_job(TypeRole::Body, "leading", Color32::WHITE, 100.0);
        assert_eq!(job.sections[0].format.line_height, Some(TypeRole::Body.line_height()));
        let singleline = singleline_job(TypeRole::SmallLabel, "leading", Color32::WHITE);
        assert_eq!(singleline.sections[0].format.line_height, Some(TypeRole::SmallLabel.line_height()));
    }

    #[test]
    fn spacing_scale_is_4_8_16_24() {
        assert_eq!(GRID, 4.0);
        assert_eq!((DETAIL_GAP, ROW_GAP, GROUP_GAP, SECTION_GAP), (4.0, 8.0, 16.0, 24.0));
    }
}

