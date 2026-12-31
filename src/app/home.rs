//! Recording setup and recent recordings: the window's start state (the
//! editor layout with no recording open) and the editor's title-bar controls.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use egui::{Color32, CornerRadius, RichText, Sense, Stroke, Ui, vec2};
use serde::{Deserialize, Serialize};

use super::hotkey::Combo;
use super::theme::{self, pal};
use super::widgets::{self, caption, gap};
use super::panel::{self, heading as heading_text, toggle_row};
use crate::project::{self, Package};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind {
    #[default]
    Display,
    Window,
    Area,
    /// A USB-connected iPhone or iPad.
    Device,
}

/// Recording preferences, remembered between launches.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub source: SourceKind,
    pub display: u32,
    pub window: Option<u32>,
    /// The chosen window's "App — Title", to find it again when its id
    /// changes (window ids don't survive an app relaunch).
    pub window_label: Option<String>,
    /// Area as x, y, w, h in display points.
    pub area: [f64; 4],
    pub system_audio: bool,
    pub mic: bool,
    pub mic_id: Option<String>,
    pub camera: bool,
    pub camera_id: Option<String>,
    /// The camera bubble's look and place, shown live in the preview and
    /// given to each new recording.
    #[serde(deserialize_with = "crate::project::model::CameraStyle::deserialize_saved")]
    pub camera_style: crate::project::model::CameraStyle,
    pub keys: bool,
    pub countdown: bool,
    pub fps: u32,
    pub projects_dir: Option<PathBuf>,
    pub hide_desktop_icons: bool,
    pub hide_dock: bool,
    pub hotkeys: Hotkeys,
    /// iPhone/iPad unique id.
    pub ios_device: Option<String>,
    /// Window sizes (points) saved from the Resize menu.
    pub window_sizes: Vec<(u32, u32)>,
    /// Pre-recording script and teleprompter overlay preferences.
    pub teleprompter: TeleprompterSettings,
}

/// Teleprompter preferences, persisted with the rest of `settings.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeleprompterSettings {
    pub enabled: bool,
    pub script: String,
    /// A screen anchor or the remembered floating position.
    pub placement: String,
    /// Automatically scroll when speaking and pause when silent.
    pub auto_scroll: bool,
    /// Target reading speed (words per minute) when voice-scrolling.
    pub wpm: f32,
    /// Script text size in points.
    pub font_size: f32,
    /// Background opacity (0.20..=0.95) for seeing behind the prompter.
    pub opacity: f32,
    /// Remembered bottom-left origin in screen points for Floating placement.
    pub custom_origin: Option<[f64; 2]>,
}

impl Default for TeleprompterSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            script: String::new(),
            placement: crate::engine::prompter::Placement::Notch.as_str().to_string(),
            auto_scroll: true,
            wpm: 150.0,
            font_size: 20.0,
            opacity: 0.72,
            custom_origin: None,
        }
    }
}

impl TeleprompterSettings {
    pub fn placement_enum(&self) -> crate::engine::prompter::Placement {
        crate::engine::prompter::Placement::parse(&self.placement)
    }

    pub fn set_placement(&mut self, p: crate::engine::prompter::Placement) {
        self.placement = p.as_str().to_string();
    }
}

/// Global shortcuts (None = unbound).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hotkeys {
    pub record: Option<Combo>,
    pub pause: Option<Combo>,
    pub cancel: Option<Combo>,
}

impl Default for Hotkeys {
    fn default() -> Self {
        use super::hotkey::{CMD, KEY_R, OPTION, SHIFT};
        Hotkeys {
            record: Some(Combo::new(KEY_R, CMD | SHIFT | OPTION)),
            pause: Some(Combo::new(35, CMD | SHIFT | OPTION)), // P
            cancel: None,
        }
    }
}

impl Hotkeys {
    pub fn record_label(&self) -> String {
        self.record.map_or_else(String::new, |c| c.label())
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            source: SourceKind::Display,
            display: 0,
            window: None,
            window_label: None,
            area: [200.0, 150.0, 1280.0, 720.0],
            system_audio: true,
            mic: false,
            mic_id: None,
            camera: false,
            camera_id: None,
            camera_style: crate::project::model::CameraStyle { mirror: true, ..Default::default() },
            keys: true,
            countdown: true,
            // Older Macs (light mode) keep up best at 30.
            fps: if crate::hw::light() { 30 } else { 60 },
            projects_dir: None,
            hide_desktop_icons: false,
            hide_dock: false,
            hotkeys: Hotkeys::default(),
            ios_device: None,
            window_sizes: vec![],
            teleprompter: TeleprompterSettings::default(),
        }
    }
}

fn settings_path() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    home.join("Library/Application Support/Glide/settings.json")
}

impl Settings {
    pub fn load() -> Self {
        project::read_json(&settings_path()).unwrap_or_default()
    }
    pub fn save(&self) {
        let p = settings_path();
        let _ = std::fs::create_dir_all(p.parent().unwrap());
        let _ = project::write_json(&p, self);
    }
    pub fn dir(&self) -> PathBuf {
        self.projects_dir.clone().unwrap_or_else(project::projects_dir)
    }

    /// Keep the chosen window when its id is gone: find it again by app and
    /// title (then by app alone), else forget it so Record asks again.
    /// Returns whether the settings changed.
    pub fn resolve_window(&mut self, dev: &Devices) -> bool {
        let Some(id) = self.window else { return false };
        if let Some(w) = dev.windows.iter().find(|w| w.id == id) {
            if self.window_label.as_ref() == Some(&w.label) {
                return false;
            }
            self.window_label = Some(w.label.clone());
            return true;
        }
        // An empty list means no permission (or nothing loaded yet).
        if dev.windows.is_empty() {
            return false;
        }
        let found = self.window_label.as_deref().and_then(|label| {
            let app = label.split(" — ").next().unwrap_or(label);
            dev.windows
                .iter()
                .find(|w| w.label == label)
                .or_else(|| dev.windows.iter().find(|w| w.label.split(" — ").next() == Some(app)))
        });
        self.window = found.map(|w| w.id);
        self.window_label = found.map(|w| w.label.clone());
        true
    }
}

#[derive(Clone)]
pub struct Device {
    pub id: String,
    pub name: String,
}

/// A window that can be recorded.
#[derive(Clone, Debug)]
pub struct WindowEntry {
    pub id: u32,
    pub label: String,
    /// Size in points.
    pub size: (f64, f64),
    /// Size of the display it's on, in points.
    pub display: (f64, f64),
}

#[derive(Default)]
pub struct Devices {
    pub displays: Vec<(u32, String)>,
    pub windows: Vec<WindowEntry>,
    pub cameras: Vec<Device>,
    pub mics: Vec<Device>,
    pub ios: Vec<Device>,
}

impl Devices {
    pub fn load() -> Self {
        use crate::capture::{camera, screen};
        Devices {
            displays: screen::displays()
                .map(|ds| ds.iter().enumerate().map(|(i, d)| (d.id, format!("Display {} — {}×{}", i + 1, d.points.0, d.points.1))).collect())
                .unwrap_or_default(),
            windows: screen::windows()
                .map(|ws| {
                    // Untitled windows too (the on-screen picker offers them).
                    let me = std::process::id() as i32;
                    // SAFETY: SCWindow/SCRunningApplication accessors.
                    let ws: Vec<_> = ws
                        .into_iter()
                        .filter(|w| !w.app.is_empty() && w.app != "Glide" && unsafe { w.window.owningApplication().is_none_or(|a| a.processID() != me) })
                        .collect();
                    let displays = crate::capture::winsize::display_sizes(&ws);
                    ws.into_iter()
                        .zip(displays)
                        .map(|(w, display)| {
                            let label = if w.title.is_empty() { w.app.clone() } else { format!("{} — {}", w.app, w.title) };
                            WindowEntry { id: w.id, label, size: w.size, display }
                        })
                        .collect()
                })
                .unwrap_or_default(),
            cameras: camera::cameras().into_iter().map(|d| Device { id: d.id, name: d.name }).collect(),
            mics: camera::microphones().into_iter().map(|d| Device { id: d.id, name: d.name }).collect(),
            ios: camera::ios_devices().into_iter().map(|d| Device { id: d.id, name: d.name }).collect(),
        }
    }
}

pub struct ProjectEntry {
    pub path: PathBuf,
    pub name: String,
    pub modified: SystemTime,
    pub duration_ms: f64,
}

pub fn scan_projects(dir: &Path) -> Vec<ProjectEntry> {
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some(project::EXTENSION) {
                continue;
            }
            let pkg = Package::new(&path);
            let Ok(meta) = project::read_json::<crate::project::recording::RecordingMeta>(&pkg.rec("meta.json")) else { continue };
            let modified = std::fs::metadata(pkg.project_file()).or_else(|_| e.metadata()).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
            out.push(ProjectEntry { name: pkg.name(), path, modified, duration_ms: meta.duration_ms });
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out
}

/// Thumbnails rendered on a background thread and cached on disk.
pub struct Thumbs {
    pub textures: HashMap<PathBuf, egui::TextureHandle>,
    pending: Arc<Mutex<Vec<(PathBuf, crate::render::Image)>>>,
    requested: std::collections::HashSet<PathBuf>,
    /// One background worker renders thumbnails in order (each needs a
    /// decoder and a GPU renderer, so they're never made in parallel).
    queue: Option<std::sync::mpsc::Sender<(PathBuf, egui::Context)>>,
}

impl Default for Thumbs {
    fn default() -> Self {
        Thumbs { textures: HashMap::new(), pending: Arc::new(Mutex::new(vec![])), requested: Default::default(), queue: None }
    }
}

impl Thumbs {
    pub fn get(&mut self, ctx: &egui::Context, path: &Path) -> Option<egui::TextureId> {
        for (p, img) in self.pending.lock().unwrap().drain(..) {
            let ci = egui::ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &img.rgba);
            self.textures.insert(p.clone(), ctx.load_texture(p.to_string_lossy(), ci, egui::TextureOptions::LINEAR));
        }
        if let Some(t) = self.textures.get(path) {
            return Some(t.id());
        }
        if self.requested.insert(path.to_path_buf()) {
            let pending = self.pending.clone();
            let tx = self.queue.get_or_insert_with(|| {
                let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, egui::Context)>();
                std::thread::spawn(move || {
                    for (p, ctx) in rx {
                        if let Some(img) = thumbnail(&p) {
                            pending.lock().unwrap().push((p, img));
                            ctx.request_repaint();
                        }
                    }
                });
                tx
            });
            let _ = tx.send((path.to_path_buf(), ctx.clone()));
        }
        None
    }

    pub fn forget(&mut self, path: &Path) {
        self.textures.remove(path);
        self.requested.remove(path);
    }
}

fn modified(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

/// Load `thumb.png` (unless the project changed since) or render one from a
/// moment without a zoom, so it shows the whole composition.
fn thumbnail(path: &Path) -> Option<crate::render::Image> {
    let pkg = Package::new(path);
    let thumb = path.join("thumb.png");
    if modified(&thumb) >= modified(&pkg.project_file())
        && let Ok(img) = image::open(&thumb)
    {
        let img = img.to_rgba8();
        return Some(crate::render::Image { width: img.width(), height: img.height(), rgba: img.into_raw() });
    }
    objc2::rc::autoreleasepool(|_| {
        let (p, rec) = pkg.load().ok()?;
        let mut scene = crate::engine::scene::Scene::new(p.clone(), &rec, 30.0);
        let d = scene.duration();
        let t = [(d * 0.25).min(1500.0), d * 0.1, d * 0.5, d * 0.75, 0.0]
            .into_iter()
            .find(|&t| crate::engine::zoom::active(&p.timeline.zooms, scene.map.to_source(t)).is_none())
            .unwrap_or(0.0);
        let frame = scene.frame(t, 270.0);
        let gpu = crate::render::Gpu::headless().ok()?;
        let mut r = crate::render::Renderer::new(gpu);
        r.prepare(&p.style, &rec, Some(path));
        let mut src = crate::media::FrameSource::open(&pkg.rec(&rec.meta.screen.file)).ok()?;
        if let Some(f) = src.frame_at(frame.source_ms) {
            f.with_bgra(|v| r.set_screen(v));
        }
        if let Some(cam) = &rec.meta.camera
            && let Ok(mut c) = crate::media::FrameSource::open(&pkg.rec(&cam.file))
            && let Some(f) = c.frame_at(frame.source_ms - cam.offset_ms)
        {
            f.with_bgra(|v| r.set_camera(v));
        }
        let img = r.render_to_image(&frame, &p.style);
        let _ = image::save_buffer(&thumb, &img.rgba, img.width, img.height, image::ExtendedColorType::Rgba8);
        Some(img)
    })
}

/// True while a shortcut button waits for keys (global hotkeys are paused
/// so the old combination reaches the field instead of starting a recording).
/// The start view's canvas in pixels (w << 32 | h), as last laid out; the
/// live preview is scaled to it.
static CANVAS_PX: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn canvas_px() -> [u32; 2] {
    let v = CANVAS_PX.load(std::sync::atomic::Ordering::Relaxed);
    [(v >> 32) as u32, v as u32]
}

pub static CAPTURING_SHORTCUT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A shortcut button that records the next key combination when clicked.
fn shortcut_row(ui: &mut Ui, label: &str, combo: &mut Option<Combo>) -> bool {
    let id = ui.id().with(("shortcut", label));
    let capturing = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    if capturing {
        CAPTURING_SHORTCUT.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let mut changed = false;
    widgets::control_row(ui, label, theme::CONTROL_H, |ui| {
        let text = if capturing { "Press keys…".to_string() } else { combo.map_or("None".into(), |c| c.label()) };
        let b = ui.add(egui::Button::new(text).selected(capturing).min_size(vec2(OPTION_W, theme::CONTROL_H)));
        if b.clicked() {
            ui.data_mut(|d| {
                d.insert_temp(id, !capturing);
            });
        }
        if capturing {
            let pressed = ui.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
                    _ => None,
                })
            });
            match pressed {
                Some((egui::Key::Escape, _)) => {
                    ui.data_mut(|d| d.insert_temp(id, false));
                }
                Some((egui::Key::Backspace | egui::Key::Delete, _)) => {
                    *combo = None;
                    changed = true;
                    ui.data_mut(|d| d.insert_temp(id, false));
                }
                Some((k, m)) => {
                    if let Some(c) = Combo::from_egui(k, m) {
                        *combo = Some(c);
                        changed = true;
                        ui.data_mut(|d| d.insert_temp(id, false));
                    }
                }
                None => {}
            }
        }
    });
    changed
}

