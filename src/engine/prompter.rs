//! Pure teleprompter model: script tokenization, voice-activity gating,
//! word tracking (both hands-free voice-paced and live transcript alignment),
//! smooth scroll targeting, and screen placement geometry.

/// Where the teleprompter window sits on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    /// Centered at the top edge, hugging the MacBook notch / camera lens.
    #[default]
    Notch,
    TopLeft,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
    /// User-positioned floating window anywhere on screen.
    Floating,
}

impl Placement {
    pub const GRID: [Placement; 9] = [
        Self::TopLeft, Self::Notch, Self::TopRight,
        Self::MiddleLeft, Self::Center, Self::MiddleRight,
        Self::BottomLeft, Self::BottomCenter, Self::BottomRight,
    ];
    pub const ALL: [Placement; 10] = [
        Self::Notch, Self::TopLeft, Self::TopRight, Self::MiddleRight, Self::BottomRight,
        Self::BottomCenter, Self::BottomLeft, Self::MiddleLeft, Self::Center, Self::Floating,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Placement::Notch => "Top center",
            Placement::TopLeft => "Top left",
            Placement::TopRight => "Top right",
            Self::MiddleLeft => "Middle left",
            Self::Center => "Center",
            Self::MiddleRight => "Middle right",
            Self::BottomCenter => "Bottom center",
            Placement::BottomLeft => "Bottom left",
            Placement::BottomRight => "Bottom right",
            Placement::Floating => "Floating",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Placement::Notch => "Notch",
            Placement::TopLeft => "Top-L",
            Placement::TopRight => "Top-R",
            Self::MiddleLeft => "Mid-L",
            Self::Center => "Center",
            Self::MiddleRight => "Mid-R",
            Self::BottomCenter => "Bot-C",
            Placement::BottomLeft => "Bot-L",
            Placement::BottomRight => "Bot-R",
            Placement::Floating => "Float",
        }
    }

    /// Cycle to the next placement preset.
    pub fn next(self) -> Placement {
        let index = Self::ALL.iter().position(|&p| p == self).unwrap();
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Placement::Notch => "notch",
            Placement::TopLeft => "top-left",
            Placement::TopRight => "top-right",
            Self::MiddleLeft => "middle-left",
            Self::Center => "center",
            Self::MiddleRight => "middle-right",
            Self::BottomCenter => "bottom-center",
            Placement::BottomLeft => "bottom-left",
            Placement::BottomRight => "bottom-right",
            Placement::Floating => "floating",
        }
    }

    pub fn parse(s: &str) -> Placement {
        match s {
            "top-left" => Placement::TopLeft,
            "top-right" => Placement::TopRight,
            "middle-left" => Self::MiddleLeft,
            "center" => Self::Center,
            "middle-right" => Self::MiddleRight,
            "bottom-center" => Self::BottomCenter,
            "bottom-left" => Placement::BottomLeft,
            "bottom-right" => Placement::BottomRight,
            "floating" => Placement::Floating,
            _ => Placement::Notch,
        }
    }
}

/// Simple rectangle in AppKit screen points (origin at bottom-left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl ScreenRect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }
}

