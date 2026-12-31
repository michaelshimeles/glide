//! Small UI building blocks in the macOS/paper-rs style.

use egui::{Color32, CornerRadius, Response, RichText, Sense, Stroke, Ui, pos2, vec2};

use super::theme::{self, pal};
pub use super::icons::Icon;

pub const SCROLL_GUTTER: i8 = (3. * theme::GRID) as i8;

pub fn panel_spacing(ui: &mut Ui) {
    // Root panels harmonize vertical rhythm without changing established row gutters.
    ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
}

/// Apply a role's leading to egui widgets that derive it from font metrics.
pub fn with_role_leading<R>(ui: &mut Ui, role: theme::TypeRole, add: impl FnOnce(&mut Ui) -> R) -> R {
    let row_height = ui.fonts_mut(|fonts| fonts.row_height(&role.font()));
    let previous = ui.spacing().extra_text_line_spacing;
    ui.spacing_mut().extra_text_line_spacing = role.line_height() - row_height;
    let result = add(ui);
    ui.spacing_mut().extra_text_line_spacing = previous;
    result
}

/// Keep a fixed gap inside the scroll area so the handle stays draggable.
pub fn inspector_content(ui: &mut Ui) {
    ui.set_max_width((ui.available_width() - f32::from(SCROLL_GUTTER)).max(0.0));
}

pub fn inspector_margin(top: i8) -> egui::Margin {
    egui::Margin {
        top,
        right: theme::PANEL_INSET - SCROLL_GUTTER,
        ..egui::Margin::same(theme::PANEL_INSET)
    }
}

pub fn inspector_scroll_style(ui: &mut Ui) {
    ui.spacing_mut().scroll = egui::style::ScrollStyle {
        bar_width: 7.0,
        handle_min_length: 24.0,
        bar_inner_margin: 4.0,
        bar_outer_margin: 0.0,
        floating_allocated_width: 0.0,
        ..egui::style::ScrollStyle::floating()
    };
}

/// The one hover bubble: compact padding, no shadow, placed beside or above its target.
fn tooltip(ui: &Ui, response: &Response, label: &str, align: egui::RectAlign, gap: f32) {
    let frame = egui::Frame::popup(ui.style())
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .inner_margin(theme::TOOLTIP_INSET)
        .corner_radius(7)
        .shadow(egui::epaint::Shadow::NONE);
    egui::Popup::from_response(response)
        .kind(egui::PopupKind::Tooltip)
        .frame(frame)
        .align(align)
        .gap(gap)
        .interactable(false)
        .show(|ui| {
            ui.set_max_width(240.);
            ui.label(label);
        });
}

pub fn left_tooltip(ui: &Ui, response: &Response, gap: f32, label: &str) {
    tooltip(ui, response, label, egui::RectAlign::LEFT, gap);
}

/// Tooltip for a control in a horizontal toolbar: above the control, flipping below
/// when the toolbar sits at the top edge of the window.
pub fn toolbar_tooltip(ui: &Ui, response: &Response, label: &str) {
    if response.hovered() && !response.is_pointer_button_down_on() {
        tooltip(ui, response, label, egui::RectAlign::TOP, theme::ROW_GAP);
    }
}

/// egui already advances by item_spacing after each widget.
pub fn gap(ui: &mut Ui, points: f32) {
    let extra = points - ui.spacing().item_spacing.y;
    if extra > 0.0 {
        ui.add_space(extra);
    }
}

/// Horizontal counterpart to `gap`: the resulting distance includes egui's
/// automatic item spacing rather than adding to it a second time.
pub fn gap_x(ui: &mut Ui, points: f32) {
    let extra = points - ui.spacing().item_spacing.x;
    if extra > 0.0 {
        ui.add_space(extra);
    }
}

pub fn heading(ui: &mut Ui, title: &str) {
    gap(ui, theme::SECTION_GAP);
    heading_text(ui, title);
}

pub fn heading_text(ui: &mut Ui, title: &str) -> Response {
    let response = ui.label(title_style(ui, title));
    gap(ui, theme::HEADING_GAP);
    response
}

fn title_style(ui: &Ui, title: &str) -> RichText {
    theme::text(theme::TypeRole::Heading, title, pal(ui).text)
}

pub fn heading_row(ui: &mut Ui, title: &str, trailing: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.label(title_style(ui, title));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
    });
    gap(ui, theme::HEADING_GAP);
}

/// A titled inspector section.
pub fn section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    if ui.min_rect().height() > 0.0 {
        gap(ui, theme::SECTION_GAP);
    }
    heading_text(ui, title);
    add(ui);
}

/// Center the line between widget bounds, accounting for egui's automatic row spacing.
pub fn panel_divider(ui: &mut Ui) {
    divider(ui, theme::TASK_GAP / 2.);
}

pub fn menu_divider(ui: &mut Ui) {
    divider(ui, theme::ROW_GAP);
}

fn divider(ui: &mut Ui, inset: f32) {
    gap(ui, inset);
    let y = ui.cursor().top();
    ui.painter().hline(ui.available_rect_before_wrap().x_range(), y, Stroke::new(1.0, pal(ui).separator));
    ui.add_space(inset);
}

pub fn divided_section(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    panel_divider(ui);
    heading_text(ui, title);
    add(ui);
}

pub fn disclosure(title: impl Into<egui::WidgetText>) -> egui::CollapsingHeader {
    egui::CollapsingHeader::new(title).icon(|ui, openness, response| {
        let color = if response.hovered() || response.has_focus() { pal(ui).text } else { pal(ui).secondary };
        Icon::AngleRight.paint_rotated(
            ui,
            response.rect.center(),
            12.0,
            color,
            openness * std::f32::consts::FRAC_PI_2,
        );
    })
}

/// Headless snapshot requests, set only by `snapshot::render`.
fn snapshot_request(ui: &Ui) -> Option<String> {
    ui.ctx().data(|d| d.get_temp::<String>(egui::Id::new("snapshot-menu-request")))
}

pub(super) fn snapshot_claim(ui: &Ui, name: &str) -> bool {
    if ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new("snapshot-menu-used")).unwrap_or(false)) {
        return false;
    }
    let claimed = snapshot_request(ui).as_deref() == Some(name);
    if claimed {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("snapshot-menu-used"), true));
    }
    claimed
}

/// Shared geometry for every dropdown menu, popup and combo-box list.
pub const MENU_W: f32 = 280.0;
pub const MENU_SUB_W: f32 = 220.0;
pub const CONTEXT_MENU_W: f32 = 220.0;
pub const MENU_INSET: i8 = 6;
const MENU_ROW: f32 = 26.;
const MENU_GAP: f32 = 2.;

pub fn menu_frame(ui: &Ui) -> egui::Frame {
    egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(MENU_INSET))
}

/// Keep the popup and its list on the same inset.
/// The area bounds include the popup frame's 1 pt stroke per side.
pub fn menu_contents(ui: &mut Ui, outer_width: f32) {
    ui.set_width((outer_width - 2.0 * f32::from(MENU_INSET) - 2.0).max(0.0));
    ui.spacing_mut().menu_margin = egui::Margin::same(MENU_INSET);
    ui.spacing_mut().item_spacing = vec2(theme::ROW_GAP, MENU_GAP);
}

pub fn menu_popup<'a>(ui: &Ui, response: &'a Response) -> egui::Popup<'a> {
    egui::Popup::menu(response)
        .style(egui::style::StyleModifier::default())
        .frame(menu_frame(ui))
        .gap(theme::DETAIL_GAP)
}

/// A click-opened menu with an explicit outer width, matching `menu_contents`.
pub fn menu_popup_sized<'a>(ui: &Ui, response: &'a Response, outer_width: f32) -> egui::Popup<'a> {
    menu_popup(ui, response).width(outer_width - 2.0)
}

pub fn context_menu<'a>(ui: &Ui, response: &'a Response) -> egui::Popup<'a> {
    egui::Popup::context_menu(response)
        .style(egui::style::StyleModifier::default())
        .frame(menu_frame(ui))
        .gap(0.0)
        .width(CONTEXT_MENU_W - 2.0)
}

pub fn context_menu_with_id<'a>(ui: &Ui, response: &'a Response, id: egui::Id) -> egui::Popup<'a> {
    context_menu(ui, response).id(id)
}

/// Right-click menu for a row inside another popup. It keeps its own open
/// state instead of using egui's single popup slot, so opening it does not
/// replace the surrounding dropdown.
pub fn nested_context_menu(ui: &Ui, response: &Response, id: egui::Id, add: impl FnOnce(&mut Ui)) {
    let ctx = ui.ctx().clone();
    let pass = ctx.cumulative_pass_nr();
    let pos = if response.secondary_clicked() {
        ctx.pointer_hover_pos().unwrap_or(response.rect.left_top())
    } else {
        // A closed parent must not restore a stale context menu when reopened.
        let Some((last, pos)) = ctx.data(|d| d.get_temp::<(u64, egui::Pos2)>(id)) else { return };
        if last + 1 < pass { return; }
        pos
    };
    let mut is_open = true;
    let out = egui::Popup::new(id, ctx.clone(), egui::PopupAnchor::Position(pos), ui.layer_id())
        .kind(egui::PopupKind::Menu)
        .layout(egui::Layout::top_down_justified(egui::Align::Min))
        .align(egui::RectAlign::TOP_START)
        .style(egui::style::StyleModifier::default())
        .frame(menu_frame(ui))
        .gap(0.0)
        .width(CONTEXT_MENU_W - 2.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .open_bool(&mut is_open)
        .show(|ui| {
            menu_contents(ui, CONTEXT_MENU_W);
            add(ui);
        });
    if out.is_none() || !is_open {
        ctx.data_mut(|d| d.remove::<(u64, egui::Pos2)>(id));
    } else {
        ctx.data_mut(|d| d.insert_temp(id, (pass, pos)));
    }
}

pub fn menu_heading(ui: &mut Ui, title: &str) {
    let p = pal(ui);
    ui.label(theme::text(theme::TypeRole::Heading, title, p.text));
    gap(ui, theme::ROW_GAP);
}

pub fn menu_section(ui: &mut Ui, title: &str) -> Response {
    let p = pal(ui);
    let label = ui.label(
        theme::text(theme::TypeRole::SmallLabel, title, p.secondary),
    );
    gap(ui, theme::ROW_GAP);
    label
}

fn menu_popup_style() -> egui::style::StyleModifier {
    egui::style::StyleModifier::new(|style| {
        style.spacing.menu_margin = egui::Margin::same(MENU_INSET);
        style.spacing.item_spacing = vec2(theme::ROW_GAP, MENU_GAP);
    })
}

pub(super) fn chevron(ui: &Ui, center: egui::Pos2, size: f32, color: Color32, open: bool) {
    if open {
        Icon::AngleDown.paint_rotated(ui, center, size, color, std::f32::consts::PI);
    } else {
        Icon::AngleDown.paint(ui, center, size, color);
    }
}

/// Combo boxes use the same Chunk chevron as every other disclosure.
pub fn combo_box(
    ui: &Ui,
    id: &'static str,
    width: f32,
    selected: impl Into<egui::WidgetText>,
) -> egui::ComboBox {
    if snapshot_claim(ui, &format!("combo:{id}")) {
        let button_id = ui.make_persistent_id(egui::IdSalt::new(id));
        egui::Popup::open_id(ui.ctx(), button_id.with("popup"));
    }
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(selected)
        .popup_style(menu_popup_style())
        .icon(|ui, rect, visuals, open| chevron(ui, rect.center(), 12.0, visuals.fg_stroke.color, open))
}

/// Label on the left, control on the right.
pub fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    control_row(ui, label, theme::CONTROL_H, |ui| {
        ui.spacing_mut().interact_size.y = theme::CONTROL_H;
        add(ui);
    });
}

fn control_row_styled(ui: &mut Ui, label: &str, height: f32, role: theme::TypeRole, color: Color32, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(ui.available_width(), height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.label(theme::text(role, label, color));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
}

pub fn control_row(ui: &mut Ui, label: &str, height: f32, add: impl FnOnce(&mut Ui)) {
    control_row_styled(ui, label, height, theme::TypeRole::Body, pal(ui).text, add);
}

pub fn metadata_row(ui: &mut Ui, label: &str, height: f32, add: impl FnOnce(&mut Ui)) {
    control_row_styled(ui, label, height, theme::TypeRole::SmallLabel, pal(ui).secondary, add);
}

pub fn small_label(ui: &mut Ui, text: &str) -> Response {
    ui.label(theme::text(theme::TypeRole::SmallLabel, text, pal(ui).secondary))
}

#[derive(Clone, Copy, PartialEq)]
enum TextButtonKind {
    Flat,
    Quiet,
    Menu,
    MenuControl,
    MenuIcon,
    IconText,
    Toggle,
}

/// Flat toolbar and toggle buttons keep exactly the same bounds in every state.
/// Unlike `Button::selectable` or `frame_when_inactive(false)`, hover only
/// changes paint, never the frame geometry.
fn text_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<Icon>,
    selected: bool,
    enabled: bool,
    width: f32,
    height: f32,
    kind: TextButtonKind,
) -> Response {
    let enabled = enabled && ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(
        vec2(width, height),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let response = hand(response, enabled);
    // Popup state controls the arrow independently of the button's fill.
    let disclosure_open = selected != response.clicked();
    let selected = selected && !matches!(icon, Some(Icon::AngleDown));
    if kind != TextButtonKind::MenuControl {
        response.widget_info(|| match kind {
            TextButtonKind::Toggle => egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, selected, label),
            TextButtonKind::IconText | TextButtonKind::Quiet | TextButtonKind::MenuIcon => {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label)
            }
            TextButtonKind::MenuControl => unreachable!(),
            _ => egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, selected, label),
        });
    }
    let p = pal(ui);
    let menu = matches!(kind, TextButtonKind::Menu | TextButtonKind::MenuControl | TextButtonKind::MenuIcon);
    let leading_icon = matches!(kind, TextButtonKind::IconText | TextButtonKind::Toggle | TextButtonKind::MenuIcon);
    let fill = if !enabled {
        Color32::TRANSPARENT
    } else if selected && (menu || kind == TextButtonKind::Toggle) {
        // A selected menu row reads stronger than hover, like a checked toggle.
        p.pressed
    } else if selected {
        theme::accent()
    } else if response.is_pointer_button_down_on() {
        p.pressed
    } else if response.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    if fill != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, CornerRadius::same(6), fill);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(rect, 6, Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
    }
    let color = if !enabled && menu {
        p.secondary
    } else if !enabled {
        p.tertiary
    } else if selected && kind == TextButtonKind::Toggle {
        p.text
    } else if selected && !menu {
        theme::ON_YELLOW
    } else if kind == TextButtonKind::Quiet || (leading_icon && kind != TextButtonKind::MenuIcon) {
        if response.hovered() { p.text } else { p.secondary }
    } else {
        p.text
    };
    let icon_room = if leading_icon {
        0.0
    } else if icon.is_some() || menu {
        20.0
    } else {
        0.0
    };
    let left = rect.left() + 8.0 + if leading_icon { 20.0 } else { 0.0 };
    let max_width = (rect.right() - 8.0 - icon_room - left).max(0.0);
    let mut job = theme::singleline_job(theme::TypeRole::Button, label, color);
    job.wrap.max_width = max_width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    let at = egui::pos2(left, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, color);
    if let Some(icon) = icon {
        let center = if leading_icon {
            egui::pos2(rect.left() + 16.0, rect.center().y)
        } else {
            egui::pos2(rect.right() - 16.0, rect.center().y)
        };
        let size = if matches!(icon, Icon::AngleDown | Icon::AngleRight) { 12.0 } else { 16.0 };
        if matches!(icon, Icon::AngleDown) {
            chevron(ui, center, size, color, disclosure_open);
        } else {
            icon.paint(ui, center, size, color);
        }
    } else if kind == TextButtonKind::Menu && selected {
        Icon::Checkmark.paint(ui, egui::pos2(rect.right() - 14.0, rect.center().y), 12.0, p.accent_text);
    }
    response
}

fn label_width_for_role(ui: &Ui, label: &str, role: theme::TypeRole) -> f32 {
    ui.painter()
        .layout_no_wrap(label.to_owned(), role.font(), pal(ui).text)
        .size()
        .x
}

fn label_width(ui: &Ui, label: &str) -> f32 {
    label_width_for_role(ui, label, theme::TypeRole::Button)
}

pub(super) fn button_width(ui: &Ui, label: &str, has_icon: bool) -> f32 {
    label_width(ui, label) + 16.0 + if has_icon { 20.0 } else { 0.0 }
}

const TOOL_PAD: f32 = 8.0;
const TOOL_ICON_SIZE: f32 = 16.0;
const TOOL_LABEL_X: f32 = 32.0;
const TOOL_CHEVRON_SIZE: f32 = 12.0;
const TOOL_MENU_CHROME: f32 = 36.0;
const TOOL_MENU_MIN_WIDTH: f32 = 2.0 * TOOL_PAD + TOOL_CHEVRON_SIZE;

/// Width of the toolbar button used by the timeline and the editor title bar.
pub(super) fn tool_button_width(ui: &Ui, label: &str) -> f32 {
    label_width(ui, label) + TOOL_LABEL_X + TOOL_PAD
}