pub enum Action {
    None,
    PreviewPrompter,
    ClosePreview,
    Record,
    SelectArea,
    HotkeysChanged,
    Open(PathBuf),
    RequestPermissions,
    /// Close the open recording (back to recording setup).
    Back,
    ResizeWindow { id: u32, width: u32, height: u32 },
    /// Pick a window on screen.
    SelectWindow,
    /// Remember the settings now (e.g. the camera bubble was restyled).
    SaveSettings,
}

/// Outcome of the last window resize, shown under the window picker.
static RESIZE_NOTE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

pub fn set_resize_note(note: Option<String>) {
    *RESIZE_NOTE.lock().unwrap_or_else(|e| e.into_inner()) = note;
}

fn size_label((w, h): (u32, u32)) -> String {
    format!("{w} × {h}")
}

/// The chosen window's size with a Resize menu (common sizes, saved sizes,
/// custom). Returns the size picked this frame.
pub fn window_size_row(ui: &mut Ui, s: &mut Settings, w: &WindowEntry) -> Option<(u32, u32)> {
    use crate::capture::winsize::PRESETS;
    let current = (w.size.0.round() as u32, w.size.1.round() as u32);
    let fits = |(a, b): (u32, u32)| a as f64 <= w.display.0 && b as f64 <= w.display.1 && (a, b) != current;
    let custom_id = ui.id().with("custom-window-size");
    let mut custom: Option<[u32; 2]> = ui.data(|d| d.get_temp(custom_id));
    let mut picked = None;
    ui.horizontal(|ui| {
        caption(ui, &format!("{} pt", size_label(current)));
        let id = egui::Id::new("resize-menu");
        let resize = widgets::flat_button(ui, "Resize", Some(widgets::Icon::AngleDown), egui::Popup::is_id_open(ui.ctx(), id));
        widgets::menu_popup_sized(ui, &resize, widgets::MENU_W).id(id).show(|ui| {
            widgets::menu_contents(ui, widgets::MENU_W);
            widgets::menu_heading(ui, "Resize window");
            let mut size_row = |ui: &mut Ui, size: (u32, u32)| {
                if widgets::menu_item_enabled(ui, &size_label(size), false, fits(size)).clicked() {
                    picked = Some(size);
                }
            };
            widgets::menu_section(ui, PRESETS[0].0);
            for &size in PRESETS[0].1 {
                size_row(ui, size);
            }
            for (name, sizes) in &PRESETS[1..] {
                widgets::menu_button(ui, name, |ui| {
                    for &size in *sizes {
                        size_row(ui, size);
                    }
                });
            }
            widgets::menu_divider(ui);
            widgets::menu_section(ui, "Saved sizes");
            if s.window_sizes.is_empty() {
                widgets::menu_item_enabled(ui, "No saved sizes", false, false);
            }
            for &size in &s.window_sizes {
                size_row(ui, size);
            }
            let known = PRESETS.iter().any(|(_, l)| l.contains(&current)) || s.window_sizes.contains(&current);
            if widgets::menu_item_enabled(ui, "Save current size", false, !known).clicked() {
                s.window_sizes.push(current);
            }
            if !s.window_sizes.is_empty() {
                widgets::menu_button(ui, "Delete saved size", |ui| {
                    let mut gone = None;
                    for &size in &s.window_sizes {
                        if widgets::menu_item(ui, &size_label(size), false).clicked() {
                            gone = Some(size);
                        }
                    }
                    if let Some(g) = gone {
                        s.window_sizes.retain(|x| *x != g);
                    }
                });
            }
            widgets::menu_divider(ui);
            let custom_button = ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new("Custom…"));
            if custom_button.clicked() {
                custom = Some([current.0, current.1]);
            }
        });
    });
    if let Some(c) = &mut custom {
        let mut done = false;
        ui.horizontal(|ui| {
            let max = (w.display.0.min(10_000.0) as u32, w.display.1.min(10_000.0) as u32);
            ui.add(egui::DragValue::new(&mut c[0]).range(200..=max.0).suffix(" w"));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut c[1]).range(200..=max.1).suffix(" h"));
            // Consume Return/Esc so a surrounding picker doesn't act on them too.
            if ui.button("Resize").clicked() || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
                picked = Some((c[0], c[1]));
                done = true;
            }
            if ui.button("Cancel").clicked() || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                done = true;
            }
        });
        if done {
            custom = None;
        }
    }
    ui.data_mut(|d| match custom {
        Some(c) => {
            d.insert_temp(custom_id, c);
        }
        None => {
            d.remove::<[u32; 2]>(custom_id);
        }
    });
    if let Some(note) = RESIZE_NOTE.lock().unwrap_or_else(|e| e.into_inner()).as_deref() {
        caption(ui, note);
    }
    picked
}

/// Combo box filling the sidebar's width.
fn combo<T: Clone + PartialEq>(ui: &mut Ui, id: &'static str, value: &mut T, options: &[(T, String)]) {
    ui.push_id(id, |ui| panel::dropdown(ui, "", value, options));
}

const OPTION_W: f32 = 128.0;

fn panel_button(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new(label))
}

/// Capture sources shown in normal builds. The device implementation remains
/// intact for a unique `ios-capture` build.
fn source_options() -> Vec<(SourceKind, &'static str)> {
    let mut options = vec![
        (SourceKind::Display, source_name(SourceKind::Display)),
        (SourceKind::Window, source_name(SourceKind::Window)),
        (SourceKind::Area, source_name(SourceKind::Area)),
    ];
    if cfg!(feature = "ios-capture") {
        options.push((SourceKind::Device, source_name(SourceKind::Device)));
    }
    options
}

/// Do not leave an invisible device selected when upgrading from a build that
/// offered it. Other settings and the saved iOS device id are left untouched.
fn normalize_source(s: &mut Settings) -> Action {
    if !cfg!(feature = "ios-capture") && s.source == SourceKind::Device {
        s.source = SourceKind::Display;
        Action::SaveSettings
    } else {
        Action::None
    }
}

/// Recording setup for the sidebar.
pub fn record_settings(ui: &mut Ui, s: &mut Settings, dev: &mut Devices, permission_note: Option<&str>) -> Action {
    let mut action = normalize_source(s);
    panel::begin(ui);
    ui.add_space(f32::from(theme::PANEL_INSET));
    if let Some(note) = permission_note {
        egui::Frame::new()
            .fill(Color32::from_rgba_unmultiplied(255, 159, 10, 30))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.label(theme::text(theme::TypeRole::Caption, note, pal(ui).text));
                if panel_button(ui, "Request access").clicked() {
                    action = Action::RequestPermissions;
                }
            });
        gap(ui, theme::SECTION_GAP);
    }

    heading_text(ui, "Capture");
    panel::segments(ui, "", &mut s.source, &source_options());
    match s.source {
        SourceKind::Display => {
            let mut displays = vec![(0, "Main display".to_string())];
            displays.extend(dev.displays.iter().cloned());
            combo(ui, "display", &mut s.display, &displays);
        }
        SourceKind::Window => {
            let mut windows = vec![(None, "Choose a window".to_string())];
            windows.extend(dev.windows.iter().map(|d| (Some(d.id), d.label.clone())));
            combo(ui, "window", &mut s.window, &windows);
            widgets::control_pair(ui, |cols| {
                let size = vec2(cols[0].available_width(), theme::CONTROL_H);
                if cols[0].add_sized(size, egui::Button::new("Select window…")).on_hover_text("Click a window on screen").clicked() {
                    action = Action::SelectWindow;
                }
                if cols[1].add_sized(size, egui::Button::new("Refresh list")).clicked() {
                    *dev = Devices::load();
                }
            });
            if let Some(w) = dev.windows.iter().find(|w| Some(w.id) == s.window)
                && let Some((width, height)) = window_size_row(ui, s, w)
            {
                action = Action::ResizeWindow { id: w.id, width, height };
            }
        }
        SourceKind::Device => {
            if dev.ios.is_empty() {
                caption(ui, "Connect an iPhone or iPad with a cable, unlock it and trust this Mac.");
            } else {
                if s.ios_device.as_ref().is_none_or(|id| !dev.ios.iter().any(|d| &d.id == id)) {
                    s.ios_device = dev.ios.first().map(|d| d.id.clone());
                }
                let devices: Vec<_> = dev.ios.iter().map(|d| (Some(d.id.clone()), d.name.clone())).collect();
                combo(ui, "ios", &mut s.ios_device, &devices);
            }
            if panel_button(ui, "Refresh devices").clicked() {
                *dev = Devices::load();
            }
        }
        SourceKind::Area => {
            if panel_button(ui, "Select area…").on_hover_text("Drag a region on the screen").clicked() {
                action = Action::SelectArea;
            }
            let summary = format!("Dimensions  ·  {:.0} × {:.0} pt at {:.0}, {:.0}", s.area[2], s.area[3], s.area[0], s.area[1]);
            widgets::disclosure(summary).id_salt("area-dimensions").show(ui, |ui| {
                for (i, label) in ["Left", "Top", "Width", "Height"].iter().enumerate() {
                    widgets::control_row(ui, label, theme::CONTROL_H, |ui| {
                        ui.add_sized([OPTION_W, theme::CONTROL_H], egui::DragValue::new(&mut s.area[i]).speed(1.0).suffix(" pt").range(0.0..=8000.0))
                            .on_hover_text("Drag to adjust or click to type. Hold Shift while dragging for finer control.");
                    });
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().button_padding.x = 2.0;
                    let width = (ui.available_width() - 2.0 * theme::ROW_GAP) / 3.0;
                    for (name, w, h) in [("1280×720", 1280.0, 720.0), ("1920×1080", 1920.0, 1080.0), ("1080×1080", 1080.0, 1080.0)] {
                        if ui.add_sized([width, theme::CONTROL_H], egui::Button::new(theme::text(theme::TypeRole::CompactButton, name, pal(ui).text))).clicked() {
                            s.area[2] = w;
                            s.area[3] = h;
                        }
                    }
                });
            });
        }
    }

    panel::divider(ui);
    heading_text(ui, "Sources");
    toggle_row(ui, "Camera", &mut s.camera);
    if s.camera {
        let mut cams = vec![(None, "System default".to_string())];
        cams.extend(dev.cameras.iter().map(|m| (Some(m.id.clone()), m.name.clone())));
        combo(ui, "cam", &mut s.camera_id, &cams);
        widgets::disclosure("Camera appearance").show(ui, |ui| {
            let pending = ui.id().with("pending-camera-save");
            if widgets::camera_look(ui, &mut s.camera_style) {
                ui.data_mut(|d| d.insert_temp(pending, true));
            }
            if !ui.input(|i| i.pointer.any_down()) && ui.data_mut(|d| d.remove_temp::<bool>(pending)).unwrap_or(false) {
                action = Action::SaveSettings;
            }
            widgets::description(ui, "Drag the camera in the preview to move it. It snaps to corners.");
        });
    }
    toggle_row(ui, "Microphone", &mut s.mic);
    if s.mic {
        let mut mics = vec![(None, "System default".to_string())];
        mics.extend(dev.mics.iter().map(|m| (Some(m.id.clone()), m.name.clone())));
        combo(ui, "mic", &mut s.mic_id, &mics);
        if crate::capture::camera::builtin_mic_off(s.mic_id.as_deref()) {
            widgets::description(ui, "The lid is closed, so the built-in microphone only records silence. Choose another microphone.");
        }
    }
    toggle_row(ui, "System audio", &mut s.system_audio);

    recording_options(ui, s, action)
}

pub(super) fn preview_id() -> egui::Id {
    egui::Id::new("teleprompter-preview")
}