/// Compute the teleprompter panel frame in AppKit screen points (bottom-left origin).
///
/// - `full`: full display frame (`NSScreen.frame`)
/// - `visible`: usable frame minus menu bar / Dock (`NSScreen.visibleFrame`)
/// - `notch_top`: extra top inset when the display has a notch (e.g. `safeAreaInsets.top`),
///   used to position the panel cleanly right below the camera housing.
/// - `size`: desired `(width, height)` in points
/// - `custom_origin`: saved bottom-left origin when `placement == Placement::Floating`
pub fn panel_rect(
    placement: Placement,
    full: ScreenRect,
    visible: ScreenRect,
    notch_top: f64,
    size: (f64, f64),
    custom_origin: Option<[f64; 2]>,
) -> ScreenRect {
    let margin = 16.0;
    let w = size.0.min((visible.w - 2.0 * margin).max(260.0)).max(260.0);
    let h = size.1.min((visible.h - 2.0 * margin).max(120.0)).max(120.0);

    let mid_x = visible.x + (visible.w - w) / 2.;
    let mid_y = visible.y + (visible.h - h) / 2.;
    let (raw_x, raw_y) = match placement {
        Placement::Notch => {
            let x = full.x + (full.w - w) / 2.0;
            // On a notched Mac, tuck right underneath the camera housing;
            // otherwise hug the top edge below the menu bar.
            let y = if notch_top > 0.0 {
                full.y + full.h - notch_top - h - 4.0
            } else {
                visible.y + visible.h - h - 8.0
            };
            (x, y)
        }
        Placement::TopLeft => (visible.x + margin, visible.y + visible.h - h - margin),
        Placement::TopRight => (visible.x + visible.w - w - margin, visible.y + visible.h - h - margin),
        Placement::MiddleLeft => (visible.x + margin, mid_y),
        Placement::Center => (mid_x, mid_y),
        Placement::MiddleRight => (visible.x + visible.w - w - margin, mid_y),
        Placement::BottomCenter => (mid_x, visible.y + margin),
        Placement::BottomLeft => (visible.x + margin, visible.y + margin),
        Placement::BottomRight => (visible.x + visible.w - w - margin, visible.y + margin),
        Placement::Floating => match custom_origin {
            Some([cx, cy]) => (cx, cy),
            None => (
                visible.x + (visible.w - w) / 2.0,
                visible.y + visible.h - h - 40.0,
            ),
        },
    };

    // Clamp to keep the panel reachable on screen.
    let min_x = full.x + 4.0;
    let max_x = (full.x + full.w - w - 4.0).max(min_x);
    let min_y = full.y + 4.0;
    let max_y = (full.y + full.h - h - 4.0).max(min_y);

    ScreenRect::new(raw_x.clamp(min_x, max_x), raw_y.clamp(min_y, max_y), w, h)
}

/// Moving between positions keeps the script's line breaks and controls fixed.
pub fn default_size(_placement: Placement) -> (f64, f64) {
    (520., 248.)
}

/// A single word inside a [`Script`], preserving its exact byte span in `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    /// UTF-8 byte range in `Script::text`.
    pub start: usize,
    pub end: usize,
    /// Normalized token (lowercase ASCII/Unicode alphanumerics) for matching.
    pub norm: String,
    /// Line index (0-based) within the original script.
    pub line: usize,
}

/// Tokenized teleprompter script.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Script {
    pub text: String,
    pub words: Vec<Word>,
    pub line_count: usize,
}

impl Script {
    pub fn parse(text: &str) -> Self {
        let mut words = Vec::new();
        let mut line = 0usize;
        let mut in_word = false;
        let mut word_start = 0usize;

        for (idx, ch) in text.char_indices() {
            if ch.is_whitespace() {
                if in_word {
                    push_word(text, word_start, idx, line, &mut words);
                    in_word = false;
                }
                if ch == '\n' {
                    line += 1;
                }
            } else if !in_word {
                in_word = true;
                word_start = idx;
            }
        }
        if in_word {
            push_word(text, word_start, text.len(), line, &mut words);
        }

        let line_count = if text.is_empty() { 0 } else { line + 1 };
        Script {
            text: text.to_owned(),
            words,
            line_count,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn estimated_duration_secs(&self, wpm: f64) -> f64 {
        let wpm = wpm.max(30.0);
        (self.words.len() as f64 / wpm) * 60.0
    }

    pub fn remaining_secs(&self, word_index: usize, wpm: f64) -> f64 {
        let wpm = wpm.max(30.0);
        let left = self.words.len().saturating_sub(word_index);
        (left as f64 / wpm) * 60.0
    }
}

fn push_word(text: &str, start: usize, end: usize, line: usize, out: &mut Vec<Word>) {
    let raw = &text[start..end];
    let norm = normalize_token(raw);
    if !norm.is_empty() {
        out.push(Word {
            start,
            end,
            norm,
            line,
        });
    }
}

/// Lowercase and strip leading/trailing punctuation, keeping letters/digits/apostrophes.
pub fn normalize_token(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
        }
    }
    out
}

