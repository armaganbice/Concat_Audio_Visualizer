// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Armagan Bice

//! Follow the Sound: an effect that moves with the sound, told how loud it
//! is. A shader hears nothing, so the window listens for it: every clip
//! heard under the layer - through its trims, its speed and its volume -
//! is read from the waveform peaks the lanes draw (`concat_media::peaks`),
//! and how loud the lot is, frame by frame, is written into the knob the
//! package's `[sound]` table names, as keys, in one edit.

use concat_doc::model::Ease;
use concat_export::ClipKind as PieceKind;
use concat_media::audio::AudioClip;
use concat_media::peaks::Peaks;

use super::*;

/// How many times a second the loudness is read.
const RATE: f64 = 30.0;

/// The quietest the meter shows, in dB under full scale: anything softer
/// is silence to it.
const FLOOR_DB: f64 = 42.0;

/// How far the meter falls in a frame, of its whole height: from the top to
/// silence in about half a second, so a hit is seen and then lets go.
const RELEASE: f64 = 0.06;

/// The `[sound]` knob of the package `clip` runs first, when it is an
/// effect layer whose package moves with the sound.
pub(super) fn sound_knob(clip: &Item) -> Option<String> {
    if !matches!(clip.content, Content::Layer) {
        return None;
    }
    let link = *doc_view::chain(&clip.effects).first()?;
    let package = Catalogue::builtin()
        .packages()
        .find(|package| package.answers_to(&link.package))?;
    Some(package.manifest.sound.as_ref()?.level.clone())
}

/// How loud the sound under `[start, end)` seconds of the timeline is,
/// `RATE` times a second, as linear peak amplitude: every piece heard there
/// read from its file's peaks, at its own volume and fades, summed.
fn loudness(pieces: &[AudioClip], start: f64, end: f64, project: Option<&str>) -> Vec<f64> {
    let mut read: Vec<(&AudioClip, Peaks)> = Vec::new();
    let mut files: Vec<((String, Option<usize>), Option<Peaks>)> = Vec::new();
    for piece in pieces {
        let path = piece.path.to_string_lossy().into_owned();
        let key = (path.clone(), piece.stream);
        let peaks = match files.iter().find(|(held, _)| *held == key) {
            Some((_, peaks)) => peaks.clone(),
            None => {
                // A file with no sound, or one that cannot be read, is
                // silence rather than a failure of the whole run.
                let peaks = concat_host::media::peaks(
                    &path,
                    piece.stream.and_then(|index| u32::try_from(index).ok()),
                    project,
                )
                .ok();
                files.push((key, peaks.clone()));
                peaks
            }
        };
        if let Some(peaks) = peaks {
            read.push((piece, peaks));
        }
    }
    let frames = (((end - start) * RATE).ceil() as usize).max(1);
    (0..frames)
        .map(|frame| {
            let t = start + frame as f64 / RATE;
            read.iter()
                .filter_map(|(piece, peaks)| heard_at(piece, peaks, t))
                .sum::<f64>()
        })
        .collect()
}

/// What `piece` plays at timeline second `t`: the loudest sample its file
/// has over the frame's worth of source there, at its volume and through
/// its fades. None where it is not playing.
fn heard_at(piece: &AudioClip, peaks: &Peaks, t: f64) -> Option<f64> {
    let into = t - piece.start;
    if into < 0.0 || into >= piece.duration || peaks.buckets_per_second <= 0.0 {
        return None;
    }
    let speed = piece.speed.abs().max(1e-3);
    let source = piece.source_start + into * speed;
    let half = 0.5 / RATE * speed;
    let rate = f64::from(peaks.buckets_per_second);
    let count = peaks.min.len().min(peaks.max.len());
    let from = (((source - half) * rate).floor().max(0.0) as usize).min(count);
    let to = (((source + half) * rate).ceil().max(0.0) as usize).min(count);
    let peak = (from..to)
        .map(|bucket| f64::from(peaks.max[bucket].max(-peaks.min[bucket])))
        .fold(0.0, f64::max);
    let mut gain = piece.volume.max(0.0);
    if piece.fade_in > 0.0 {
        gain *= (into / piece.fade_in).min(1.0);
    }
    if piece.fade_out > 0.0 {
        gain *= ((piece.duration - into) / piece.fade_out).min(1.0);
    }
    Some(peak * gain)
}