pub(super) fn script_settings(ui: &mut Ui, tp: &mut TeleprompterSettings) -> Action {
    use crate::engine::prompter::Placement;
    panel::begin(ui);
    let mut changed = panel::switch(ui, "Teleprompter", &mut tp.enabled, true).changed();
    let mut preview = ui.data(|d| d.get_temp::<bool>(preview_id()).unwrap_or(false));
    let clicked = panel::switch(ui, "Show teleprompter preview", &mut preview, false)
        .on_hover_text("Rehearse without recording. Voice activation uses the microphone.").changed();
    let mut floating = tp.placement_enum() == Placement::Floating;
    if toggle_row(ui, "Floating window", &mut floating) {
        tp.set_placement(if floating { Placement::Floating } else { Placement::Notch });
        changed = true;
    }
    let mut size = f64::from(tp.font_size) / 20.;
    if panel::slider(ui, "Text size", &mut size, 0.7..=1.7, 0.05, "×") {
        tp.font_size = (size * 20.).round() as f32;
        changed = true;
    }
    let mut opacity = (f64::from(tp.opacity) * 100.).round();
    if panel::slider(ui, "Opacity", &mut opacity, 25.0..=95.0, 1., "%") {
        tp.opacity = (opacity / 100.) as f32;
        changed = true;
    }
    panel::divider(ui);
    heading_text(ui, "Script");
    if !tp.script.is_empty() {
        let rect = ui.min_rect();
        let clear = ui.interact(egui::Rect::from_min_size(rect.right_bottom()-vec2(52.,15.), vec2(52.,15.)),
            ui.id().with("clear-script"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.painter().text(clear.rect.right_center(), egui::Align2::RIGHT_CENTER, "Clear…", egui::FontId::proportional(13.), pal(ui).secondary);
        clear.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Clear script"));
        widgets::menu_popup_sized(ui, &clear, widgets::MENU_W).id(egui::Id::new("clear-script-menu")).show(|ui| {
            widgets::menu_contents(ui, widgets::MENU_W);
            if widgets::menu_item(ui, "Clear entire script", false).clicked() {
                tp.script.clear();
                changed = true;
                ui.close();
            }
        });
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 294.), Sense::hover());
    panel::pad(ui, rect);
    let mut editor = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(12.)));
    let focused = egui::ScrollArea::vertical().id_salt("script-text").auto_shrink(false).show(&mut editor, |ui| {
        let edit = egui::TextEdit::multiline(&mut tp.script)
            .frame(egui::Frame::NONE).desired_width(f32::INFINITY).desired_rows(17)
            .hint_text(RichText::new("Type or paste your script…").color(pal(ui).secondary))
            .font(egui::FontId::proportional(13.));
        let response = ui.add(edit);
        changed |= response.changed();
        response.has_focus()
    }).inner;
    if focused {
        ui.painter().rect_stroke(rect, 8, Stroke::new(1.5, pal(ui).accent_line), egui::StrokeKind::Inside);
    }
    panel::divider(ui);
    let anchor = Placement::GRID.iter().position(|&p| p == tp.placement_enum()).unwrap_or(1);
    let (mut x, mut y) = ((anchor % 3) as f64 / 2., (anchor / 3) as f64 / 2.);
    if panel::position(ui, &mut x, &mut y, true) {
        tp.set_placement(Placement::GRID[(y * 2.) as usize * 3 + (x * 2.) as usize]);
        changed = true;
    }
    panel::divider(ui);
    ui.add_space(1.5);
    heading_text(ui, "Scrolling");
    ui.add_space(1.5);
    changed |= panel::dropdown(ui, "Trigger", &mut tp.auto_scroll, &[(true, "Voice activated"), (false, "Manual")]);
    let mut pace = f64::from(tp.wpm);
    if panel::slider(ui, "Speed", &mut pace, 80.0..=260.0, 5., "w/m") {
        tp.wpm = pace as f32;
        changed = true;
    }
    if clicked {
        if preview { Action::PreviewPrompter } else { Action::ClosePreview }
    } else if changed { Action::SaveSettings } else { Action::None }
}

fn recording_options(ui: &mut Ui, s: &mut Settings, mut action: Action) -> Action {
    panel::divider(ui);
    heading_text(ui, "Recording");
    panel::segments(ui, "Frame rate", &mut s.fps, &[(30, "30 fps"), (60, "60 fps")]);
    panel::segments(ui, "Countdown", &mut s.countdown, &[(false, "Off"), (true, "3 sec")]);
    toggle_row(ui, "Record keystrokes", &mut s.keys);
    let id = ui.id().with("shortcut-settings");
    let mut expanded = ui.data(|d| d.get_temp(id).unwrap_or(false));
    if panel::switch(ui, "Keyboard shortcuts", &mut expanded, false).on_hover_text("Show shortcut settings").changed() {
        ui.data_mut(|d| d.insert_temp(id, expanded));
    }
    if expanded {
        let mut changed = false;
        changed |= shortcut_row(ui, "Start / stop", &mut s.hotkeys.record);
        changed |= shortcut_row(ui, "Pause / resume", &mut s.hotkeys.pause);
        changed |= shortcut_row(ui, "Cancel recording", &mut s.hotkeys.cancel);
        widgets::description(ui, "Click a shortcut, then press the new keys (⌫ clears, ⎋ keeps it).");
        if changed {
            action = Action::HotkeysChanged;
        }
    }
    if matches!(s.source, SourceKind::Display | SourceKind::Area) {
        panel::divider(ui);
        heading_text(ui, "Desktop");
        toggle_row(ui, "Hide desktop icons", &mut s.hide_desktop_icons);
        toggle_row(ui, "Hide Dock", &mut s.hide_dock);
    }
    action
}

/// One line describing what Record will capture.
pub fn source_summary(s: &Settings, dev: &Devices) -> String {
    let source = match s.source {
        SourceKind::Display => dev.displays.iter().find(|d| d.0 == s.display).map_or("Main display".to_string(), |d| d.1.split(" — ").next().unwrap_or("Display").to_string()),
        SourceKind::Window => s.window.and_then(|w| dev.windows.iter().find(|d| d.id == w)).map_or("A window (pick it next)".to_string(), |d| d.label.clone()),
        SourceKind::Area => format!("Area {:.0} × {:.0}", s.area[2], s.area[3]),
        SourceKind::Device => s.ios_device.as_ref().and_then(|id| dev.ios.iter().find(|d| &d.id == id)).map_or("iPhone / iPad".to_string(), |d| d.name.clone()),
    };
    let on = |b: bool| if b { "on" } else { "off" };
    format!("{source}  ·  system audio {}  ·  mic {}  ·  camera {}", on(s.system_audio), on(s.mic), on(s.camera))
}

fn source_name(k: SourceKind) -> &'static str {
    match k {
        SourceKind::Display => "Display",
        SourceKind::Window => "Window",
        SourceKind::Area => "Area",
        SourceKind::Device => "iPhone/iPad",
    }
}

/// Outer popup width: 384 pt content, the shared 6 pt menu inset on each side,
/// and 1 pt stroke per side.
const RECENTS_W: f32 = 384.0 + 2.0 * (widgets::MENU_INSET as f32) + 2.0;
const RECENT_ROW_H: f32 = 48.0;
const RECENT_INSET: f32 = 6.;

pub(super) fn recent_context_menu_id(index: usize) -> egui::Id {
    egui::Id::new(("recent-context-menu", index))
}

/// Recent recordings, newest first, with small thumbnails; plus Open… and
/// Show in Finder for the recordings folder. Opened from the toolbar's
/// recordings menu in both recording setup and the editor.
pub fn recents(ui: &mut Ui, projects: &[ProjectEntry], thumbs: &mut Thumbs, current: Option<&Path>, dir: &Path) -> Action {
    const LIST_MAX_H: f32 = 6.0 * RECENT_ROW_H + 5.0 * theme::DETAIL_GAP;
    let p = pal(ui);
    let mut action = Action::None;
    widgets::menu_contents(ui, RECENTS_W);
    let width = ui.available_width();
    let header_h = theme::TypeRole::Heading.line_height().max(theme::TypeRole::Metadata.line_height());
    let (row, _) = ui.allocate_exact_size(vec2(width, header_h + 8.), Sense::hover());
    let row = row.shrink2(vec2(8., 0.));
    let heading = ui.painter().layout_job(theme::singleline_job(
        theme::TypeRole::Heading,
        "Recent recordings",
        p.text,
    ));
    ui.painter().galley(row.left_center() - vec2(0.0, heading.size().y / 2.0), heading, p.text);
    if !projects.is_empty() {
        let metadata = ui.painter().layout_job(theme::singleline_job(
            theme::TypeRole::Metadata,
            format!("{} total", projects.len()),
            p.secondary,
        ));
        ui.painter().galley(
            row.right_center() - vec2(metadata.size().x, metadata.size().y / 2.0),
            metadata,
            p.secondary,
        );
    }
    gap(ui, theme::DETAIL_GAP);
    if projects.is_empty() {
        recordings_empty(ui);
    } else {
        egui::ScrollArea::vertical().id_salt("recordings-list").max_height(LIST_MAX_H).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = theme::DETAIL_GAP;
            action = recent_list(ui, projects, thumbs, current, ui.available_width());
        });
    }
    widgets::menu_divider(ui);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::ROW_GAP;
        let size = vec2((ui.available_width() - theme::ROW_GAP) / 2.0, theme::CONTROL_H);
        let open = ui.add_sized(size, egui::Button::new("Open recording…"));
        if open.on_hover_text("Choose a recording on disk").clicked() {
            ui.close();
            if let Some(f) = rfd::FileDialog::new().set_directory(dir).pick_folder() {
                action = Action::Open(f);
            }
        }
        if ui.add_sized(size, egui::Button::new("Show in Finder")).on_hover_text("Show the recordings folder").clicked() {
            super::macos::open_folder(dir);
            ui.close();
        }
    });
    action
}

/// Empty state for the recordings menu: what is missing and what fills it.
fn recordings_empty(ui: &mut Ui) {
    let p = pal(ui);
    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(46.0, 34.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(8), p.control);
        ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, p.control_border), egui::StrokeKind::Inside);
        widgets::Icon::Play.paint(ui, rect.center(), 16.0, p.secondary);
        gap(ui, theme::ROW_GAP);
        ui.label(theme::text(theme::TypeRole::Heading, "No recordings yet", p.text));
        gap(ui, theme::DETAIL_GAP);
        caption(ui, "Record your screen and it will show up here.");
    });
}

/// Rows of recent recordings with thumbnails, newest first.
fn recent_list(ui: &mut Ui, projects: &[ProjectEntry], thumbs: &mut Thumbs, current: Option<&Path>, width: f32) -> Action {
    let mut action = Action::None;
    let p = pal(ui);
    for (index, e) in projects.iter().enumerate() {
        let open = current == Some(e.path.as_path());
        let (rect, resp) = ui.allocate_exact_size(vec2(width, RECENT_ROW_H), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, open, &e.name));
        if resp.hovered() || open {
            ui.painter().rect_filled(rect, CornerRadius::same(7), if open { p.pressed } else { p.hover });
        }
        if resp.has_focus() {
            ui.painter().rect_stroke(rect, CornerRadius::same(7), Stroke::new(1.5, p.accent_line), egui::StrokeKind::Inside);
        }
        let content = rect.shrink(RECENT_INSET);
        let thumb = egui::Rect::from_min_size(content.min, vec2(64.0, content.height()));
        ui.painter().rect_filled(thumb, CornerRadius::same(5), p.control);
        if let Some(tex) = thumbs.get(ui.ctx(), &e.path) {
            egui::Image::new((tex, thumb.size())).corner_radius(5).paint_at(ui, thumb);
        }
        let x = thumb.right() + theme::ROW_GAP;
        // Reserve the same column on every row so opening a project never reflows its name.
        let check = rect.right_center() - vec2(16., 0.);
        let text_w = check.x - 8.0 - theme::ROW_GAP - x;
        if open {
            widgets::Icon::Checkmark.paint(ui, check, 16.0, p.accent_text);
        }
        let mut name_job = theme::singleline_job(theme::TypeRole::Button, e.name.clone(), p.text);
        name_job.wrap.max_width = text_w;
        name_job.wrap.max_rows = 1;
        name_job.wrap.break_anywhere = true;
        let name = ui.painter().layout_job(name_job);
        let elided = name.elided;
        let name_h = name.size().y;
        let meta = ui.painter().layout_job(theme::singleline_job(
            theme::TypeRole::Metadata,
            format!("{}  ·  {}", widgets::fmt_time(e.duration_ms), ago(e.modified)),
            p.secondary,
        ));
        let metadata_h = theme::TypeRole::Metadata.line_height();
        let top = rect.center().y - (name_h + theme::DETAIL_GAP + metadata_h) / 2.0;
        ui.painter().galley(egui::pos2(x, top), name, p.text);
        let meta_y = top + name_h + theme::DETAIL_GAP + (metadata_h - meta.size().y) / 2.0;
        ui.painter().galley(egui::pos2(x, meta_y), meta, p.secondary);
        let resp = if elided { resp.on_hover_text(&e.name) } else { resp };
        if resp.clicked() {
            if !open {
                action = Action::Open(e.path.clone());
            }
            ui.close();
        }
        widgets::nested_context_menu(ui, &resp, recent_context_menu_id(index), |ui| {
            if widgets::menu_item(ui, "Show in Finder", false).clicked() {
                super::macos::reveal(&e.path);
                ui.close();
                egui::Popup::close_id(ui.ctx(), recordings_menu_id());
            }
        });
    }
    action
}

/// What the editor's title bar needs from the app: recording settings and
/// recent recordings. Its `action` is handled after the frame.
pub struct Chrome<'a> {
    pub settings: &'a mut Settings,
    pub devices: &'a mut Devices,
    pub projects: &'a [ProjectEntry],
    pub thumbs: &'a mut Thumbs,
    pub action: Action,
}

pub(super) fn recordings_menu_id() -> egui::Id {
    egui::Id::new("toolbar-recordings")
}

pub(super) fn record_options_menu_id() -> egui::Id {
    egui::Id::new("toolbar-record-options")
}