/// Paint the shared icon-and-label content inside an existing button rect.
pub(super) fn paint_tool_button(ui: &Ui, rect: egui::Rect, icon: Icon, label: &str, icon_tint: Option<Color32>, color: Color32) {
    icon.paint(ui, pos2(rect.left() + TOOL_ICON_SIZE, rect.center().y), TOOL_ICON_SIZE, icon_tint.unwrap_or(color));
    ui.painter().text(
        pos2(rect.left() + TOOL_LABEL_X, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        theme::TypeRole::Button.font(),
        color,
    );
}

/// The shared toolbar action: 30 pt high, 16 pt icon at 16 pt, label at 32 pt,
/// and 8 pt padding on the outside. `icon_tint` is used for the record dot.
pub(super) fn tool_button(ui: &mut Ui, icon: Icon, label: &str, icon_tint: Option<Color32>) -> Response {
    let width = tool_button_width(ui, label);
    symbol_button(ui, label, true, vec2(width, theme::CONTROL_H), true, |ui, center, color| {
        let rect = egui::Rect::from_center_size(center, vec2(width, theme::CONTROL_H));
        paint_tool_button(ui, rect, icon, label, icon_tint, color);
    })
}

/// A trailing-chevron toolbar button. Returns the response and whether the
/// label was elided to fit `max_width`. The label yields before the chevron,
/// and neither paint nor allocation exceeds the supplied width.
pub(super) fn tool_menu_button(ui: &mut Ui, label: &str, max_width: f32, selected: bool) -> (Response, bool) {
    let title = |s: &str| theme::singleline_job(theme::TypeRole::PrimaryButton, s, pal(ui).text);
    let natural = ui.painter().layout_job(title(label));
    let natural_width = natural.size().x + TOOL_MENU_CHROME;
    let width = natural_width.min(max_width.max(0.0));
    let elided = !label.is_empty() && natural_width > width;
    let room = width - TOOL_MENU_CHROME;
    let galley = if !elided {
        Some(natural)
    } else if room >= ui.painter().layout_job(title("…")).size().x {
        let mut job = title(label);
        job.wrap.max_width = room;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        Some(ui.painter().layout_job(job))
    } else {
        None
    };
    let response = symbol_button_state(ui, label, true, vec2(width, theme::TOOLBAR_BUTTON), true, Some(selected), |ui, center, color, open| {
        let rect = egui::Rect::from_center_size(center, vec2(width, theme::TOOLBAR_BUTTON));
        if let Some(galley) = galley && galley.size().x <= room + 0.01 {
            ui.painter().galley(pos2(rect.left() + TOOL_PAD, center.y - galley.size().y / 2.0), galley, pal(ui).text);
        }
        let chevron_size = TOOL_CHEVRON_SIZE.min(width);
        let chevron_pad = if width >= TOOL_MENU_MIN_WIDTH {
            TOOL_PAD
        } else {
            ((width - chevron_size) / 2.0).max(0.0)
        };
        if chevron_size > 0.0 {
            chevron(
                ui,
                pos2(rect.right() - chevron_pad - chevron_size / 2.0, center.y),
                chevron_size,
                color,
                open,
            );
        }
    });
    (response, elided)
}

/// A borderless button with an optional trailing Chunk icon.
pub fn flat_button(ui: &mut Ui, label: &str, icon: Option<Icon>, selected: bool) -> Response {
    let width = button_width(ui, label, icon.is_some());
    text_button(ui, label, icon, selected, true, width, theme::CONTROL_H, TextButtonKind::Flat)
}

/// Tertiary action: discoverable, but quieter than the document and primary action.
pub fn flat_button_quiet(ui: &mut Ui, label: &str, icon: Option<Icon>, selected: bool) -> Response {
    let width = button_width(ui, label, icon.is_some());
    text_button(ui, label, icon, selected, true, width, theme::CONTROL_H, TextButtonKind::Quiet)
}

/// Flat button with fixed bounds, for the precisely laid out recording strip.
pub fn flat_button_sized(ui: &mut Ui, label: &str, icon: Option<Icon>, selected: bool, size: egui::Vec2) -> Response {
    text_button(ui, label, icon, selected, true, size.x, size.y, TextButtonKind::Flat)
}

/// A full-width menu row with a stable hover frame and a Chunk checkmark.
pub fn menu_item(ui: &mut Ui, label: &str, selected: bool) -> Response {
    menu_item_enabled(ui, label, selected, true)
}

pub fn menu_item_enabled(ui: &mut Ui, label: &str, selected: bool, enabled: bool) -> Response {
    let available = ui.available_width();
    let width = if available.is_finite() { available.max(140.0) } else { 140.0 };
    text_button(ui, label, None, selected, enabled, width, MENU_ROW, TextButtonKind::Menu)
}

/// A full-width menu action with a leading Chunk icon.
pub fn menu_icon_item(ui: &mut Ui, label: &str, icon: Icon) -> Response {
    menu_icon_item_enabled(ui, label, icon, true)
}

pub fn menu_icon_item_enabled(ui: &mut Ui, label: &str, icon: Icon, enabled: bool) -> Response {
    let available = ui.available_width();
    let width = if available.is_finite() { available.max(140.0) } else { 140.0 };
    text_button(ui, label, Some(icon), false, enabled, width, MENU_ROW, TextButtonKind::MenuIcon)
}

/// A menu row which opens another menu, with a Chunk trailing chevron.
pub fn menu_button(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) -> Response {
    menu_button_sized(ui, label, MENU_SUB_W, add)
}

pub fn menu_button_sized(ui: &mut Ui, label: &str, outer_width: f32, add: impl FnOnce(&mut Ui)) -> Response {
    let available = ui.available_width();
    let width = if available.is_finite() { available.max(140.0) } else { 140.0 };
    let response = text_button(
        ui,
        label,
        Some(Icon::AngleRight),
        false,
        true,
        width,
        MENU_ROW,
        TextButtonKind::Menu,
    );
    use egui::containers::menu::{MenuConfig, MenuState, SubMenu};
    let submenu_id = SubMenu::id_from_widget_id(response.id);
    if snapshot_claim(ui, &format!("submenu:{label}")) {
        // MenuState drops an open item that wasn't shown last pass; mark it
        // shown this pass so the snapshot can open it before it has ever been drawn.
        MenuState::mark_shown(ui.ctx(), submenu_id);
        MenuState::from_ui(ui, |state, _| state.open_item = Some(submenu_id));
    }
    SubMenu::new()
        .config(MenuConfig::new().style(menu_popup_style()))
        .show(ui, &response, |ui| {
            menu_contents(ui, outer_width);
            add(ui);
        });
    response
}

/// Select a menu value without egui's state-dependent selectable-label frame.
pub fn selectable_value<T: PartialEq>(ui: &mut Ui, current: &mut T, value: T, label: &str) -> Response {
    let selected = *current == value;
    let mut response = menu_item(ui, label, selected);
    if response.clicked() {
        *current = value;
        response.mark_changed();
    }
    response
}

fn menu_control_row(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let available = ui.available_width();
    let width = if available.is_finite() { available.max(140.0) } else { 140.0 };
    text_button(ui, label, None, selected, true, width, MENU_ROW, TextButtonKind::MenuControl)
}

/// Mutually exclusive menu choice with a radio affordance, not a checkmark.
pub fn menu_radio<T: PartialEq + Copy>(ui: &mut Ui, label: &str, current: &mut T, value: T) -> Response {
    let selected = *current == value;
    let mut response = menu_control_row(ui, label, selected);
    let p = pal(ui);
    let center = response.rect.right_center() - vec2(16.0, 0.0);
    let color = if selected { p.accent_line } else { p.tertiary };
    ui.painter().circle_stroke(center, 6.0, Stroke::new(1.5, color));
    if selected {
        ui.painter().circle_filled(center, 3.0, color);
    }
    if response.clicked() && !selected {
        *current = value;
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, ui.is_enabled(), *current == value, label));
    response
}

/// Independent menu setting with a stable checkbox in the same trailing column.
pub fn menu_checkbox(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    let mut response = menu_control_row(ui, label, *on);
    let p = pal(ui);
    let center = response.rect.right_center() - vec2(16.0, 0.0);
    let rect = egui::Rect::from_center_size(center, vec2(16.0, 16.0));
    if *on {
        ui.painter().rect_filled(rect, 4, theme::accent());
    }
    let color = if *on { p.accent_line } else { p.tertiary };
    ui.painter().rect_stroke(rect, 4, Stroke::new(1.5, color), egui::StrokeKind::Inside);
    if *on {
        Icon::Checkmark.paint(ui, center, 12.0, theme::ON_YELLOW);
    }
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, label));
    response
}

/// A checked toggle keeps the same label and footprint as its unchecked state.
pub fn icon_text_button(ui: &mut Ui, icon: Icon, label: &str, checked: Option<bool>) -> Response {
    let width = button_width(ui, label, true);
    let kind = if checked.is_some() { TextButtonKind::Toggle } else { TextButtonKind::IconText };
    let selected = checked.unwrap_or(false);
    text_button(ui, label, Some(icon), selected, true, width, theme::CONTROL_H, kind)
}

/// The bar spans the hit area. Only the thumb center travels a shorter distance.
pub(super) fn slider_geometry(track: egui::Rect) -> (egui::Rect, egui::Rangef) {
    let rail = egui::Rect::from_center_size(track.center(), vec2(track.width(), theme::SLIDER_RAIL_H));
    let travel = rail.x_range().shrink(theme::SLIDER_KNOB_W.min(rail.width()) / 2.);
    (rail, travel)
}

fn slider_background_id() -> egui::Id {
    egui::Id::new("compact-slider-background")
}

/// Set the exact panel color used when repainting a compact slider track.
pub fn set_slider_background(ui: &Ui, color: Color32) {
    ui.data_mut(|data| data.insert_temp(slider_background_id(), color));
}

fn slider_background(ui: &Ui) -> Color32 {
    ui.data(|data| data.get_temp::<Color32>(slider_background_id()))
        .unwrap_or_else(|| pal(ui).inspector)
}

/// Repaint only the track with AppKit mini-slider proportions. egui retains
/// value editing, keyboard handling and the full 30 pt interaction rectangle.
pub fn repaint_compact_slider(
    ui: &Ui,
    response: &egui::Response,
    value: f64,
    range: std::ops::RangeInclusive<f64>,
    logarithmic: bool,
    track_width: f32,
    dotted: bool,
) {
    let track_width = track_width.min(response.rect.width());
    let track = egui::Rect::from_min_size(
        response.rect.min,
        vec2(track_width, response.rect.height()),
    );
    let painter = ui.painter();
    painter.rect_filled(track, 0.0, slider_background(ui));
    let center_y = track.center().y;
    let (rail, travel) = slider_geometry(track);
    painter.rect_filled(rail, theme::SLIDER_RAIL_H / 2.0, ui.visuals().widgets.inactive.bg_fill);

    let (min, max) = (*range.start(), *range.end());
    let fraction = if min == max {
        0.5
    } else if value <= min {
        0.0
    } else if value >= max {
        1.0
    } else if logarithmic && min > 0.0 {
        (value.log10() - min.log10()) / (max.log10() - min.log10())
    } else {
        (value - min) / (max - min)
    };
    let fraction = fraction.clamp(0.0, 1.0) as f32;
    let x = egui::lerp(travel, fraction);
    if fraction > 0.0 && min != max {
        let active = rail.with_max_x(x);
        painter.rect_filled(active, theme::SLIDER_RAIL_H / 2.0, ui.visuals().selection.bg_fill);
    }

    if dotted && min != max {
        let count = ((max - min).round() as usize + 1).clamp(2, 13);
        for index in 0..count {
            let dot_fraction = index as f32 / (count - 1) as f32;
            let dot_x = egui::lerp(travel, dot_fraction);
            let color = if dot_fraction <= fraction { slider_background(ui) } else { pal(ui).tertiary };
            painter.circle_filled(egui::pos2(dot_x, center_y), 1.5, color);
        }
    }

    let knob = egui::Rect::from_center_size(egui::pos2(x, center_y), vec2(theme::SLIDER_KNOB_W, theme::SLIDER_KNOB_H));
    if ui.is_enabled() {
        painter.add(
            egui::epaint::Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: Color32::from_black_alpha(45),
            }
            .as_shape(knob, CornerRadius::same(6)),
        );
    }
    let color = if !ui.is_enabled() {
        pal(ui).tertiary
    } else if ui.visuals().dark_mode {
        Color32::from_rgb(0xf2, 0xf2, 0xf4)
    } else {
        Color32::WHITE
    };
    painter.rect_filled(knob, CornerRadius::same(6), color);
    if response.has_focus() {
        painter.rect_stroke(track.expand(2.0), CornerRadius::same(4), Stroke::new(1.0, pal(ui).accent_line), egui::StrokeKind::Outside);
    }
}

/// A labelled slider; returns true when changed.
pub fn slider(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, suffix: &str) -> bool {
    slider_impl(ui, label, v, range, suffix, 0., true)
}

pub fn stepped_slider(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, suffix: &str, step: f64) -> bool {
    slider_impl(ui, label, v, range, suffix, step, true)
}

/// A labelled slider without a numeric value field.
pub fn compact_slider(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, step: f64) -> bool {
    slider_impl(ui, label, v, range, "", step, false)
}

fn slider_impl(ui: &mut Ui, label: &str, v: &mut f64, range: std::ops::RangeInclusive<f64>, suffix: &str, step: f64, show_value: bool) -> bool {
    let mut changed = false;
    let label_width = ui.painter().layout_no_wrap(label.to_owned(), theme::TypeRole::Body.font(), pal(ui).text).size().x;
    let available = ui.available_width() - label_width - theme::ROW_GAP;
    let width = available.clamp(126.0, theme::PROPERTY_W);
    control_row(ui, label, theme::PROPERTY_H, |ui| {
        let spacing = ui.spacing_mut();
        spacing.interact_size = vec2(if show_value { theme::VALUE_W } else { 0.0 }, theme::PROPERTY_H);
        spacing.item_spacing.x = theme::ROW_GAP;
        spacing.slider_width = if show_value { width - theme::VALUE_W - theme::ROW_GAP } else { width };
        spacing.slider_rail_height = theme::SLIDER_RAIL_H;
        spacing.button_padding.x = theme::DETAIL_GAP;
        let track_width = spacing.slider_width;
        // Opening a panel must preserve values between slider increments.
        let line = pal(ui).accent_line;
        let selection = &mut ui.visuals_mut().selection;
        selection.bg_fill = line;
        if line != theme::YELLOW {
            selection.stroke.color = Color32::WHITE;
        }
        let value_range = range.clone();
        let slider = egui::Slider::new(v, range)
            .clamping(egui::SliderClamping::Edits)
            .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: theme::SLIDER_KNOB_ASPECT });
        let slider = if show_value { slider } else { slider.show_value(false) };
        // Anchor the pair on the right, with the track before the editable value.
        let r = ui.allocate_ui_with_layout(vec2(width, theme::PROPERTY_H), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(
                (if step > 0. { slider.step_by(step) } else { slider })
                    .suffix(suffix)
                    .max_decimals(2)
                    .custom_formatter(|n, _| format!("{n:.2}").trim_end_matches('0').trim_end_matches('.').to_owned())
                    .trailing_fill(true),
            )
        }).inner;
        repaint_compact_slider(ui, &r, *v, value_range, false, track_width, !show_value);
        changed = r.changed();
    });
    changed
}

/// Keep the track compact while giving the switch a full-height target.
pub fn switch(ui: &mut Ui, label: &str, on: &mut bool) -> Response {
    let (target, mut resp) = ui.allocate_exact_size(vec2(36.0, theme::CONTROL_H), Sense::click());
    let rect = egui::Rect::from_center_size(target.center(), vec2(34.0, 20.0));
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, label));
    let t = ui.ctx().animate_bool(resp.id, *on);
    let p = pal(ui);
    let off = if ui.visuals().dark_mode { Color32::from_rgb(0x4a, 0x4a, 0x4d) } else { Color32::from_rgb(0xd9, 0xd9, 0xdc) };
    let bg = lerp_color(off, theme::accent(), t);
    ui.painter().rect_filled(rect, 10, bg);
    let edge = if *on && !ui.visuals().dark_mode { p.accent_line } else { p.control_border };
    ui.painter().rect_stroke(rect, 10, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), 12, Stroke::new(1.5, p.text), egui::StrokeKind::Outside);
    }
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    ui.painter().circle(egui::pos2(x, rect.center().y), 8.0, lerp_color(Color32::WHITE, theme::ON_YELLOW, t), Stroke::new(0.5, p.control_border));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Label + switch on one row.
pub fn toggle_row(ui: &mut Ui, label: &str, on: &mut bool) -> bool {
    let mut changed = false;
    control_row(ui, label, theme::CONTROL_H, |ui| changed = switch(ui, label, on).changed());
    changed
}