/// Adaptive voice-activity gate for hands-free scrolling.
///
/// Tracks a slow-moving ambient noise floor and uses hysteresis plus a short
/// hang time so natural pauses between words don't cause jerky stop/start
/// scrolling, while stopping to think or take a breath cleanly pauses.
#[derive(Clone, Debug)]
pub struct VoiceGate {
    /// Current adaptive noise floor (RMS 0..1).
    noise_floor: f32,
    /// Smoothed RMS level for display (0..1).
    smoothed_level: f32,
    /// Whether the speaker is currently considered active.
    speaking: bool,
    /// Seconds remaining before silence flips `speaking` to false.
    hang_remaining: f64,
    /// Minimum RMS threshold even in a dead-quiet room.
    min_threshold: f32,
    /// Hang time in seconds after speech drops below the release threshold.
    hang_secs: f64,
}

impl Default for VoiceGate {
    fn default() -> Self {
        Self {
            noise_floor: 0.006,
            smoothed_level: 0.0,
            speaking: false,
            hang_remaining: 0.0,
            min_threshold: 0.018,
            hang_secs: 0.42,
        }
    }
}

impl VoiceGate {
    /// Feed a new RMS microphone sample (`0.0..=1.0`) and elapsed `dt` seconds.
    /// Returns `true` when the speaker is active.
    pub fn update(&mut self, rms: f32, dt: f64) -> bool {
        let rms = rms.clamp(0.0, 1.0);
        let dt = dt.clamp(0.0, 0.25);

        // Smooth display level: fast attack, gentle release.
        let alpha = if rms > self.smoothed_level { 0.45 } else { 0.14 };
        self.smoothed_level += (rms - self.smoothed_level) * alpha;

        // Hysteresis thresholds relative to the ambient noise floor.
        let attack = (self.noise_floor * 3.0).max(self.min_threshold);
        let release = (self.noise_floor * 2.1).max(self.min_threshold * 0.7);

        if rms >= attack {
            self.speaking = true;
            self.hang_remaining = self.hang_secs;
        } else if self.speaking {
            if rms >= release {
                // Still sustaining speech.
                self.hang_remaining = self.hang_secs;
            } else {
                self.hang_remaining -= dt;
                if self.hang_remaining <= 0.0 {
                    self.speaking = false;
                    self.hang_remaining = 0.0;
                }
            }
        }

        // Adapt noise floor slowly when not speaking (or when quieter than current floor).
        if !self.speaking || rms < self.noise_floor {
            let rate = if rms < self.noise_floor { 0.08 } else { 0.015 };
            self.noise_floor = (self.noise_floor + (rms - self.noise_floor) * rate).clamp(0.002, 0.08);
        }

        self.speaking
    }

    pub fn is_speaking(&self) -> bool {
        self.speaking
    }

    pub fn level(&self) -> f32 {
        self.smoothed_level
    }

    pub fn reset(&mut self) {
        self.speaking = false;
        self.hang_remaining = 0.0;
        self.smoothed_level = 0.0;
    }
}

/// Snapshot of tracker state for rendering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackerSnapshot {
    pub word_index: usize,
    pub total_words: usize,
    pub speaking: bool,
    pub auto_scroll: bool,
    pub level: f32,
    pub progress: f64,
    pub remaining_secs: f64,
}

/// Tracks the user's current position in the script.
///
/// Combines hands-free voice-paced advancement (starts immediately when you
/// speak, pauses the moment you stop) with optional live transcript alignment
/// via [`Tracker::apply_spoken_words`] to lock directly onto spoken words.
#[derive(Clone, Debug)]
pub struct Tracker {
    script: Script,
    word_index: usize,
    /// Fractional progress within the current word (`0.0..1.0`).
    frac: f64,
    pub wpm: f64,
    pub auto_scroll: bool,
    gate: VoiceGate,
}

impl Tracker {
    pub fn new(text: &str, wpm: f64, auto_scroll: bool) -> Self {
        Self {
            script: Script::parse(text),
            word_index: 0,
            frac: 0.0,
            wpm: wpm.clamp(60.0, 320.0),
            auto_scroll,
            gate: VoiceGate::default(),
        }
    }

