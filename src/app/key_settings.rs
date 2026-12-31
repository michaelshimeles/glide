//! Only new input enters the field. Saved credentials stay in Keychain.
use super::{theme, widgets};
use crate::mistral_key::{STORE, Store};
use anyhow::{Result, bail};
use egui::{
    Align, Color32, Id, Key, Layout, Margin, Modifiers, Stroke, Ui, vec2,
};
use zeroize::{Zeroize, Zeroizing};

// Four equal columns, with the last two reserved for footer actions.
const COL: f32 = 96.;
const WIDTH: f32 = 4. * COL + 3. * theme::ROW_GAP;
/// The settings form needs room around its fields and footer.
const OUTER_W: f32 = WIDTH + 2.0 * theme::GROUP_GAP + 2.0;
const FIELD_INSET: f32 = 8.;
fn popup_id() -> Id {
    Id::new("mistral-settings")
}

fn request_id() -> Id {
    Id::new("open-mistral-settings")
}

fn anchor_id() -> Id {
    Id::new("mistral-settings-anchor")
}

pub fn button(ui: &mut Ui) {
    if ui.button("Settings").clicked() {
        request(ui.ctx());
    }
}

/// Inline actions open the same dropdown anchored to the toolbar cog.
pub(super) fn request(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(request_id(), true));
}

pub fn request_on_click(response: egui::Response) {
    let ctx = response.ctx.clone();
    // Remember the control every frame so the dropdown stays anchored under it.
    ctx.data_mut(|d| d.insert_temp(anchor_id(), response.rect));
    let response = response.on_hover_text("Settings · Mistral API key  ⌘,");
    if response.clicked() {
        request(&ctx);
    }
}

#[derive(Default, PartialEq)]
enum Mode {
    #[default]
    View,
    Replace,
    Remove,
}

fn primary_action(ui: &mut Ui, text: &str, size: egui::Vec2, enabled: bool) -> egui::Response {
    if enabled {
        widgets::primary_sized(ui, text, size)
    } else {
        let p = theme::pal(ui);
        ui.scope(|ui| {
            // Disabled controls stay quiet without fading their labels into the fill.
            ui.visuals_mut().disabled_alpha = 1.0;
            ui.add_enabled(
                false,
                egui::Button::new(theme::text(theme::TypeRole::PrimaryButton, text, p.secondary))
                .fill(p.control)
                .stroke(Stroke::new(1., p.control_border))
                .corner_radius(egui::CornerRadius::same(7))
                .min_size(size),
            )
        })
        .inner
    }
}

pub struct Dialog {
    store: Store<'static>,
    input: Zeroizing<String>,
    saved: bool,
    mode: Mode,
    focus: bool,
    reveal: bool,
    environment_override: bool,
    error: Option<String>,
    removed: bool,
}

impl Dialog {
    fn new() -> Self {
        Self {
            store: STORE,
            input: Zeroizing::new(String::new()),
            saved: false,
            mode: Mode::View,
            focus: true,
            reveal: false,
            environment_override: false,
            error: None,
            removed: false,
        }
    }

    fn open() -> Self {
        let mut dialog = Self::new();
        dialog.environment_override = std::env::var_os("MISTRAL_API_KEY").is_some();
        match dialog.store.present() {
            Ok(saved) => dialog.saved = saved,
            Err(e) => dialog.error = Some(format!("{e:#}")),
        }
        dialog
    }

    pub(crate) fn preview(state: &str) -> Result<Self> {
        let mut dialog = Self::new();
        dialog.saved = matches!(
            state,
            "saved" | "success" | "override" | "replace" | "remove"
        );
        match state {
            "empty" | "saved" | "success" => {}
            "override" => dialog.environment_override = true,
            "replace" => dialog.mode = Mode::Replace,
            "remove" => dialog.mode = Mode::Remove,
            "error" => {
                dialog.error =
                    Some("Couldn’t save the key. Unlock your login Keychain and try again.".into())
            }
            _ => bail!("unknown key settings preview: {state}"),
        }
        Ok(dialog)
    }

    fn reset(&mut self, mode: Mode) {
        self.input.zeroize();
        self.reveal = false;
        self.focus = true;
        self.error = None;
        self.removed = false;
        self.mode = mode;
    }