pub fn gradient_polygon(painter: &egui::Painter, points: [egui::Pos2; 4], near: Color32, far: Color32) {
    let mut mesh = egui::Mesh::default();
    for (point, color) in points.into_iter().zip([near, far, far, near]) {
        mesh.colored_vertex(point, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press_key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn pointer_button(pos: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn render_compact_slider(ctx: &egui::Context, value: &mut f64, track_rect: &mut egui::Rect, events: Vec<egui::Event>) -> egui::FullOutput {
        crate::app::test_frame(ctx,
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(120.0, 40.0))),
                events,
                ..Default::default()
            },
            |ui| {
                ui.spacing_mut().slider_width = 96.0;
                ui.spacing_mut().slider_rail_height = theme::SLIDER_RAIL_H;
                let response = ui.add(
                    egui::Slider::new(value, 0.0..=1.0)
                        .show_value(false)
                        .trailing_fill(false)
                        .handle_shape(egui::style::HandleShape::Rect { aspect_ratio: theme::SLIDER_KNOB_ASPECT }),
                );
                *track_rect = response.rect;
                repaint_compact_slider(ui, &response, *value, 0.0..=1.0, false, 96.0, false);
                assert!(response.interact_rect.height() >= theme::CONTROL_H);
            },
        )
    }

    #[test]
    fn title_bar_and_timeline_button_metrics() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut tool_rect = None;
        let mut menu_rect = None;
        let mut primary_rect = None;
        let mut menu_elided = true;
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 100.0))),
            ..Default::default()
        }, |ui| {
            tool_rect = Some(tool_button(ui, Icon::Scissors, "Split", None).rect);
            let (response, elided) = tool_menu_button(ui, "Legacy clamp", 400.0, false);
            menu_rect = Some(response.rect);
            menu_elided = elided;
            primary_rect = Some(primary_tool_button(ui, "Export").rect);
        });
        let text = |label: &str| output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == label => Some(t),
            _ => None,
        }).unwrap();
        let icon = |icon: Icon| {
            let id = egui::Id::new(("chunk-icon", icon.slug()));
            let texture = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap();
            output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Mesh(m) if m.texture_id == texture.id() => Some(m.calc_bounds()),
                _ => None,
            }).unwrap()
        };

        let tool = tool_rect.unwrap();
        let split = text("Split");
        assert_eq!(tool.size(), vec2(split.galley.size().x + 40.0, theme::CONTROL_H));
        assert_eq!(split.pos.x - tool.left(), 32.0);
        assert_eq!(tool.right() - (split.pos.x + split.galley.size().x), 8.0);
        assert_eq!(split.galley.job.sections[0].format.font_id.family, theme::TypeRole::Button.font().family);
        let scissors = icon(Icon::Scissors);
        assert_eq!(scissors.center().x - tool.left(), 16.0);
        assert_eq!(scissors.width(), 16.0);

        let menu = menu_rect.unwrap();
        let title = text("Legacy clamp");
        let chevron = icon(Icon::AngleDown);
        assert!(!menu_elided);
        assert_eq!(menu.size(), vec2(title.galley.size().x + 36.0, theme::TOOLBAR_BUTTON));
        assert_eq!(title.pos.x - menu.left(), 8.0);
        assert_eq!(chevron.center().x, menu.right() - 14.0);
        assert_eq!(chevron.width(), 12.0);
        assert_eq!(chevron.left() - (title.pos.x + title.galley.size().x), 8.0);
        assert_eq!(menu.right() - chevron.right(), 8.0);

        let primary = primary_rect.unwrap();
        let export = text("Export");
        assert_eq!(primary.size(), vec2(export.galley.size().x + 32.0, theme::TOOLBAR_BUTTON));
        assert!((export.pos.x - primary.left() - 16.0).abs() < 0.01);
        assert_eq!(export.galley.job.sections[0].format.font_id.family, theme::TypeRole::PrimaryButton.font().family);
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(rect) if rect.rect == primary && rect.fill == theme::accent())));
    }

    #[test]
    fn menu_chevrons_flip_on_open_and_close() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let id = egui::Id::new("chevron-test");
        let render = |events| {
            let out = crate::app::test_frame(&ctx, egui::RawInput { events, ..Default::default() }, |ui| {
                let open = egui::Popup::is_id_open(ui.ctx(), id);
                let (button, _) = tool_menu_button(ui, "Recordings", 200., open);
                menu_popup(ui, &button).id(id).show(|ui| { ui.label("Recent"); });
            });
            let texture = ctx.data(|d| d.get_temp::<egui::TextureHandle>(
                egui::Id::new(("chunk-icon", Icon::AngleDown.slug())),
            )).unwrap();
            out.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Mesh(m) if m.texture_id == texture.id() => {
                    let top = m.vertices.iter().find(|v| v.uv == egui::Pos2::ZERO).unwrap();
                    Some(top.pos.y > m.calc_bounds().center().y)
                }
                _ => None,
            }).unwrap()
        };
        assert!(!render(vec![]));
        let pos = pos2(12., 15.);
        for open in [true, false] {
            render(vec![egui::Event::PointerMoved(pos), pointer_button(pos, true)]);
            assert_eq!(render(vec![pointer_button(pos, false)]), open);
            assert_eq!(egui::Popup::is_id_open(&ctx, id), open);
            assert_eq!(render(vec![]), open);
        }
    }

    #[test]
    fn toolbar_menu_button_elides_without_losing_chevron_padding() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let label = "A very long recording title that needs elision";
        for max_width in [120.0, 48.0, 40.0, 37.0, 20.0, 8.0] {
            let mut button = None;
            let mut returned_elided = false;
            let mut ellipsis_width = 0.0;
            let output = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 100.0))),
                ..Default::default()
            }, |ui| {
                ellipsis_width = ui.painter().layout_job(theme::singleline_job(theme::TypeRole::PrimaryButton, "…", pal(ui).text)).size().x;
                let (response, elided) = tool_menu_button(ui, label, max_width, false);
                button = Some(response.rect);
                returned_elided = elided;
            });
            let rect = button.unwrap();
            let texture = ctx.data(|data| data.get_temp::<egui::TextureHandle>(
                egui::Id::new(("chunk-icon", Icon::AngleDown.slug())),
            )).unwrap();
            let chevron = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id == texture.id() => Some(mesh.calc_bounds()),
                _ => None,
            }).unwrap();
            assert!(returned_elided, "max width {max_width}");
            assert_eq!(rect.width(), max_width);
            assert_eq!(rect.height(), theme::TOOLBAR_BUTTON);
            assert!(chevron.left() >= rect.left() - 0.01 && chevron.right() <= rect.right() + 0.01,
                "chevron escaped {rect:?} at {max_width}: {chevron:?}");
            if max_width >= TOOL_MENU_MIN_WIDTH {
                assert_eq!(chevron.width(), TOOL_CHEVRON_SIZE);
                assert_eq!(chevron.right(), rect.right() - TOOL_PAD);
            }

            let title = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                _ => None,
            });
            let label_room = max_width - TOOL_MENU_CHROME;
            if label_room + 0.01 < ellipsis_width {
                assert!(title.is_none(), "label painted without room for an ellipsis at {max_width}");
            }
            if let Some(title) = title {
                let last = title.galley.rows.last().and_then(|row| row.row.glyphs.last()).map(|glyph| glyph.chr);
                assert!(title.galley.elided);
                assert_eq!(last, Some('…'));
                assert_eq!(title.pos.x, rect.left() + TOOL_PAD);
                assert!(title.galley.size().x <= label_room + 0.01);
                assert!(title.pos.x + title.galley.size().x + TOOL_PAD <= chevron.left() + 0.01);
            }
        }
    }

    #[test]
    fn toolbar_buttons_keep_quiet_hover_pressed_and_open_paint() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let render = |events, selected| {
            let mut tool = None;
            let mut menu = None;
            let output = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 100.0))),
                events,
                ..Default::default()
            }, |ui| {
                tool = Some(tool_button(ui, Icon::Scissors, "Split", None).rect);
                menu = Some(tool_menu_button(ui, "Recordings", 400.0, selected).0.rect);
            });
            (output, tool.unwrap(), menu.unwrap())
        };
        let (idle, tool, menu) = render(vec![], false);
        let pos = tool.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let (hovered, hovered_tool, _) = render(vec![egui::Event::PointerMoved(pos)], false);
        let (pressed, pressed_tool, _) = render(vec![egui::Event::PointerMoved(pos), button(true)], false);
        let (open, _, open_menu) = render(vec![], true);
        assert_eq!((hovered_tool.min, hovered_tool.max), (tool.min, tool.max));
        assert_eq!((pressed_tool.min, pressed_tool.max), (tool.min, tool.max));
        assert_eq!((open_menu.min, open_menu.max), (menu.min, menu.max));
        let p = theme::palette(false);
        let fill = |output: &egui::FullOutput, rect: egui::Rect| output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(shape) if shape.rect == rect => Some(shape.fill),
            _ => None,
        });
        assert_eq!(fill(&idle, tool), None);
        assert_eq!(fill(&hovered, tool), Some(p.hover));
        assert_eq!(fill(&pressed, tool), Some(p.pressed));
        assert_eq!(fill(&open, menu), Some(p.pressed));

        let _ = render(vec![button(false)], false);
        let menu_pos = menu.center();
        let menu_click = |pressed| egui::Event::PointerButton {
            pos: menu_pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = render(vec![egui::Event::PointerMoved(menu_pos), menu_click(true)], false);
        let (opening, _, opening_menu) = render(vec![menu_click(false)], false);
        assert_eq!(fill(&opening, opening_menu), Some(p.pressed),
            "the opening release should already use open-menu paint");
    }

    #[test]
    fn inspector_scrollbars_float_without_allocating_width() {
        let ctx = egui::Context::default();
        let _ = crate::app::test_frame(&ctx, Default::default(), |ui| {
            inspector_scroll_style(ui);
            let scroll = ui.spacing().scroll;
            assert!(scroll.floating);
            assert_eq!(scroll.allocated_width(), 0.0);
            assert_eq!(scroll.bar_width, 7.0);
            assert_eq!(scroll.handle_min_length, 24.0);
            assert_eq!(scroll.bar_inner_margin, 4.0);
        });
    }

    #[test]
    fn position_grid_moves_within_available_space_only_on_click() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut point = (0.37, 0.41);
        let mut render = |events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 120.))),
                events,
                ..Default::default()
            };
            let _ = crate::app::test_frame(&ctx, input, |ui| {
                position_picker(ui, "Position", &mut point.0, &mut point.1, (0.8, 0.6));
                assert!(ui.min_rect().width() <= 280.);
            });
            point
        };
        assert_eq!(render(vec![]), (0.37, 0.41));
        for row in 0..3 {
            for col in 0..3 {
                let pos = egui::pos2(126. + 68. * col as f32, 18. + 30. * row as f32);
                let click = |pressed| egui::Event::PointerButton {
                    pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
                };
                render(vec![egui::Event::PointerMoved(pos), click(true)]);
                assert_eq!(render(vec![click(false)]), (0.4 * col as f64, 0.3 * row as f64));
            }
        }
    }

    #[test]
    fn position_editor_drags_to_arbitrary_points_and_clamps_to_the_pad() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        fn render(ctx: &egui::Context, point: &mut (f64, f64), events: Vec<egui::Event>) -> egui::FullOutput {
            crate::app::test_frame(ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 180.))),
                events,
                ..Default::default()
            }, |ui| {
                position_editor(ui, "Position", &mut point.0, &mut point.1, (1.0, 1.0));
                assert!(ui.min_rect().width() <= 281.0);
            })
        }
        let mut point = (0.37, 0.41);
        let output = render(&ctx, &mut point, vec![]);
        for label in ["X", "Y"] {
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.text() == label)));
        }
        let pad = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if (rect.rect.size() - vec2(96.0, 96.0)).length() < 0.01 => Some(rect.rect),
            _ => None,
        }).expect("position pad");
        let bounds = pad.shrink(18.0);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let target = bounds.lerp_inside(vec2(0.23, 0.71));
        let _ = render(&ctx, &mut point, vec![egui::Event::PointerMoved(target), button(target, true)]);
        let _ = render(&ctx, &mut point, vec![button(target, false)]);
        assert!((point.0 - 0.23).abs() < 0.02, "x was {}", point.0);
        assert!((point.1 - 0.71).abs() < 0.02, "y was {}", point.1);

        let outside = egui::pos2(bounds.right() + 40.0, bounds.top() - 40.0);
        let _ = render(&ctx, &mut point, vec![egui::Event::PointerMoved(target), button(target, true)]);
        let _ = render(&ctx, &mut point, vec![egui::Event::PointerMoved(outside)]);
        let _ = render(&ctx, &mut point, vec![button(outside, false)]);
        assert_eq!(point, (1.0, 0.0));
    }

    #[test]
    fn position_widgets_share_surface_and_knob_geometry() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let p = theme::palette(false);
        let mut point = (0.4, 0.6);
        let picker = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 120.))),
            ..Default::default()
        }, |ui| {
            position_picker(ui, "Position", &mut point.0, &mut point.1, (0.8, 0.6));
        });
        let pad = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 180.))),
            ..Default::default()
        }, |ui| position_editor(ui, "Position", &mut point.0, &mut point.1, (1.0, 1.0)));
        let surface = |output: &egui::FullOutput, size: egui::Vec2| output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if (rect.rect.size() - size).length() < 0.01 && rect.stroke.width == 1.0 => {
                Some((rect.corner_radius, rect.stroke))
            }
            _ => None,
        });
        let picker_surface = surface(&picker, vec2(172., 96.)).expect("position grid surface");
        let pad_surface = surface(&pad, vec2(96., 96.)).expect("position pad surface");
        for (radius, stroke) in [picker_surface, pad_surface] {
            assert_eq!(radius, CornerRadius::same(8));
            assert_eq!(stroke.color, p.control_border);
        }
        assert!(picker.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect)
            if rect.rect.size() == vec2(172., 96.) && rect.fill == p.field)));
        let pad_rect = pad.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.rect.size() == vec2(96., 96.) && rect.fill == p.field => Some(rect.rect),
            _ => None,
        }).expect("position pad fill");
        let guide_under_knob = pad_rect.shrink(18.0).center();
        assert!(!pad.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
            if (circle.center - guide_under_knob).length() < 0.01 && circle.radius == 2.5
                && circle.fill == p.secondary)), "guide dot shows through the drag handle");
        for output in [&picker, &pad] {
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
                if circle.radius == 9.0 && circle.fill == theme::accent())));
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
                if circle.radius == 2.5 && circle.fill == theme::ON_YELLOW)));
        }
        assert_eq!(picker.shapes.iter().filter(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
            if circle.radius == Knob::CENTER_RADIUS && circle.fill == p.secondary)).count(), 8);
        let pad_guides = pad.shapes.iter().filter(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
            if circle.radius == 2.5 && circle.fill == p.secondary)).count();
        assert_eq!(pad_guides, 8, "the pad shows quiet guide dots except under the knob");
        assert!(!pad.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
            if circle.radius == 9.0 && circle.fill == p.pressed)), "the pad should not draw full-size idle knobs");
    }

    #[test]
    fn position_and_size_fields_share_gutters_and_fill_the_row() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for width in [super::super::panel::WIDTH, 220.] {
            let output = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 300.))),
                ..Default::default()
            }, |ui| {
                position_and_size_editor(ui, &mut 0.1, &mut 0.2, &mut 0.5, &mut 0.5, 0.1);
            });
            let mut rects = output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(r) => Some(r),
                _ => None,
            });
            let pad = rects.find(|r| r.rect.size() == vec2(width, 172.)).unwrap().rect;
            let fields: Vec<_> = rects.filter(|r| r.rect.height() == theme::CONTROL_H && r.fill.a() == 255)
                .map(|r| r.rect).collect();
            let [x, y, w, h] = fields[..] else { panic!("{fields:?}") };
            assert_eq!(h.left() - w.right(), theme::ROW_GAP);
            assert_eq!(x.left(), pad.left());
            assert_eq!(y.left() - x.right(), theme::ROW_GAP);
            assert_eq!(x.top(), y.top());
            assert_eq!(w.top() - x.bottom(), theme::ROW_GAP);
            assert_eq!(w.left(), pad.left());
            assert_eq!([y.right(), h.right()], [width; 2]);
        }
    }

    #[test]
    fn control_pair_and_camera_shape_rows_use_their_measured_gutters() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut parent_spacing = egui::Vec2::ZERO;
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 80.))),
            ..Default::default()
        }, |ui| {
            ui.spacing_mut().item_spacing = vec2(3., 17.);
            control_pair(ui, |cols| {
                scrub(&mut cols[0], "Width", &mut 0.25, 0.0..=1.0, "%");
                scrub(&mut cols[1], "Height", &mut 0.5, 0.0..=1.0, "%");
            });
            parent_spacing = ui.spacing().item_spacing;
        });
        assert_eq!(parent_spacing, vec2(3., 17.), "control_pair changed its parent's spacing");
        let mut fields: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.rect.height() == theme::CONTROL_H && rect.fill.a() == 255 => {
                Some(rect.rect)
            }
            _ => None,
        }).collect();
        fields.sort_by(|a, b| a.left().total_cmp(&b.left()));
        let [left, right] = fields[..] else { panic!("unexpected pair fields: {fields:?}") };
        assert_eq!(left.width(), 136.);
        assert_eq!(right.left() - left.right(), theme::ROW_GAP);
        assert_eq!(right.right(), 280.);

        let mut camera = crate::project::model::CameraStyle::default();
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 800.))),
            ..Default::default()
        }, |ui| {
            ui.set_width(super::super::panel::WIDTH);
            camera_look(ui, &mut camera);
        });
        for label in ["Circle", "Squircle", "Custom", "Normal", "In zoom", "Shadow"] {
            assert!(output.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label)), "missing {label}");
        }
        assert!(output.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r)
            if r.rect.size() == vec2(super::super::panel::WIDTH, 66.))));
    }

    #[test]
    fn position_pad_clicks_near_guides_align_exactly_and_drag_stays_free() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut point = (0.31, 0.37);
        fn render(ctx: &egui::Context, point: &mut (f64, f64), events: Vec<egui::Event>) -> egui::FullOutput {
            crate::app::test_frame(ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 180.))),
                events,
                ..Default::default()
            }, |ui| position_editor(ui, "Position", &mut point.0, &mut point.1, (1.0, 1.0)))
        }
        let output = render(&ctx, &mut point, vec![]);
        let pad = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if (rect.rect.size() - vec2(96.0, 96.0)).length() < 0.01 => Some(rect.rect),
            _ => None,
        }).expect("position pad");
        let bounds = pad.shrink(18.0);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let click = |ctx: &egui::Context, point: &mut (f64, f64), pos| {
            let _ = render(ctx, point, vec![egui::Event::PointerMoved(pos), button(pos, true)]);
            let _ = render(ctx, point, vec![button(pos, false)]);
        };

        let bottom_right = bounds.lerp_inside(vec2(1.0, 1.0));
        let near_bottom_right = bottom_right + vec2(-5.0, 4.0);
        click(&ctx, &mut point, near_bottom_right);
        assert_eq!(point, (1.0, 1.0), "clicking near the bottom-right dot should align exactly");

        let middle_left = bounds.lerp_inside(vec2(0.0, 0.5));
        let near_middle_left = middle_left + vec2(4.0, -5.0);
        click(&ctx, &mut point, near_middle_left);
        assert_eq!(point, (0.0, 0.5), "clicking near the middle-left dot should align exactly");

        let top_center = bounds.lerp_inside(vec2(0.5, 0.0));
        let press = top_center + vec2(3.0, 4.0);
        let target = bounds.lerp_inside(vec2(0.27, 0.63));
        let _ = render(&ctx, &mut point, vec![egui::Event::PointerMoved(press), button(press, true)]);
        let _ = render(&ctx, &mut point, vec![egui::Event::PointerMoved(target)]);
        let _ = render(&ctx, &mut point, vec![button(target, false)]);
        assert!((point.0 - 0.27).abs() < 0.02, "x was {}", point.0);
        assert!((point.1 - 0.63).abs() < 0.02, "y was {}", point.1);
    }

    #[test]
    fn position_pad_hover_and_focus_use_shared_rings_and_keyboard_nudging() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let p = theme::palette(false);
        let mut point = (0.5, 0.5);
        fn render(ctx: &egui::Context, point: &mut (f64, f64), events: Vec<egui::Event>) -> egui::FullOutput {
            crate::app::test_frame(ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 180.))),
                events,
                ..Default::default()
            }, |ui| position_editor(ui, "Position", &mut point.0, &mut point.1, (1.0, 1.0)))
        }
        let idle = render(&ctx, &mut point, vec![]);
        let pad = idle.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if (rect.rect.size() - vec2(96.0, 96.0)).length() < 0.01 => Some(rect.rect),
            _ => None,
        }).expect("position pad");
        let hovered = render(&ctx, &mut point, vec![egui::Event::PointerMoved(pad.center())]);
        assert!(hovered.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Circle(circle)
            if circle.radius == 11.0 && circle.stroke.width == 1.5 && circle.stroke.color == p.text)));
        let button = |pressed| egui::Event::PointerButton {
            pos: pad.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = render(&ctx, &mut point, vec![button(true)]);
        let _ = render(&ctx, &mut point, vec![button(false)]);
        let key = |pressed| egui::Event::Key {
            key: egui::Key::ArrowLeft,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let before = point.0;
        let held = render(&ctx, &mut point, vec![key(true)]);
        let _ = render(&ctx, &mut point, vec![key(false)]);
        assert!(point.0 < before, "left arrow did not nudge the position");
        assert!(held.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(rect)
            if (rect.rect.size() - vec2(100.0, 100.0)).length() < 0.01
                && rect.stroke.width == 1.5
                && rect.stroke.color == p.accent_line)));
    }

    #[test]
    fn position_pad_noop_knob_click_preserves_the_exact_model_value() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        fn render(ctx: &egui::Context, point: &mut (f64, f64), events: Vec<egui::Event>) -> egui::FullOutput {
            crate::app::test_frame(ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 180.))),
                events,
                ..Default::default()
            }, |ui| position_editor(ui, "Position", &mut point.0, &mut point.1, (1., 1.)))
        }

        let original = (0.37, 0.41);
        let mut point = original;
        let output = render(&ctx, &mut point, vec![]);
        let knob = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Circle(circle) if circle.radius == Knob::RADIUS && circle.fill == theme::accent() => {
                Some(circle.center)
            }
            _ => None,
        }).expect("current position knob");
        render(&ctx, &mut point, vec![egui::Event::PointerMoved(knob), pointer_button(knob, true)]);
        render(&ctx, &mut point, vec![pointer_button(knob, false)]);
        render(&ctx, &mut point, vec![]);
        assert_eq!(point, original, "a no-op knob click wrote f32 conversion noise");
    }

    #[test]
    fn scrub_keeps_labels_and_units_apart_at_half_width() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for (label, unit) in [("Distance", " px"), ("Intensity", "%"), ("In zoom", "%")] {
            let output = crate::app::test_frame(&ctx, Default::default(), |ui| {
                ui.set_width(136.);
                scrub(ui, label, &mut 99.99, 0.0..=100.0, unit);
            });
            let field = output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Rect(r) if r.rect.size() == vec2(136., 30.) => Some(r),
                _ => None,
            }).unwrap();
            assert_eq!(field.corner_radius, CornerRadius::same(6));
            let bounds = |text: &str| output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == text => Some(egui::Rect::from_min_size(t.pos, t.galley.size())),
                _ => None,
            }).unwrap();
            let name = bounds(label);
            let value = bounds(&format!("99.99{unit}"));
            assert_eq!(name.left(), field.rect.left() + 8.);
            assert!(name.right() + 4. <= value.left());
            assert!((value.right() - field.rect.right() + 8.).abs() < 1.);
        }
    }

    #[test]
    fn scrub_scale_fills_the_whole_field_and_centers_marks() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let input = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(136., theme::CONTROL_H));
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, input.size())),
            ..Default::default()
        }, |ui| {
            ui.set_width(input.width());
            scrub(ui, "Width", &mut 25., 0.0..=100.0, "%");
        });
        let fill = output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) if r.rect == input && r.fill.a() < 255 => Some((r, s.clip_rect)),
            _ => None,
        }).unwrap();
        assert_eq!(fill.0.corner_radius, CornerRadius::same(6));
        assert_eq!(fill.1, input.with_max_x(input.left() + input.width() * 0.25));
        let marks: Vec<_> = output.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::LineSegment { points, .. } => Some(points),
            _ => None,
        }).collect();
        assert_eq!(marks.len(), 9);
        for points in marks {
            assert_eq!((points[0].y + points[1].y) / 2., input.center().y);
        }
    }

    #[test]
    fn scrub_field_drags_from_label_and_commits_typed_percent_on_enter() {
        use egui::{Event, Key, Modifiers, PointerButton, RawInput, pos2};
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let render = |value: &mut f64, events| {
            crate::app::test_frame(&ctx, RawInput { events, ..Default::default() }, |ui| {
                ui.set_width(136.);
                scrub_percent(ui, "Width", value, 0.25, 2.);
                assert!(ui.min_rect().width() <= 137.);
            });
        };
        let button = |pos, pressed| Event::PointerButton {
            pos, pressed, button: PointerButton::Primary, modifiers: Modifiers::NONE,
        };
        let mut value = 0.456789;
        render(&mut value, vec![]);
        assert_eq!(value, 0.456789);
        let start = pos2(18., 15.);
        let end = start + vec2(32., 0.);
        render(&mut value, vec![Event::PointerMoved(start), button(start, true)]);
        render(&mut value, vec![Event::PointerMoved(end)]);
        render(&mut value, vec![button(end, false)]);
        assert!(value > 0.6);
        let dragged = value;
        render(&mut value, vec![button(end, true)]);
        render(&mut value, vec![button(end, false)]);
        render(&mut value, vec![]);
        render(&mut value, vec![Event::Text("125".into())]);
        assert_eq!(value, dragged);
        render(&mut value, vec![Event::Key {
            key: Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE,
        }]);
        assert_eq!(value, 1.25);
    }

    #[test]
    fn scrub_escape_discards_the_draft_on_escape_and_the_next_empty_frame() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut value = 0.456789;
        let render = |value: &mut f64, events| {
            crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(136., 30.))),
                events,
                ..Default::default()
            }, |ui| {
                ui.set_width(136.);
                scrub_percent(ui, "Width", value, 0.25, 2.);
            });
        };
        let field = egui::pos2(68., 15.);
        render(&mut value, vec![]);
        render(&mut value, vec![egui::Event::PointerMoved(field), pointer_button(field, true)]);
        render(&mut value, vec![pointer_button(field, false)]);
        render(&mut value, vec![]);
        render(&mut value, vec![egui::Event::Text("125".into())]);
        assert_eq!(value, 0.456789, "typing must not update the project");
        render(&mut value, vec![press_key(egui::Key::Escape)]);
        assert_eq!(value, 0.456789, "Escape must cancel immediately");
        render(&mut value, vec![]);
        assert_eq!(value, 0.456789, "Escape must not commit on the following frame");
    }

    #[test]
    fn scrub_noop_enter_and_click_away_preserve_exact_values() {
        let run = |initial: f64, click_away: bool| {
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            let mut value = initial;
            let render = |value: &mut f64, events| {
                let mut other = egui::Rect::NOTHING;
                let output = crate::app::test_frame(&ctx, egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(200., 100.))),
                    events,
                    ..Default::default()
                }, |ui| {
                    ui.set_width(136.);
                    scrub_percent(ui, "Width", value, 0.25, 2.);
                    other = ui.button("Other").rect;
                });
                (output, other)
            };
            let (_, other) = render(&mut value, vec![]);
            let field = egui::pos2(68., 15.);
            render(&mut value, vec![egui::Event::PointerMoved(field), pointer_button(field, true)]);
            render(&mut value, vec![pointer_button(field, false)]);
            render(&mut value, vec![]);
            if click_away {
                let other = other.center();
                render(&mut value, vec![egui::Event::PointerMoved(other), pointer_button(other, true)]);
                render(&mut value, vec![pointer_button(other, false)]);
            } else {
                render(&mut value, vec![press_key(egui::Key::Enter)]);
            }
            render(&mut value, vec![]);
            assert_eq!(value, initial, "no-op commit changed the value (click_away: {click_away})");
        };
        for initial in [0.456789, 3.0] {
            run(initial, false);
            run(initial, true);
        }
    }

    #[test]
    fn mirror_switch_changes_only_camera_orientation() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut camera = crate::project::model::CameraStyle::default();
        let before = camera;
        let mut render = |events| crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 800.))),
            events,
            ..Default::default()
        }, |ui| { camera_look(ui, &mut camera); });
        let out = render(vec![]);
        assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t)
            if t.galley.text() == "Mirrored" && t.pos.y < theme::CONTROL_H)));
        let pos = egui::pos2(262., theme::CONTROL_H / 2.);
        let button = |pressed| egui::Event::PointerButton {
            pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
        };
        render(vec![egui::Event::PointerMoved(pos), button(true)]);
        render(vec![button(false)]);
        assert_eq!(camera, crate::project::model::CameraStyle { mirror: !before.mirror, ..before });
    }

    #[test]
    fn camera_shapes_fit_without_changing_project_values() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for shape in crate::project::model::CameraShape::ALL {
            let mut c = crate::project::model::CameraStyle { shape, size: 0.333, border: 2.5, ..Default::default() };
            let _ = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 800.))),
                ..Default::default()
            }, |ui| {
                assert!(!camera_look(ui, &mut c));
                assert!(ui.min_rect().width() <= 281.);
            });
        }
    }

    #[test]
    fn panel_gaps_follow_the_relationship_between_elements() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        for width in [220., 280.] {
            let _ = crate::app::test_frame(&ctx, Default::default(), |ui| {
                ui.set_width(width);
                panel_spacing(ui);
                let title = heading_text(ui, "Title");
                let description_response = description(ui, "This description wraps onto another line in a narrow inspector.");
                assert_eq!(description_response.rect.top() - title.rect.bottom(), theme::ROW_GAP);
                let control = ui.button("Control").rect;
                assert_eq!(control.top() - description_response.rect.bottom(), theme::ROW_GAP);
                let detail = description(ui, "Detail");
                assert_eq!(detail.rect.top() - control.bottom(), theme::ROW_GAP);
                gap(ui, theme::GROUP_GAP);
                let group = ui.button("Group").rect;
                assert_eq!(group.top() - detail.rect.bottom(), theme::GROUP_GAP);
                gap(ui, theme::SECTION_GAP);
                let section = ui.button("Section").rect;
                assert_eq!(section.top() - group.bottom(), theme::SECTION_GAP);
            });
        }
    }

    #[test]
    fn divider_keeps_sixteen_points_on_both_sides() {
        let ctx = egui::Context::default();
        for spacing in [4., 8.] {
            let mut bounds = (0., 0.);
            let output = crate::app::test_frame(&ctx, Default::default(), |ui| {
                ui.spacing_mut().item_spacing.y = spacing;
                bounds.0 = ui.label("Above").rect.bottom();
                panel_divider(ui);
                bounds.1 = ui.label("Below").rect.top();
            });
            let y = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::LineSegment { points, .. } => Some(points[0].y),
                _ => None,
            }).expect("panel divider");
            assert_eq!((y - bounds.0, bounds.1 - y), (16., 16.));
        }
    }

    #[test]
    fn horizontal_gap_includes_automatic_item_spacing() {
        let ctx = egui::Context::default();
        for spacing in [4.0, 8.0] {
            let _ = crate::app::test_frame(&ctx, egui::RawInput::default(), |ui| {
                ui.spacing_mut().item_spacing.x = spacing;
                ui.horizontal(|ui| {
                    let left = ui.label("Before").rect.right();
                    gap_x(ui, theme::SECTION_GAP);
                    let right = ui.label("After").rect.left();
                    assert_eq!(right - left, theme::SECTION_GAP);
                });
            });
        }
    }

    #[test]
    fn controls_keep_their_bounds_on_hover_press_and_selection() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let render_flat = |events, selected| {
            let mut bounds = None;
            let _ = crate::app::test_frame(&ctx,
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 100.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    bounds = Some(flat_button(ui, "Recordings", Some(Icon::AngleDown), selected).rect);
                },
            );
            bounds.unwrap()
        };
        let idle = render_flat(vec![], false);
        let pos = idle.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let hovered = render_flat(vec![egui::Event::PointerMoved(pos)], false);
        let pressed = render_flat(vec![egui::Event::PointerMoved(pos), button(true)], false);
        let selected = render_flat(vec![button(false)], true);
        assert_eq!((hovered.min, hovered.max), (idle.min, idle.max));
        assert_eq!((pressed.min, pressed.max), (idle.min, idle.max));
        assert_eq!((selected.min, selected.max), (idle.min, idle.max));

        let render_menu = |selected| {
            let mut bounds = None;
            let _ = crate::app::test_frame(&ctx, egui::RawInput::default(), |ui| {
                ui.allocate_ui(vec2(240.0, 100.0), |ui| {
                    bounds = Some(menu_item(ui, "Window", selected).rect);
                });
            });
            bounds.unwrap()
        };
        let menu_idle = render_menu(false);
        let menu_selected = render_menu(true);
        assert_eq!((menu_selected.min, menu_selected.max), (menu_idle.min, menu_idle.max));
    }

    #[test]
    fn menus_share_inset_row_height_gap_and_trailing_column() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx);
        let mut rows = Vec::new();
        let mut radio = 1;
        let mut check = true;
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(600., 400.))),
            ..Default::default()
        }, |ui| {
            let frame = menu_frame(ui);
            assert_eq!(frame.inner_margin, egui::Margin::same(MENU_INSET));
            frame.show(ui, |ui| {
                menu_contents(ui, MENU_W);
                rows.push(menu_item(ui, "Selected", true).rect);
                rows.push(menu_item(ui, "Other", false).rect);
                rows.push(menu_radio(ui, "Radio", &mut radio, 1).rect);
                rows.push(menu_checkbox(ui, "Check", &mut check).rect);
            });
        });
        assert_eq!(rows.len(), 4);
        let width = MENU_W - 2.0 * f32::from(MENU_INSET) - 2.0;
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.width(), width, "row {i}");
            assert_eq!(row.height(), 26.0, "row {i}");
            if let Some(previous) = i.checked_sub(1).map(|j| rows[j]) {
                assert_eq!(row.top() - previous.bottom(), MENU_GAP, "gap before row {i}");
            }
        }
        let p = theme::palette(false);
        let paint = |row: egui::Rect, fill: Color32| output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.rect == row && rect.fill == fill
        ));
        assert!(paint(rows[0], p.pressed), "selected row has no visible fill");
        assert!(!output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.rect == rows[1] && rect.fill != Color32::TRANSPARENT
        )), "unselected row should stay transparent");
        assert!(paint(rows[2], p.pressed), "selected radio row has no visible fill");
        assert!(paint(rows[3], p.pressed), "checked checkbox row has no visible fill");

        let labels = ["Selected", "Other", "Radio", "Check"];
        for (i, label) in labels.into_iter().enumerate() {
            let text = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                _ => None,
            }).unwrap_or_else(|| panic!("missing {label}"));
            assert_eq!(text.pos.x, rows[i].left() + 8.0, "{label} horizontal inset");
            assert_eq!(text.pos.y + text.galley.size().y / 2.0, rows[i].center().y, "{label} baseline");
        }

        let tex = ctx.data(|data| data.get_temp::<egui::TextureHandle>(egui::Id::new(("chunk-icon", Icon::Checkmark.slug())))).expect("checkmark texture");
        let mark = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Mesh(mesh) if mesh.texture_id == tex.id() => {
                Some(egui::Rect::from_points(&mesh.vertices.iter().map(|v| v.pos).collect::<Vec<_>>()))
            }
            _ => None,
        }).expect("checkmark");
        assert_eq!(mark.center().x, rows[0].right() - 14.0);
        assert_eq!(mark.center().y, rows[0].center().y);
        assert_eq!(mark.right(), rows[0].right() - 8.0);
        assert_eq!(mark.width(), 12.0);

        let box_rect = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if rect.rect.size() == vec2(16., 16.) && rect.fill == theme::accent() => Some(rect.rect),
            _ => None,
        }).expect("checkbox");
        assert_eq!(box_rect.center().x, rows[3].right() - 16.0);
        assert_eq!(box_rect.center().y, rows[3].center().y);
        assert_eq!(box_rect.right(), rows[3].right() - 8.0);
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Circle(circle) if circle.radius == 3.0
                && circle.fill == p.accent_line
                && circle.center == egui::pos2(rows[2].right() - 16.0, rows[2].center().y)
        )), "radio dot is not in the trailing column");
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Circle(circle) if circle.radius == 6.0
                && circle.stroke.color == p.accent_line
                && circle.center == egui::pos2(rows[2].right() - 16.0, rows[2].center().y)
        )), "radio ring is not in the trailing column");
    }

    #[test]
    fn menu_selection_is_distinct_from_hover_in_both_appearances() {
        for dark in [false, true] {
            let ctx = egui::Context::default();
            theme::install_fonts(&ctx);
            theme::apply(&ctx);
            let render = |events| crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400., 200.))),
                system_theme: Some(if dark { egui::Theme::Dark } else { egui::Theme::Light }),
                events,
                ..Default::default()
            }, |ui| {
                menu_frame(ui).show(ui, |ui| {
                    menu_contents(ui, MENU_W);
                    menu_item(ui, "Selected", true);
                    menu_item(ui, "Other", false);
                });
            });
            let p = theme::palette(dark);
            let contrast = |over: Color32| {
                let mixed = theme::blend(p.popover, over);
                (mixed.r() as i32 - p.popover.r() as i32).abs()
                    + (mixed.g() as i32 - p.popover.g() as i32).abs()
                    + (mixed.b() as i32 - p.popover.b() as i32).abs()
            };
            assert!(contrast(p.pressed) > contrast(p.hover) + 20,
                "selected fill must read stronger than hover (dark={dark}): selected {} vs hover {}",
                contrast(p.pressed), contrast(p.hover));
            let idle = render(vec![]);
            let selected = idle.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.rect.height() == 26.0 => Some((rect.rect, rect.fill)),
                _ => None,
            }).expect("selected row");
            assert_eq!(selected.1, p.pressed);
            let pos = egui::pos2(selected.0.center().x, selected.0.bottom() + 1.0 + MENU_GAP + 13.0);
            let hovered = render(vec![egui::Event::PointerMoved(pos)]);
            let hover_rect = hovered.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.rect.height() == 26.0 && rect.rect.top() > selected.0.bottom() => Some((rect.rect, rect.fill)),
                _ => None,
            }).expect("hovered row");
            assert_eq!(hover_rect.1, p.hover);
            let selected_after = hovered.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.rect == selected.0 => Some(rect.fill),
                _ => None,
            }).expect("selected row while another row is hovered");
            assert_eq!(selected_after, p.pressed);
        }
    }

    #[test]
    fn menu_headings_sections_and_dividers_keep_compact_spacing() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx);
        let mut rows = Vec::new();
        let output = crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(500., 400.))),
            ..Default::default()
        }, |ui| {
            menu_contents(ui, MENU_W);
            menu_heading(ui, "Heading");
            menu_section(ui, "Section");
            rows.push(menu_item(ui, "One", false).rect);
            menu_divider(ui);
            rows.push(menu_item(ui, "Two", false).rect);
        });
        let text = |label: &str| output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == label => Some(text),
            _ => None,
        }).unwrap_or_else(|| panic!("missing {label}"));
        let heading = text("Heading");
        let section = text("Section");
        assert_eq!(section.pos.y - (heading.pos.y + heading.galley.size().y), theme::ROW_GAP);
        assert_eq!(rows[0].top() - (section.pos.y + section.galley.size().y), theme::ROW_GAP);
        let line_y = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, .. } if (points[0].y - points[1].y).abs() < 0.01 => Some(points[0].y),
            _ => None,
        }).expect("menu divider");
        assert_eq!(line_y - rows[0].bottom(), theme::ROW_GAP);
        assert_eq!(rows[1].top() - line_y, theme::ROW_GAP);
    }

    #[test]
    fn sized_menus_keep_their_outer_and_row_widths() {
        for outer_width in [MENU_W, MENU_SUB_W, CONTEXT_MENU_W, 196., 292.] {
            let ctx = egui::Context::default();
            theme::install_fonts(&ctx);
            theme::apply(&ctx);
            let id = egui::Id::new(("sized-menu-test", outer_width.to_bits()));
            egui::Popup::open_id(&ctx, id);
            let mut output = None;
            for _ in 0..2 {
                output = Some(crate::app::test_frame(&ctx, egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(500., 400.))),
                    ..Default::default()
                }, |ui| {
                    let response = ui.button("Open");
                    menu_popup_sized(ui, &response, outer_width).id(id).show(|ui| {
                        menu_contents(ui, outer_width);
                        menu_item(ui, "One", true);
                    });
                }));
            }
            let area = ctx.memory(|memory| memory.area_rect(id)).expect("menu area");
            assert_eq!(area.width(), outer_width, "menu outer width {outer_width}: {area:?}");
            let row_width = outer_width - 2.0 * f32::from(MENU_INSET) - 2.0;
            assert!(output.unwrap().shapes.iter().any(|shape| matches!(
                &shape.shape,
                egui::Shape::Rect(rect) if rect.rect.height() == 26.0 && rect.rect.width() == row_width
            )), "row width {row_width} for menu {outer_width}");
        }
    }

    #[test]
    fn inspector_margins_keep_the_panel_inset_on_all_sides() {
        for (top, expected_top) in [(0, 0), (theme::PANEL_INSET, theme::PANEL_INSET)] {
            let margin = inspector_margin(top);
            assert_eq!(margin.left, theme::PANEL_INSET);
            assert_eq!(margin.right, theme::PANEL_INSET - SCROLL_GUTTER);
            assert_eq!(margin.top, expected_top);
            assert_eq!(margin.bottom, theme::PANEL_INSET);
        }
    }

    #[test]
    fn loop_toggle_keeps_its_bounds() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let render = |events, selected| {
            let mut bounds = None;
            let _ = crate::app::test_frame(&ctx,
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(80.0, 60.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    bounds = Some(icon_text_button(ui, Icon::ArrowsRepeat, "Loop", Some(selected)).rect);
                },
            );
            bounds.unwrap()
        };
        let idle = render(vec![], false);
        let pos = idle.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let hovered = render(vec![egui::Event::PointerMoved(pos)], false);
        let pressed = render(vec![egui::Event::PointerMoved(pos), button(true)], false);
        let selected = render(vec![button(false)], true);
        assert_eq!((hovered.min, hovered.max), (idle.min, idle.max));
        assert_eq!((pressed.min, pressed.max), (idle.min, idle.max));
        assert_eq!((selected.min, selected.max), (idle.min, idle.max));
        let has_icon = |slug| ctx.data(|data| {
            data.get_temp::<egui::TextureHandle>(egui::Id::new(("chunk-icon", slug))).is_some()
        });
        assert!(has_icon("arrows-repeat"));
        assert!(!has_icon("checkmark"));
    }

    #[test]
    fn auto_sized_controls_fit_their_labels() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let output = crate::app::test_frame(&ctx, egui::RawInput::default(), |ui| {
            let response = icon_text_button(ui, Icon::Scissors, "Split", None);
            assert!(response.rect.width() >= label_width(ui, "Split") + 36.0);
        });
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Text(text) if text.galley.text() == "Split" && !text.galley.elided
        )));

        let output = crate::app::test_frame(&ctx, egui::RawInput::default(), |ui| {
            let mut format = 0;
            segmented(ui, &mut format, &[(0, "GIF"), (1, "MP4")]);
            assert!(ui.min_rect().width() >= 70.0, "segments collapsed: {:?}", ui.min_rect());
        });
        for label in ["GIF", "MP4"] {
            assert!(output.shapes.iter().any(|shape| matches!(
                &shape.shape,
                egui::Shape::Text(text) if text.galley.text() == label
            )));
        }
    }

    #[test]
    fn inputs_and_dropdowns_have_exactly_the_same_height() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let _ = crate::app::test_frame(&ctx,
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(500.0, 100.0))),
                ..Default::default()
            },
            |ui| {
                ui.horizontal(|ui| {
                    let combo = combo_box(ui, "height-check", theme::PROPERTY_W, "Auto").show_ui(ui, |_| {}).response;
                    let mut number = 1.0;
                    let input = ui.add(egui::DragValue::new(&mut number));
                    let mut text = String::new();
                    let edit = ui.add(singleline_text_edit(&mut text));
                    for (name, height) in [("dropdown", combo.rect.height()), ("input", input.rect.height()), ("text", edit.rect.height())] {
                        assert!((height - theme::CONTROL_H).abs() < 0.01, "{name} height was {height}");
                    }
                });
            },
        );
        let _ = crate::app::test_frame(&ctx, egui::RawInput::default(), |ui| {
            let mut value = 0.5;
            stepped_slider(ui, "Amount", &mut value, 0.0..=1.0, "%", 0.01);
            assert!((ui.min_rect().height() - theme::CONTROL_H).abs() < 0.01, "slider row was {:?}", ui.min_rect());
        });
    }

    #[test]
    fn compact_slider_uses_appkit_proportions_and_preserves_dragging() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut value = 0.25f64;
        let mut track_rect = egui::Rect::NOTHING;
        let output = render_compact_slider(&ctx, &mut value, &mut track_rect, vec![]);
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.rect.width() == theme::SLIDER_KNOB_W && rect.rect.height() == theme::SLIDER_KNOB_H
        )));
        assert!(output.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Rect(rect) if rect.rect.height() == theme::SLIDER_RAIL_H
        )));

        let pos = egui::pos2(track_rect.right() - 2.0, track_rect.center().y);
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        render_compact_slider(&ctx, &mut value, &mut track_rect, vec![egui::Event::PointerMoved(pos), button(true)]);
        render_compact_slider(&ctx, &mut value, &mut track_rect, vec![button(false)]);
        assert!(value > 0.9, "slider drag no longer updates the value: {value}");
    }

    #[test]
    fn compact_slider_paints_no_active_fill_at_zero() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut value = 0.0;
        let mut track_rect = egui::Rect::NOTHING;
        let has_active_fill = |output: &egui::FullOutput| {
            output.shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Rect(rect) if rect.fill == theme::YELLOW && rect.rect.height() == theme::SLIDER_RAIL_H
            ))
        };

        let output = render_compact_slider(&ctx, &mut value, &mut track_rect, vec![]);
        assert!(!has_active_fill(&output), "zero-valued slider painted an active fill");
        for fraction in [0., 0.25, 1.] {
            value = fraction;
            let frame = render_compact_slider(&ctx, &mut value, &mut track_rect, vec![]);
            let x = track_rect.left() + 8. + (track_rect.width() - 16.) * fraction as f32;
            assert!(frame.shapes.iter().any(|s| matches!(&s.shape,
                egui::Shape::Rect(r) if r.rect.size() == vec2(16., 12.) && (r.rect.center().x - x).abs() < 0.01)));
        }

        value = 0.5;
        let output = render_compact_slider(&ctx, &mut value, &mut track_rect, vec![]);
        assert!(has_active_fill(&output), "positive-valued slider lost its active fill");
    }

    #[test]
    fn color_field_matches_property_size_and_opens_the_full_picker() {
        fn frame(ctx: &egui::Context, color: &mut crate::project::model::Color, events: Vec<egui::Event>) -> egui::FullOutput {
            crate::app::test_frame(ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 400.0))),
                events,
                ..Default::default()
            }, |ui| {
                ui.set_width(280.);
                color_row(ui, "Color", color);
            })
        }
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut color = crate::project::model::Color::rgb(255, 120, 80);
        let before = frame(&ctx, &mut color, vec![]);
        let field = before.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(r) if r.rect.size() == vec2(theme::PROPERTY_W, theme::CONTROL_H) => Some(r.rect),
            _ => None,
        }).expect("standard property field");
        let side = 16.0;
        let wells: Vec<_> = before.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::Rect(rect) if (rect.rect.size() - vec2(side, side)).length() < 0.1 => Some(rect),
            _ => None,
        }).collect();
        assert!(wells.len() >= 2, "missing color well fill or border");
        assert!(wells.iter().all(|rect| rect.corner_radius == CornerRadius::same(4)));
        let pos = wells[0].rect.center();
        assert_eq!(pos, field.left_center() + vec2(16., 0.0));
        assert!(before.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Text(t) if t.galley.text() == "#ff7850" && t.pos.x > wells[0].rect.right()
                && field.contains_rect(egui::Rect::from_min_size(t.pos, t.galley.size())))));
        let mut opacity = String::new();
        for shape in &before.shapes {
            if let egui::Shape::Text(t) = &shape.shape && t.pos.x >= field.right() - 52.0 {
                assert!(field.contains_rect(egui::Rect::from_min_size(t.pos, t.galley.size())));
                opacity.push_str(t.galley.text());
            }
        }
        assert_eq!(opacity, "100%");
        let button = |pressed| egui::Event::PointerButton {
            pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
        };
        frame(&ctx, &mut color, vec![egui::Event::PointerMoved(pos), button(true)]);
        frame(&ctx, &mut color, vec![button(false)]);
        let open = frame(&ctx, &mut color, vec![]);
        for channel in ["R", "G", "B"] {
            assert!(open.shapes.iter().any(|shape| matches!(&shape.shape,
                egui::Shape::Text(text) if text.galley.text() == channel)), "missing {channel} in the color picker");
        }
    }

    #[test]
    fn color_opacity_keeps_divider_and_percent_fixed_while_typing() {
        use egui::{Event, Shape};
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut color = crate::project::model::Color::rgb(255, 255, 255);
        let mut render = |events| crate::app::test_frame(&ctx, egui::RawInput {
            events, ..Default::default()
        }, |ui| {
            ui.set_width(280.);
            color_row(ui, "Color", &mut color);
            assert_eq!(ui.min_rect().width(), 280.);
        });
        let check = |out: egui::FullOutput, number: &str, editing| {
            let field = out.shapes.iter().find_map(|s| match &s.shape {
                Shape::Rect(r) if r.rect.size() == vec2(172., 30.) => Some(r.rect),
                _ => None,
            }).unwrap();
            let divider = field.right() - 52.;
            assert!(out.shapes.iter().any(|s| matches!(&s.shape,
                Shape::LineSegment { points, .. } if points.iter().all(|p| p.x == divider))));
            let mut text = vec![];
            for s in &out.shapes {
                if let Shape::Text(t) = &s.shape && t.pos.x >= divider {
                    let bounds = t.galley.rect.translate(t.pos.to_vec2());
                    assert!((bounds.center().y - field.center().y).abs() <= 1., "{bounds:?}");
                    text.push((bounds.left(), bounds.right(), t.galley.text()));
                }
            }
            text.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert_eq!(text.iter().map(|t| t.2).collect::<String>(), format!("{number}%"), "{text:?}");
            assert!(text[0].0 >= divider + 7., "{text:?}");
            assert!((text.last().unwrap().1 - field.right() + 8.).abs() < 1., "{text:?}");
            if editing {
                assert!((text[0].1 - text[1].0).abs() < 1., "{text:?}");
            }
            field.right_center() - vec2(26., 0.)
        };
        let pos = check(render(vec![]), "100", false);
        let button = |pressed| Event::PointerButton {
            pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
        };
        render(vec![Event::PointerMoved(pos), button(true)]);
        render(vec![button(false)]);
        check(render(vec![]), "100", true);
        check(render(vec![Event::Text("0".into())]), "0", true);
        render(vec![Event::Key {
            key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE,
        }]);
        check(render(vec![]), "0", false);
        assert_eq!(color.0[3], 0);
    }

    #[test]
    fn color_opacity_alpha_127_survives_noop_escape_and_invalid_drafts() {
        fn render(ctx: &egui::Context, alpha: &mut u8, events: Vec<egui::Event>) -> egui::FullOutput {
            crate::app::test_frame(ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(80., 40.))),
                events,
                ..Default::default()
            }, |ui| {
                let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(52., theme::CONTROL_H));
                color_opacity(ui, alpha, rect);
            })
        }
        fn click(ctx: &egui::Context, alpha: &mut u8) {
            let pos = egui::pos2(26., theme::CONTROL_H / 2.);
            render(ctx, alpha, vec![egui::Event::PointerMoved(pos), pointer_button(pos, true)]);
            render(ctx, alpha, vec![pointer_button(pos, false)]);
            render(ctx, alpha, vec![]);
        }

        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut alpha = 127;
        render(&ctx, &mut alpha, vec![]);

        click(&ctx, &mut alpha);
        render(&ctx, &mut alpha, vec![press_key(egui::Key::Enter)]);
        render(&ctx, &mut alpha, vec![]);
        assert_eq!(alpha, 127, "no-op Enter rounded alpha");

        click(&ctx, &mut alpha);
        let outside = egui::pos2(70., 35.);
        render(&ctx, &mut alpha, vec![egui::Event::PointerMoved(outside), pointer_button(outside, true)]);
        render(&ctx, &mut alpha, vec![pointer_button(outside, false)]);
        render(&ctx, &mut alpha, vec![]);
        assert_eq!(alpha, 127, "no-op click-away rounded alpha");

        click(&ctx, &mut alpha);
        render(&ctx, &mut alpha, vec![egui::Event::Text("0".into())]);
        assert_eq!(alpha, 127, "typing updated alpha before commit");
        render(&ctx, &mut alpha, vec![press_key(egui::Key::Escape)]);
        assert_eq!(alpha, 127, "Escape rounded alpha");
        render(&ctx, &mut alpha, vec![]);
        assert_eq!(alpha, 127, "the empty frame after Escape rounded alpha");

        click(&ctx, &mut alpha);
        render(&ctx, &mut alpha, vec![egui::Event::Text("invalid".into())]);
        assert_eq!(alpha, 127, "an invalid draft updated alpha");
        render(&ctx, &mut alpha, vec![press_key(egui::Key::Enter)]);
        render(&ctx, &mut alpha, vec![]);
        assert_eq!(alpha, 127, "an invalid commit rounded alpha");
    }

    #[test]
    fn picker_keeps_hue_from_white_and_preserves_opacity() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut color = [255, 255, 255, 93];
        let mut render = |events| crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(270., 300.))),
            events, ..Default::default()
        }, |ui| picker(ui, &mut color, egui::color_picker::Alpha::OnlyBlend));
        render(vec![]);
        for pos in [pos2(90., 188.), pos2(269., 1.)] {
            render(vec![egui::Event::PointerMoved(pos), pointer_button(pos, true)]);
            render(vec![pointer_button(pos, false)]);
        }
        let [r, g, b, a] = color;
        assert!(r < 3 && g > 250 && b < 3, "{color:?}");
        assert_eq!(a, 93);
    }

    #[test]
    fn color_hex_edits_rgb_and_alpha_and_preserves_invalid_drafts() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut color = crate::project::model::Color::rgb(255, 120, 80);
        let render = |color: &mut crate::project::model::Color, events| crate::app::test_frame(&ctx, egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 200.0))),
            events,
            ..Default::default()
        }, |ui| {
            ui.set_width(280.0);
            color_row(ui, "Color", color);
        });
        let key = |key, pressed, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let output = render(&mut color, vec![]);
        let pos = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "#ff7850" => Some(text.pos + text.galley.size() / 2.0),
            _ => None,
        }).expect("hex field");
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        render(&mut color, vec![egui::Event::PointerMoved(pos), button(true)]);
        render(&mut color, vec![button(false)]);
        let replace = |text: &str| vec![
            key(egui::Key::A, true, egui::Modifiers::COMMAND),
            key(egui::Key::A, false, egui::Modifiers::COMMAND),
            egui::Event::Text(text.to_owned()),
        ];
        render(&mut color, replace("#00ff88"));
        assert_eq!(color, crate::project::model::Color::rgb(0, 255, 136));
        render(&mut color, replace("#11223344"));
        assert_eq!(color.0, [0x11, 0x22, 0x33, 0x44]);
        render(&mut color, replace("abcdef"));
        assert_eq!(color.0, [0xab, 0xcd, 0xef, 0x44]);
        render(&mut color, replace("#12"));
        assert_eq!(color.0, [0xab, 0xcd, 0xef, 0x44]);
        let invalid = render(&mut color, vec![]);
        assert!(invalid.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Text(text) if text.galley.text() == "#12"
        )), "invalid draft was erased while editing");
        render(&mut color, vec![
            key(egui::Key::Enter, true, egui::Modifiers::NONE),
            key(egui::Key::Enter, false, egui::Modifiers::NONE),
        ]);
        let restored = render(&mut color, vec![]);
        assert!(restored.shapes.iter().any(|shape| matches!(
            &shape.shape,
            egui::Shape::Text(text) if text.galley.text() == "#abcdef"
        )), "canonical hex was not restored on focus loss");
        let pos = restored.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(t) if t.galley.text().starts_with("27") => Some(t.pos + t.galley.size() / 2.0),
            _ => None,
        }).expect("rounded opacity");
        let pointer = |pos, pressed| egui::Event::PointerButton {
            pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
        };
        render(&mut color, vec![egui::Event::PointerMoved(pos), pointer(pos, true)]);
        let end = pos - vec2(40.0, 0.0);
        render(&mut color, vec![egui::Event::PointerMoved(end)]);
        render(&mut color, vec![pointer(end, false)]);
        assert_eq!(color.0, [0xab, 0xcd, 0xef, 0]);
        let transparent = render(&mut color, vec![]);
        assert!(transparent.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(r) if r.rect.size() == vec2(8.0, 8.0) && r.fill == Color32::from_gray(150)
        )), "missing transparency checkerboard");
    }

    #[test]
    fn panel_text_contrast() {
        fn luminance(c: Color32) -> f32 {
            let [r, g, b, _] = egui::Rgba::from(c).to_array();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        }
        for dark in [false, true] {
            let p = theme::palette(dark);
            if !dark {
                assert!(1.05 / (luminance(p.accent_line) + 0.05) >= 4.5);
            }
            for background in [p.sidebar, p.inspector, p.popover, p.window, p.field] {
                for text in [p.text, p.secondary, p.accent_text] {
                    let a = luminance(text);
                    let b = luminance(background);
                    assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
                }
                let (a, b) = (luminance(p.accent_line), luminance(background));
                assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 3.);
            }
        }
        assert!((luminance(theme::YELLOW) + 0.05) / (luminance(theme::ON_YELLOW) + 0.05) >= 7.);
    }

    #[test]
    fn focused_switch_responds_to_space() {
        let ctx = egui::Context::default();
        let mut on = false;
        for pressed in [false, true] {
            let mut input = egui::RawInput::default();
            if pressed {
                input.events.push(egui::Event::Key {
                    key: egui::Key::Space,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            let _ = crate::app::test_frame(&ctx, input, |ui| {
                let response = switch(ui, "Camera", &mut on);
                assert!(response.rect.height() >= theme::CONTROL_H);
                response.request_focus();
            });
            assert_eq!(on, pressed);
        }
    }
}

/// Segmented control. Returns true when the selection changed.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    segments(ui, value, options, false)
}

pub fn choice<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)]) -> bool {
    segments(ui, value, options, true)
}