    pub fn script(&self) -> &Script {
        &self.script
    }

    pub fn set_script(&mut self, text: &str) {
        if self.script.text == text {
            return;
        }
        self.script = Script::parse(text);
        self.word_index = self.word_index.min(self.script.len().saturating_sub(1));
        self.frac = 0.0;
    }

    pub fn set_wpm(&mut self, wpm: f64) {
        self.wpm = wpm.clamp(60.0, 320.0);
    }

    pub fn set_auto_scroll(&mut self, on: bool) {
        self.auto_scroll = on;
    }

    pub fn word_index(&self) -> usize {
        self.word_index
    }

    pub fn is_speaking(&self) -> bool {
        self.gate.is_speaking()
    }

    /// Reset to the beginning of the script (e.g., on recording Restart).
    pub fn reset(&mut self) {
        self.word_index = 0;
        self.frac = 0.0;
        self.gate.reset();
    }

    /// Manually move the reading indicator backward or forward by `delta` words.
    pub fn step_word(&mut self, delta: isize) {
        if self.script.is_empty() {
            return;
        }
        let max = self.script.len() - 1;
        let next = (self.word_index as isize + delta).clamp(0, max as isize) as usize;
        self.word_index = next;
        self.frac = 0.0;
    }

    /// Jump directly to a word index.
    pub fn jump_to_word(&mut self, idx: usize) {
        if self.script.is_empty() {
            return;
        }
        self.word_index = idx.min(self.script.len() - 1);
        self.frac = 0.0;
    }

    /// Advance the tracker based on elapsed time `dt` and live microphone `rms`.
    /// When `recording_paused` is true, reading stays paused.
    /// Returns `true` if the active word index changed.
    pub fn update(&mut self, dt: f64, rms: f32, recording_paused: bool) -> bool {
        let speaking = self.gate.update(rms, dt);
        if recording_paused || !self.auto_scroll || !speaking || self.script.is_empty() {
            return false;
        }
        let max = self.script.len() - 1;
        if self.word_index >= max {
            return false;
        }

        // Slightly weight longer words so the indicator lingers naturally on them.
        let word_len = self.script.words[self.word_index].norm.chars().count() as f64;
        let weight = (word_len / 5.0).clamp(0.65, 1.85);
        let words_per_sec = self.wpm / 60.0;
        self.frac += (words_per_sec / weight) * dt.clamp(0.0, 0.25);

        let before = self.word_index;
        while self.frac >= 1.0 && self.word_index < max {
            self.frac -= 1.0;
            self.word_index += 1;
        }
        self.word_index != before
    }

    /// Align the reading indicator against freshly recognized spoken words.
    ///
    /// Searches a bounded lookahead window around `word_index` (and a tiny
    /// lookback in case the speaker repeated a phrase) so a noisy recognition
    /// chunk never jumps to the end of the script.
    /// Returns `true` if the indicator moved.
    pub fn apply_spoken_words(&mut self, spoken: &str) -> bool {
        if self.script.is_empty() {
            return false;
        }
        let tokens: Vec<String> = spoken
            .split_whitespace()
            .map(normalize_token)
            .filter(|t| !t.is_empty())
            .collect();
        if tokens.is_empty() {
            return false;
        }

        let start = self.word_index.saturating_sub(2);
        let end = (self.word_index + 16).min(self.script.len());
        let mut cursor = self.word_index;
        let mut matched_any = false;

        for tok in &tokens {
            let mut best: Option<(usize, f32)> = None;
            for i in start..end {
                let candidate = &self.script.words[i].norm;
                let sim = token_similarity(tok, candidate);
                if sim < 0.72 {
                    continue;
                }
                // Favor candidates right at or just ahead of the current cursor.
                let dist = if i >= cursor {
                    (i - cursor) as f32
                } else {
                    (cursor - i) as f32 * 1.5
                };
                let score = sim - dist * 0.04;
                if best.is_none_or(|(_, bs)| score > bs) {
                    best = Some((i, score));
                }
            }
            if let Some((idx, _)) = best {
                cursor = idx;
                matched_any = true;
            }
        }

        if matched_any && cursor != self.word_index {
            self.word_index = cursor;
            self.frac = 0.0;
            return true;
        }
        false
    }

