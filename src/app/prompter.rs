//! Floating native AppKit teleprompter panel:
//! - Invisible to screen recordings (`NSWindowSharingType::None` + SCK exclusion)
//! - Transparent rounded background with adjustable opacity
//! - Placeable in the Notch, any screen corner, or floating anywhere
//! - Word-level tracking indicator with smooth scrolling
//! - Hands-free voice-activity gating (scrolls when you speak, pauses when you stop)
//! - Integrated recording controls (timer, cancel, restart, pause/resume, stop, hide)

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_foundation::*;

use super::Cmd;
use super::appkit_font::{self, Weight};
use super::appkit_icons;
use super::icons::Icon;
use crate::engine::prompter::{
    Placement, ScreenRect, Tracker, default_size, format_duration, panel_rect,
};
use crate::util::ns;

const HEADER_H: CGFloat = 48.0;
const CONTROLS_H: CGFloat = 56.0;
const PAD_X: CGFloat = 15.0; // NSTextContainer adds another 5 pt.

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GlidePrompterTarget"]
    pub struct Target;

    impl Target {
        #[unsafe(method(cancel:))]
        fn cancel(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::Cancel);
        }
        #[unsafe(method(restart:))]
        fn restart(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::Restart);
        }
        #[unsafe(method(togglePause:))]
        fn toggle_pause(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::TogglePause);
        }
        #[unsafe(method(stop:))]
        fn stop(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::ToggleRecording);
        }
        #[unsafe(method(hidePrompter:))]
        fn hide_prompter(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::TogglePrompter);
        }
        #[unsafe(method(cyclePlacement:))]
        fn cycle_placement(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::CyclePrompterPlacement);
        }
        #[unsafe(method(toggleAutoScroll:))]
        fn toggle_auto_scroll(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::PrompterToggleAutoScroll);
        }
        #[unsafe(method(prevWord:))]
        fn prev_word(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::PrompterStepWord(-3));
        }
        #[unsafe(method(nextWord:))]
        fn next_word(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::PrompterStepWord(3));
        }
        #[unsafe(method(resetScript:))]
        fn reset_script(&self, _s: Option<&AnyObject>) {
            super::push(Cmd::PrompterReset);
        }
    }
);

define_class!(
    /// Transparent rounded container that lets the user drag the panel anywhere.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "GlidePrompterBackground"]
    pub struct Background;

    impl Background {
        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouse_down_can_move_window(&self) -> bool {
            true
        }
    }
);

fn cg(c: &NSColor) -> impl std::ops::Deref<Target = objc2_core_graphics::CGColor> {
    c.CGColor()
}

fn rect(x: CGFloat, y: CGFloat, w: CGFloat, h: CGFloat) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}

fn icon_button(
    icon: Icon,
    tip: &str,
    action: Sel,
    target: &Target,
    frame: CGRect,
    mtm: MainThreadMarker,
    size: CGFloat,
) -> Retained<NSButton> {
    let img = appkit_icons::image(icon, tip, size).unwrap_or_default();
    // SAFETY: target outlives the button (both owned by Prompter).
    let b =
        unsafe { NSButton::buttonWithImage_target_action(&img, Some(target), Some(action), mtm) };
    b.setBezelStyle(NSBezelStyle::AccessoryBarAction);
    b.setShowsBorderOnlyWhileMouseInside(true);
    b.setContentTintColor(Some(&NSColor::colorWithWhite_alpha(1.0, 0.88)));
    b.setToolTip(Some(&ns(tip)));
    b.setFrame(frame);
    b
}