fn segments<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, options: &[(T, &str)], fill: bool) -> bool {
    let mut changed = false;
    let p = pal(ui);
    egui::Frame::new()
        .fill(if ui.visuals().dark_mode { Color32::from_rgb(0x1f, 0x1f, 0x21) } else { Color32::from_rgb(0xe3, 0xe3, 0xe6) })
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.spacing_mut().interact_size.y = theme::CONTROL_H - 4.0;
            // Inside right-aligned rows items flow right to left; add them in
            // reverse so they still read left to right.
            let rtl = ui.layout().main_dir() == egui::Direction::RightToLeft;
            ui.horizontal(|ui| {
                let count = options.len().max(1) as f32;
                let width = if fill { (ui.available_width() - 2.0 * (count - 1.0)) / count } else { 0.0 };
                let compact = fill && (count >= 4.0 || width < 60.0);
                let segment_role = if fill && !compact {
                    theme::TypeRole::Button
                } else {
                    theme::TypeRole::CompactButton
                };
                let segment_font = segment_role.font();
                // Share the spare room evenly around labels of different lengths.
                // Auto-sized segments still need their text and padding measured
                // explicitly now that their frames are painted without egui::Button.
                let mut widths = options
                    .iter()
                    .map(|(_, label)| {
                        if fill {
                            width
                        } else {
                            ui.painter()
                                .layout_no_wrap((*label).to_owned(), segment_font.clone(), p.text)
                                .size()
                                .x
                                + 12.0
                        }
                    })
                    .collect::<Vec<_>>();
                if compact {
                    for (w, (_, label)) in widths.iter_mut().zip(options) {
                        *w = ui.painter().layout_no_wrap((*label).to_owned(), segment_font.clone(), p.text).size().x;
                    }
                    let padding = width - widths.iter().sum::<f32>() / count;
                    for w in &mut widths {
                        *w += padding;
                    }
                }
                ui.spacing_mut().button_padding.x = if compact { 4.0 } else { 6.0 };
                for i in 0..options.len() {
                    let index = if rtl { options.len() - 1 - i } else { i };
                    let (v, label) = &options[index];
                    let width = widths[index];
                    let sel = *value == *v;
                    let (rect, response) = ui.allocate_exact_size(vec2(width, theme::CONTROL_H - 4.0), Sense::click());
                    let response = hand(response, ui.is_enabled());
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, ui.is_enabled(), sel, *label)
                    });
                    let fill_color = if sel {
                        if ui.visuals().dark_mode { Color32::from_rgb(0x5c, 0x5c, 0x60) } else { Color32::WHITE }
                    } else if response.is_pointer_button_down_on() {
                        p.pressed
                    } else if response.hovered() {
                        p.hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    if fill_color != Color32::TRANSPARENT {
                        ui.painter().rect_filled(rect, CornerRadius::same(5), fill_color);
                    }
                    // Stroke is painted inside in every state, so selection and
                    // hover cannot change the segment's layout size.
                    ui.painter().rect_stroke(
                        rect,
                        CornerRadius::same(5),
                        Stroke::new(0.5, if sel { p.control_border } else { Color32::TRANSPARENT }),
                        egui::StrokeKind::Inside,
                    );
                    if response.has_focus() {
                        ui.painter().rect_stroke(rect, 5, Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
                    }
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        *label,
                        segment_font.clone(),
                        p.text,
                    );
                    if response.clicked() && !sel {
                        *value = *v;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Primary (accent) button.
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    primary_sized(ui, text, vec2(0., theme::CONTROL_H))
}

pub fn primary_sized(ui: &mut Ui, text: &str, size: egui::Vec2) -> Response {
    ui.add(
        egui::Button::new(theme::text(theme::TypeRole::PrimaryButton, text, theme::ON_YELLOW))
            .fill(theme::accent())
            .stroke(Stroke::new(1., pal(ui).accent_line))
            .corner_radius(CornerRadius::same(7))
            .min_size(size),
    )
}

pub(super) fn primary_tool_button_width(ui: &Ui, label: &str) -> f32 {
    label_width_for_role(ui, label, theme::TypeRole::PrimaryButton) + 2.0 * theme::GROUP_GAP
}

/// The title bar's primary action has 16 pt horizontal padding.
pub(super) fn primary_tool_button(ui: &mut Ui, label: &str) -> Response {
    let width = primary_tool_button_width(ui, label);
    let (rect, response) = ui.allocate_exact_size(vec2(width, theme::TOOLBAR_BUTTON), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    let fill = if response.is_pointer_button_down_on() {
        lerp_color(theme::accent(), Color32::BLACK, 0.12)
    } else if response.hovered() {
        lerp_color(theme::accent(), Color32::WHITE, 0.12)
    } else {
        theme::accent()
    };
    let border = if response.has_focus() { Stroke::new(2., pal(ui).text) } else { Stroke::new(1., pal(ui).accent_line) };
    ui.painter().rect(rect, 8, fill, border, egui::StrokeKind::Inside);
    ui.painter().text(rect.left_center() + vec2(theme::GROUP_GAP, 0.), egui::Align2::LEFT_CENTER,
        label, theme::TypeRole::PrimaryButton.font(), theme::ON_YELLOW);
    hand(response, ui.is_enabled())
}

/// Fit the gradient presets in one row.
pub fn color_tile_side(ui: &Ui) -> f32 {
    let columns = crate::project::model::GRADIENTS.len() as f32;
    (ui.available_width() - (columns - 1.0) * theme::ROW_GAP) / columns
}

pub fn color_row(ui: &mut Ui, label: &str, c: &mut crate::project::model::Color) {
    row(ui, label, |ui| {
        let size = vec2(theme::PROPERTY_W.min(ui.available_width()), theme::CONTROL_H);
        ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let rect = ui.max_rect();
            let p = pal(ui);
            ui.painter().rect_filled(rect, 6, p.control);
            ui.spacing_mut().item_spacing.x = 0.0;
            color_edit(ui, c);
            let opacity_width = 52.0;
            let x = rect.right() - opacity_width;
            let focused = color_hex(ui, c, (x - ui.cursor().left()).max(0.0));
            ui.painter().vline(x, rect.top() + 6.0..=rect.bottom() - 6.0, Stroke::new(1.0, p.control_border));
            let opacity = color_opacity(ui, &mut c.0[3], rect.with_min_x(x));
            let focused = focused || opacity.has_focus() || opacity.dragged();
            field_border(ui, rect, focused);
        });
    });
}

fn color_opacity(ui: &mut Ui, alpha: &mut u8, rect: egui::Rect) -> Response {
    let mut percent = (f32::from(*alpha) * 100.0 / 255.0).round() as u8;
    let outcome = field_drag(
        ui,
        rect,
        "",
        "%",
        &mut percent,
        0.0..=100.0,
        1.0,
        0,
        true,
        parse_field_number,
    );
    if !outcome.editing {
        field_value(ui, rect, format!("{percent}%"));
    }
    if outcome.changed {
        *alpha = (f32::from(percent) * 255.0 / 100.0).round() as u8;
    }
    outcome.response.on_hover_text("Color opacity · Drag to adjust, Shift for precision, click to type")
}

pub(super) fn color_hex(ui: &mut Ui, c: &mut crate::project::model::Color, width: f32) -> bool {
    let id = ui.auto_id_with("color-hex");
    let [r, g, b, alpha] = c.0;
    let mut hex = ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or_else(|| format!("#{r:02x}{g:02x}{b:02x}"));
    let edit = singleline_text_edit(&mut hex)
        .font(theme::TypeRole::Value.font())
        .text_color(pal(ui).text)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin { right: 8, ..Default::default() });
    let response = ui.add_sized([width, theme::CONTROL_H], edit);
    let parsed = crate::project::model::Color::parse(&hex);
    if response.changed() {
        ui.data_mut(|d| d.insert_temp(id, hex.clone()));
        if let Some(mut parsed) = parsed {
            if hex.trim_start_matches('#').len() == 6 {
                parsed.0[3] = alpha;
            }
            *c = parsed;
        }
    }
    if response.lost_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    response.on_hover_text(if parsed.is_some() {
        "Hex color · #RRGGBB or #RRGGBBAA"
    } else {
        "Enter 6 or 8 hexadecimal digits"
    }).has_focus()
}