    pub fn snapshot(&self) -> TrackerSnapshot {
        let total = self.script.len();
        let progress = if total <= 1 {
            if total == 0 { 0.0 } else { 1.0 }
        } else {
            self.word_index as f64 / (total - 1) as f64
        };
        TrackerSnapshot {
            word_index: self.word_index,
            total_words: total,
            speaking: self.gate.is_speaking(),
            auto_scroll: self.auto_scroll,
            level: self.gate.level(),
            progress,
            remaining_secs: self.script.remaining_secs(self.word_index, self.wpm),
        }
    }
}

/// Normalized similarity in `0.0..=1.0` between two lowercase alphanumeric tokens.
fn token_similarity(a: &str, b: &str) -> f32 {
    if a == b {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    // Common prefix boost for mild inflection/STT truncation.
    let (shorter, longer) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if shorter.len() >= 4 && longer.starts_with(shorter) {
        return (shorter.len() as f32 / longer.len() as f32).max(0.8);
    }
    let d = edit_distance(a, b);
    let max_len = a.chars().count().max(b.chars().count());
    1.0 - (d as f32 / max_len as f32)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for (i, &ca) in a.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()]
}

/// Compute target vertical scroll offset so the active line sits roughly
/// `focus_ratio` (e.g. `0.35`, near the webcam eye-line) down the viewport.
pub fn target_scroll_y(
    active_line_y: f64,
    line_height: f64,
    viewport_height: f64,
    content_height: f64,
    focus_ratio: f64,
) -> f64 {
    let max_scroll = (content_height - viewport_height).max(0.0);
    let desired = active_line_y - (viewport_height * focus_ratio - line_height * 0.5);
    desired.clamp(0.0, max_scroll)
}

