//! Port of `src/engine/audio.ts`: procedural war-room drone + tactical SFX,
//! generated as PCM in memory (no asset files, no new dependencies).
//!
//! Web Audio's node graph is rendered offline into mono 48 kHz buffers:
//! bus gains (`muted`, master, music, sfx) are applied on `AudioSink` handles,
//! `masterTone` (lowpass 6400 Hz Q 0.5) and the click lowpass are baked into
//! the buffers. Playback uses a custom `SynthClip: Decodable` asset because
//! `AudioSource` would require the `wav` feature (and panics without it).

use std::f64::consts::{PI, TAU};
use std::num::{NonZeroU16, NonZeroU32};
use std::sync::Arc;
use std::time::Duration;

use bevy::audio::{
    AddAudioSource, AudioPlayer, AudioSink, AudioSinkPlayback, ChannelCount, Decodable,
    PlaybackSettings, SampleRate, Source, Volume,
};
use bevy::prelude::*;

use crate::events::EventState;
use crate::game::PlayPhase;
use crate::settings::{AudioSettings, GameSettings};

pub const SAMPLE_RATE: u32 = 48_000;
pub const DRONE_LOOP_HZ: f64 = 0.065;
const MASTER_LOWPASS_HZ: f64 = 6400.0;
const MASTER_LOWPASS_Q: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SfxKind {
    UiClick,
    NationSelect,
    Pause,
    Resume,
    Alert,
}

impl SfxKind {
    #[cfg(test)]
    pub const ALL: [Self; 5] = [
        Self::UiClick,
        Self::NationSelect,
        Self::Pause,
        Self::Resume,
        Self::Alert,
    ];

    pub fn seconds(self) -> f32 {
        match self {
            Self::UiClick => 0.048,
            Self::NationSelect => 0.142,
            Self::Pause | Self::Resume => 0.105,
            Self::Alert => 0.37,
        }
    }
}

/// Queued sound effects requested by UI/game systems.
#[derive(Resource, Default)]
pub struct SfxRequests(pub Vec<SfxRequest>);

#[derive(Clone, Copy, Debug)]
pub enum SfxRequest {
    Play(SfxKind),
    Delayed { kind: SfxKind, delay: f32 },
}

impl SfxRequests {
    pub fn play(&mut self, kind: SfxKind) {
        self.0.push(SfxRequest::Play(kind));
    }

    pub fn play_delayed(&mut self, kind: SfxKind, delay: f32) {
        self.0.push(SfxRequest::Delayed { kind, delay });
    }
}

#[derive(Resource, Default)]
struct PendingSfx(Vec<PendingPlay>);

struct PendingPlay {
    kind: SfxKind,
    remaining: f32,
}

/// Test sound web parity: `playNationSelect()` + `playAlert()` after 150 ms.
pub fn queue_test_sound(requests: &mut SfxRequests) {
    requests.play(SfxKind::NationSelect);
    requests.play_delayed(SfxKind::Alert, 0.15);
}