pub(super) fn picker(ui: &mut Ui, rgba: &mut [u8; 4], alpha: egui::color_picker::Alpha) {
    use egui::ecolor::{hsv_from_rgb, rgb_from_hsv};
    let rgb = |h, s, v| rgb_from_hsv((h, s, v)).map(|n| (255. * n).round() as u8);
    let hue_color = |h| {
        let [r, g, b] = rgb(h, 1., 1.);
        Color32::from_rgb(r, g, b)
    };
    let id = ui.id().with("picker-hue");
    // Keep the chosen hue while saturation or brightness is zero.
    let [r, g, b, _] = *rgba;
    let (mut h, mut s, mut v) = ui.data(|d| d.get_temp::<(f32, f32, f32)>(id))
        .filter(|&(h, s, v)| rgb(h, s, v) == [r, g, b])
        .unwrap_or_else(|| hsv_from_rgb([r, g, b].map(|n| n as f32 / 255.)));
    ui.spacing_mut().item_spacing = vec2(6., 8.);
    let width = ui.available_width();
    let (pad, sv) = ui.allocate_exact_size(vec2(width, 172.), Sense::click_and_drag());
    let (strip, hue) = ui.allocate_exact_size(vec2(width, 16.), Sense::click_and_drag());
    if let Some(pos) = sv.interact_pointer_pos() {
        s = ((pos.x - pad.left()) / pad.width()).clamp(0., 1.);
        v = ((pad.bottom() - pos.y) / pad.height()).clamp(0., 1.);
    }
    if let Some(pos) = hue.interact_pointer_pos() {
        h = ((pos.x - strip.left()) / width).clamp(0., 1.);
    }
    sv.on_hover_cursor(egui::CursorIcon::Crosshair);
    hue.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    ui.data_mut(|d| d.insert_temp(id, (h, s, v)));
    rgba[..3].copy_from_slice(&rgb(h, s, v));
    let painter = ui.painter();
    gradient_polygon(painter, [pad.left_top(), pad.right_top(), pad.right_bottom(), pad.left_bottom()], Color32::WHITE, hue_color(h));
    gradient_polygon(painter, [pad.left_top(), pad.left_bottom(), pad.right_bottom(), pad.right_top()], Color32::TRANSPARENT, Color32::BLACK);
    for i in 0..6 {
        let a = i as f32 / 6.;
        let b = (i + 1) as f32 / 6.;
        let at = |x, y| strip.lerp_inside(vec2(x, y));
        gradient_polygon(painter, [at(a, 0.), at(b, 0.), at(b, 1.), at(a, 1.)], hue_color(a), hue_color(b));
    }
    for center in [pad.lerp_inside(vec2(s, 1. - v)), strip.lerp_inside(vec2(h, 0.5))] {
        painter.circle_stroke(center, 5., Stroke::new(3., Color32::BLACK));
        painter.circle_stroke(center, 5., Stroke::new(2., Color32::WHITE));
    }
    let channels = if alpha == egui::color_picker::Alpha::Opaque { 3 } else { 4 };
    let (row, _) = ui.allocate_exact_size(vec2(width, theme::CONTROL_H), Sense::hover());
    let pitch = (width + 6.) / channels as f32;
    for (i, name) in ["R", "G", "B", "A"].into_iter().take(channels).enumerate() {
        let rect = egui::Rect::from_min_size(row.min + vec2(i as f32 * pitch, 0.), vec2(pitch - 6., row.height()));
        let mut n = rgba[i] as f64;
        if super::panel::number(ui, rect, name, &mut n, 0. ..=255., 1., "") {
            rgba[i] = n as u8;
        }
    }
}