    fn field(&mut self, ui: &mut Ui) -> bool {
        let field_label = if self.saved { "New API key" } else { "API key" };
        let label = widgets::menu_section(ui, field_label);
        let enter = ui
            .horizontal(|ui| {
                let p = theme::pal(ui);
                let field_width = WIDTH - COL - theme::ROW_GAP;
                let radius = egui::CornerRadius::same(7);
                // One outer frame owns the fill and border; the inner editor has no frame.
                let frame = egui::Frame::new()
                    .fill(p.field)
                    .corner_radius(radius)
                    .inner_margin(Margin::symmetric(FIELD_INSET as i8, 0))
                    .show(ui, |ui| {
                        widgets::singleline_text_edit(&mut *self.input)
                            .frame(egui::Frame::NONE)
                            .margin(Margin::ZERO)
                            .password(!self.reveal)
                            .hint_text("Paste your Mistral API key")
                            .desired_width(field_width - 2. * FIELD_INSET)
                            .min_size(vec2(field_width - 2. * FIELD_INSET, theme::CONTROL_H))
                            .show(ui)
                    });
                let frame_rect = frame.response.rect;
                let mut field = frame.inner;
                let _ = (*field.response).clone().labelled_by(label.id);
                field.state.clear_undoer();
                if self.focus {
                    field.response.request_focus();
                    self.focus = false;
                }
                let border = if field.response.has_focus() {
                    Stroke::new(1.5, p.accent_line)
                } else {
                    Stroke::new(1., p.control_border)
                };
                ui.painter()
                    .rect_stroke(frame_rect, radius, border, egui::StrokeKind::Inside);
                if field.response.changed() {
                    self.error = None;
                    self.removed = false;
                }
                if ui
                    .add_enabled(
                        !self.input.is_empty(),
                        egui::Button::new(if self.reveal { "Hide" } else { "Show" })
                            .min_size(vec2(COL, theme::CONTROL_H)),
                    )
                    .clicked()
                {
                    self.reveal = !self.reveal;
                }
                field.response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
            })
            .inner;
        widgets::caption(
            ui,
            if self.removed {
                "Key removed from macOS Keychain."
            } else if self.saved {
                "Saving replaces the key in macOS Keychain for the app and CLI."
            } else {
                "Glide saves the key in macOS Keychain and checks it on first use."
            },
        );
        enter
    }

    fn draw(&mut self, ui: &mut Ui) -> bool {
        ui.set_width(WIDTH);
        ui.spacing_mut().item_spacing = vec2(theme::ROW_GAP, theme::DETAIL_GAP);
        let red = if ui.visuals().dark_mode {
            Color32::from_rgb(255, 112, 105)
        } else {
            Color32::from_rgb(185, 36, 32)
        };
        let removing = self.mode == Mode::Remove;
        let editing = !self.saved || self.mode == Mode::Replace;
        let size = vec2(COL, theme::CONTROL_H);
        widgets::menu_heading(ui, if removing {
            "Remove Mistral API key?"
        } else {
            "Mistral API key"
        });
        let description = if removing {
            "This removes the key from macOS Keychain for both the app and CLI. Your edits stay intact. The key stays valid at Mistral."
        } else {
            "When you remove fillers, Glide sends narration to Mistral for transcription and cut suggestions. Mistral bills your account."
        };
        ui.add(egui::Label::new(theme::text(
            theme::TypeRole::Body,
            description,
            theme::pal(ui).text,
        )));
        if self.environment_override {
            widgets::gap(ui, theme::GROUP_GAP);
            ui.label(theme::text(theme::TypeRole::Heading, "Using MISTRAL_API_KEY", theme::pal(ui).text));
            widgets::caption(
                ui,
                "The environment variable takes priority. Changes here only affect Keychain.",
            );
        }
        let mut enter = false;
        if !removing {
            widgets::gap(ui, theme::GROUP_GAP);
            if editing {
                enter = self.field(ui);
            } else {
                widgets::control_row(ui, "Saved in macOS Keychain", theme::CONTROL_H, |ui| {
                    if ui.add_sized(size, egui::Button::new("Replace…")).clicked() {
                        self.reset(Mode::Replace);
                    }
                });
            }
        }
        if let Some(error) = &self.error {
            widgets::gap(ui, theme::ROW_GAP);
            egui::ScrollArea::vertical()
                .id_salt("keychain-error")
                .max_height(96.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let mut job = theme::layout_job(theme::TypeRole::Body, error.as_str(), red, ui.available_width());
                    job.wrap.break_anywhere = true;
                    ui.add(egui::Label::new(job));
                });
        }
        widgets::panel_divider(ui);
        let mut changed = false;
        ui.horizontal(|ui| {
            if !editing
                && !removing
                && ui
                    .add_sized(size, egui::Button::new(theme::text(theme::TypeRole::Button, "Remove…", red)))
                    .clicked()
            {
                self.reset(Mode::Remove);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if removing {
                    if ui
                        .add_sized(
                            size,
                            egui::Button::new(theme::text(theme::TypeRole::PrimaryButton, "Remove key", Color32::WHITE))
                                .fill(Color32::from_rgb(185, 36, 32)),
                        )
                        .clicked()
                    {
                        match self.store.remove() {
                            Ok(()) => {
                                self.reset(Mode::View);
                                self.saved = false;
                                self.removed = true;
                                changed = true;
                            }
                            Err(e) => self.error = Some(format!("{e:#}")),
                        }
                    }
                    if ui.add_sized(size, egui::Button::new("Cancel")).clicked() {
                        self.reset(Mode::View);
                    }
                } else if editing {
                    let enabled = !self.input.trim().is_empty();
                    let action = if self.saved {
                        "Replace key"
                    } else {
                        "Save key"
                    };
                    let save = primary_action(ui, action, size, enabled);
                    if enabled && (save.clicked() || enter) {
                        match self.store.save(&self.input) {
                            Ok(()) => {
                                self.reset(Mode::View);
                                self.saved = true;
                                changed = true;
                            }
                            Err(e) => self.error = Some(format!("{e:#}")),
                        }
                    }
                    if ui.add_sized(size, egui::Button::new("Cancel")).clicked() {
                        if self.saved {
                            self.reset(Mode::View);
                        } else {
                            ui.close();
                        }
                    }
                } else if widgets::primary_sized(ui, "Done", size).clicked() {
                    ui.close();
                }
            });
        });
        changed
    }
}