fn pulse(layer: &AnyObject, on: bool) {
    // SAFETY: CALayer / CABasicAnimation messages with matching types.
    unsafe {
        let key = ns("pulse");
        if !on || crate::hw::light() {
            let _: () = msg_send![layer, removeAnimationForKey: &*key];
            return;
        }
        let Some(cls) = AnyClass::get(c"CABasicAnimation") else {
            return;
        };
        let anim: Retained<AnyObject> = msg_send![cls, animationWithKeyPath: &*ns("opacity")];
        let _: () = msg_send![&*anim, setFromValue: &*NSNumber::new_f64(1.0)];
        let _: () = msg_send![&*anim, setToValue: &*NSNumber::new_f64(0.3)];
        let _: () = msg_send![&*anim, setDuration: 0.85f64];
        let _: () = msg_send![&*anim, setAutoreverses: true];
        let _: () = msg_send![&*anim, setRepeatCount: f32::INFINITY];
        let _: () = msg_send![layer, addAnimation: &*anim, forKey: &*key];
    }
}

/// Query the target screen's full frame, visible frame, and notch inset (in points).
fn screen_metrics(mtm: MainThreadMarker, display: u32) -> (ScreenRect, ScreenRect, f64) {
    let screens = NSScreen::screens(mtm);
    let id_of = |s: &NSScreen| -> Option<u32> {
        let n = s.deviceDescription().objectForKey(&ns("NSScreenNumber"))?;
        n.downcast::<NSNumber>().ok().map(|n| n.unsignedIntValue())
    };
    let screen = screens
        .iter()
        .find(|s| display != 0 && id_of(s) == Some(display))
        .or_else(|| screens.iter().next());
    let Some(s) = screen else {
        let f = ScreenRect::new(0.0, 0.0, 1440.0, 900.0);
        return (f, f, 0.0);
    };
    let f = s.frame();
    let v = s.visibleFrame();
    // macOS 12+ reports the notch height via safeAreaInsets.top.
    let notch_top: f64 = unsafe {
        let insets: NSEdgeInsets = msg_send![&*s, safeAreaInsets];
        insets.top
    };
    (
        ScreenRect::new(f.origin.x, f.origin.y, f.size.width, f.size.height),
        ScreenRect::new(v.origin.x, v.origin.y, v.size.width, v.size.height),
        notch_top.max(0.0),
    )
}

pub struct Prompter {
    panel: Retained<NSPanel>,
    status_label: Retained<NSTextField>,
    place_btn: Retained<NSButton>,
    auto_btn: Retained<NSButton>,
    text_view: Retained<NSTextView>,
    rec_dot: Retained<NSView>,
    timer: Retained<NSTextField>,
    pause_btn: Retained<NSButton>,
    restart_btn: Retained<NSButton>,
    stop_btn: Retained<NSButton>,
    _target: Retained<Target>,
    display: u32,
    placement: Placement,
    font_size: f64,
    tracker: Tracker,
    last_word: Option<usize>,
    last_speaking: Option<bool>,
    last_auto: Option<bool>,
    last_clock: String,
    last_paused: bool,
    pause_hint: String,
    last_countdown: Option<u64>,
    visible: bool,
}