fn color_edit(ui: &mut Ui, c: &mut crate::project::model::Color) {
    let [r, g, b, a] = c.0;
    let col = Color32::from_rgba_unmultiplied(r, g, b, a);
    let mut rgba = [r, g, b, 255];
    let popup_id = ui.auto_id_with("color-picker");
    if snapshot_claim(ui, "color") {
        egui::Popup::open_id(ui.ctx(), popup_id);
    }
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    let side = vec2(32., theme::CONTROL_H);
    let mut response = symbol_button(ui, "Edit color", true, side, false, |ui, center, _color| {
        let rect = egui::Rect::from_center_size(center, vec2(16.0, 16.0));
        if a < 255 {
            ui.painter().rect_filled(rect, 4, Color32::from_gray(220));
            let gray = Color32::from_gray(150);
            ui.painter().rect_filled(egui::Rect::from_min_max(rect.min, center), CornerRadius { nw: 4, ..Default::default() }, gray);
            ui.painter().rect_filled(egui::Rect::from_min_max(center, rect.max), CornerRadius { se: 4, ..Default::default() }, gray);
        }
        ui.painter().rect_filled(rect, 4, col);
        let p = pal(ui);
        let stroke = if open { Stroke::new(2.0, p.accent_line) } else { Stroke::new(1.0, p.control_border) };
        ui.painter().rect_stroke(rect, 4, stroke, egui::StrokeKind::Inside);
    }).on_hover_text("Click to edit color");
    const PICKER: f32 = 275.0;
    const PICKER_OUTER: f32 = PICKER + 2.0 * MENU_INSET as f32 + 2.0;
    let mut picked = false;
    menu_popup_sized(ui, &response, PICKER_OUTER)
        .id(popup_id)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            menu_contents(ui, PICKER_OUTER);
            picker(ui, &mut rgba, egui::color_picker::Alpha::Opaque);
            picked = rgba != [r, g, b, 255];
        });
    if picked {
        response.mark_changed();
        let [r, g, b, _] = rgba;
        c.0 = [r, g, b, a];
    }
}

