//! Review joins in the current edit. Never replace the whole timeline with
//! an old snapshot: other trims, gain adjustments and speed edits may follow.
use crate::engine::timemap::TimeMap;
use crate::project::model::{Slice, SpeechMark, Timeline};

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.001
}

impl SpeechMark {
    fn track<'a>(&self, tl: &'a Timeline, duration: f64) -> Option<(&'a [Slice], f64)> {
        if let Some(id) = self.voice_id {
            let vo = tl.voiceovers.iter().find(|vo| vo.id == id)?;
            Some((&vo.slices, vo.duration))
        } else {
            Some((&tl.slices, duration))
        }
    }

    // Return the insertion index, including a leading or trailing trim.
    fn gap(&self, s: &[Slice], duration: f64) -> Option<usize> {
        if !(0. <= self.start && self.start < self.end && self.end <= duration + 0.001) {
            return None;
        }
        let i = s.partition_point(|sl| sl.start < self.start);
        let left = i.checked_sub(1).and_then(|i| s.get(i));
        let right = s.get(i);
        let a = left.map_or(0., |sl| sl.end);
        let b = right.map_or(duration, |sl| sl.start);
        (!s.is_empty() && same(self.start, a) && same(self.end, b)).then_some(i)
    }

    pub fn valid(&self, tl: &Timeline, duration: f64) -> bool {
        self.track(tl, duration)
            .is_some_and(|(s, d)| self.gap(s, d).is_some())
    }

    pub fn playback(&self, tl: &Timeline, map: &TimeMap) -> f64 {
        if let Some(id) = self.voice_id
            && let Some(vo) = tl.voiceovers.iter().find(|vo| vo.id == id)
        {
            let local = TimeMap::new(&vo.slices, vo.duration);
            return (map.to_playback_nearest(vo.start) + local.to_playback_nearest(self.start))
                .min(map.duration());
        }
        map.to_playback_nearest(self.start)
    }

    pub fn saved_ms(&self, tl: &Timeline) -> f64 {
        let speed = if self.voice_id.is_none() {
            tl.slices
                .iter()
                .find(|s| same(s.end, self.start))
                .or_else(|| tl.slices.first())
                .map_or(1., |s| s.speed)
        } else {
            1.
        };
        (self.end - self.start) / speed
    }
}

pub fn summary(tl: &Timeline) -> String {
    let n = tl.speech.len();
    let saved = tl.speech.iter().map(|m| m.saved_ms(tl)).sum::<f64>() / 1000.;
    format!(
        "{n} {}, saves {saved:.1} s",
        if n == 1 { "cut" } else { "cuts" }
    )
}

/// A manual edit to a join takes ownership of that edge. Don't reconstruct
/// a gap the user has since moved, or resurrect a deleted voice-over.
pub fn reconcile(tl: &mut Timeline, duration: f64) {
    tl.speech_tracks.retain(|t| {
        t.voice_id.is_none_or(|id| {
            tl.voiceovers
                .iter()
                .any(|vo| vo.id == id && vo.file == t.file)
        })
    });
    let mut marks = std::mem::take(&mut tl.speech);
    marks.retain(|m| m.valid(tl, duration));
    tl.speech = marks;
}

/// Fill the gap and keep separate slices if their playback settings differ.
pub(crate) fn restore_join(slices: &mut Vec<Slice>, i: usize) -> bool {
    if i == 0 || i >= slices.len() {
        return false;
    }
    let left = slices[i - 1];
    let right = slices[i];
    if right.start < left.end {
        return false;
    }
    if left == (Slice {
        id: left.id, start: left.start, end: left.end,
        speech_join: left.speech_join, ..right
    }) {
        slices[i - 1].end = right.end;
        slices.remove(i);
    } else if right.start > left.end {
        slices[i - 1].end = right.start;
        slices[i].speech_join = None;
    } else {
        return false;
    }
    true
}

pub fn restore(tl: &mut Timeline, duration: f64, index: usize) -> bool {
    let Some(mark) = tl.speech.get(index) else {
        return false;
    };
    let Some((s, d)) = mark.track(tl, duration) else {
        return false;
    };
    let Some(i) = mark.gap(s, d) else {
        return false;
    };
    let voice = mark.voice_id;
    let slices = if let Some(id) = voice {
        &mut tl
            .voiceovers
            .iter_mut()
            .find(|vo| vo.id == id)
            .unwrap()
            .slices
    } else {
        &mut tl.slices
    };
    if i == 0 {
        slices[0].start = 0.;
        slices[0].speech_join = None;
    } else if i == slices.len() {
        slices[i - 1].end = mark.end;
    } else if !restore_join(slices, i) {
        return false;
    }
    if voice.is_some() && slices.len() == 1 && same(slices[0].start, 0.) && same(slices[0].end, d) {
        slices.clear();
    }
    tl.speech.remove(index);
    true
}

pub fn restore_all(tl: &mut Timeline, duration: f64) -> anyhow::Result<()> {
    let mut draft = tl.clone();
    while let Some(i) = draft.speech.len().checked_sub(1) {
        anyhow::ensure!(
            restore(&mut draft, duration, i),
            "An edit moved a speech cut. The timeline was left unchanged."
        );
    }
    *tl = draft;
    Ok(())
}