/// Format seconds as `M:SS` for the teleprompter read-time estimate.
pub fn format_duration(secs: f64) -> String {
    let s = secs.round().max(0.0) as u64;
    let m = s / 60;
    let r = s % 60;
    if m > 0 {
        format!("{m}m {r:02}s")
    } else {
        format!("{r}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_script_preserves_spans_and_strips_punctuation() {
        let s = Script::parse("Hello, world!\nThis is Glide—fast.");
        assert_eq!(s.len(), 5);
        assert_eq!(s.line_count, 2);
        assert_eq!(&s.text[s.words[0].start..s.words[0].end], "Hello,");
        assert_eq!(s.words[0].norm, "hello");
        assert_eq!(s.words[0].line, 0);
        assert_eq!(s.words[1].norm, "world");
        assert_eq!(s.words[2].line, 1);
        assert_eq!(s.words[4].norm, "glidefast");
    }

    #[test]
    fn parse_empty_and_whitespace_script() {
        let s = Script::parse("   \n\t  ");
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);
        assert_eq!(s.estimated_duration_secs(150.0), 0.0);
    }

    #[test]
    fn voice_gate_starts_on_speech_and_pauses_after_hang_time() {
        let mut g = VoiceGate::default();
        assert!(!g.update(0.002, 0.05));
        assert!(!g.is_speaking());

        // Loud voice starts immediately.
        assert!(g.update(0.12, 0.05));
        assert!(g.is_speaking());

        // Brief breath (< 0.42s) stays speaking.
        assert!(g.update(0.002, 0.15));
        assert!(g.update(0.002, 0.15));

        // Sustained silence pauses.
        assert!(!g.update(0.002, 0.20));
        assert!(!g.is_speaking());
    }

    #[test]
    fn tracker_scrolls_when_speaking_and_pauses_when_silent() {
        let mut t = Tracker::new("one two three four five six seven eight", 180.0, true);
        // Silent: should not advance.
        for _ in 0..20 {
            t.update(0.05, 0.001, false);
        }
        assert_eq!(t.word_index(), 0);

        // Speaking at 180 WPM (3 words/sec): advances.
        for _ in 0..30 {
            t.update(0.05, 0.15, false);
        }
        let after_speech = t.word_index();
        assert!(after_speech > 0, "expected tracker to advance while speaking");

        // Recording paused: never advances even with voice.
        t.update(0.2, 0.2, true);
        assert_eq!(t.word_index(), after_speech);

        // Stop speaking long enough for hang time to expire.
        for _ in 0..15 {
            t.update(0.05, 0.001, false);
        }
        let after_pause = t.word_index();
        for _ in 0..20 {
            t.update(0.05, 0.001, false);
        }
        assert_eq!(t.word_index(), after_pause, "expected tracker to stay paused in silence");

        // Reset returns to word 0.
        t.reset();
        assert_eq!(t.word_index(), 0);
        assert!(!t.is_speaking());
    }

    #[test]
    fn apply_spoken_words_tracks_fuzzy_and_punctuation_without_jumping() {
        let text = "Welcome back to Glide. Today we are going to record a quick product demo and share it with the team. Welcome back later.";
        let mut t = Tracker::new(text, 150.0, true);
        assert!(t.apply_spoken_words("welcome back to glide"));
        assert_eq!(t.word_index(), 3);

        // Mild skip + punctuation.
        assert!(t.apply_spoken_words("today we're going to record"));
        assert_eq!(t.word_index(), 9);

        // Out-of-window noise should not jump to the end.
        assert!(!t.apply_spoken_words("supercalifragilistic xyz"));
        assert_eq!(t.word_index(), 9);
    }

    #[test]
    fn grid_placements_round_trip_and_follow_screen_order() {
        let screen = ScreenRect::new(100., 40., 1200., 900.);
        for (i, p) in Placement::GRID.into_iter().enumerate() {
            assert_eq!(Placement::parse(p.as_str()), p);
            let rect = panel_rect(p, screen, screen, 0., (400., 200.), None);
            assert_eq!(rect.x, [116., 500., 884.][i % 3]);
            assert_eq!(rect.y, if p == Placement::Notch { 732. } else { [724., 390., 56.][i / 3] });
        }
    }

    #[test]
    fn panel_rect_positions_notch_corners_and_floating() {
        let full = ScreenRect::new(0.0, 0.0, 1512.0, 982.0);
        let vis = ScreenRect::new(0.0, 70.0, 1512.0, 874.0);

        let notch = panel_rect(Placement::Notch, full, vis, 32.0, (560.0, 200.0), None);
        assert_eq!(notch.x, (1512.0 - 560.0) / 2.0);
        assert_eq!(notch.y, 982.0 - 32.0 - 200.0 - 4.0);

        let tl = panel_rect(Placement::TopLeft, full, vis, 0.0, (420.0, 220.0), None);
        assert_eq!(tl.x, 16.0);
        assert_eq!(tl.y, vis.y + vis.h - 220.0 - 16.0);

        let br = panel_rect(Placement::BottomRight, full, vis, 0.0, (420.0, 220.0), None);
        assert_eq!(br.x, vis.w - 420.0 - 16.0);
        assert_eq!(br.y, vis.y + 16.0);

        // Floating clamps out-of-bounds coordinates back onto screen.
        let fl = panel_rect(Placement::Floating, full, vis, 0.0, (500.0, 240.0), Some([9999.0, -200.0]));
        assert_eq!(fl.x, 1512.0 - 500.0 - 4.0);
        assert_eq!(fl.y, 4.0);
    }

    #[test]
    fn scroll_target_keeps_active_line_near_eye_line() {
        // Line far down in a tall script.
        let y = target_scroll_y(400.0, 28.0, 180.0, 900.0, 0.35);
        assert!((y - (400.0 - (63.0 - 14.0))).abs() < 1e-6);

        // Clamped at top and bottom.
        assert_eq!(target_scroll_y(0.0, 28.0, 180.0, 900.0, 0.35), 0.0);
        assert_eq!(target_scroll_y(900.0, 28.0, 180.0, 900.0, 0.35), 720.0);
    }
}