/// Single-line input with the same height, font and padding as every dropdown.
pub fn singleline_text_edit<'t>(text: &'t mut dyn egui::TextBuffer) -> egui::TextEdit<'t> {
    egui::TextEdit::singleline(text)
        .min_size(vec2(0.0, theme::CONTROL_H))
        .margin(egui::Margin::symmetric(8, theme::DETAIL_GAP as i8))
        .vertical_align(egui::Align::Center)
        .font(theme::TypeRole::Body.font())
}

/// Small secondary caption text.
pub fn caption(ui: &mut Ui, text: &str) -> Response {
    ui.label(theme::text(theme::TypeRole::Caption, text, pal(ui).secondary))
}

/// A description attached to the preceding title or control in a vertical panel.
/// It uses the same element gap as other sibling rows; 4 pt is reserved for
/// details inside a composite control.
pub fn description(ui: &mut Ui, text: &str) -> Response {
    caption(ui, text)
}

/// Format milliseconds as m:ss.t
pub fn fmt_time(ms: f64) -> String {
    let s = (ms / 1000.0).max(0.0);
    format!("{}:{:04.1}", (s / 60.0) as u64, s % 60.0)
}

/// Small borderless button painted with a Chunk interface icon.
pub fn icon_button(ui: &mut Ui, icon: Icon, enabled: bool) -> Response {
    let toolbar = matches!(
        icon,
        Icon::AngleLeft | Icon::Layers | Icon::Cog | Icon::ArrowRotateLeft | Icon::ArrowRotateRight | Icon::ArrowULeftUp | Icon::ArrowURightUp
    );
    let size = if toolbar { egui::Vec2::splat(theme::TOOLBAR_BUTTON) } else { vec2(26.0, 22.0) };
    if toolbar {
        icon_button_quiet_sized(ui, icon, enabled, size)
    } else {
        icon_button_sized(ui, icon, enabled, size)
    }
}

/// Icon button with explicit stable bounds, used by the compact transport.
pub fn icon_button_sized(ui: &mut Ui, icon: Icon, enabled: bool, size: egui::Vec2) -> Response {
    icon_button_tone(ui, icon, enabled, size, false)
}

/// Tertiary icon action with a softer idle color and a clear hover color.
pub fn icon_button_quiet_sized(ui: &mut Ui, icon: Icon, enabled: bool, size: egui::Vec2) -> Response {
    icon_button_tone(ui, icon, enabled, size, true)
}

fn icon_button_tone(ui: &mut Ui, icon: Icon, enabled: bool, size: egui::Vec2, quiet: bool) -> Response {
    let name = match icon {
        Icon::AngleLeft => "Back to recording setup",
        Icon::Cog => "Settings",
        Icon::Layers => "Presets",
        Icon::ArrowRotateLeft | Icon::ArrowULeftUp => "Undo",
        Icon::ArrowRotateRight | Icon::ArrowURightUp => "Redo",
        _ => icon.slug(),
    };
    symbol_button(ui, name, enabled, size, quiet, |ui, center, color| icon.paint(ui, center, 16.0, color))
}

pub(super) fn symbol_button(ui: &mut Ui, name: &str, enabled: bool, size: egui::Vec2, quiet: bool,
    paint: impl FnOnce(&Ui, egui::Pos2, Color32)) -> Response {
    symbol_button_state(ui, name, enabled, size, quiet, None, |ui, center, color, _| paint(ui, center, color))
}

pub(super) fn hand(response: Response, enabled: bool) -> Response {
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

fn symbol_button_state(ui: &mut Ui, name: &str, enabled: bool, size: egui::Vec2, quiet: bool, open: Option<bool>,
    paint: impl FnOnce(&Ui, egui::Pos2, Color32, bool)) -> Response {
    let enabled = enabled && ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let response = hand(response, enabled);
    // Menu popups toggle after the button is painted. Derive the next state from
    // the click so the opening and closing frames do not show stale paint.
    let selected = open.is_some_and(|open| open != response.clicked());
    let p = pal(ui);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    if enabled && (selected || response.hovered()) {
        let fill = if selected || response.is_pointer_button_down_on() { p.pressed } else { p.hover };
        ui.painter().rect_filled(rect, CornerRadius::same(5), fill);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(rect, 6, Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
    }
    let color = if !enabled {
        p.tertiary
    } else if quiet && !selected && !response.hovered() {
        p.secondary
    } else {
        p.text
    };
    paint(ui, rect.center(), color, selected);
    response
}

/// Outline of a camera bubble filling `rect`, clockwise: a rounded rect with
/// corner radius `radius`, or a superellipse when `n` > 0.
pub fn bubble_outline(rect: egui::Rect, radius: f32, n: f32) -> Vec<egui::Pos2> {
    let c = rect.center();
    let (hw, hh) = (rect.width() / 2.0, rect.height() / 2.0);
    if n > 0.0 {
        return (0..128)
            .map(|i| {
                let t = i as f32 / 128.0 * std::f32::consts::TAU;
                let (ct, st) = (t.cos(), t.sin());
                c + vec2(ct.signum() * ct.abs().powf(2.0 / n) * hw, st.signum() * st.abs().powf(2.0 / n) * hh)
            })
            .collect();
    }
    let r = radius.clamp(0.0, hw.min(hh));
    let mut pts = Vec::with_capacity(4 * 17);
    // Corner centres, starting top right and going clockwise (y down).
    for (k, (sx, sy)) in [(1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].into_iter().enumerate() {
        let cc = c + vec2(sx * (hw - r), sy * (hh - r));
        let a0 = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::FRAC_PI_2;
        for j in 0..=16 {
            let a = a0 + j as f32 / 16.0 * std::f32::consts::FRAC_PI_2;
            pts.push(cc + vec2(a.cos(), a.sin()) * r);
        }
    }
    pts
}

const FIELD_PAD: f32 = theme::ROW_GAP;

pub(super) fn field_scale(ui: &Ui, rect: egui::Rect, value: f64, range: &std::ops::RangeInclusive<f64>, unit: &str, corner_radius: f32) {
    let span = range.end() - range.start();
    if !value.is_finite() || !span.is_finite() || span <= 0. {
        return;
    }
    let fraction = if unit == "%" { value / 100. } else { (value - range.start()) / span };
    let edge = egui::lerp(rect.x_range(), fraction.clamp(0., 1.) as f32);
    let (fill, mark) = if ui.visuals().dark_mode {
        (Color32::from_white_alpha(18), Color32::from_white_alpha(55))
    } else {
        (Color32::from_black_alpha(15), Color32::from_black_alpha(46))
    };
    if edge > rect.left() {
        ui.painter_at(rect.with_max_x(edge)).rect_filled(rect, corner_radius, fill);
    }
    for i in 1..10 {
        let x = egui::lerp(rect.x_range(), i as f32 / 10.);
        let half_height = if i == 5 { 2.5 } else { 1.5 };
        let y = rect.center().y;
        ui.painter().vline(x, y - half_height..=y + half_height, Stroke::new(1., mark));
    }
}

fn field_border(ui: &Ui, rect: egui::Rect, active: bool) {
    let p = pal(ui);
    let stroke = if active { Stroke::new(1.5, p.accent_line) } else { Stroke::new(1., p.control_border) };
    ui.painter().rect_stroke(rect, 6, stroke, egui::StrokeKind::Inside);
}

fn field_value(ui: &Ui, rect: egui::Rect, text: String) -> egui::Rect {
    ui.painter().text(rect.right_center() - vec2(FIELD_PAD, 0.), egui::Align2::RIGHT_CENTER,
        text, theme::TypeRole::Value.font(), pal(ui).text)
}

#[derive(Clone)]
struct FieldDraft {
    original: f64,
    initial_text: String,
    text: String,
}

struct FieldOutcome {
    response: Response,
    editing: bool,
    changed: bool,
}

fn parse_field_number(text: &str) -> Option<f64> {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| if c == '−' { '-' } else { c })
        .collect::<String>()
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
}

fn parse_scrub_number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

fn clamp_field_number(value: f64, range: &std::ops::RangeInclusive<f64>) -> f64 {
    value.clamp(*range.start(), *range.end())
}

fn field_decimals(ui: &Ui, id: egui::Id, speed: f64, max_decimals: usize) -> usize {
    let aim_radius = ui.input(|input| input.aim_radius()) as f64;
    let automatic = (aim_radius / speed.abs()).log10().ceil().clamp(0.0, 15.0) as usize;
    let slow = ui.input(|input| input.modifiers.shift_only()) && ui.ctx().is_being_dragged(id);
    automatic.saturating_add(slow as usize).min(max_decimals)
}

fn field_number_text(ui: &Ui, id: egui::Id, value: f64, speed: f64, max_decimals: usize) -> String {
    let decimals = field_decimals(ui, id, speed, max_decimals);
    ui.style().number_formatter.format(value, decimals..=max_decimals)
}

fn select_field_text(ui: &Ui, id: egui::Id, text: &str) {
    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
        egui::text::CCursor::default(),
        egui::text::CCursor::new(text.chars().count()),
    )));
    state.store(ui.ctx(), id);
}

fn commit_field_draft<Num: egui::emath::Numeric>(
    value: &mut Num,
    draft: &FieldDraft,
    range: &std::ops::RangeInclusive<f64>,
    parse: fn(&str) -> Option<f64>,
) -> bool {
    if draft.text == draft.initial_text || value.to_f64() != draft.original {
        return false;
    }
    let Some(parsed) = parse(&draft.text) else { return false };
    let converted = Num::from_f64(clamp_field_number(parsed, range));
    if converted.to_f64() == draft.original {
        return false;
    }
    *value = converted;
    true
}

fn field_drag<Num: egui::emath::Numeric>(
    ui: &mut Ui,
    rect: egui::Rect,
    label: &str,
    unit: &str,
    value: &mut Num,
    range: std::ops::RangeInclusive<f64>,
    speed: f64,
    max_decimals: usize,
    clamp_existing_to_range: bool,
    parse: fn(&str) -> Option<f64>,
) -> FieldOutcome {
    let mut child = ui.new_child(egui::UiBuilder::new()
        .id_salt(("property", label))
        .max_rect(rect)
        .layout(egui::Layout::right_to_left(egui::Align::Center).with_main_align(egui::Align::Max)));
    let id = child.next_auto_id();
    let draft_id = id.with("owned-numeric-draft");
    let escape = child.input(|input| input.key_pressed(egui::Key::Escape));
    let focused = child.memory(|memory| memory.has_focus(id));
    let mut session = child.data_mut(|data| data.get_temp::<FieldDraft>(draft_id));

    // DragValue's own edit state can replay on the frame after Escape because
    // egui keeps a two-frame lost-focus window. Own the text state instead so
    // cancellation removes the only copy of the draft immediately.
    if escape {
        session = None;
        child.memory_mut(|memory| memory.surrender_focus(id));
    } else if focused && session.is_none() {
        let original = value.to_f64();
        let text = field_number_text(&child, id, original, speed, max_decimals);
        select_field_text(&child, id, &text);
        session = Some(FieldDraft { original, initial_text: text.clone(), text });
    }
    let had_session = session.is_some();
    let editing = focused && !escape && session.is_some();
    let mut input = rect;
    if editing {
        // Keep the unit fixed even when the editor expands to fit a long draft.
        input.max.x = field_value(ui, rect, unit.to_owned()).left();
        input.min.x += FIELD_PAD;
        child.add_space(rect.right() - input.right());
        child.visuals_mut().selection.stroke = Stroke::NONE;
        child.visuals_mut().text_edit_bg_color = Some(Color32::TRANSPARENT);
        child.visuals_mut().override_text_color = Some(pal(ui).text);
    } else {
        child.set_opacity(0.);
    }
    child.shrink_clip_rect(input);
    child.style_mut().drag_value_text_style = egui::TextStyle::Name("value".into());
    child.spacing_mut().interact_size = input.size();
    child.spacing_mut().button_padding = egui::Vec2::ZERO;

    let mut changed = false;
    let response = if editing {
        let mut draft = session.take().expect("editing field has a draft");
        let arrow = child.input_mut(|input| {
            input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp) as f64
                - input.count_and_consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown) as f64
        });
        if arrow != 0.0 {
            let current = value.to_f64();
            let decimals = field_decimals(&child, id, speed, max_decimals);
            let next = egui::emath::round_to_decimals(current + speed * arrow, decimals);
            let converted = Num::from_f64(clamp_field_number(next, &range));
            if converted.to_f64() != current {
                *value = converted;
                changed = true;
            }
            let original = value.to_f64();
            let text = field_number_text(&child, id, original, speed, max_decimals);
            draft.original = original;
            draft.initial_text = text.clone();
            draft.text = text;
        }

        // Match DragValue's editor bounds and typography while keeping its
        // private, replayable edit state out of the commit path.
        let text_style = child.style().drag_value_text_style.clone();
        let padding = child.spacing().button_padding;
        let interact_size = child.spacing().interact_size;
        let horizontal_align = child.layout().horizontal_align();
        let vertical_align = child.layout().vertical_align();
        let mut response = child.add(
            egui::TextEdit::singleline(&mut draft.text)
                .clip_text(false)
                .horizontal_align(horizontal_align)
                .vertical_align(vertical_align)
                .margin(padding)
                .min_size(interact_size)
                .id(id)
                .desired_width(interact_size.x - 2.0 * padding.x)
                .font(text_style),
        );
        let numeric_value = value.to_f64();
        response.widget_info(|| egui::WidgetInfo::drag_value(ui.is_enabled(), numeric_value));
        if changed {
            response.mark_changed();
        }
        if response.lost_focus() {
            if commit_field_draft(value, &draft, &range, parse) {
                changed = true;
                response.mark_changed();
            }
        } else {
            session = Some(draft);
        }
        response
    } else {
        let drag = egui::DragValue::new(value)
            .range(range.clone())
            .clamp_existing_to_range(clamp_existing_to_range)
            .speed(speed)
            .max_decimals(max_decimals)
            .custom_parser(parse)
            .update_while_editing(false);
        let mut response = child.add(drag);
        changed = response.changed() && !escape;
        if had_session && !focused && !escape {
            let draft = session.take().expect("finishing field has a draft");
            let lost_focus = response.lost_focus() || child.memory(|memory| memory.had_focus_last_frame(id));
            if lost_focus && commit_field_draft(value, &draft, &range, parse) {
                changed = true;
                response.mark_changed();
            }
        }
        if response.clicked() && !escape {
            let original = value.to_f64();
            let text = field_number_text(&child, id, original, speed, max_decimals);
            select_field_text(&child, id, &text);
            session = Some(FieldDraft { original, initial_text: text.clone(), text });
        }
        response
    };

    child.data_mut(|data| {
        if let Some(session) = session {
            data.insert_temp(draft_id, session);
        } else {
            data.remove::<FieldDraft>(draft_id);
        }
    });
    response.widget_info(|| egui::WidgetInfo::drag_value(ui.is_enabled(), value.to_f64()));
    FieldOutcome { response, editing, changed }
}