impl Chrome<'_> {
    pub(super) fn script_panel(&mut self, ui: &mut Ui) {
        let action = script_settings(ui, &mut self.settings.teleprompter);
        self.set(action);
    }

    fn set(&mut self, a: Action) {
        if !matches!(a, Action::None) {
            self.action = a;
        }
    }

    /// The title opens recents on both screens. Always reserve the chevron.
    pub(super) fn navigation(&mut self, ui: &mut Ui, title: &str, open: Option<&Path>, right: f32) {
        if open.is_some() {
            let back = widgets::icon_button(ui, widgets::Icon::AngleLeft, true);
            widgets::toolbar_tooltip(ui, &back, "Back to recording setup");
            if back.clicked() {
                self.set(Action::Back);
            }
            widgets::gap_x(ui, theme::DETAIL_GAP);
        }
        let recordings_open = egui::Popup::is_id_open(ui.ctx(), recordings_menu_id());
        let (r, elided) = widgets::tool_menu_button(ui, title, right - ui.cursor().left(), recordings_open);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{title}, recent recordings")));
        let dir = self.settings.dir();
        let mut a = Action::None;
        widgets::menu_popup(ui, &r)
            .id(recordings_menu_id())
            // Rows dismiss explicitly after acting so a right-click can keep the
            // library open while its context menu is showing.
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                a = recents(ui, self.projects, self.thumbs, open, &dir);
            });
        let recordings_open = egui::Popup::is_id_open(ui.ctx(), recordings_menu_id());
        if !recordings_open && !r.clicked() {
            widgets::toolbar_tooltip(ui, &r, if elided { title } else { "Recent recordings" });
        }
        self.set(a);
    }

    pub(super) fn record_width(&self, ui: &Ui) -> f32 {
        let label = format!("Record {}", source_name(self.settings.source));
        widgets::tool_button_width(ui, &label) + theme::ROW_GAP + theme::TOOLBAR_BUTTON
    }

    /// The main button records immediately. Its chevron edits the next capture.
    pub fn record_controls(&mut self, ui: &mut Ui) {
        let mut a = normalize_source(self.settings);
        let s = &mut *self.settings;
        let source = source_name(s.source);
        let label = format!("Record {source}");
        let p = pal(ui);
        let gap = theme::ROW_GAP;
        let menu_w = theme::TOOLBAR_BUTTON;
        let main_w = widgets::tool_button_width(ui, &label);
        let width = main_w + gap + menu_w;
        let (group, _) = ui.allocate_exact_size(vec2(width, theme::TOOLBAR_BUTTON), Sense::hover());
        let main_rect = egui::Rect::from_min_size(group.min, vec2(main_w, group.height()));
        let menu_rect = egui::Rect::from_min_max(
            egui::pos2(main_rect.right() + gap, group.top()),
            group.max,
        );
        let main_id = ui.id().with("record-main");
        let menu_id = ui.id().with("record-options");
        // Read non-pointer activation before any widget can surrender focus.
        let non_pointer_clicked = |id| {
            let keyboard = ui.ctx().memory(|memory| memory.has_focus(id)) && ui.input(|input| {
                input.key_pressed(egui::Key::Space) || input.key_pressed(egui::Key::Enter)
            });
            let accesskit = ui.input(|input| {
                input.has_accesskit_action_request(id, egui::accesskit::Action::Click)
            });
            keyboard || accesskit
        };
        let main_non_pointer_clicked = non_pointer_clicked(main_id);
        let menu_non_pointer_clicked = non_pointer_clicked(menu_id);
        let main = ui.interact(main_rect, main_id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let menu = ui.interact(menu_rect, menu_id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        // Claim direct hits in the spacer before hit slop can assign them to
        // either half. Omit FOCUSABLE so the spacer stays out of tab navigation.
        let gap_rect = egui::Rect::from_min_max(main_rect.right_top(), menu_rect.left_bottom());
        let _ = ui.interact(gap_rect, ui.id().with("record-gap"), Sense::CLICK);

        // A frame can coalesce several gestures, and egui hit-tests only its
        // latest pointer position. Pair each release with its own press and
        // click budget instead of combining independent releases in the frame.
        #[derive(Clone, Copy)]
        struct PointerPress {
            pos: egui::Pos2,
            started: f64,
            moved_too_far: bool,
        }
        let press_id = ui.id().with("record-pointer-press");
        let (max_click_dist, max_click_duration) = ui.ctx().options(|options| {
            (options.input_options.max_click_dist, options.input_options.max_click_duration)
        });
        let time = ui.input(|input| input.time);
        let mut press = ui.ctx().data(|data| data.get_temp::<PointerPress>(press_id));
        let mut main_pointer_release = false;
        let mut menu_pointer_release = false;
        ui.input(|input| {
            for event in &input.events {
                match event {
                    egui::Event::PointerMoved(pos) => {
                        if let Some(press) = press.as_mut() {
                            press.moved_too_far |= press.pos.distance(*pos) > max_click_dist;
                        }
                    }
                    egui::Event::PointerButton { pos, pressed, button, .. } => {
                        if *pressed {
                            press = Some(PointerPress { pos: *pos, started: time, moved_too_far: false });
                        } else {
                            if *button == egui::PointerButton::Primary
                                && let Some(press) = press
                                && !press.moved_too_far
                                && time - press.started <= max_click_duration
                            {
                                main_pointer_release |= main_rect.contains(press.pos) && main_rect.contains(*pos);
                                menu_pointer_release |= menu_rect.contains(press.pos) && menu_rect.contains(*pos);
                            }
                            press = None;
                        }
                    }
                    _ => {}
                }
            }
        });
        if let Some(press) = press {
            ui.ctx().data_mut(|data| data.insert_temp(press_id, press));
        } else {
            ui.ctx().data_mut(|data| data.remove::<PointerPress>(press_id));
        }

        let main_clicked = main_non_pointer_clicked
            || (main.clicked_by(egui::PointerButton::Primary) && main_pointer_release);
        let menu_clicked = menu_non_pointer_clicked
            || (menu.clicked_by(egui::PointerButton::Primary) && menu_pointer_release);
        main.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Record {source}")));
        menu.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Recording options"));

        let options_open = egui::Popup::is_id_open(ui.ctx(), record_options_menu_id()) != menu_clicked;
        let painter = ui.painter();
        painter.rect(group, 8, p.control, Stroke::new(1., p.control_border), egui::StrokeKind::Inside);
        let divider = gap_rect.center().x;
        painter.vline(divider, group.top() + 8. ..=group.bottom() - 8., Stroke::new(1., p.control_border));
        // Paint to the divider while keeping the spacer inert for both actions.
        for (rect, corners, response, open) in [
            (group.with_max_x(divider), CornerRadius { nw: 8, sw: 8, ..Default::default() }, &main, false),
            (group.with_min_x(divider), CornerRadius { ne: 8, se: 8, ..Default::default() }, &menu, options_open),
        ] {
            if open || response.hovered() {
                let fill = if open || response.is_pointer_button_down_on() { p.pressed } else { p.hover };
                painter.rect_filled(rect, corners, fill);
            }
            if response.has_focus() {
                painter.rect_stroke(rect, corners, Stroke::new(1.5, p.text), egui::StrokeKind::Inside);
            }
        }
        painter.circle_filled(main_rect.left_center() + vec2(18., 0.), 6., RED);
        painter.text(main_rect.left_center() + vec2(32., 0.), egui::Align2::LEFT_CENTER, &label, theme::TypeRole::Button.font(), p.text);
        let arrow = group.with_min_x(divider).center();
        widgets::chevron(ui, arrow, 12., if options_open || menu.hovered() { p.text } else { p.secondary }, options_open);

        widgets::menu_popup_sized(ui, &menu, widgets::MENU_W)
            .open_memory(menu_clicked.then_some(egui::containers::SetOpenCommand::Toggle))
            .id(record_options_menu_id())
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                widgets::menu_contents(ui, widgets::MENU_W);
                widgets::menu_heading(ui, "Recording options");
                widgets::menu_section(ui, "Source");
                for (kind, label) in source_options() {
                    if widgets::menu_radio(ui, label, &mut s.source, kind).changed() {
                        a = Action::SaveSettings;
                    }
                }
                widgets::menu_divider(ui);
                widgets::menu_section(ui, "Capture");
                if widgets::menu_checkbox(ui, "System audio", &mut s.system_audio).changed() {
                    a = Action::SaveSettings;
                }
                if widgets::menu_checkbox(ui, "Microphone", &mut s.mic).changed() {
                    a = Action::SaveSettings;
                }
                if widgets::menu_checkbox(ui, "Camera", &mut s.camera).changed() {
                    a = Action::SaveSettings;
                }
                widgets::menu_divider(ui);
                let setup = ui.add_sized([ui.available_width(), theme::CONTROL_H], egui::Button::new("Recording setup…"));
                if setup.on_hover_text("Open all recording and teleprompter settings").clicked() {
                    a = Action::Back;
                    ui.close();
                }
            });
        let options_open = egui::Popup::is_id_open(ui.ctx(), record_options_menu_id());
        if !options_open && !menu_clicked {
            widgets::toolbar_tooltip(ui, &menu, "Choose the source and capture options");
        }
        let record_tooltip = format!("{}  ({})", source_summary(s, self.devices), s.hotkeys.record_label());
        widgets::toolbar_tooltip(ui, &main, &record_tooltip);
        if main_clicked {
            a = Action::Record;
        }
        self.set(a);
    }
}

/// What the recording-setup view shows live: the source's preview, the
/// camera's, audio levels (None = that input is off) and why there's no
/// preview, if there isn't one.
#[derive(Default)]
pub struct LiveView {
    pub screen: Option<(egui::TextureId, egui::Vec2)>,
    pub camera: Option<(egui::TextureId, egui::Vec2)>,
    pub system_level: Option<f32>,
    pub mic_level: Option<f32>,
    pub note: Option<String>,
    /// Shown over the live screen (e.g. Glide itself covers the display).
    pub covered: Option<String>,
}

const RED: Color32 = Color32::from_rgb(255, 69, 58);
const SIDEBAR_W: f32 = theme::PANEL_W;

fn audio_control(ui: &mut Ui, rect: egui::Rect, label: &str, on: &mut bool, level: Option<f32>) -> bool {
    let p = pal(ui);
    let mut response = ui.interact(rect, ui.id().with(label), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, *on, label));
    let painter = ui.painter();
    if response.hovered() || response.is_pointer_button_down_on() {
        painter.rect_filled(rect, 7, if response.is_pointer_button_down_on() { p.pressed } else { p.hover });
    }
    if response.has_focus() {
        painter.rect_stroke(rect, 7, Stroke::new(1.5, p.accent_line), egui::StrokeKind::Inside);
    }
    let fg = if *on { p.text } else { p.secondary };
    painter.text(rect.left_center() + vec2(10., 0.), egui::Align2::LEFT_CENTER, label,
        theme::TypeRole::Body.font(), fg);
    let center = rect.right_center() - vec2(32., 0.);
    if !*on {
        painter.text(center, egui::Align2::CENTER_CENTER, "Off", theme::TypeRole::Caption.font(), p.secondary);
    } else {
        let db = 20. * level.unwrap_or_default().max(1e-6).log10();
        for i in 0..11 {
            let threshold = -60. + i as f32 * 5.4;
            let color = match i {
                _ if db < threshold => p.pressed,
                10 => RED,
                8..=9 => Color32::from_rgb(238, 173, 44),
                _ => Color32::from_rgb(48, 185, 111),
            };
            let pos = center + vec2((i as f32 - 5.) * 4., 0.);
            painter.rect_filled(egui::Rect::from_center_size(pos, vec2(2.5, 12.)), 1, color);
        }
    }
    let verb = if *on { "Disable" } else { "Enable" };
    response.on_hover_text(format!("{verb} {}", label.to_lowercase())).changed()
}

fn capture_strip(ui: &mut Ui, s: &mut Settings, dev: &Devices, live: &LiveView) -> Action {
    let p = pal(ui);
    let strip = egui::Rect::from_center_size(ui.max_rect().center(), vec2(520., 48.));
    let painter = ui.painter().clone();
    painter.rect(strip, 14, p.popover, Stroke::new(1., p.control_border), egui::StrokeKind::Inside);
    let mut x = strip.left() + 8.;
    let mut slot = |width: f32| {
        let rect = egui::Rect::from_min_size(egui::pos2(x, strip.top() + 8.), vec2(width, 32.));
        x += width;
        rect
    };
    let mut changed = audio_control(ui, slot(146.), "Microphone", &mut s.mic, live.mic_level);
    slot(theme::ROW_GAP);
    changed |= audio_control(ui, slot(118.), "System", &mut s.system_audio, live.system_level);
    slot(12.0);
    let timer = slot(64.);
    let countdown = ui
        .scope_builder(egui::UiBuilder::new().max_rect(timer), |ui| {
            widgets::flat_button_sized(
                ui,
                if s.countdown { "3 s" } else { "Off" },
                Some(widgets::Icon::Stopwatch),
                false,
                timer.size(),
            )
        })
        .inner;
    if countdown.clicked() {
        s.countdown = !s.countdown;
        changed = true;
    }
    countdown.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, s.countdown, "3 second countdown"));
    countdown.on_hover_text("Toggle 3 second countdown");
    slot(16.0);
    let record = slot(140.);
    let title = match s.source {
        SourceKind::Area => "Select area…",
        SourceKind::Window if s.window.is_none() => "Select window…",
        SourceKind::Window => "Record window",
        SourceKind::Display => "Record display",
        SourceKind::Device => "Record device",
    };
    let button = egui::Button::new(theme::text(theme::TypeRole::PrimaryButton, format!("     {title}"), p.window))
        .fill(p.text).corner_radius(8).stroke(Stroke::NONE);
    let response = ui.put(record, button);
    let center = response.rect.center();
    let width = painter.layout_no_wrap(title.to_owned(), theme::TypeRole::PrimaryButton.font(), p.window).size().x;
    widgets::Icon::Circle.paint(ui, center - vec2(width / 2. + 4., 0.), 9.0, RED);
    if response.has_focus() {
        painter.rect_stroke(record.expand(2.), 10, Stroke::new(1.5, p.accent_line), egui::StrokeKind::Outside);
    }
    if response.hovered() {
        painter.rect_filled(record, 8, if response.is_pointer_button_down_on() { p.pressed } else { p.hover });
    }
    if response.on_hover_text(format!("{title}  {}\n{}", s.hotkeys.record_label(), source_summary(s, dev))).clicked() {
        Action::Record
    } else if changed {
        Action::SaveSettings
    } else {
        Action::None
    }
}