/// Used only when no Settings control has been drawn yet (isolated previews).
fn fallback_anchor(ctx: &egui::Context) -> egui::Rect {
    let screen = ctx.content_rect();
    let size = egui::vec2(theme::CONTROL_H, theme::CONTROL_H);
    let gap = theme::GROUP_GAP as f32;
    egui::Rect::from_min_size(
        egui::pos2(screen.right() - gap - size.x, screen.top() + 8.0),
        size,
    )
}

/// Return true after a successful save or removal.
pub fn show(ui: &mut Ui, dialog: &mut Option<Dialog>, available: bool) -> bool {
    show_with(ui, dialog, available, Dialog::open)
}

fn show_with(ui: &mut Ui, dialog: &mut Option<Dialog>, available: bool, load: impl FnOnce() -> Dialog) -> bool {
    let ctx = ui.ctx().clone();
    let requested = ctx
        .data_mut(|data| data.remove_temp::<bool>(request_id()))
        .unwrap_or(false)
        || ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Comma));
    if !available {
        *dialog = None;
        return false;
    }
    if requested && dialog.is_none() {
        *dialog = Some(load());
    }
    let Some(state) = dialog else { return false };
    let anchor = ctx
        .data(|data| data.get_temp::<egui::Rect>(anchor_id()))
        .unwrap_or_else(|| fallback_anchor(&ctx));
    let mut open = true;
    let out = egui::Popup::new(
        popup_id(),
        ctx.clone(),
        egui::PopupAnchor::ParentRect(anchor),
        ui.layer_id(),
    )
    .kind(egui::PopupKind::Menu)
    // Justified layouts also stretch the spaces in wrapped paragraphs.
    .layout(Layout::top_down(Align::Min))
    .align(egui::RectAlign::BOTTOM_END)
    .style(egui::style::StyleModifier::default())
    .frame(widgets::menu_frame(ui).inner_margin(Margin::same(theme::GROUP_GAP as i8)))
    .gap(theme::ROW_GAP)
    .width(OUTER_W - 2.0)
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
    .open_bool(&mut open)
    .show(|ui| {
        ui.set_width(WIDTH);
        ui.spacing_mut().item_spacing = vec2(theme::ROW_GAP, theme::DETAIL_GAP);
        state.draw(ui)
    });
    let closed = !open || out.is_none();
    let changed = out.map(|out| out.inner).unwrap_or(false);
    if closed {
        *dialog = None;
    }
    changed
}

#[cfg(test)]
mod tests;