/// A compact property field. The entire surface accepts dragging and keyboard entry.
pub fn scrub(ui: &mut Ui, label: &str, value: &mut f64, range: std::ops::RangeInclusive<f64>, unit: &str) -> bool {
    let p = pal(ui);
    let size = vec2(ui.available_width(), theme::CONTROL_H);
    let span = range.end() - range.start();
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let background = ui.painter().add(egui::Shape::Noop);
    let outcome = field_drag(
        ui,
        rect,
        label,
        unit,
        value,
        range.clone(),
        (span / 180.).clamp(0.1, 1.),
        2,
        false,
        parse_scrub_number,
    );
    let FieldOutcome { response, editing, changed } = outcome;
    if changed {
        *value = (*value).clamp(*range.start(), *range.end());
    }
    let painter = ui.painter();
    let active = response.dragged() || response.has_focus();
    let hovered = response.hovered();
    let fill = if hovered && !editing { p.hover } else { p.control };
    painter.set(background, egui::Shape::rect_filled(rect, 6, fill));
    if !editing {
        field_scale(ui, rect, *value, &range, unit, 6.);
        let number = format!("{value:.2}");
        let number = number.trim_end_matches('0').trim_end_matches('.');
        let bounds = field_value(ui, rect, format!("{number}{unit}"));
        let start = rect.left_center() + vec2(FIELD_PAD, 0.);
        let mut job = egui::text::LayoutJob::simple_singleline(label.to_owned(),
            theme::TypeRole::Body.font(), p.secondary);
        job.wrap = egui::text::TextWrapping::truncate_at_width((bounds.left() - start.x - theme::DETAIL_GAP).max(0.));
        let name = painter.layout_job(job);
        painter.galley(start - vec2(0., name.size().y / 2.), name, p.secondary);
    }
    field_border(ui, rect, active);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::DragValue, ui.is_enabled(), label));
    response.on_hover_text(format!("{label} · Drag to adjust, Shift for precision, click to type"));
    changed
}

pub(super) fn scrub_percent(ui: &mut Ui, label: &str, value: &mut f64, min: f64, max: f64) -> bool {
    let mut percent = *value * 100.;
    if scrub(ui, label, &mut percent, min * 100.0..=max * 100.0, "%") {
        *value = percent / 100.;
        return true;
    }
    false
}

pub(super) fn control_pair<R>(ui: &mut Ui, fields: impl FnOnce(&mut [Ui]) -> R) -> R {
    ui.scope(|ui| {
        panel_spacing(ui);
        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
        ui.columns(2, fields)
    }).inner
}

fn dimensions(ui: &mut Ui, width: &mut f64, height: &mut f64, min: f64, max: f64) -> bool {
    let [left, right] = super::panel::pair(ui);
    let range = min * 100. ..=max * 100.;
    let w = super::panel::percent(ui, left, "Width", width, range.clone(), 1.);
    let h = super::panel::percent(ui, right, "Height", height, range, 1.);
    w || h
}

/// Show a normalized value as a percentage without rounding untouched values.
pub fn percent(ui: &mut Ui, label: &str, value: &mut f64, limits: std::ops::RangeInclusive<f64>) -> bool {
    let mut pct = *value * 100.;
    if stepped_slider(ui, label, &mut pct, *limits.start() * 100.0..=*limits.end() * 100.0, "%", 1.) {
        *value = pct / 100.;
        return true;
    }
    false
}

/// Shared surface for the inspector's direct-manipulation canvases: the
/// shadow stage, crop box, position grid and position pad.
#[derive(Clone, Copy)]
pub struct ControlCanvas {
    pub rect: egui::Rect,
}

impl ControlCanvas {
    pub const RADIUS: u8 = 8;
    pub const INSET: f32 = 18.0;

    pub fn new(rect: egui::Rect) -> Self {
        Self { rect }
    }

    pub fn interior(&self) -> egui::Rect {
        self.rect.shrink(Self::INSET)
    }

    pub fn fill(&self, painter: &egui::Painter, p: theme::Palette) {
        painter.rect_filled(self.rect, CornerRadius::same(Self::RADIUS), p.field);
    }

    pub fn outline(&self, painter: &egui::Painter, p: theme::Palette) {
        painter.rect_stroke(
            self.rect,
            CornerRadius::same(Self::RADIUS),
            Stroke::new(1.0, p.control_border),
            egui::StrokeKind::Inside,
        );
    }

    pub fn surface(&self, painter: &egui::Painter, p: theme::Palette) {
        self.fill(painter, p);
        self.outline(painter, p);
    }

    pub fn focus_ring(&self, painter: &egui::Painter, p: theme::Palette) {
        painter.rect_stroke(
            self.rect.expand(2.0),
            CornerRadius::same(Self::RADIUS + 2),
            Stroke::new(Knob::RING_WIDTH, p.accent_line),
            egui::StrokeKind::Outside,
        );
    }

    /// Paint the outline and focus ring above canvas contents.
    pub fn chrome(&self, painter: &egui::Painter, p: theme::Palette, focused: bool) {
        self.outline(painter, p);
        if focused {
            self.focus_ring(painter, p);
        }
    }
}

/// One circular anchor or drag handle. Selected anchors and handles use the
/// accent fill; idle anchors stay neutral. Hover and press add a text ring,
/// while keyboard focus uses the accent focus ring.
#[derive(Clone, Copy)]
pub struct Knob {
    pub center: egui::Pos2,
    pub selected: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
}

impl Knob {
    pub const RADIUS: f32 = 9.0;
    pub const CENTER_RADIUS: f32 = 2.5;
    pub const RING_RADIUS: f32 = 11.0;
    pub const RING_WIDTH: f32 = 1.5;

    pub fn new(center: egui::Pos2, selected: bool) -> Self {
        Self { center, selected, hovered: false, pressed: false, focused: false }
    }

    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    pub fn interactive(mut self, response: &Response) -> Self {
        self.hovered = response.hovered();
        self.pressed = response.is_pointer_button_down_on();
        self.focused = response.has_focus();
        self
    }

    pub fn paint(&self, painter: &egui::Painter, p: theme::Palette, dark: bool) {
        if !self.selected && !self.hovered && !self.pressed && !self.focused {
            painter.circle_filled(self.center, Self::CENTER_RADIUS, p.secondary);
            return;
        }
        let fill = if self.selected { theme::accent() } else if dark { p.control } else { p.pressed };
        painter.circle_filled(self.center, Self::RADIUS, fill);
        if self.focused {
            painter.circle_stroke(self.center, Self::RING_RADIUS, Stroke::new(Self::RING_WIDTH, p.accent_line));
        } else if self.hovered || self.pressed {
            painter.circle_stroke(self.center, Self::RING_RADIUS, Stroke::new(Self::RING_WIDTH, p.text));
        }
        painter.circle_filled(
            self.center,
            Self::CENTER_RADIUS,
            if self.selected { theme::ON_YELLOW } else { p.secondary },
        );
    }
}

/// Radio affordance shared by position grids and the shadow stage.
pub fn radio_dot(ui: &Ui, response: &Response, center: egui::Pos2, selected: bool) {
    Knob::new(center, selected)
        .interactive(response)
        .paint(ui.painter(), pal(ui), ui.visuals().dark_mode);
}

const ANCHORS: [&str; 9] = [
    "Top left", "Top center", "Top right",
    "Middle left", "Center", "Middle right",
    "Bottom left", "Bottom center", "Bottom right",
];

/// Row-major anchors, with the origin in the upper left. Custom values leave all dots unselected.
pub fn position_grid(ui: &mut Ui, label: &str, selected: Option<usize>) -> Option<usize> {
    let mut choice = None;
    control_row(ui, label, 96., |ui| {
        let p = pal(ui);
        let (rect, _) = ui.allocate_exact_size(vec2(theme::PROPERTY_W.min(ui.available_width()), 96.), Sense::hover());
        let canvas = ControlCanvas::new(rect);
        canvas.surface(ui.painter(), p);
        let bounds = canvas.interior();
        for (i, name) in ANCHORS.iter().enumerate() {
            let center = bounds.lerp_inside(vec2((i % 3) as f32 / 2., (i / 3) as f32 / 2.));
            let hit = egui::Rect::from_center_size(center, vec2(32., 30.));
            let response = ui.interact(hit, ui.next_auto_id().with(i), Sense::click());
            if ui.input(|input| input.pointer.any_pressed()) && response.is_pointer_button_down_on() {
                response.request_focus();
            }
            let active = selected == Some(i);
            response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, ui.is_enabled(), active, format!("{label}: {name}")));
            radio_dot(ui, &response, center, active);
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(*name).clicked() {
                choice = Some(i);
            }
        }
    });
    choice
}

pub fn position_picker(ui: &mut Ui, label: &str, x: &mut f64, y: &mut f64, room: (f64, f64)) {
    let point = |i: usize| ((i % 3) as f64 * room.0 / 2., (i / 3) as f64 * room.1 / 2.);
    let selected = (0..9).find(|&i| {
        let (px, py) = point(i);
        (px - *x).abs() < 1e-6 && (py - *y).abs() < 1e-6
    });
    if let Some(i) = position_grid(ui, label, selected) {
        (*x, *y) = point(i);
    }
}

/// Continuous position editor with a draggable pad and attached X/Y controls.
/// `room` is the normalized distance available to the positioned element.
pub fn position_editor(ui: &mut Ui, label: &str, x: &mut f64, y: &mut f64, room: (f64, f64)) {
    position_controls(ui, label, x, y, room, true);
}

/// Continuous position-and-size editor for a normalized rectangle. Size changes
/// clamp the position so the rectangle stays inside the unit frame.
pub fn position_and_size_editor(
    ui: &mut Ui,
    x: &mut f64,
    y: &mut f64,
    width: &mut f64,
    height: &mut f64,
    min_size: f64,
) {
    let room = ((1.0 - *width).max(0.0), (1.0 - *height).max(0.0));
    super::panel::begin(ui);
    super::panel::bounded_coordinates(ui, x, y, false, room);
    if dimensions(ui, width, height, min_size, 1.) {
        *x = (*x).clamp(0.0, (1.0 - *width).max(0.0));
        *y = (*y).clamp(0.0, (1.0 - *height).max(0.0));
    }
}

fn position_controls(ui: &mut Ui, label: &str, x: &mut f64, y: &mut f64, room: (f64, f64), show_label: bool) {
    const PAD: f32 = 96.0;
    const FIELDS_H: f32 = 2.0 * theme::CONTROL_H + theme::ROW_GAP;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
        if show_label {
            heading_text(ui, label);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
            let (rect, _) = ui.allocate_exact_size(vec2(PAD, PAD), Sense::hover());
            draggable_position_pad(ui, rect, label, x, y, room);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), PAD),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.spacing_mut().item_spacing.y = theme::ROW_GAP;
                    ui.add_space((PAD - FIELDS_H) / 2.0);
                    scrub_percent(ui, "X", x, 0., room.0.max(0.));
                    scrub_percent(ui, "Y", y, 0., room.1.max(0.));
                },
            );
        });
    });
}

fn draggable_position_pad(ui: &mut Ui, rect: egui::Rect, label: &str, x: &mut f64, y: &mut f64, room: (f64, f64)) {
    const GUIDE_HIT_RADIUS: f32 = 12.0;
    let enabled = ui.is_enabled();
    let mut response = ui.interact(
        rect,
        ui.next_auto_id().with("continuous-position"),
        if enabled { Sense::click_and_drag() } else { Sense::hover() },
    );
    if ui.input(|input| input.pointer.any_pressed()) && response.is_pointer_button_down_on() {
        response.request_focus();
    }
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, enabled, label));
    let canvas = ControlCanvas::new(rect);
    let bounds = canvas.interior();
    let normalized = |value: f64, room: f64| {
        if room > 0.0 { (value / room).clamp(0.0, 1.0) as f32 } else { 0.0 }
    };
    let guide_at = |index: usize| {
        bounds.lerp_inside(vec2((index % 3) as f32 / 2.0, (index / 3) as f32 / 2.0))
    };
    let visible = |guide: egui::Pos2, center: egui::Pos2| {
        guide.distance(center) >= Knob::RING_RADIUS + Knob::CENTER_RADIUS + Knob::RING_WIDTH
    };
    let nearest_guide = |pos: egui::Pos2, center: egui::Pos2| {
        (0..ANCHORS.len()).find(|&index| {
            let guide = guide_at(index);
            visible(guide, center) && guide.distance(pos) <= GUIDE_HIT_RADIUS
        })
    };

    let pointer = ui.input(|i| i.pointer.interact_pos());
    let current_center = bounds.lerp_inside(vec2(normalized(*x, room.0), normalized(*y, room.1)));
    let position_at = |pos: egui::Pos2| {
        let nx = ((pos.x - bounds.left()) / bounds.width().max(1.0)).clamp(0.0, 1.0) as f64;
        let ny = ((pos.y - bounds.top()) / bounds.height().max(1.0)).clamp(0.0, 1.0) as f64;
        (nx * room.0.max(0.0), ny * room.1.max(0.0))
    };
    let current_click = position_at(current_center);
    let clicked_guide = if response.clicked() {
        pointer.and_then(|pos| nearest_guide(pos, current_center))
    } else {
        None
    };
    if (response.clicked() || response.dragged()) && let Some(pos) = pointer {
        let next = if let Some(index) = clicked_guide {
            (((index % 3) as f64 / 2.0) * room.0.max(0.0), ((index / 3) as f64 / 2.0) * room.1.max(0.0))
        } else {
            position_at(pos)
        };
        // The knob center already went through f32 layout conversion. Clicking
        // it without dragging must not write that round-trip back into the model.
        let noop_click = response.clicked() && clicked_guide.is_none() && next == current_click;
        if !noop_click && next != (*x, *y) {
            (*x, *y) = next;
            response.mark_changed();
        }
    }
    if response.has_focus() {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                response.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
        let (left, right, up, down) = ui.input(|input| {
            (
                input.num_presses(egui::Key::ArrowLeft),
                input.num_presses(egui::Key::ArrowRight),
                input.num_presses(egui::Key::ArrowUp),
                input.num_presses(egui::Key::ArrowDown),
            )
        });
        if left + right + up + down > 0 {
            let dx = (right as i32 - left as i32) as f64 * room.0.max(0.0) * 0.01;
            let dy = (down as i32 - up as i32) as f64 * room.1.max(0.0) * 0.01;
            *x = (*x + dx).clamp(0.0, room.0.max(0.0));
            *y = (*y + dy).clamp(0.0, room.1.max(0.0));
            response.mark_changed();
        }
    }

    let p = pal(ui);
    let dark = ui.visuals().dark_mode;
    let painter = ui.painter();
    canvas.surface(painter, p);
    let center = bounds.lerp_inside(vec2(normalized(*x, room.0), normalized(*y, room.1)));
    let hovered_guide = if response.hovered() {
        pointer.and_then(|pos| nearest_guide(pos, center))
    } else {
        None
    };
    for index in 0..ANCHORS.len() {
        let guide = guide_at(index);
        if !visible(guide, center) {
            continue;
        }
        let hovered = hovered_guide == Some(index);
        if hovered && guide.distance(center) < Knob::RING_RADIUS + Knob::RADIUS + Knob::RING_WIDTH {
            painter.circle_filled(guide, Knob::CENTER_RADIUS, p.text);
        } else {
            Knob::new(guide, false).hovered(hovered).paint(painter, p, dark);
        }
    }
    Knob::new(center, true)
        .hovered(response.hovered() && hovered_guide.is_none())
        .pressed(response.is_pointer_button_down_on() && hovered_guide.is_none())
        .paint(painter, p, dark);
    if response.has_focus() {
        canvas.focus_ring(painter, p);
    }
    let cursor = if response.dragged() {
        egui::CursorIcon::Grabbing
    } else if hovered_guide.is_some() {
        egui::CursorIcon::PointingHand
    } else {
        egui::CursorIcon::Grab
    };
    let hint = match hovered_guide {
        Some(index) => format!("{label} · {}", ANCHORS[index]),
        None => format!("{label} · drag anywhere to position"),
    };
    let _ = response.on_hover_cursor(cursor).on_hover_text(hint);
}

pub fn camera_look(ui: &mut Ui, c: &mut crate::project::model::CameraStyle) -> bool {
    let before = *c;
    super::panel::begin(ui);
    super::panel::camera_look(ui, c);
    super::panel::camera_shadow(ui, c);
    *c != before
}