/// The bubble's rect for `style` over a preview of the screen at `frame`,
/// laid out as the editor lays it out over the output.
fn bubble_rect(style: &crate::project::model::CameraStyle, frame: egui::Rect, cam: egui::Vec2) -> egui::Rect {
    use crate::engine::{camera, geom::v2};
    let out = v2(frame.width() as f64, frame.height() as f64);
    let r = camera::bubble_rect_for_style(out, style, v2(cam.x as f64, cam.y as f64), style.size, style.position);
    egui::Rect::from_min_size(frame.min + vec2(r.x as f32, r.y as f32), vec2(r.w as f32, r.h as f32))
}

/// Anti-aliased mesh filling the convex outline `pts` (centre `c`): a 1 px
/// ramp to transparent along the edge, as egui feathers its own shapes.
fn outline_mesh(pts: &[egui::Pos2], c: egui::Pos2, tex: egui::TextureId, color: Color32, uv: impl Fn(egui::Pos2) -> egui::Pos2) -> egui::Mesh {
    let mut m = egui::Mesh::with_texture(tex);
    let n = pts.len() as u32;
    m.vertices.push(egui::epaint::Vertex { pos: c, uv: uv(c), color });
    for (i, &p) in pts.iter().enumerate() {
        let (prev, next) = (pts[(i + pts.len() - 1) % pts.len()], pts[(i + 1) % pts.len()]);
        let t = next - prev;
        let mut normal = vec2(t.y, -t.x).normalized();
        if normal.dot(p - c) < 0.0 {
            normal = -normal;
        }
        for (q, col) in [(p - normal * 0.5, color), (p + normal * 0.5, Color32::TRANSPARENT)] {
            m.vertices.push(egui::epaint::Vertex { pos: q, uv: uv(q), color: col });
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let (ai, ao, bi, bo) = (1 + 2 * i, 2 + 2 * i, 1 + 2 * j, 2 + 2 * j);
        m.add_triangle(0, ai, bi);
        m.add_triangle(ai, ao, bi);
        m.add_triangle(bi, ao, bo);
    }
    m
}

fn preview_shadow(settings: crate::project::model::Shadow, output_height: f64) -> egui::epaint::Shadow {
    let (sin, cos) = settings.angle.to_radians().sin_cos();
    let scale = output_height / 1080.0;
    egui::epaint::Shadow {
        offset: [(cos * settings.distance * scale).round() as i8, (sin * settings.distance * scale).round() as i8],
        blur: (settings.blur * scale).round() as u8,
        spread: 0,
        color: Color32::from_black_alpha((settings.intensity * 0.6 * 255.0).round() as u8),
    }
}

/// The live camera over the preview `frame` in its bubble (shape, border,
/// shadow, mirror), draggable: it moves while dragged and snaps to a corner
/// when released near one.
fn camera_bubble(ui: &mut Ui, style: &mut crate::project::model::CameraStyle, frame: egui::Rect, tex: egui::TextureId, cam: egui::Vec2) -> Action {
    use crate::engine::{camera, geom::v2};
    const SNAP: f64 = 0.12;
    let mut action = Action::None;
    let bubble = bubble_rect(style, frame, cam);
    let resp = ui.interact(bubble, ui.id().with("camera-drag"), Sense::drag());
    let m = frame.width().min(frame.height()) * camera::SAFE_MARGIN as f32;
    let room = frame.size() - vec2(2.0 * m, 2.0 * m) - bubble.size();
    if resp.dragged() {
        let delta = resp.drag_delta();
        if room.x >= 1.0 {
            style.position.x = (style.position.x + f64::from(delta.x / room.x)).clamp(0.0, 1.0);
        }
        if room.y >= 1.0 {
            style.position.y = (style.position.y + f64::from(delta.y / room.y)).clamp(0.0, 1.0);
        }
    }
    let snap = |p: f64, space: f32| {
        if space < 1.0 { Some(p) } else if p < SNAP { Some(0.0) } else if p > 1.0 - SNAP { Some(1.0) } else { None }
    };
    let corner = snap(style.position.x, room.x).zip(snap(style.position.y, room.y)).map(|(x, y)| v2(x, y));
    if resp.drag_stopped() {
        if let Some(c) = corner {
            style.position = c;
        }
        action = Action::SaveSettings;
    }
    let bubble = bubble_rect(style, frame, cam);
    let radius = style.radius(bubble.width() as f64, bubble.height() as f64) as f32;
    let n = style.squircle_exponent() as f32;
    let painter = ui.painter_at(frame);
    let settings = style.shadow_settings;
    if style.shadow && settings.intensity > 0.0 {
        let r = if n > 0.0 { bubble.width().min(bubble.height()) * 0.3 } else { radius };
        painter.add(preview_shadow(settings, frame.height() as f64).as_shape(bubble, CornerRadius::same(r.min(255.0) as u8)));
    }
    let bw = style.border_px(frame.height() as f64, bubble.width().min(bubble.height()) as f64) as f32;
    if bw > 0.0 {
        let [r, g, b, a] = style.border_color.0;
        let pts = widgets::bubble_outline(bubble, radius, n);
        painter.add(outline_mesh(&pts, bubble.center(), egui::TextureId::default(), Color32::from_rgba_unmultiplied(r, g, b, a), |_| egui::epaint::WHITE_UV));
    }
    let inner = bubble.shrink(bw);
    // Centre crop of the camera to the bubble's aspect, mirrored if asked.
    let crop = crate::engine::scene::centre_crop((cam.x / cam.y) as f64, (inner.width() / inner.height()) as f64);
    let uv = |p: egui::Pos2| {
        let (fx, fy) = ((p.x - inner.min.x) / inner.width(), (p.y - inner.min.y) / inner.height());
        let fx = if style.mirror { 1.0 - fx } else { fx };
        egui::pos2(crop.x as f32 + fx * crop.w as f32, crop.y as f32 + fy * crop.h as f32)
    };
    let pts = widgets::bubble_outline(inner, (radius - bw).max(0.0), n);
    painter.add(outline_mesh(&pts, inner.center(), tex, Color32::WHITE, uv));
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(if resp.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
    }
    if resp.dragged()
        && let Some(c) = corner
    {
        // Where it will snap.
        let ghost = bubble_rect(&crate::project::model::CameraStyle { position: c, ..*style }, frame, cam);
        painter.rect_stroke(ghost, CornerRadius::same(6), Stroke::new(1.5, theme::accent().gamma_multiply(0.8)), egui::StrokeKind::Outside);
    }
    action
}

/// The window with no recording open, laid out like Rec: the selected
/// source live, filling the canvas (with the camera in a bubble), recording
/// setup in a sidebar on the right, and a bar along the bottom with audio
/// levels, countdown and the next recording action. Recent recordings open
/// from the persistent toolbar menu.
pub fn start_view(
    ui: &mut Ui,
    s: &mut Settings,
    dev: &mut Devices,
    projects: &[ProjectEntry],
    thumbs: &mut Thumbs,
    permission_note: Option<&str>,
    live: &LiveView,
    show_script: &mut bool,
) -> Action {
    let mut chrome = Chrome { settings: s, devices: dev, projects, thumbs, action: Action::None };
    let p = pal(ui);
    super::title_bar(ui, "start-toolbar")
        .show(ui, |ui| {
            super::toolbar_background(ui);
            ui.horizontal_centered(|ui| {
                chrome.navigation(ui, "New recording", None, ui.max_rect().right() - theme::TOOLBAR_BUTTON - theme::SECTION_GAP);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    super::key_settings::request_on_click(widgets::icon_button(ui, widgets::Icon::Cog, true));
                });
            });
        });

    egui::Panel::right("start-sidebar")
        .exact_size(SIDEBAR_W)
        .resizable(false)
        .frame(egui::Frame::new().fill(p.sidebar).inner_margin(widgets::inspector_margin(0)))
        .show(ui, |ui| {
            widgets::set_slider_background(ui, p.sidebar);
            widgets::inspector_scroll_style(ui);
            egui::ScrollArea::vertical().id_salt(("setup", *show_script)).auto_shrink(false).show(ui, |ui| {
                widgets::inspector_content(ui);
                if *show_script {
                    ui.add_space(f32::from(theme::PANEL_INSET));
                    chrome.script_panel(ui);
                    return;
                }
                let a = record_settings(ui, chrome.settings, chrome.devices, permission_note);
                chrome.set(a);
            });
        });

    egui::Panel::bottom("start-controls")
        .exact_size(80.)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(p.window))
        .show(ui, |ui| {
            let action = capture_strip(ui, chrome.settings, chrome.devices, live);
            chrome.set(action);
        });

    super::rail::setup(ui, show_script);
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(p.window).inner_margin(egui::Margin { bottom: 0, ..egui::Margin::same(16) }))
        .show(ui, |ui| {
            let area = ui.available_rect_before_wrap();
            let backdrop = if ui.visuals().dark_mode { Color32::from_rgb(0x1c, 0x1c, 0x1e) } else { Color32::from_rgb(0xe4, 0xe4, 0xe7) };
            ui.painter().rect_filled(area, CornerRadius::same(8), backdrop);
            // The source, live, as large as the canvas allows: frames come
            // scaled to the canvas's pixels and are drawn 1:1, pixel-aligned.
            let ppp = ui.ctx().pixels_per_point();
            let px = |v: f32| (v * ppp).floor().max(0.0) as u64;
            CANVAS_PX.store(px(area.width()) << 32 | px(area.height()), std::sync::atomic::Ordering::Relaxed);
            let rect = match live.screen {
                Some((tex, size)) => {
                    let fit = (area.width() / size.x).min(area.height() / size.y).min(1.0);
                    let snap = |v: f32| (v * ppp).round() / ppp;
                    let min = area.center() - size * fit / 2.0;
                    let rect = egui::Rect::from_min_size(egui::pos2(snap(min.x), snap(min.y)), size * fit);
                    egui::Image::new((tex, size)).corner_radius(6).paint_at(ui, rect);
                    if let Some(note) = &live.covered {
                        let mut job = theme::layout_job(
                            theme::TypeRole::Body,
                            note.clone(),
                            p.secondary,
                            (rect.width() - 48.0).max(1.0),
                        );
                        job.wrap.break_anywhere = true;
                        let galley = ui.painter().layout_job(job);
                        let card = egui::Rect::from_center_size(rect.center(), galley.size() + vec2(32.0, 20.0));
                        ui.painter().rect_filled(card, CornerRadius::same(8), Color32::from_black_alpha(150));
                        ui.painter().galley(card.min + vec2(16.0, 10.0), galley, p.secondary);
                    }
                    rect
                }
                None => {
                    let note = live.note.as_deref().unwrap_or("Starting preview…");
                    let mut job = theme::layout_job(
                        theme::TypeRole::Body,
                        note,
                        p.secondary,
                        (area.width() - 48.0).max(1.0),
                    );
                    job.wrap.break_anywhere = true;
                    let galley = ui.painter().layout_job(job);
                    ui.painter().galley(area.center() - galley.size() / 2.0, galley, p.secondary);
                    area
                }
            };
            // The camera bubble, styled and placed as it will be recorded.
            if let Some((cam, cam_size)) = live.camera
                && chrome.settings.camera
            {
                let a = camera_bubble(ui, &mut chrome.settings.camera_style, rect, cam, cam_size);
                chrome.set(a);
            }
        });
    chrome.action
}