/// Loudness as the meter shows it, 0 to 100 a frame: in decibels above
/// `FLOOR_DB` under full scale, scaled so the loudest the run hears - its
/// 98th percentile, so one click does not flatten the rest - reaches the
/// top, and falling back by `RELEASE` a frame at most, as a meter's needle
/// does. Empty when the run hears nothing.
pub(super) fn meter(amplitudes: &[f64]) -> Vec<f64> {
    let levels: Vec<f64> = amplitudes
        .iter()
        .map(|&amplitude| {
            let db = 20.0 * amplitude.max(1e-6).log10();
            ((db + FLOOR_DB) / FLOOR_DB).clamp(0.0, 1.0)
        })
        .collect();
    let mut heard: Vec<f64> = levels
        .iter()
        .copied()
        .filter(|&level| level > 0.0)
        .collect();
    if heard.is_empty() {
        return Vec::new();
    }
    heard.sort_by(f64::total_cmp);
    let top = heard[((heard.len() - 1) as f64 * 0.98).round() as usize].max(0.05);
    let mut needle = 0.0_f64;
    levels
        .iter()
        .map(|&level| {
            needle = (level / top).min(1.0).max(needle - RELEASE);
            (needle * 1000.0).round() / 10.0
        })
        .collect()
}

/// The frames of `meter` worth a key: the first and the last, every turn -
/// a peak or a trough - and every frame where the line bends. A needle
/// falling at its steady rate is a straight line between two keys, which a
/// linear ease draws as well as thirty keys a second would.
pub(super) fn thinned(meter: &[f64]) -> Vec<(usize, f64)> {
    let last = meter.len().saturating_sub(1);
    meter
        .iter()
        .enumerate()
        .filter(|&(frame, &value)| {
            if frame == 0 || frame == last {
                return true;
            }
            let (before, after) = (meter[frame - 1], meter[frame + 1]);
            let turns = (value - before) * (after - value) <= 0.0 && before != after;
            let bends = ((before + after) * 0.5 - value).abs() > 0.75;
            turns || bends
        })
        .map(|(frame, &value)| (frame, value))
        .collect()
}

impl Studio {
    /// Whether `clip` is a layer Follow the Sound can be run on.
    pub(super) fn follows_sound(&self, clip: &Item) -> bool {
        sound_knob(clip).is_some()
    }

    /// Follow the Sound on layer `id`: every clip heard under it read in
    /// the background, and the loudness laid on its knob as one edit.
    pub fn follow_sound(&mut self, id: &str) {
        let Some(clip) = self.clip(id).cloned() else {
            return;
        };
        let Some(knob) = sound_knob(&clip) else {
            return;
        };
        if self.lane_locked(clip.lane) {
            return;
        }
        let (start, end) = (doc_view::start_s(&clip), doc_view::end_s(&clip));
        let project_dir = self
            .session
            .as_ref()
            .map(|session| std::path::PathBuf::from(session.path()));
        let Some(sequence) = doc_view::showing(self.doc()) else {
            return;
        };
        // The clips the mix plays, as the export reads them: a lane's
        // mute, a clip's speed, volume and fades all heard as they are.
        let pieces: Vec<AudioClip> =
            concat_export::flatten::clips_of(self.doc(), sequence, None, project_dir.as_deref())
                .iter()
                .filter(|piece| matches!(piece.kind, PieceKind::Video | PieceKind::Audio))
                .filter(|piece| !piece.muted && piece.volume > 0.0)
                .filter(|piece| piece.start < end && piece.start + piece.duration > start)
                .flat_map(concat_export::audio_pieces)
                .collect();
        if pieces.is_empty() {
            self.notify(&t("studio.followSoundNone"), true);
            return;
        }
        self.notify(&t("studio.followSoundListening"), false);
        let project = project_dir.map(|dir| dir.to_string_lossy().into_owned());
        let id = id.to_owned();
        crate::host::spawn_long_in_project(
            move || meter(&loudness(&pieces, start, end, project.as_deref())),
            move |studio, _, _, meter| studio.lay_sound(&id, &knob, start, &meter),
        );
    }