fn clamp01(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// `masterBus` gain: muted ? 0 : clamp01(masterVolume).
pub fn master_gain(audio: &AudioSettings) -> f32 {
    if audio.muted {
        0.0
    } else {
        clamp01(audio.master_volume)
    }
}

/// Drone sink volume = masterBus * musicBus.
pub fn drone_bus_volume(audio: &AudioSettings) -> f32 {
    master_gain(audio) * clamp01(audio.music_volume)
}

/// SFX sink volume = masterBus * sfxBus.
pub fn sfx_bus_volume(audio: &AudioSettings) -> f32 {
    master_gain(audio) * clamp01(audio.sfx_volume)
}

/// Web `getSfxReady` gate: nothing is spawned when muted or a bus is ~0.
pub fn sfx_allowed(audio: &AudioSettings) -> bool {
    !audio.muted && audio.master_volume > 0.001 && audio.sfx_volume > 0.001
}

/// Settings "Test Suono" guard (<= 0.01, same as `SettingsModal.tsx`).
pub fn test_sound_allowed(audio: &AudioSettings) -> bool {
    !audio.muted && audio.master_volume > 0.01 && audio.sfx_volume > 0.01
}

#[derive(Asset, TypePath, Clone)]
pub struct SynthClip {
    pub samples: Arc<[f32]>,
    pub sample_rate: NonZeroU32,
    pub channels: NonZeroU16,
}

impl SynthClip {
    pub fn from_mono(samples: Vec<f32>) -> Self {
        Self {
            samples: samples.into(),
            sample_rate: NonZeroU32::new(SAMPLE_RATE).expect("non-zero sample rate"),
            channels: NonZeroU16::new(1).expect("non-zero channel count"),
        }
    }
}

impl Decodable for SynthClip {
    type Decoder = SynthSource;

    fn decoder(&self) -> Self::Decoder {
        SynthSource {
            samples: Arc::clone(&self.samples),
            sample_rate: self.sample_rate,
            channels: self.channels,
            index: 0,
        }
    }
}

pub struct SynthSource {
    samples: Arc<[f32]>,
    sample_rate: NonZeroU32,
    channels: NonZeroU16,
    index: usize,
}

impl Iterator for SynthSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let sample = *self.samples.get(self.index)?;
        self.index += 1;
        Some(sample)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.samples.len().saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl Source for SynthSource {
    fn current_span_len(&self) -> Option<usize> {
        Some(self.samples.len().saturating_sub(self.index))
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        let frames = self.samples.len() as f64;
        Some(Duration::from_secs_f64(
            frames / (self.sample_rate.get() as f64),
        ))
    }
}

#[derive(Resource)]
pub struct AudioAssets {
    pub ui_click: Handle<SynthClip>,
    pub nation_select: Handle<SynthClip>,
    pub pause: Handle<SynthClip>,
    pub resume: Handle<SynthClip>,
    pub alert: Handle<SynthClip>,
}

impl AudioAssets {
    fn clip_for(&self, kind: SfxKind) -> &Handle<SynthClip> {
        match kind {
            SfxKind::UiClick => &self.ui_click,
            SfxKind::NationSelect => &self.nation_select,
            SfxKind::Pause => &self.pause,
            SfxKind::Resume => &self.resume,
            SfxKind::Alert => &self.alert,
        }
    }
}

#[derive(Component)]
struct DroneAudio;

#[derive(Component)]
struct SfxLifetime {
    remaining: f32,
}

pub struct WarRoomAudioPlugin;

impl Plugin for WarRoomAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<SynthClip>()
            .init_resource::<SfxRequests>()
            .init_resource::<PendingSfx>()
            .add_systems(Startup, setup_audio_assets)
            .add_systems(
                Update,
                (
                    apply_audio_volumes,
                    tick_pending_sfx,
                    detect_crisis_alert,
                    cleanup_sfx_lifetime,
                )
                    .chain(),
            )
            .add_systems(PostUpdate, drain_sfx_requests);
    }
}

fn setup_audio_assets(
    mut commands: Commands,
    mut clips: ResMut<Assets<SynthClip>>,
    settings: Option<Res<GameSettings>>,
) {
    let drone = clips.add(SynthClip::from_mono(synth_drone(SAMPLE_RATE)));
    let ui_click = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::UiClick)));
    let nation_select = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::NationSelect)));
    let pause = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::Pause)));
    let resume = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::Resume)));
    let alert = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::Alert)));
    let audio = settings
        .as_deref()
        .map(|settings| settings.audio.clone())
        .unwrap_or_default();
    commands.spawn((
        Name::new("WarRoomDrone"),
        DroneAudio,
        AudioPlayer::<SynthClip>(drone.clone()),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(drone_bus_volume(&audio))),
    ));
    commands.insert_resource(AudioAssets {
        ui_click,
        nation_select,
        pause,
        resume,
        alert,
    });
}

fn apply_audio_volumes(
    settings: Option<Res<GameSettings>>,
    mut sinks: Query<(&mut AudioSink, Option<&DroneAudio>)>,
) {
    let audio = settings
        .map(|settings| settings.audio.clone())
        .unwrap_or_default();
    let drone_target = drone_bus_volume(&audio);
    let sfx_target = sfx_bus_volume(&audio);
    for (mut sink, drone) in &mut sinks {
        let desired = if drone.is_some() {
            drone_target
        } else {
            sfx_target
        };
        if (sink.volume().to_linear() - desired).abs() > 1e-4 {
            sink.set_volume(Volume::Linear(desired));
        }
    }
}