fn ago(t: SystemTime) -> String {
    let s = SystemTime::now().duration_since(t).map(|d| d.as_secs()).unwrap_or(0);
    match s {
        0..=59 => "just now".into(),
        60..=3599 => format!("{} min ago", s / 60),
        3600..=86_399 => format!("{} h ago", s / 3600),
        _ => format!("{} days ago", s / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_drag_preserves_position_on_an_axis_without_room() {
        use crate::{engine::geom::v2, project::model::CameraStyle};
        let frame = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(960., 540.));
        for (width, height, delta) in [(2., 1., vec2(0., 20.)), (1., 2., vec2(20., 0.))] {
            let ctx = egui::Context::default();
            let mut style = CameraStyle { size: 0.65, width, height, position: v2(0.65, 0.55), ..Default::default() };
            let start = bubble_rect(&style, frame, frame.size()).center();
            let end = start + delta;
            let button = |pos, pressed| egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: Default::default(),
            };
            for events in [vec![], vec![egui::Event::PointerMoved(start)], vec![button(start, true)],
                vec![egui::Event::PointerMoved(end)], vec![button(end, false)]] {
                let _ = crate::app::test_frame(&ctx, egui::RawInput { screen_rect: Some(frame), events, ..Default::default() }, |ui| {
                    camera_bubble(ui, &mut style, frame, egui::TextureId::User(1), frame.size());
                });
            }
            assert!((bubble_rect(&style, frame, frame.size()).center() - end).length() < 0.01);
            if width == 2. { assert_eq!(style.position.x, 0.65); } else { assert_eq!(style.position.y, 0.55); }
        }
    }

    #[test]
    fn thick_camera_border_leaves_finite_texture_coordinates() {
        let frame = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(960., 540.));
        let mut style = crate::project::model::CameraStyle { size: 0.1, height: 0.25, border: 20., ..Default::default() };
        let tex = egui::TextureId::User(1);
        let output = crate::app::test_frame(&egui::Context::default(), egui::RawInput {
            screen_rect: Some(frame), ..Default::default()
        }, |ui| {
            camera_bubble(ui, &mut style, frame, tex, frame.size());
        });
        let mesh = output.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Mesh(m) if m.texture_id == tex => Some(m),
            _ => None,
        }).expect("camera mesh");
        assert!(mesh.vertices.iter().all(|v| v.uv.is_finite()));
    }

    #[test]
    fn camera_preview_shadow_uses_design_pixels() {
        let shadow = preview_shadow(crate::project::model::Shadow {
            intensity: 0.75,
            angle: 0.0,
            distance: 25.0,
            blur: 20.0,
        }, 540.0);
        assert_eq!(shadow.offset, [13, 0]);
        assert_eq!(shadow.blur, 10);
        assert_eq!(shadow.color.a(), 115);
    }

    #[test]
    fn camera_preview_uses_rounded_dimension_multipliers() {
        let frame = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(960.0, 540.0));
        let cam = vec2(1920.0, 1080.0);
        let plain = crate::project::model::CameraStyle { position: crate::engine::geom::v2(0.0, 0.0), ..Default::default() };
        let base = bubble_rect(&plain, frame, cam);
        let scaled = crate::project::model::CameraStyle { width: 1.5, height: 0.75, ..plain };
        let r = bubble_rect(&scaled, frame, cam);
        assert!((r.width() - base.width() * 1.5).abs() < 0.01);
        assert!((r.height() - base.height() * 0.75).abs() < 0.01);
    }

    #[test]
    fn rehearsal_can_open_and_close_without_enabling_recording_overlay() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut tp = TeleprompterSettings::default();
        let mut render = |events| {
            let mut action = Action::None;
            let out = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 800.))),
                events,
                ..Default::default()
            }, |ui| action = script_settings(ui, &mut tp));
            (text_shapes(&out), action)
        };
        for open in [false, true] {
            let title = "Show teleprompter preview";
            ctx.data_mut(|d| d.insert_temp(preview_id(), open));
            let (texts, _) = render(vec![]);
            let label = texts.iter().find(|t| t.0 == title).unwrap();
            let pos = label.1 + label.2 / 2.;
            let button = |pressed| egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            render(vec![egui::Event::PointerMoved(pos), button(true)]);
            let action = render(vec![button(false)]).1;
            assert!(matches!((open, action), (false, Action::PreviewPrompter) | (true, Action::ClosePreview)));
        }
        assert_eq!(tp, TeleprompterSettings::default());
    }

    #[test]
    fn script_panel_keeps_long_scripts_and_saved_values_in_both_modes() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx);
        for auto_scroll in [true, false] {
            let mut tp = TeleprompterSettings { auto_scroll, script: "A long script. ".repeat(200), ..Default::default() };
            let before = tp.clone();
            for offset in [0., 200.] {
                let output = crate::app::test_frame(&ctx, egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(280., 800.))),
                    ..Default::default()
                }, |ui| {
                    egui::ScrollArea::vertical().vertical_scroll_offset(offset).show(ui, |ui| {
                        assert!(matches!(script_settings(ui, &mut tp), Action::None));
                        assert!(ui.min_rect().width() <= 281.);
                    });
                });
                let has = |label: &str| output.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == label));
                assert!(has("Speed"));
                if offset > 0. {
                    assert!(has("Position") && has("Opacity"));
                }
            }
            assert_eq!(tp, before);
        }
    }

    #[test]
    fn capture_strip_controls_work_at_minimum_window_width() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx);
        let width = 980. - theme::PANEL_W - crate::app::rail::WIDTH;
        let mut settings = Settings { mic: false, system_audio: false, countdown: false, ..Default::default() };
        let render = |s: &mut Settings, events| {
            let mut action = Action::None;
            let output = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 80.))),
                events, ..Default::default()
            }, |ui| {
                action = capture_strip(ui, s, &Devices::default(), &LiveView::default());
                assert!(ui.min_rect().width() <= width);
            });
            if s.source == SourceKind::Display {
                let record = output.shapes.iter().find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text().trim() == "Record display" => Some(text),
                    _ => None,
                }).expect("bottom record label");
                assert_eq!(record.galley.job.sections[0].format.font_id.family, theme::TypeRole::PrimaryButton.font().family);
            }
            action
        };
        let click = |s: &mut Settings, x| {
            let pos = egui::pos2(x, 40.);
            let button = |pressed| egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            render(s, vec![]);
            render(s, vec![egui::Event::PointerMoved(pos), button(true)]);
            render(s, vec![button(false)])
        };
        for x in [125., 261., 376.] {
            assert!(matches!(click(&mut settings, x), Action::SaveSettings));
        }
        assert!(settings.mic && settings.system_audio && settings.countdown);
        for source in [SourceKind::Display, SourceKind::Window, SourceKind::Area, SourceKind::Device] {
            settings.source = source;
            assert!(matches!(click(&mut settings, 512.), Action::Record));
        }
    }

    fn win(id: u32, label: &str) -> WindowEntry {
        WindowEntry { id, label: label.into(), size: (800.0, 600.0), display: (1440.0, 900.0) }
    }

    #[test]
    fn record_split_control_records_and_opens_its_menu() {
        fn render(ctx: &egui::Context, chrome: &mut Chrome, events: Vec<egui::Event>) -> (egui::FullOutput, Action) {
            let output = crate::app::test_frame(ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 600.0))),
                events,
                ..Default::default()
            }, |ui| chrome.record_controls(ui));
            (output, std::mem::replace(&mut chrome.action, Action::None))
        }
        fn click(ctx: &egui::Context, chrome: &mut Chrome, pos: egui::Pos2) -> Action {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            render(ctx, chrome, vec![egui::Event::PointerMoved(pos), button(true)]);
            render(ctx, chrome, vec![button(false)]).1
        }
        fn gesture(ctx: &egui::Context, chrome: &mut Chrome, press: egui::Pos2, release: egui::Pos2, after: Option<egui::Pos2>) -> Action {
            let button = |pos, pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            render(ctx, chrome, vec![egui::Event::PointerMoved(press), button(press, true)]);
            let mut events = vec![egui::Event::PointerMoved(release), button(release, false)];
            if let Some(pos) = after {
                events.push(egui::Event::PointerMoved(pos));
            }
            render(ctx, chrome, events).1
        }
        fn click_label(ctx: &egui::Context, chrome: &mut Chrome, label: &str) -> Action {
            let (output, _) = render(ctx, chrome, vec![]);
            let pos = text_shapes(&output).iter().find(|(text, ..)| text == label)
                .map(|(_, pos, size, ..)| *pos + *size / 2.0)
                .unwrap_or_else(|| panic!("missing {label}"));
            click(ctx, chrome, pos)
        }

        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut settings = Settings::default();
        let mut devices = Devices::default();
        let mut thumbs = Thumbs::default();
        let mut chrome = Chrome { settings: &mut settings, devices: &mut devices, projects: &[], thumbs: &mut thumbs, action: Action::None };
        let mut main_w = 0.0;
        let _ = crate::app::test_frame(&ctx, egui::RawInput::default(), |ui| {
            main_w = chrome.record_width(ui) - theme::ROW_GAP - theme::TOOLBAR_BUTTON;
        });
        let (output, _) = render(&ctx, &mut chrome, vec![]);
        let record = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "Record Display" => Some(text),
            _ => None,
        }).expect("toolbar record label");
        assert_eq!(record.galley.job.sections[0].format.font_id.family, theme::TypeRole::Button.font().family);
        assert_eq!(record.pos.x, 32.0);
        assert_eq!(main_w, record.galley.size().x + 40.0);
        assert!(matches!(click(&ctx, &mut chrome, egui::pos2(main_w / 2.0, 15.0)), Action::Record));
        assert!(!egui::Popup::is_id_open(&ctx, record_options_menu_id()), "Record main opened its options menu");
        for offset in [1.0, theme::ROW_GAP / 2.0, theme::ROW_GAP - 1.0] {
            let action = click(&ctx, &mut chrome, egui::pos2(main_w + offset, 15.0));
            assert!(matches!(action, Action::None),
                "the split gap triggered an action at {offset} pt");
            assert!(!egui::Popup::is_id_open(&ctx, record_options_menu_id()),
                "the split gap opened the options menu at {offset} pt");
        }
        for (press, release, after) in [
            (1.0, -0.5, None),
            (7.0, 8.5, None),
            (1.0, 1.0, Some(-0.5)),
            (7.0, 7.0, Some(8.5)),
        ] {
            let action = gesture(
                &ctx,
                &mut chrome,
                egui::pos2(main_w + press, 15.0),
                egui::pos2(main_w + release, 15.0),
                after.map(|offset| egui::pos2(main_w + offset, 15.0)),
            );
            assert!(matches!(action, Action::None),
                "gap gesture {press} -> {release} triggered an action");
            assert!(!egui::Popup::is_id_open(&ctx, record_options_menu_id()),
                "gap gesture {press} -> {release} opened the options menu");
        }

        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let moved = |pos| egui::Event::PointerMoved(pos);
        // A gap release followed by a new main press must not reuse the new
        // press for the old release. The new press still works on its own.
        let gap = egui::pos2(main_w + 1.0, 15.0);
        let main_release = egui::pos2(main_w - 0.5, 15.0);
        let main_press = egui::pos2(main_w - 0.25, 15.0);
        let _ = render(&ctx, &mut chrome, vec![moved(gap), button(gap, true)]);
        let action = render(&ctx, &mut chrome, vec![
            moved(main_release), button(main_release, false),
            moved(main_press), button(main_press, true),
        ]).1;
        assert!(matches!(action, Action::None), "coalesced gap release triggered Record");
        let action = render(&ctx, &mut chrome, vec![moved(main_press), button(main_press, false)]).1;
        assert!(matches!(action, Action::Record), "the coalesced main press was lost");

        // The same pairing rule applies to the options chevron.
        let gap = egui::pos2(main_w + 7.0, 15.0);
        let menu_release = egui::pos2(main_w + 8.5, 15.0);
        let menu_press = egui::pos2(main_w + 8.75, 15.0);
        let _ = render(&ctx, &mut chrome, vec![moved(gap), button(gap, true)]);
        let action = render(&ctx, &mut chrome, vec![
            moved(menu_release), button(menu_release, false),
            moved(menu_press), button(menu_press, true),
        ]).1;
        assert!(matches!(action, Action::None), "coalesced gap release triggered an action");
        assert!(!egui::Popup::is_id_open(&ctx, record_options_menu_id()),
            "coalesced gap release opened the options menu");
        let _ = render(&ctx, &mut chrome, vec![moved(menu_press), button(menu_press, false)]);
        assert!(egui::Popup::is_id_open(&ctx, record_options_menu_id()),
            "the coalesced menu press was lost");
        egui::Popup::close_id(&ctx, record_options_menu_id());
        let _ = render(&ctx, &mut chrome, vec![]);

        // A rejected drag and a later gap gesture must not be combined into a
        // click merely because they share a frame.
        let main_press = egui::pos2(main_w - 20.0, 15.0);
        let main_drag = egui::pos2(main_w - 10.0, 15.0);
        let gap = egui::pos2(main_w + 1.0, 15.0);
        let main_release = egui::pos2(main_w - 0.5, 15.0);
        let _ = render(&ctx, &mut chrome, vec![moved(main_press), button(main_press, true)]);
        let action = render(&ctx, &mut chrome, vec![
            moved(main_drag), button(main_drag, false),
            moved(gap), button(gap, true),
            moved(main_release), button(main_release, false),
        ]).1;
        assert!(matches!(action, Action::None), "drag and gap gestures were combined into Record");

        let menu_press = egui::pos2(main_w + 20.0, 15.0);
        let menu_drag = egui::pos2(main_w + 30.0, 15.0);
        let gap = egui::pos2(main_w + 7.0, 15.0);
        let menu_release = egui::pos2(main_w + 8.5, 15.0);
        let _ = render(&ctx, &mut chrome, vec![moved(menu_press), button(menu_press, true)]);
        let action = render(&ctx, &mut chrome, vec![
            moved(menu_drag), button(menu_drag, false),
            moved(gap), button(gap, true),
            moved(menu_release), button(menu_release, false),
        ]).1;
        assert!(matches!(action, Action::None), "drag and gap gestures triggered an action");
        assert!(!egui::Popup::is_id_open(&ctx, record_options_menu_id()),
            "drag and gap gestures were combined into Record Options");

        // A valid release keeps working when a gap press follows it, and that
        // new gap press remains inert when its own release arrives.
        let main_press = egui::pos2(main_w - 1.0, 15.0);
        let main_release = egui::pos2(main_w - 0.5, 15.0);
        let gap = egui::pos2(main_w + 1.0, 15.0);
        let _ = render(&ctx, &mut chrome, vec![moved(main_press), button(main_press, true)]);
        let action = render(&ctx, &mut chrome, vec![
            moved(main_release), button(main_release, false),
            moved(gap), button(gap, true),
        ]).1;
        assert!(matches!(action, Action::Record), "a valid release was rejected by the next press");
        let action = render(&ctx, &mut chrome, vec![moved(gap), button(gap, false)]).1;
        assert!(matches!(action, Action::None), "the following gap release triggered Record");

        let menu_press = egui::pos2(main_w + 9.0, 15.0);
        let menu_release = egui::pos2(main_w + 8.5, 15.0);
        let gap = egui::pos2(main_w + 7.0, 15.0);
        let _ = render(&ctx, &mut chrome, vec![moved(menu_press), button(menu_press, true)]);
        let _ = render(&ctx, &mut chrome, vec![
            moved(menu_release), button(menu_release, false),
            moved(gap), button(gap, true),
        ]);
        assert!(egui::Popup::is_id_open(&ctx, record_options_menu_id()),
            "a valid menu release was rejected by the next press");
        let action = render(&ctx, &mut chrome, vec![moved(gap), button(gap, false)]).1;
        assert!(matches!(action, Action::None), "the following gap release triggered an action");
        egui::Popup::close_id(&ctx, record_options_menu_id());
        let _ = render(&ctx, &mut chrome, vec![]);

        click(&ctx, &mut chrome, egui::pos2(main_w + theme::ROW_GAP + 15.0, 15.0));

        let (hover_output, _) = render(&ctx, &mut chrome, vec![]);
        assert!(!text_shapes(&hover_output).iter().any(|text| text.0 == "Choose the source and capture options"),
            "Record Options tooltip covered its open menu");
        let (output, _) = render(&ctx, &mut chrome, vec![egui::Event::PointerMoved(egui::pos2(590.0, 590.0))]);
        let menu_button = egui::Rect::from_min_size(
            egui::pos2(main_w + theme::DETAIL_GAP, 0.0),
            vec2(theme::TOOLBAR_BUTTON + theme::DETAIL_GAP, theme::TOOLBAR_BUTTON),
        );
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::Rect(rect) if rect.rect == menu_button && rect.fill == theme::palette(false).pressed)),
            "Record Options lost its open-menu paint");
        let labels: Vec<_> = text_shapes(&output).into_iter().map(|(text, ..)| text).collect();
        for expected in ["Recording options", "Source", "Capture", "Recording setup…"] {
            assert!(labels.iter().any(|label| label == expected), "missing {expected}: {labels:?}");
        }
        let menu_rect = ctx.memory(|memory| memory.area_rect(record_options_menu_id())).expect("record menu area");
        assert!((menu_rect.width() - 280.0).abs() < 0.01, "menu width changed: {menu_rect:?}");

        assert!(matches!(click_label(&ctx, &mut chrome, "Window"), Action::SaveSettings));
        assert_eq!(chrome.settings.source, SourceKind::Window);
        let mic = chrome.settings.mic;
        assert!(matches!(click_label(&ctx, &mut chrome, "Microphone"), Action::SaveSettings));
        assert_ne!(chrome.settings.mic, mic);
        assert!(matches!(click_label(&ctx, &mut chrome, "Recording setup…"), Action::Back));

        let (output, _) = render(&ctx, &mut chrome, vec![]);
        let label = format!("Record {}", source_name(chrome.settings.source));
        let pos = text_shapes(&output).iter().find(|text| text.0 == label)
            .map(|(_, pos, size, ..)| *pos + *size / 2.0)
            .expect("record label before tooltip check");
        let record_tooltip = format!("{}  ({})", source_summary(&*chrome.settings, &*chrome.devices), chrome.settings.hotkeys.record_label());
        let hover = vec![egui::Event::PointerMoved(pos)];
        let _ = render(&ctx, &mut chrome, hover.clone());
        let (hover_output, _) = render(&ctx, &mut chrome, hover);
        assert!(text_shapes(&hover_output).iter().any(|text| text.0 == record_tooltip),
            "Record did not use the shared toolbar tooltip");
    }

    #[test]
    fn record_split_preserves_non_pointer_clicks_beside_gap_pointer_events() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut settings = Settings::default();
        let mut devices = Devices::default();
        let mut thumbs = Thumbs::default();
        let mut chrome = Chrome { settings: &mut settings, devices: &mut devices, projects: &[], thumbs: &mut thumbs, action: Action::None };
        let mut main_w = 0.0;
        let _ = crate::app::test_frame(&ctx, egui::RawInput::default(), |ui| {
            main_w = chrome.record_width(ui) - theme::ROW_GAP - theme::TOOLBAR_BUTTON;
        });
        let mut render = |events| {
            let mut ids = (egui::Id::NULL, egui::Id::NULL);
            let _ = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(600.0, 600.0))),
                events,
                ..Default::default()
            }, |ui| {
                ids.0 = ui.id().with("record-main");
                ids.1 = ui.id().with("record-options");
                chrome.record_controls(ui);
            });
            (ids, std::mem::replace(&mut chrome.action, Action::None))
        };
        let ((main_id, menu_id), _) = render(vec![]);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let moved = |pos| egui::Event::PointerMoved(pos);
        let accesskit = |id: egui::Id| egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
            action: egui::accesskit::Action::Click,
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node: id.accesskit_id(),
            data: None,
        });

        let gap = egui::pos2(main_w + 1.0, 15.0);
        let main = egui::pos2(main_w - 0.5, 15.0);
        let _ = render(vec![moved(gap), button(gap, true)]);
        let (_, action) = render(vec![moved(main), button(main, false), accesskit(main_id)]);
        assert!(matches!(action, Action::Record),
            "AccessKit Record was suppressed by the gap pointer gesture");

        let gap = egui::pos2(main_w + 7.0, 15.0);
        let menu = egui::pos2(main_w + 8.5, 15.0);
        let _ = render(vec![moved(gap), button(gap, true)]);
        let (_, action) = render(vec![moved(menu), button(menu, false), accesskit(menu_id)]);
        assert!(matches!(action, Action::None));
        assert!(egui::Popup::is_id_open(&ctx, record_options_menu_id()),
            "AccessKit Record Options was suppressed by the gap pointer gesture");
        egui::Popup::close_id(&ctx, record_options_menu_id());
        let _ = render(vec![]);

        let enter = || egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let gap = egui::pos2(main_w + 1.0, 15.0);
        ctx.memory_mut(|memory| memory.request_focus(main_id));
        let (_, action) = render(vec![
            moved(gap), button(gap, true), moved(gap), button(gap, false), enter(),
        ]);
        assert!(matches!(action, Action::Record),
            "keyboard Record was suppressed by the gap target taking focus");

        let gap = egui::pos2(main_w + 7.0, 15.0);
        ctx.memory_mut(|memory| memory.request_focus(menu_id));
        let (_, action) = render(vec![
            moved(gap), button(gap, true), moved(gap), button(gap, false), enter(),
        ]);
        assert!(matches!(action, Action::None));
        assert!(egui::Popup::is_id_open(&ctx, record_options_menu_id()),
            "keyboard Record Options was suppressed by the gap target taking focus");
    }

    #[test]
    fn editor_title_leaves_room_for_capture_and_editing() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let dir = std::env::temp_dir().join(format!("glide-toolbar-{}", std::process::id()));
        let path = dir.join("Toolbar.glide");
        crate::synth::write_package(&path, 1.0, 640, 400).unwrap();
        let mut editor = crate::app::editor::Editor::open(&path, crate::render::Gpu::headless().unwrap()).unwrap();
        editor.project.name = "Long recording name ".repeat(20);
        let mut settings = Settings { projects_dir: Some(dir.clone()), ..Default::default() };
        let mut devices = Devices::default();
        let mut thumbs = Thumbs::default();
        let mut chrome = Chrome { settings: &mut settings, devices: &mut devices, projects: &[], thumbs: &mut thumbs, action: Action::None };
        for (source, name) in source_options() {
            chrome.settings.source = source;
            for width in [980.0, 1320.0] {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 640.0))),
                    ..Default::default()
                };
                let out = crate::app::test_frame(&ctx, input, |ui| editor.toolbar(ui, &mut chrome));
                let texts = text_shapes(&out);
                let find = |label: &str| texts.iter().find(|t| t.0 == label).unwrap();
                let title = find(&editor.project.name);
                assert!(!texts.iter().any(|t| t.0 == "Recordings"));
                assert!(!texts.iter().any(|t| t.0 == "Presets"));
                let icon_rect = |icon: widgets::Icon| {
                    let id = egui::Id::new(("chunk-icon", icon.slug()));
                    let tex = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap();
                    out.shapes.iter().find_map(|s| match &s.shape {
                        egui::Shape::Mesh(m) if m.texture_id == tex.id() => Some(m.calc_bounds()),
                        _ => None,
                    }).unwrap()
                };
                let icon_x = |icon: widgets::Icon| icon_rect(icon).center().x;
                let undo = icon_x(widgets::Icon::ArrowRotateLeft);
                let redo = icon_x(widgets::Icon::ArrowRotateRight);
                let presets = icon_x(widgets::Icon::Layers);
                let settings = icon_x(widgets::Icon::Cog);
                let record = find(&format!("Record {name}"));
                let export = find("Export");
                let half = theme::TOOLBAR_BUTTON / 2.0;
                let back = icon_rect(widgets::Icon::AngleLeft).center();
                let back_right = back.x + half;
                let title_left = title.1.x - 8.0;
                let title_chevron = icon_rect(widgets::Icon::AngleDown);
                let title_right = title_chevron.center().x + 14.0;
                assert_eq!(back, egui::pos2(f32::from(theme::toolbar_left()) + half, 24.));
                assert!((title_left - back_right - theme::DETAIL_GAP).abs() < 0.01);
                assert!(title.3 && title.4 == Some('…'), "title was not elided: {title:?}");
                assert!(title.1.x + title.2.x + theme::ROW_GAP <= title_chevron.left() + 0.01);
                assert!((title_right + theme::GROUP_GAP - (undo - half)).abs() < 0.01);
                assert_eq!((undo + redo) / 2., width / 2.);
                assert_eq!(settings - presets, 36.);
                assert_eq!(redo - undo, 36.);
                assert!(presets - redo >= theme::TOOLBAR_BUTTON + theme::GROUP_GAP);
                let record_left = record.1.x - 32.0;
                let record_right = record.1.x + record.2.x + 8.0 + theme::ROW_GAP + theme::TOOLBAR_BUTTON;
                let export_left = export.1.x - 16.0;
                assert!(out.shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Circle(c)
                    if c.fill == RED && c.radius == 6. && c.center == egui::pos2(record_left + 18., 24.))));
                assert!((record_left - settings - half - 24.).abs() < 0.01);
                assert!((export_left - record_right - 12.).abs() < 0.01);
                assert!((width - 16. - (export.1.x + export.2.x + 16.)).abs() < 1.0);
            }
        }
        let input = |events| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1320.0, 640.0))),
            events,
            ..Default::default()
        };
        let out = crate::app::test_frame(&ctx, input(vec![]), |ui| editor.toolbar(ui, &mut chrome));
        let (_, origin, size, ..) = text_shapes(&out).into_iter().find(|text| text.0 == "Export").unwrap();
        let pos = origin + size / 2.0;
        let button = |pressed| egui::Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = crate::app::test_frame(&ctx, input(vec![egui::Event::PointerMoved(pos), button(true)]), |ui| editor.toolbar(ui, &mut chrome));
        let _ = crate::app::test_frame(&ctx, input(vec![button(false)]), |ui| editor.toolbar(ui, &mut chrome));
        assert!(editor.export.open, "Export no longer opens its dialog");
        drop(editor);
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Rendered text, its position and size, whether it was elided and its
    /// last rendered glyph.
    fn text_shapes(output: &egui::FullOutput) -> Vec<(String, egui::Pos2, egui::Vec2, bool, Option<char>)> {
        output.shapes.iter().filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => {
                let last = t.galley.rows.last().and_then(|r| r.row.glyphs.last()).map(|g| g.chr);
                Some((t.galley.text().to_owned(), t.pos, t.galley.size(), t.galley.elided, last))
            }
            _ => None,
        }).collect()
    }

    #[test]
    fn back_and_title_keep_their_actions() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut settings = Settings::default();
        let mut devices = Devices::default();
        let mut thumbs = Thumbs::default();
        let mut chrome = Chrome { settings: &mut settings, devices: &mut devices, projects: &[], thumbs: &mut thumbs, action: Action::None };
        let mut render = |events| {
            let output = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.))),
                events,
                ..Default::default()
            }, |ui| {
                ui.horizontal(|ui| chrome.navigation(ui, "Product tour", Some(Path::new("Product.glide")), 400.));
            });
            let action = std::mem::replace(&mut chrome.action, Action::None);
            (output, action)
        };
        let (out, _) = render(vec![]);
        let texts = text_shapes(&out);
        let center = |label: &str| {
            let (_, origin, size, ..) = texts.iter().find(|t| t.0 == label).unwrap();
            *origin + *size / 2.0
        };
        let back = egui::pos2(16., 16.);
        let title = center("Product tour");
        let mut click = |pos| {
            let button = |pressed| egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            render(vec![egui::Event::PointerMoved(pos), button(true)]);
            render(vec![button(false)]).1
        };
        assert!(matches!(click(back), Action::Back));
        assert!(matches!(click(title), Action::None));
        let (out, _) = render(vec![]);
        let texts = text_shapes(&out);
        assert!(texts.iter().any(|t| t.0 == "No recordings yet"));
        assert_eq!(texts.iter().filter(|t| t.0 == "Recent recordings").count(), 1,
            "the open menu should not also show its tooltip");
        let (out, _) = render(vec![egui::Event::PointerMoved(egui::pos2(790.0, 590.0))]);
        let title = text_shapes(&out).into_iter().find(|t| t.0 == "Product tour").unwrap();
        let width = title.2.x + 36.0;
        let rect = egui::Rect::from_center_size(
            egui::pos2(title.1.x - 8.0 + width / 2.0, title.1.y + title.2.y / 2.0),
            vec2(width, theme::TOOLBAR_BUTTON),
        );
        let open = out.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Rect(shape) if shape.rect.height() == theme::TOOLBAR_BUTTON
                && shape.fill == theme::palette(false).pressed => Some(shape.rect),
            _ => None,
        }).expect("the title lost its open-menu paint");
        // Galley bounds can differ fractionally from the allocated button width.
        let min_delta = (open.min - rect.min).length();
        let max_delta = (open.max - rect.max).length();
        assert!(min_delta < 0.26 && max_delta < 0.26,
            "open-menu paint moved: expected {rect:?}, got {open:?}");
    }

    #[test]
    fn recordings_live_in_one_persistent_toolbar_menu() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx);
        let mut settings = Settings::default();
        let mut devices = Devices::default();
        let mut thumbs = Thumbs::default();
        for script in [false, true] {
            let mut show_script = script;
            let output = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(980., 630.))),
                ..Default::default()
            }, |ui| {
                let _ = start_view(ui, &mut settings, &mut devices, &[], &mut thumbs, None, &LiveView::default(), &mut show_script);
            });
            let texts = text_shapes(&output);
            let trimmed: Vec<&str> = texts.iter().map(|(t, _, _, _, _)| t.trim()).collect();
            assert!(!trimmed.contains(&"Recordings"), "{trimmed:?}");
            assert!(!trimmed.iter().any(|t| t.contains("Recent recordings")), "duplicate library section: {trimmed:?}");
            assert!(trimmed.contains(&"New recording"));
        }
    }

    #[test]
    fn resize_submenu_stays_open_with_its_parent() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let id = egui::Id::new("resize-menu");
        let mut settings = Settings::default();
        let mut render = |events| {
            let out = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900., 800.))),
                events, ..Default::default()
            }, |ui| { window_size_row(ui, &mut settings, &win(1, "Test")); });
            text_shapes(&out)
        };
        egui::Popup::open_id(&ctx, id);
        render(vec![]);
        let (name, sizes) = crate::capture::winsize::PRESETS[1];
        let (_, pos, size, ..) = render(vec![]).into_iter().find(|t| t.0 == name).unwrap();
        render(vec![egui::Event::PointerMoved(pos + size / 2.)]);
        for _ in 0..3 {
            let labels = render(vec![]);
            assert!(egui::Popup::is_id_open(&ctx, id));
            assert!(labels.iter().any(|t| t.0 == size_label(sizes[0])));
        }
    }

    #[test]
    fn secondary_click_keeps_recent_recordings_open() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let entries = [ProjectEntry {
            path: "sample.glide".into(), name: "Sample".into(),
            modified: SystemTime::now(), duration_ms: 6000.,
        }];
        let mut thumbs = Thumbs::default();
        thumbs.requested.insert(entries[0].path.clone());
        let mut settings = Settings::default();
        let mut devices = Devices::default();
        let mut chrome = Chrome { settings: &mut settings, devices: &mut devices, projects: &entries, thumbs: &mut thumbs, action: Action::None };
        let mut render = |events| {
            let out = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800., 600.))),
                events, ..Default::default()
            }, |ui| { ui.horizontal(|ui| chrome.navigation(ui, "Recordings", None, 400.)); });
            text_shapes(&out)
        };
        egui::Popup::open_id(&ctx, recordings_menu_id());
        render(vec![]);
        let (_, origin, size, ..) = render(vec![]).into_iter().find(|t| t.0 == "Sample").unwrap();
        let pos = origin + size / 2.;
        let button = |pressed| egui::Event::PointerButton {
            pos, pressed, button: egui::PointerButton::Secondary, modifiers: egui::Modifiers::NONE,
        };
        render(vec![egui::Event::PointerMoved(pos), button(true)]);
        render(vec![button(false)]);
        for _ in 0..3 {
            assert_eq!(render(vec![]).iter().filter(|t| t.0 == "Show in Finder").count(), 2);
        }
        egui::Popup::close_id(&ctx, recordings_menu_id());
        render(vec![]);
        egui::Popup::open_id(&ctx, recordings_menu_id());
        render(vec![]);
        assert_eq!(render(vec![]).iter().filter(|t| t.0 == "Show in Finder").count(), 1);
    }

    #[test]
    fn recent_rows_keep_their_columns_and_only_open_other_projects() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let entries: Vec<_> = (0..6).map(|i| ProjectEntry {
            path: PathBuf::from(format!("test-{i}.glide")),
            name: format!("Recording 2026-12-28 at 19.15.5{i}"),
            modified: SystemTime::now() - std::time::Duration::from_secs(120),
            duration_ms: 6000.0,
        }).collect();
        let mut thumbs = Thumbs::default();
        thumbs.requested.extend(entries.iter().map(|e| e.path.clone()));
        let mut render = |events| {
            let mut action = Action::None;
            let out = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(RECENTS_W, 600.0))),
                events,
                ..Default::default()
            }, |ui| {
                widgets::menu_frame(ui).show(ui, |ui| {
                    action = recents(ui, &entries, &mut thumbs, Some(&entries[0].path), Path::new("."));
                });
            });
            (out, action)
        };
        let (output, _) = render(vec![]);
        let texts = text_shapes(&output);
        let find = |label: &str| texts.iter().find(|t| t.0 == label).unwrap();
        let metadata_label = format!("{}  ·  {}", widgets::fmt_time(entries[0].duration_ms), ago(entries[0].modified));
        for (label, role) in [
            ("Recent recordings", theme::TypeRole::Heading),
            ("6 total", theme::TypeRole::Metadata),
            (entries[0].name.as_str(), theme::TypeRole::Button),
            (metadata_label.as_str(), theme::TypeRole::Metadata),
        ] {
            let text = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                _ => None,
            }).unwrap_or_else(|| panic!("missing {label}"));
            let format = &text.galley.job.sections[0].format;
            assert_eq!(format.font_id.family, role.font().family, "{label} weight");
            assert_eq!(format.line_height, Some(role.line_height()), "{label} leading");
        }
        let first = find(&entries[0].name);
        for (i, entry) in entries.iter().enumerate() {
            let name = find(&entry.name);
            assert!(!name.3);
            assert_eq!(name.1.x, first.1.x);
            assert_eq!(name.1.y - first.1.y, i as f32 * (RECENT_ROW_H + theme::DETAIL_GAP));
        }
        assert!(!texts.iter().any(|t| t.0 == "Open"));
        let left = find("Open recording…");
        let right = find("Show in Finder");
        assert_eq!(left.1.y, right.1.y);
        assert!((left.1.x + left.2.x / 2.0 + right.1.x + right.2.x / 2.0 - RECENTS_W).abs() < 1.0);
        let mut click = |pos| {
            let button = |pressed| egui::Event::PointerButton {
                pos, pressed, button: egui::PointerButton::Primary, modifiers: egui::Modifiers::NONE,
            };
            render(vec![egui::Event::PointerMoved(pos), button(true)]);
            render(vec![button(false)]).1
        };
        assert!(matches!(click(first.1 + first.2 / 2.0), Action::None));
        let last = find(&entries[5].name);
        assert!(matches!(click(last.1 + last.2 / 2.0), Action::Open(path) if path == entries[5].path));
    }

    #[test]
    fn recordings_menu_truncates_long_names_and_has_an_empty_state() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx);
        let dir = PathBuf::from("/tmp/glide-recordings-test");
        let long = "A very long recording name that should end with an ellipsis instead of being clipped".to_string();
        let projects = vec![ProjectEntry {
            path: dir.join("long.glide"),
            name: long.clone(),
            modified: SystemTime::now(),
            duration_ms: 6000.,
        }];
        let mut thumbs = Thumbs::default();
        let render = |projects: &[ProjectEntry], thumbs: &mut Thumbs| {
            let output = crate::app::test_frame(&ctx, egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(RECENTS_W, 620.))),
                ..Default::default()
            }, |ui| {
                let mut action = Action::None;
                widgets::menu_frame(ui).show(ui, |ui| {
                    action = recents(ui, projects, thumbs, None, &dir);
                });
                assert!(matches!(action, Action::None));
            });
            text_shapes(&output)
        };
        let texts = render(&projects, &mut thumbs);
        let labels: Vec<&str> = texts.iter().map(|(t, _, _, _, _)| t.trim()).collect();
        assert!(labels.contains(&"Recent recordings"));
        assert!(labels.contains(&"Open recording…"));
        assert!(labels.contains(&"Show in Finder"));
        let name = texts.iter().find(|(t, _, _, _, _)| *t == long).expect("row name");
        assert!(name.3 && name.4 == Some('…'), "long name is not elided with an ellipsis: {name:?}");
        let column = 384. - RECENT_INSET - 64. - theme::ROW_GAP * 2. - 24.;
        assert!(name.2.x <= column, "elided name exceeds its column: {:?}", name.2);
        let right = texts.iter().map(|(_, pos, size, _, _)| pos.x + size.x).fold(0.0_f32, f32::max);
        assert!(right <= RECENTS_W, "popover text overflows: {right}");
        assert!(labels.contains(&"1 total"), "{labels:?}");

        let empty = render(&[], &mut thumbs);
        let labels: Vec<&str> = empty.iter().map(|(t, _, _, _, _)| t.trim()).collect();
        assert!(labels.contains(&"No recordings yet"), "{labels:?}");
        assert!(labels.contains(&"Record your screen and it will show up here."), "{labels:?}");
    }

    #[test]
    fn device_source_follows_the_build_feature_without_losing_saved_settings() {
        let enabled = cfg!(feature = "ios-capture");
        let options = source_options();
        assert_eq!(options.len(), if enabled { 4 } else { 3 });
        assert_eq!(options.iter().any(|(kind, _)| *kind == SourceKind::Device), enabled);

        let mut settings = Settings {
            source: SourceKind::Device,
            ios_device: Some("saved-device".into()),
            mic: true,
            ..Default::default()
        };
        let action = normalize_source(&mut settings);
        if enabled {
            assert!(matches!(action, Action::None));
            assert_eq!(settings.source, SourceKind::Device);
        } else {
            assert!(matches!(action, Action::SaveSettings));
            assert_eq!(settings.source, SourceKind::Display);
        }
        assert_eq!(settings.ios_device.as_deref(), Some("saved-device"));
        assert!(settings.mic);
    }

    #[test]
    fn setup_controls_fit_and_follow_the_capture_source() {
        let ctx = egui::Context::default();
        theme::install_fonts(&ctx);
        theme::apply(&ctx);
        let width = theme::PANEL_W - 2.0 * f32::from(theme::PANEL_INSET);
        let mut dev = Devices {
            windows: vec![win(10, &"Long title ".repeat(30))],
            ..Default::default()
        };
        let mut s = Settings { window: Some(10), ..Default::default() };
        let render = |s: &mut Settings, dev: &mut Devices, events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 1400.0))),
                events,
                ..Default::default()
            };
            let output = crate::app::test_frame(&ctx, input, |ui| {
                record_settings(ui, s, dev, None);
                assert!(ui.min_rect().width() <= width + 1.0, "{:?}: {:?}", s.source, ui.min_rect());
            });
            output.shapes.into_iter().filter_map(|shape| match shape.shape {
                egui::Shape::Text(t) => Some((t.galley.text().to_owned(), t.pos + t.galley.size() * 0.5)),
                _ => None,
            }).collect::<Vec<_>>()
        };
        for source in [SourceKind::Display, SourceKind::Area, SourceKind::Window, SourceKind::Device] {
            s.source = source;
            let labels = render(&mut s, &mut dev, vec![]);
            let has = |name| labels.iter().any(|(label, _)| label == name);
            if source == SourceKind::Device && !cfg!(feature = "ios-capture") {
                assert!(!has("iPhone/iPad"));
                assert!(has("Main display"));
                assert_eq!(s.source, SourceKind::Display);
                continue;
            }
            assert_eq!(has("Desktop"), matches!(source, SourceKind::Display | SourceKind::Area));
            if source == SourceKind::Display {
                let y = |name| labels.iter().find(|(label, _)| label == name).unwrap().1.y;
                for (above, below) in [
                    ("Camera", "Microphone"), ("Microphone", "System audio"),
                    ("Frame rate", "Countdown"), ("Countdown", "Record keystrokes"),
                    ("Hide desktop icons", "Hide Dock"),
                ] {
                    assert_eq!(y(below) - y(above), theme::CONTROL_H + theme::ROW_GAP, "{above} → {below}");
                }
            }
            assert_eq!(has("Select window…"), source == SourceKind::Window);
            assert_eq!(has("Refresh devices"), source == SourceKind::Device);
            assert_eq!(has("Select area…"), source == SourceKind::Area);
            assert!(!has("System default"));
        }
        s.source = SourceKind::Display;
        for label in ["Camera", "Microphone", "Off", "30 fps", "Camera appearance", "Camera", "Microphone"] {
            let labels = render(&mut s, &mut dev, vec![]);
            let mut pos = labels.iter().find(|(text, _)| text == label).unwrap().1;
            if matches!(label, "Camera" | "Microphone") {
                pos.x = width - 18.0;
            }
            let button = |pressed| egui::Event::PointerButton {
                pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
            };
            render(&mut s, &mut dev, vec![egui::Event::PointerMoved(pos), button(true)]);
            render(&mut s, &mut dev, vec![button(false)]);
            let labels = render(&mut s, &mut dev, vec![]);
            assert_eq!(labels.iter().filter(|(l, _)| l == "System default").count(), s.camera as usize + s.mic as usize);
            assert_eq!(labels.iter().any(|(l, _)| l == "Camera appearance"), s.camera);
        }
        assert!(!s.camera && !s.mic && !s.countdown);
        assert_eq!(s.fps, 30);
    }

    #[test]
    fn window_is_found_again_after_its_id_changes() {
        let mut s = Settings { window: Some(10), ..Default::default() };
        let mut dev = Devices { windows: vec![win(10, "Safari — Docs"), win(11, "Notes")], ..Default::default() };
        assert!(s.resolve_window(&dev));
        assert_eq!(s.window_label.as_deref(), Some("Safari — Docs"));
        assert!(!s.resolve_window(&dev));
        // Safari relaunched: same window, new id.
        dev.windows = vec![win(42, "Safari — Docs"), win(11, "Notes")];
        assert!(s.resolve_window(&dev));
        assert_eq!(s.window, Some(42));
        // Title changed: same app.
        dev.windows = vec![win(43, "Safari — Other"), win(11, "Notes")];
        s.resolve_window(&dev);
        assert_eq!(s.window, Some(43));
        // App gone: forget it so Record asks again.
        dev.windows = vec![win(11, "Notes")];
        s.resolve_window(&dev);
        assert_eq!(s.window, None);
        // No window list (no permission): keep what's chosen.
        s.window = Some(7);
        dev.windows.clear();
        assert!(!s.resolve_window(&dev));
        assert_eq!(s.window, Some(7));
    }
}