impl Prompter {
    pub fn new(
        mtm: MainThreadMarker,
        display: u32,
        settings: &super::home::TeleprompterSettings,
        stop_hint: &str,
        pause_hint: &str,
    ) -> Prompter {
        let target: Retained<Target> = unsafe { msg_send![Target::alloc(mtm), init] };
        let placement = settings.placement_enum();
        let (full, vis, notch_top) = screen_metrics(mtm, display);
        let size = default_size(placement);
        let frame = panel_rect(
            placement,
            full,
            vis,
            notch_top,
            size,
            settings.custom_origin,
        );
        let (w, h) = (frame.w, frame.h);

        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            rect(frame.x, frame.y, w, h),
            style,
            NSBackingStoreType::Buffered,
            false,
        );
        // SAFETY: plain configuration of an owned panel.
        unsafe {
            panel.setReleasedWhenClosed(false);
            panel.setFloatingPanel(true);
            panel.setBecomesKeyOnlyIfNeeded(true);
            panel.setHidesOnDeactivate(false);
            panel.setLevel(NSStatusWindowLevel);
            panel.setOpaque(false);
            panel.setBackgroundColor(Some(&NSColor::clearColor()));
            panel.setHasShadow(true);
            panel.setMovableByWindowBackground(true);
            if std::env::var_os("GLIDE_SELFTEST_SHOTS").is_none() {
                panel.setSharingType(NSWindowSharingType::None);
            }
            panel.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary
                    | NSWindowCollectionBehavior::IgnoresCycle,
            );
            if let Some(dark) = NSAppearance::appearanceNamed(NSAppearanceNameDarkAqua) {
                panel.setAppearance(Some(&dark));
            }
        }

        // Translucent dark rounded container.
        let bg: Retained<Background> =
            unsafe { msg_send![Background::alloc(mtm), initWithFrame: rect(0.0, 0.0, w, h)] };
        bg.setWantsLayer(true);
        let alpha = (settings.opacity as f64).clamp(0.25, 0.95);
        if let Some(l) = bg.layer() {
            l.setBackgroundColor(Some(&cg(&NSColor::colorWithWhite_alpha(0.12, alpha))));
            l.setCornerRadius(14.0);
            l.setMasksToBounds(true);
            l.setBorderWidth(1.0);
            l.setBorderColor(Some(&cg(&NSColor::colorWithWhite_alpha(1.0, 0.14))));
        }
        panel.setContentView(Some(&bg));

        // Top header bar.
        let header_y = h - HEADER_H;
        let status_label = NSTextField::labelWithString(&ns(""), mtm);
        status_label.setFont(Some(&appkit_font::font(13.0, Weight::Medium)));
        status_label.setTextColor(Some(&NSColor::colorWithWhite_alpha(1.0, 0.88)));
        status_label.setFrame(rect(48., header_y + 15., w - 320., 18.));
        bg.addSubview(&status_label);

        let top = |offset| rect(w - offset, header_y + 9., 30., 30.);
        let hide_btn = icon_button(
            Icon::EyeSlash,
            "Hide teleprompter",
            sel!(hidePrompter:),
            &target,
            top(42.),
            mtm,
            16.0,
        );
        let next_btn = icon_button(
            Icon::AngleRight,
            "Forward 3 words",
            sel!(nextWord:),
            &target,
            top(162.),
            mtm,
            16.0,
        );
        let prev_btn = icon_button(
            Icon::AngleLeft,
            "Back 3 words",
            sel!(prevWord:),
            &target,
            top(196.),
            mtm,
            16.0,
        );
        let reset_btn = icon_button(
            Icon::SkipBackward,
            "Return to first word",
            sel!(resetScript:),
            &target,
            top(230.),
            mtm,
            16.0,
        );
        let auto_btn = icon_button(
            Icon::Waveform,
            "Switch scrolling mode",
            sel!(toggleAutoScroll:),
            &target,
            rect(12., header_y + 9., 30., 30.),
            mtm,
            16.0,
        );

        let place_btn = unsafe {
            NSButton::buttonWithTitle_target_action(
                &ns(placement.label()),
                Some(&target),
                Some(sel!(cyclePlacement:)),
                mtm,
            )
        };
        place_btn.setBezelStyle(NSBezelStyle::AccessoryBarAction);
        place_btn.setFont(Some(&appkit_font::font(11.0, Weight::Medium)));
        place_btn.setContentTintColor(Some(&NSColor::colorWithWhite_alpha(1.0, 0.85)));
        place_btn.setToolTip(Some(&ns("Move to the next screen position")));
        place_btn.setFrame(rect(w - 124., header_y + 9., 78., 30.));
        for b in [
            &hide_btn, &next_btn, &prev_btn, &reset_btn, &auto_btn, &place_btn,
        ] {
            bg.addSubview(b);
        }

        // Script viewport between header and controls.
        let body_h = (h - HEADER_H - CONTROLS_H).max(60.0);
        let scroll_view =
            NSScrollView::initWithFrame(NSScrollView::alloc(mtm), rect(0.0, CONTROLS_H, w, body_h));
        scroll_view.setBorderType(NSBorderType::NoBorder);
        scroll_view.setDrawsBackground(false);
        scroll_view.setHasVerticalScroller(false);
        scroll_view.setHasHorizontalScroller(false);

        let text_view =
            NSTextView::initWithFrame(NSTextView::alloc(mtm), rect(0.0, 0.0, w, body_h));
        text_view.setEditable(false);
        text_view.setSelectable(false);
        text_view.setDrawsBackground(false);
        text_view.setTextContainerInset(NSSize::new(PAD_X, 8.0));
        text_view.setHorizontallyResizable(false);
        text_view.setVerticallyResizable(true);
        // SAFETY: the newly created text view owns its default text system.
        if let Some(container) = unsafe { text_view.textContainer() } {
            container.setWidthTracksTextView(true);
        }
        scroll_view.setDocumentView(Some(&text_view));
        bg.addSubview(&scroll_view);

        // Integrated recording controls bar (matching RecordBar).
        let rec_dot = NSView::initWithFrame(NSView::alloc(mtm), rect(20., 24., 8., 8.));
        rec_dot.setWantsLayer(true);
        if let Some(l) = rec_dot.layer() {
            l.setCornerRadius(4.0);
            l.setBackgroundColor(Some(&cg(&NSColor::systemRedColor())));
        }
        bg.addSubview(&rec_dot);

        let timer = NSTextField::labelWithString(&ns("00:00"), mtm);
        timer.setFont(Some(&appkit_font::font(13.0, Weight::SemiBold)));
        timer.setTextColor(Some(&NSColor::whiteColor()));
        timer.setFrame(rect(36., 19., 140., 18.));
        bg.addSubview(&timer);

        let ctrl_y = (CONTROLS_H - 32.0) / 2.0;
        let stop_btn = unsafe {
            NSButton::buttonWithTitle_target_action(
                &ns("Stop"),
                Some(&target),
                Some(sel!(stop:)),
                mtm,
            )
        };
        stop_btn.setImage(appkit_icons::image(Icon::Stop, "Stop recording", 16.0).as_deref());
        stop_btn.setImagePosition(NSCellImagePosition::ImageLeft);
        stop_btn.setImageHugsTitle(true);
        stop_btn.setFont(Some(&appkit_font::font(13.0, Weight::SemiBold)));
        stop_btn.setBordered(false);
        stop_btn.setContentTintColor(Some(&NSColor::colorWithWhite_alpha(0.15, 1.)));
        stop_btn.setToolTip(Some(&ns(&format!("Stop and edit  {stop_hint}"))));
        stop_btn.setFrame(rect(w - 100., ctrl_y, 84., 32.));
        stop_btn.setWantsLayer(true);
        if let Some(l) = stop_btn.layer() {
            l.setCornerRadius(8.);
            l.setBackgroundColor(Some(&cg(&NSColor::colorWithWhite_alpha(0.94, 1.))));
        }
        bg.addSubview(&stop_btn);

        let pause_btn = icon_button(
            Icon::Pause,
            &format!("Pause  {pause_hint}"),
            sel!(togglePause:),
            &target,
            rect(w - 140., ctrl_y, 32., 32.),
            mtm,
            16.0,
        );
        let restart_btn = icon_button(
            Icon::ArrowRotateLeft,
            "Discard and restart recording",
            sel!(restart:),
            &target,
            rect(w - 188., ctrl_y, 32., 32.),
            mtm,
            16.0,
        );
        let cancel_btn = icon_button(
            Icon::Trash,
            "Discard recording",
            sel!(cancel:),
            &target,
            rect(w - 224., ctrl_y, 32., 32.),
            mtm,
            16.0,
        );
        for b in [&pause_btn, &restart_btn, &cancel_btn] {
            bg.addSubview(b);
        }

        let tracker = Tracker::new(&settings.script, settings.wpm as f64, settings.auto_scroll);
        panel.orderFrontRegardless();

        let mut p = Prompter {
            panel,
            status_label,
            place_btn,
            auto_btn,
            text_view,
            rec_dot,
            timer,
            pause_btn,
            restart_btn,
            stop_btn,
            _target: target,
            display,
            placement,
            font_size: (settings.font_size as f64).clamp(14.0, 34.0),
            tracker,
            last_word: None,
            last_speaking: None,
            last_auto: None,
            last_clock: String::new(),
            last_paused: false,
            pause_hint: pause_hint.to_owned(),
            last_countdown: None,
            visible: true,
        };
        p.render_script(true);
        p
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_visible(&mut self, show: bool) {
        self.visible = show;
        if show {
            self.panel.orderFrontRegardless();
        } else {
            self.panel.orderOut(None);
        }
    }

    pub fn placement(&self) -> Placement {
        self.placement
    }

    pub fn origin(&self) -> [f64; 2] {
        let o = self.panel.frame().origin;
        [o.x, o.y]
    }

    pub fn set_placement(&mut self, placement: Placement, custom_origin: Option<[f64; 2]>) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        self.placement = placement;
        let (full, vis, notch_top) = screen_metrics(mtm, self.display);
        let size = default_size(placement);
        let frame = panel_rect(placement, full, vis, notch_top, size, custom_origin);
        self.panel
            .setFrame_display(rect(frame.x, frame.y, frame.w, frame.h), true);
        self.place_btn.setTitle(&ns(placement.label()));
        self.render_script(true);
    }

    pub fn reset_script(&mut self) {
        self.tracker.reset();
        self.render_script(true);
    }

    pub fn step_word(&mut self, delta: isize) {
        self.tracker.step_word(delta);
        self.render_script(false);
    }

    pub fn toggle_auto_scroll(&mut self) -> bool {
        let next = !self.tracker.auto_scroll;
        self.tracker.set_auto_scroll(next);
        self.update_status();
        next
    }

    /// Feed live elapsed time, mic RMS, and recording status into the prompter.
    pub fn tick(&mut self, dt: f64, rms: f32, clock: &str, paused: bool, countdown: Option<u64>) {
        let word_changed = self.tracker.update(dt, rms, paused || countdown.is_some());
        if word_changed || self.last_word.is_none() {
            self.render_script(false);
        }
        self.update_controls(clock, paused, countdown);
        self.update_status();
    }

    fn update_status(&mut self) {
        let snap = self.tracker.snapshot();
        if self.last_speaking == Some(snap.speaking)
            && self.last_auto == Some(snap.auto_scroll)
            && self.last_word == Some(snap.word_index)
        {
            return;
        }
        self.last_speaking = Some(snap.speaking);
        self.last_auto = Some(snap.auto_scroll);
        self.last_word = Some(snap.word_index);

        let tip = if snap.auto_scroll {
            "Switch to manual scrolling"
        } else {
            "Switch to voice-activated scrolling"
        };
        self.auto_btn.setToolTip(Some(&ns(tip)));
        let icon = if snap.auto_scroll {
            Icon::Waveform
        } else {
            Icon::Hand
        };
        if let Some(img) = appkit_icons::image(icon, tip, 16.0) {
            self.auto_btn.setImage(Some(&img));
        }
        let label = if self.last_paused {
            "Recording paused".to_string()
        } else if snap.total_words == 0 {
            "No script".to_string()
        } else if !snap.auto_scroll {
            format!("Manual · {} of {}", snap.word_index + 1, snap.total_words)
        } else {
            let state = if snap.speaking {
                "Scrolling"
            } else {
                "Listening"
            };
            format!("{state} · {} left", format_duration(snap.remaining_secs))
        };
        self.status_label.setStringValue(&ns(&label));
    }

    fn update_controls(&mut self, clock: &str, paused: bool, countdown: Option<u64>) {
        if self.last_clock == clock
            && self.last_paused == paused
            && self.last_countdown == countdown
        {
            return;
        }
        let was_countdown = self.last_countdown.is_some();
        let was_paused = self.last_paused;
        self.last_clock = clock.to_string();
        self.last_paused = paused;
        self.last_countdown = countdown;

        let Some(dot) = self.rec_dot.layer() else {
            return;
        };
        if let Some(n) = countdown {
            self.timer.setStringValue(&ns(&format!("Starts in {n}")));
            dot.setBackgroundColor(Some(&cg(&NSColor::systemGrayColor())));
            pulse(&dot, false);
            for b in [&self.pause_btn, &self.restart_btn, &self.stop_btn] {
                b.setEnabled(false);
            }
            return;
        }
        self.timer.setStringValue(&ns(clock));
        if was_countdown {
            for b in [&self.pause_btn, &self.restart_btn, &self.stop_btn] {
                b.setEnabled(true);
            }
        }
        if was_countdown || paused != was_paused {
            self.last_speaking = None;
            let (color, icon, tip) = if paused {
                (NSColor::systemOrangeColor(), Icon::Play, "Resume")
            } else {
                (NSColor::systemRedColor(), Icon::Pause, "Pause")
            };
            dot.setBackgroundColor(Some(&cg(&color)));
            pulse(&dot, !paused);
            self.pause_btn
                .setToolTip(Some(&ns(&format!("{tip}  {}", self.pause_hint))));
            if let Some(img) = appkit_icons::image(icon, tip, 16.0) {
                self.pause_btn.setImage(Some(&img));
            }
        }
    }

    fn render_script(&mut self, force: bool) {
        let script = self.tracker.script();
        let active = self.tracker.word_index();
        if !force && self.last_word == Some(active) {
            return;
        }

        let display_text = if script.is_empty() {
            "Add your script in recording setup before pressing Record."
        } else {
            &script.text
        };

        let attr = NSMutableAttributedString::initWithString(
            NSMutableAttributedString::alloc(),
            &ns(display_text),
        );
        let full_len = ns(display_text).length();
        let full_range = NSRange::new(0, full_len);

        let regular_font = appkit_font::font(self.font_size, Weight::Regular);
        let upcoming_color = NSColor::colorWithWhite_alpha(1.0, 0.90);
        let past_color = NSColor::colorWithWhite_alpha(1.0, 0.56);
        let native = |color: egui::Color32| {
            NSColor::colorWithSRGBRed_green_blue_alpha(
                f64::from(color.r()) / 255.,
                f64::from(color.g()) / 255.,
                f64::from(color.b()) / 255.,
                1.,
            )
        };
        let active_color = native(super::theme::ON_YELLOW);
        let active_bg = native(super::theme::YELLOW);

        let style = NSMutableParagraphStyle::new();
        style.setLineSpacing(6.0);

        unsafe {
            attr.addAttribute_value_range(NSFontAttributeName, &regular_font, full_range);
            attr.addAttribute_value_range(
                NSForegroundColorAttributeName,
                &upcoming_color,
                full_range,
            );
            attr.addAttribute_value_range(NSParagraphStyleAttributeName, &style, full_range);
        }

        // SAFETY: the retained text view still owns its original text system.
        let storage = unsafe { self.text_view.textStorage() };
        if !script.is_empty() {
            let active_word = &script.words[active];
            let before_utf16 = utf16_len(&script.text[..active_word.start]);
            let word_utf16 = utf16_len(&script.text[active_word.start..active_word.end]);
            let active_range = NSRange::new(before_utf16, word_utf16);

            if before_utf16 > 0 {
                unsafe {
                    attr.addAttribute_value_range(
                        NSForegroundColorAttributeName,
                        &past_color,
                        NSRange::new(0, before_utf16),
                    );
                }
            }
            unsafe {
                attr.addAttribute_value_range(
                    NSForegroundColorAttributeName,
                    &active_color,
                    active_range,
                );
                attr.addAttribute_value_range(
                    NSBackgroundColorAttributeName,
                    &active_bg,
                    active_range,
                );
            }

            if let Some(storage) = storage {
                storage.setAttributedString(&attr);
            }
            // Scroll the active word into view near the eye-line.
            self.text_view.scrollRangeToVisible(active_range);
        } else if let Some(storage) = storage {
            storage.setAttributedString(&attr);
        }
    }
}

fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

impl Drop for Prompter {
    fn drop(&mut self) {
        self.panel.orderOut(None);
        self.panel.close();
    }
}