fn tick_pending_sfx(
    time: Res<Time>,
    mut pending: ResMut<PendingSfx>,
    mut requests: ResMut<SfxRequests>,
) {
    if pending.0.is_empty() {
        return;
    }
    let delta = time.delta_secs();
    let mut due = Vec::new();
    pending.0.retain_mut(|play| {
        play.remaining -= delta;
        if play.remaining <= 0.0 {
            due.push(play.kind);
            false
        } else {
            true
        }
    });
    for kind in due {
        requests.play(kind);
    }
}

fn drain_sfx_requests(
    mut commands: Commands,
    mut requests: ResMut<SfxRequests>,
    mut pending: ResMut<PendingSfx>,
    assets: Option<Res<AudioAssets>>,
    settings: Option<Res<GameSettings>>,
) {
    if requests.0.is_empty() {
        return;
    }
    let audio = settings
        .map(|settings| settings.audio.clone())
        .unwrap_or_default();
    let ready = assets.is_some() && sfx_allowed(&audio);
    let bus = sfx_bus_volume(&audio);
    for request in std::mem::take(&mut requests.0) {
        match request {
            SfxRequest::Delayed { kind, delay } => {
                pending.0.push(PendingPlay {
                    kind,
                    remaining: delay.max(0.0),
                });
            }
            SfxRequest::Play(kind) => {
                let Some(assets) = assets.as_deref() else {
                    continue;
                };
                if !ready {
                    continue;
                }
                commands.spawn((
                    Name::new("Sfx"),
                    SfxLifetime {
                        remaining: kind.seconds() + 0.2,
                    },
                    AudioPlayer::<SynthClip>(assets.clip_for(kind).clone()),
                    PlaybackSettings::DESPAWN.with_volume(Volume::Linear(bus)),
                ));
            }
        }
    }
}

fn detect_crisis_alert(
    phase: Res<PlayPhase>,
    events: Res<EventState>,
    mut requests: ResMut<SfxRequests>,
    mut last: Local<Option<(String, String)>>,
) {
    if *phase != PlayPhase::Running {
        return;
    }
    let key = events
        .pending
        .as_ref()
        .map(|pending| (pending.template_id.clone(), pending.title.clone()));
    match key {
        Some(key) => {
            if last.as_ref() != Some(&key) {
                requests.play(SfxKind::Alert);
            }
            *last = Some(key);
        }
        None => *last = None,
    }
}