    /// The meter heard for layer `id` laid on its knob: the keys it had
    /// there replaced, at the layer's place on the timeline when it was
    /// asked, as one edit.
    fn lay_sound(&mut self, id: &str, knob: &str, start: f64, meter: &[f64]) {
        let (Some(clip), Some(item)) = (self.clip(id).cloned(), doc_view::parse::<ItemId>(id))
        else {
            return;
        };
        if meter.is_empty() {
            self.notify(&t("studio.followSoundNone"), true);
            return;
        }
        let mut effects = doc_view::chain_owned(&clip.effects);
        let Some(link) = effects.first_mut() else {
            return;
        };
        if sound_knob(&clip).as_deref() != Some(knob) {
            return;
        }
        doc_view::clear_param(link, knob);
        for (frame, value) in thinned(meter) {
            let at = doc_view::content_at(&clip, doc_view::tick(start + frame as f64 / RATE));
            doc_view::set_param_key(link, knob, at, value, Ease::LINEAR);
        }
        self.flush_commit();
        self.apply(Command::UpdateClip {
            item,
            patch: ItemPatch {
                effects: Some(effects),
                ..ItemPatch::default()
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_meter_reaches_the_top_on_the_loudest_and_falls_back_slowly() {
        let mut amplitudes = vec![0.0; 40];
        amplitudes[5] = 0.5;
        amplitudes[6] = 0.5;
        amplitudes[20] = 0.05;
        let meter = meter(&amplitudes);
        assert_eq!(meter.len(), 40);
        assert_eq!(meter[0], 0.0, "silence before anything is heard");
        assert_eq!(meter[5], 100.0, "the loudest reaches the top");
        assert!(
            meter[7] > 90.0 && meter[7] < 100.0,
            "then falls back: {}",
            meter[7]
        );
        assert!(
            meter[20] > 0.0 && meter[20] < 100.0,
            "a quieter hit stands lower"
        );
    }

    #[test]
    fn silence_is_no_meter() {
        assert!(meter(&[0.0; 10]).is_empty());
    }

    #[test]
    fn a_steady_fall_is_two_keys_and_every_turn_is_kept() {
        let meter = [0.0, 100.0, 94.0, 88.0, 82.0, 76.0, 90.0, 84.0];
        let keys: Vec<usize> = thinned(&meter)
            .into_iter()
            .map(|(frame, _)| frame)
            .collect();
        assert_eq!(keys, vec![0, 1, 5, 6, 7]);
    }

    #[test]
    fn a_piece_is_heard_through_its_trim_speed_volume_and_fades() {
        let peaks = Peaks {
            min: vec![-0.2; 1000],
            max: (0..1000)
                .map(|bucket| if bucket >= 500 { 0.8 } else { 0.1 })
                .collect(),
            buckets_per_second: 100.0,
        };
        let piece = AudioClip {
            path: "a.wav".into(),
            stream: None,
            start: 2.0,
            duration: 4.0,
            source_start: 3.0,
            speed: 1.0,
            tempo: Vec::new(),
            preserve_pitch: true,
            volume: 0.5,
            volume_curve: Default::default(),
            fade_in: 0.0,
            fade_out: 0.0,
            filter_chain: String::new(),
        };
        assert_eq!(heard_at(&piece, &peaks, 1.0), None, "before the clip");
        // One second in plays the file's fourth second: 0.2 at half volume.
        let quiet = heard_at(&piece, &peaks, 3.0).expect("playing");
        assert!((quiet - 0.1).abs() < 1e-6, "{quiet}");
        // Three seconds in plays its sixth: 0.8 at half volume.
        let loud = heard_at(&piece, &peaks, 5.0).expect("playing");
        assert!((loud - 0.4).abs() < 1e-6, "{loud}");
        assert_eq!(heard_at(&piece, &peaks, 6.0), None, "after the clip");
    }
}