fn cleanup_sfx_lifetime(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut SfxLifetime)>,
) {
    let delta = time.delta_secs();
    for (entity, mut lifetime) in &mut query {
        lifetime.remaining -= delta;
        if lifetime.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

// ---------------------------------------------------------------------------
// DSP
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn lowpass(sample_rate: f64, freq: f64, q: f64) -> Self {
        let (sin, cos) = (TAU * freq / sample_rate).sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self {
            b0: (1.0 - cos) * 0.5 / a0,
            b1: (1.0 - cos) / a0,
            b2: (1.0 - cos) * 0.5 / a0,
            a1: -2.0 * cos / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn lowshelf(sample_rate: f64, freq: f64, gain_db: f64) -> Self {
        let a = 10f64.powf(gain_db / 40.0);
        let (sin, cos) = (TAU * freq / sample_rate).sin_cos();
        let alpha = sin * 0.5 * 2f64.sqrt();
        let beta = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) + (a - 1.0) * cos + beta;
        Self {
            b0: a * ((a + 1.0) - (a - 1.0) * cos + beta) / a0,
            b1: 2.0 * a * ((a - 1.0) - (a + 1.0) * cos) / a0,
            b2: a * ((a + 1.0) - (a - 1.0) * cos - beta) / a0,
            a1: -2.0 * ((a - 1.0) + (a + 1.0) * cos) / a0,
            a2: ((a + 1.0) + (a - 1.0) * cos - beta) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn set_lowpass(&mut self, sample_rate: f64, freq: f64, q: f64) {
        let (sin, cos) = (TAU * freq / sample_rate).sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = (1.0 - cos) * 0.5 / a0;
        self.b1 = (1.0 - cos) / a0;
        self.b2 = self.b0;
        self.a1 = -2.0 * cos / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Triangle,
}

fn triangle(phase: f64, harmonics: usize) -> f64 {
    let mut sum = 0.0;
    for i in 0..harmonics {
        let m = (2 * i + 1) as f64;
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        sum += sign * (m * phase).sin() / (m * m);
    }
    sum * 8.0 / (PI * PI)
}

fn wave_sample(wave: Wave, phase: f64, harmonics: usize) -> f64 {
    match wave {
        Wave::Sine => phase.sin(),
        Wave::Triangle => triangle(phase, harmonics),
    }
}

/// Drone voices: (Hz, wave, gain, detune cents) — D minor 9 open voicing.
const DRONE_VOICES: [(f64, Wave, f64, f64); 5] = [
    (73.42, Wave::Sine, 0.42, -2.0),
    (110.0, Wave::Triangle, 0.24, 3.0),
    (146.83, Wave::Sine, 0.22, -4.0),
    (174.61, Wave::Triangle, 0.13, 5.0),
    (164.81, Wave::Sine, 0.10, -5.0),
];

/// Procedural D minor 9 drone: one exact LFO cycle per loop, loop-seamless
/// via integer-cycle voice phases and one filter warm-up pass.
pub fn synth_drone(sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate as f64;
    let n = (sr / DRONE_LOOP_HZ).round() as usize;
    let mut dry = vec![0.0f64; n];
    for (freq, wave, gain, detune) in DRONE_VOICES {
        let eff = freq * 2f64.powf(detune / 1200.0);
        let cycles = (eff * n as f64 / sr).round();
        let step = TAU * cycles / n as f64;
        for (i, sample) in dry.iter_mut().enumerate() {
            let phase = step * i as f64;
            *sample += wave_sample(wave, phase, 8) * gain;
        }
    }
    // Chained filters: modulated lowpass -> lowshelf -> gain -> masterTone.
    // Both passes share state; the first is warm-up and is discarded so the
    // rendered loop starts at the filter's periodic steady state.
    let mut drone_filter = Biquad::lowpass(sr, 340.0, 0.7);
    let mut shelf = Biquad::lowshelf(sr, 130.0, 2.5);
    let mut master = Biquad::lowpass(sr, MASTER_LOWPASS_HZ, MASTER_LOWPASS_Q);
    let mut out = vec![0.0f32; n];
    for pass in 0..2 {
        for i in 0..n {
            let lfo = (TAU * i as f64 / n as f64).sin();
            drone_filter.set_lowpass(sr, 340.0 + 95.0 * lfo, 0.7);
            let mut value = drone_filter.process(dry[i]);
            value = shelf.process(value) * 0.14;
            value = master.process(value);
            if pass == 1 {
                out[i] = value as f32;
            }
        }
    }
    out
}

/// Exponential ramp phase: frequency `f0 -> f1` over `dur`, then constant
/// `f1`; phase starts at 0 for local time `t = 0`.
fn ramp_phase(t: f64, f0: f64, f1: f64, dur: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    let ratio = f1 / f0;
    let u = t.min(dur);
    let mut phase = if (ratio - 1.0).abs() < 1e-12 {
        TAU * f0 * u
    } else {
        TAU * f0 * dur / ratio.ln() * (ratio.powf(u / dur) - 1.0)
    };
    if t > dur {
        phase += TAU * f1 * (t - dur);
    }
    phase
}

/// Web Audio gain envelope: `0.0001` at start, linear ramp to `peak` at
/// `attack_end`, exponential ramp back to `0.0001` at `end`, then constant.
fn envelope(t: f64, start: f64, attack_end: f64, peak: f64, end: f64) -> f64 {
    const FLOOR: f64 = 0.0001;
    if t < start {
        return 0.0;
    }
    if t < attack_end {
        let u = (t - start) / (attack_end - start).max(1e-9);
        FLOOR + (peak - FLOOR) * u.clamp(0.0, 1.0)
    } else if t < end {
        let u = (t - attack_end) / (end - attack_end).max(1e-9);
        peak * (FLOOR / peak).powf(u.clamp(0.0, 1.0))
    } else {
        FLOOR
    }
}

fn apply_fade_out(samples: &mut [f32], sample_rate: u32) {
    let fade = ((0.001 * sample_rate as f64).round() as usize).min(samples.len());
    if fade == 0 {
        return;
    }
    let len = samples.len();
    for k in 0..fade {
        let factor = 1.0 - (k as f32 + 1.0) / fade as f32;
        samples[len - fade + k] *= factor;
    }
}

fn render_master(samples: &mut [f32], sample_rate: u32) {
    let mut master = Biquad::lowpass(sample_rate as f64, MASTER_LOWPASS_HZ, MASTER_LOWPASS_Q);
    for sample in samples.iter_mut() {
        *sample = master.process(*sample as f64) as f32;
    }
    apply_fade_out(samples, sample_rate);
}

/// Synthesize one SFX clip at `SAMPLE_RATE` (48 kHz mono f32).
pub fn synth_sfx(kind: SfxKind) -> Vec<f32> {
    synth_sfx_at(kind, SAMPLE_RATE)
}

pub fn synth_sfx_at(kind: SfxKind, sample_rate: u32) -> Vec<f32> {
    let sr = sample_rate as f64;
    let seconds = match kind {
        SfxKind::UiClick => 0.048,
        SfxKind::NationSelect => 0.142,
        SfxKind::Pause | SfxKind::Resume => 0.105,
        SfxKind::Alert => 0.37,
    };
    let n = (seconds * sr).round() as usize;
    let mut out = vec![0.0f32; n];
    match kind {
        SfxKind::UiClick => {
            let mut lowpass = Biquad::lowpass(sr, 1800.0, 1.0);
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let phase = ramp_phase(t, 540.0, 340.0, 0.038);
                let wave = triangle(phase, 8);
                let env = envelope(t, 0.0, 0.004, 0.14, 0.042);
                *sample = lowpass.process(wave * env) as f32;
            }
        }
        SfxKind::NationSelect => {
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (idx, freq) in [329.63f64, 493.88].into_iter().enumerate() {
                    let start = idx as f64 * 0.022;
                    let stop = start + 0.12;
                    if t < start || t > stop {
                        continue;
                    }
                    let local = t - start;
                    let phase = ramp_phase(local, freq, freq * 1.01, 0.09);
                    let wave = if idx == 0 {
                        triangle(phase, 8)
                    } else {
                        phase.sin()
                    };
                    let peak = if idx == 0 { 0.13 } else { 0.09 };
                    let env = envelope(t, start, start + 0.008, peak, start + 0.11);
                    value += wave * env;
                }
                *sample = value as f32;
            }
        }
        SfxKind::Pause | SfxKind::Resume => {
            let (f0, f1, ramp) = if kind == SfxKind::Pause {
                (440.0, 293.66, 0.085)
            } else {
                (329.63, 440.0, 0.08)
            };
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let phase = ramp_phase(t, f0, f1, ramp);
                let env = envelope(t, 0.0, 0.007, 0.14, 0.095);
                *sample = (phase.sin() * env) as f32;
            }
        }
        SfxKind::Alert => {
            let notes = [
                (587.33f64, 0.0f64, 0.14f64, 0.14f64),
                (440.0, 0.11, 0.24, 0.13),
            ];
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (freq, offset, dur, amp) in notes {
                    let stop = offset + dur + 0.02;
                    if t < offset || t > stop {
                        continue;
                    }
                    let local = t - offset;
                    let phase = TAU * freq * local;
                    let wave = triangle(phase, 8) + 0.25 * (1.5 * phase).sin();
                    let env = envelope(t, offset, offset + 0.01, amp, offset + dur);
                    value += wave * env;
                }
                *sample = value as f32;
            }
        }
    }
    render_master(&mut out, sample_rate);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0f32, |acc, s| acc.max(s.abs()))
    }

    fn rms(samples: &[f32]) -> f32 {
        let sum: f64 = samples.iter().map(|s| (*s as f64) * (*s as f64)).sum();
        (sum / samples.len().max(1) as f64).sqrt() as f32
    }

    fn zero_crossings(samples: &[f32]) -> usize {
        samples
            .windows(2)
            .filter(|w| (w[0] >= 0.0) != (w[1] >= 0.0))
            .count()
    }

    fn goertzel(samples: &[f32], freq: f64) -> f64 {
        let n = samples.len() as f64;
        let coeff = 2.0 * (TAU * freq / SAMPLE_RATE as f64).cos();
        let (mut s1, mut s2) = (0.0f64, 0.0f64);
        for sample in samples {
            let s0 = *sample as f64 + coeff * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        (s1 * s1 + s2 * s2 - coeff * s1 * s2).sqrt() / n
    }

    #[test]
    fn clip_lengths_match_web_durations() {
        assert_eq!(synth_sfx(SfxKind::UiClick).len(), 2304);
        assert_eq!(synth_sfx(SfxKind::NationSelect).len(), 6816);
        assert_eq!(synth_sfx(SfxKind::Pause).len(), 5040);
        assert_eq!(synth_sfx(SfxKind::Resume).len(), 5040);
        assert_eq!(synth_sfx(SfxKind::Alert).len(), 17760);
        let drone = synth_drone(SAMPLE_RATE);
        assert_eq!(drone.len(), 738_462);
        let seconds = drone.len() as f64 / SAMPLE_RATE as f64;
        assert!((seconds - 1.0 / DRONE_LOOP_HZ).abs() < 1e-3);
    }

    #[test]
    fn every_clip_is_finite_bounded_and_non_silent() {
        for kind in SfxKind::ALL {
            let clip = synth_sfx(kind);
            assert!(clip.iter().all(|s| s.is_finite()), "{kind:?} non-finite");
            assert!(peak(&clip) < 1.0, "{kind:?} clipping: {}", peak(&clip));
            assert!(peak(&clip) > 0.02, "{kind:?} too quiet: {}", peak(&clip));
            assert!(rms(&clip) > 0.001, "{kind:?} silent");
            let tail = &clip[clip.len() - 4..];
            assert!(
                tail.iter().all(|s| s.abs() < 1e-3),
                "{kind:?} tail: {tail:?}"
            );
        }
    }

    #[test]
    fn drone_is_bounded_in_low_band_seamless_and_deterministic() {
        let first = synth_drone(SAMPLE_RATE);
        let second = synth_drone(SAMPLE_RATE);
        assert_eq!(first, second, "drone synthesis must be deterministic");
        assert!(first.iter().all(|s| s.is_finite()));
        let drone_peak = peak(&first);
        assert!((0.05..0.5).contains(&drone_peak), "drone peak {drone_peak}");
        assert!(rms(&first) > 0.02);
        // 0.14 * music 0.45 * master 0.7 ≈ 0.044 sink volume keeps it quiet.
        let seam = (first[0] - first[first.len() - 1]).abs();
        assert!(seam < 0.02, "loop seam discontinuity {seam}");
        // Low-passed D-minor drone: very few zero crossings (fundamental 73 Hz).
        let crossings = zero_crossings(&first);
        assert!(
            crossings < SAMPLE_RATE as usize / 8,
            "drone too bright: {crossings} crossings"
        );
    }

    #[test]
    fn click_starts_near_540hz_and_sweeps_down_to_340hz() {
        let click = synth_sfx(SfxKind::UiClick);
        let start = &click[48..480]; // 1ms..10ms
        let start_hz =
            zero_crossings(start) as f64 * SAMPLE_RATE as f64 / (2.0 * start.len() as f64);
        assert!(
            (470.0..560.0).contains(&start_hz),
            "click start {start_hz} Hz"
        );
        let end = &click[1440..2016]; // 30ms..42ms
        let end_hz = zero_crossings(end) as f64 * SAMPLE_RATE as f64 / (2.0 * end.len() as f64);
        assert!((300.0..380.0).contains(&end_hz), "click end {end_hz} Hz");
    }

    #[test]
    fn nation_select_contains_e4_and_b4_tones() {
        let clip = synth_sfx(SfxKind::NationSelect);
        let window = &clip[480..4800];
        let e4 = goertzel(window, 329.63);
        let b4 = goertzel(window, 493.88);
        assert!(e4 > goertzel(window, 880.0));
        assert!(b4 > goertzel(window, 200.0));
        assert!(e4 > 0.005 && b4 > 0.005, "e4 {e4} b4 {b4}");
    }

    #[test]
    fn pause_sweeps_down_and_resume_sweeps_up() {
        let pause = synth_sfx(SfxKind::Pause);
        let resume = synth_sfx(SfxKind::Resume);
        let early = &pause[96..960];
        let late = &pause[2400..4080];
        let pause_early =
            zero_crossings(early) as f64 * SAMPLE_RATE as f64 / (2.0 * early.len() as f64);
        let pause_late =
            zero_crossings(late) as f64 * SAMPLE_RATE as f64 / (2.0 * late.len() as f64);
        assert!(
            pause_early > pause_late,
            "pause {pause_early} -> {pause_late}"
        );
        assert!((360.0..440.0).contains(&pause_early));
        assert!((280.0..320.0).contains(&pause_late));

        let resume_early =
            zero_crossings(&resume[96..960]) as f64 * SAMPLE_RATE as f64 / (2.0 * 864.0);
        let resume_late =
            zero_crossings(&resume[2400..4080]) as f64 * SAMPLE_RATE as f64 / (2.0 * 1680.0);
        assert!(
            resume_late > resume_early,
            "resume {resume_early} -> {resume_late}"
        );
        assert!((290.0..340.0).contains(&resume_early));
        assert!((380.0..445.0).contains(&resume_late));
    }

    #[test]
    fn alert_has_d5_a4_and_overtone_partials() {
        let clip = synth_sfx(SfxKind::Alert);
        let first = &clip[480..6000];
        let second = &clip[6720..16800];
        let d5 = goertzel(first, 587.33);
        let d5_over = goertzel(first, 881.0);
        let a4 = goertzel(second, 440.0);
        let a4_over = goertzel(second, 660.0);
        assert!(d5 > goertzel(first, 300.0));
        assert!(d5_over > 0.001, "overtone 881: {d5_over}");
        assert!(a4 > goertzel(second, 150.0));
        assert!(a4_over > 0.001, "overtone 660: {a4_over}");
    }

    #[test]
    fn synth_source_reports_decoder_metadata() {
        let samples = synth_sfx(SfxKind::UiClick);
        let clip = SynthClip::from_mono(samples.clone());
        let mut source = clip.decoder();
        assert_eq!(source.channels().get(), 1);
        assert_eq!(source.sample_rate().get(), SAMPLE_RATE);
        assert_eq!(
            source.total_duration(),
            Some(Duration::from_secs_f64(2304.0 / SAMPLE_RATE as f64))
        );
        assert_eq!(source.current_span_len(), Some(2304));
        let decoded: Vec<f32> = source.by_ref().collect();
        assert_eq!(decoded, samples);
        assert_eq!(source.current_span_len(), Some(0));
        assert!(source.next().is_none());
    }

    #[test]
    fn bus_volumes_and_gates_follow_audio_ts() {
        let mut audio = AudioSettings::default();
        assert!((drone_bus_volume(&audio) - 0.7 * 0.45).abs() < 1e-6);
        assert!((sfx_bus_volume(&audio) - 0.7 * 0.75).abs() < 1e-6);
        assert!(sfx_allowed(&audio));
        assert!(test_sound_allowed(&audio));

        audio.muted = true;
        assert_eq!(drone_bus_volume(&audio), 0.0);
        assert_eq!(sfx_bus_volume(&audio), 0.0);
        assert!(!sfx_allowed(&audio));
        assert!(!test_sound_allowed(&audio));

        audio.muted = false;
        audio.master_volume = 0.005;
        // SFX gate is > 0.001, test sound guard is > 0.01.
        assert!(sfx_allowed(&audio));
        assert!(!test_sound_allowed(&audio));
        audio.master_volume = 0.0005;
        assert!(!sfx_allowed(&audio));
        assert!(!test_sound_allowed(&audio));
        audio.master_volume = 0.5;
        audio.sfx_volume = 0.005;
        // SFX gate is 0.001 (audio.ts), test sound guard is 0.01 (SettingsModal).
        assert!(sfx_allowed(&audio));
        assert!(!test_sound_allowed(&audio));
        audio.sfx_volume = 0.0005;
        assert!(!sfx_allowed(&audio));
        assert!(!test_sound_allowed(&audio));
    }

    #[test]
    fn test_sound_queues_nation_select_then_delayed_alert() {
        let mut requests = SfxRequests::default();
        queue_test_sound(&mut requests);
        assert_eq!(requests.0.len(), 2);
        assert!(matches!(
            requests.0[0],
            SfxRequest::Play(SfxKind::NationSelect)
        ));
        assert!(matches!(
            requests.0[1],
            SfxRequest::Delayed {
                kind: SfxKind::Alert,
                ..
            }
        ));
    }
}
