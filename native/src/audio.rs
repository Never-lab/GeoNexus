//! Procedural war-room soundtrack + tactical SFX ported/expanded from
//! `src/engine/audio.ts`, generated as PCM in memory (no asset files, no new
//! dependencies).
//!
//! # Music
//!
//! Two mono 48 kHz stems, both exactly 96 s (32 bars at 80 BPM, 4/4) in D
//! minor, played together as looping `AudioPlayer<SynthClip>` entities:
//!
//! - **Base score** (`synth_music_base`), grand-strategy / war-room cue over
//!   the 8-bar progression `Dm – Bb – F – C – Gm – Dm – Bb – A` (A major with
//!   C# leading tone as dominant). Form:
//!   - Intro, bars 1-8 (0-24 s): warm detuned pad, deep bass, distant bells,
//!     clock tick-tock.
//!   - Development, bars 9-16 (24-48 s): felt-piano eighth-note arpeggio,
//!     soft horn swells, quiet martial war drum / snare.
//!   - Climax, bars 17-24 (48-72 s): full arpeggio with octave accents, horn
//!     melody, bells, stronger march drums and low brass bed.
//!   - Release, bars 25-32 (72-96 s): thinning arpeggio and percussion, horn
//!     resolution chord, bells and clock lead back into the intro.
//! - **Tension stem** (`synth_music_tension`), layered on top and faded in
//!   when in `PlayPhase::Running` with an active war (`ActiveWars` with a
//!   non-capitulated front) and/or a pending crisis (`EventState.pending`),
//!   faded out in peace/menu: spiccato low-string ostinato, cello drone, E5
//!   tremolo pedal (9th/tritone colour), dark brass stabs, deep war drums,
//!   marching snare and a slow breathing lowpass filter.
//! - Seamless loop: each stem is rendered for `96 s + 1 beat` and the 0.75 s
//!   tail is folded into the head with an equal-power `sin/cos` crossfade.
//! - Mix: base is peak-normalized to 0.60 and tension to 0.55; tension bus
//!   gain is capped at 0.45, so even at master=music=1 the two stems sum to
//!   at most 0.85 peak (headroom, no clipping). Sink gains follow
//!   `master * music` (`drone_bus_volume`), with base presence 0.65 in menu
//!   and 1.0 in game, smoothed per frame; SFX (`synth_sfx`) is unchanged
//!   from the web parity port.
//!
//! Web Audio's node graph is rendered offline into these buffers: bus gains
//! (`muted`, master, music, sfx) are applied on `AudioSink` handles, and the
//! `masterTone` (lowpass 6400 Hz Q 0.5) plus the click lowpass are baked into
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

use crate::economy::NationEconomy;
use crate::events::EventState;
use crate::game::{GameClock, PlayPhase};
use crate::settings::{AudioSettings, GameSettings};
use crate::war::ActiveWars;

pub const SAMPLE_RATE: u32 = 48_000;

/// Soundtrack grid: 80 BPM, 4/4, 32 bars = 96 s = four 8-bar sections.
pub const MUSIC_BPM: f64 = 80.0;
pub const MUSIC_BEATS_PER_BAR: usize = 4;
pub const MUSIC_BARS: usize = 32;
const MUSIC_PROGRESSION_BARS: usize = 8;
const SECTION_BARS: usize = 8;
const CROSSFADE_BEATS: f64 = 1.0;
pub const MUSIC_LOOP_SECONDS: f64 = 96.0;

const MUSIC_BASE_PEAK: f64 = 0.60;
const MUSIC_TENSION_PEAK: f64 = 0.55;
const MUSIC_TENSION_MAX_MIX: f32 = 0.45;
const MENU_MUSIC_PRESENCE: f32 = 0.65;
const GAME_MUSIC_PRESENCE: f32 = 1.0;
const TENSION_WAR_LEVEL: f32 = 0.72;
const TENSION_CRISIS_LEVEL: f32 = 0.90;
const MIX_BASE_TAU: f32 = 1.5;
const MIX_TENSION_ATTACK_TAU: f32 = 1.8;
const MIX_TENSION_RELEASE_TAU: f32 = 3.0;

const MASTER_LOWPASS_HZ: f64 = 6400.0;
const MASTER_LOWPASS_Q: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SfxKind {
    UiClick,
    NationSelect,
    Pause,
    Resume,
    Alert,
    LawPassed,
    LawRejected,
    TreatySigned,
    Scandal,
    CriticalAlert,
    BreakingNews,
}

impl SfxKind {
    #[cfg(test)]
    pub const ALL: [Self; 11] = [
        Self::UiClick,
        Self::NationSelect,
        Self::Pause,
        Self::Resume,
        Self::Alert,
        Self::LawPassed,
        Self::LawRejected,
        Self::TreatySigned,
        Self::Scandal,
        Self::CriticalAlert,
        Self::BreakingNews,
    ];

    pub fn seconds(self) -> f32 {
        match self {
            Self::UiClick => 0.048,
            Self::NationSelect => 0.142,
            Self::Pause | Self::Resume => 0.105,
            Self::Alert => 0.37,
            Self::LawPassed => 0.42,
            Self::LawRejected => 0.36,
            Self::TreatySigned => 0.52,
            Self::Scandal => 0.30,
            Self::CriticalAlert => 0.62,
            Self::BreakingNews => 0.85,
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

/// Music bus sink volume = masterBus * musicBus (name kept for existing
/// callers; applies to both base score and tension stem).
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

/// Base-score presence on the music bus: calmer in menu, fuller in game.
fn music_base_presence(phase: PlayPhase) -> f32 {
    match phase {
        PlayPhase::Menu => MENU_MUSIC_PRESENCE,
        PlayPhase::Running => GAME_MUSIC_PRESENCE,
    }
}

/// Tension-stem target (0..1) before the 0.45 bus cap. Only active in game,
/// driven by war fronts and pending crisis events.
fn tension_intensity(phase: PlayPhase, at_war: bool, crisis_pending: bool) -> f32 {
    if phase != PlayPhase::Running {
        return 0.0;
    }
    match (at_war, crisis_pending) {
        (true, true) => 1.0,
        (false, true) => TENSION_CRISIS_LEVEL,
        (true, false) => TENSION_WAR_LEVEL,
        (false, false) => 0.0,
    }
}

/// Any war front still fighting (capitulated fronts do not count).
fn active_war(wars: &ActiveWars) -> bool {
    wars.fronts.iter().any(|front| !front.is_capitulated())
}

/// Frame-rate independent exponential volume glide.
fn smooth_towards(current: f32, target: f32, dt: f32, tau: f32) -> f32 {
    if !target.is_finite() {
        return current;
    }
    if !current.is_finite() {
        return target;
    }
    if !dt.is_finite() || dt <= 0.0 {
        return current;
    }
    if tau <= 0.0 {
        return target;
    }
    let alpha = (1.0 - (-dt / tau).exp()).clamp(0.0, 1.0);
    current + (target - current) * alpha
}

/// Smoothed music mix state (base presence and tension level).
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
struct MusicMixState {
    base: f32,
    tension: f32,
}

impl Default for MusicMixState {
    fn default() -> Self {
        Self {
            base: GAME_MUSIC_PRESENCE,
            tension: 0.0,
        }
    }
}

fn advance_music_mix(mix: &mut MusicMixState, base_target: f32, tension_target: f32, dt: f32) {
    mix.base = smooth_towards(mix.base, base_target, dt, MIX_BASE_TAU);
    let tau = if tension_target > mix.tension {
        MIX_TENSION_ATTACK_TAU
    } else {
        MIX_TENSION_RELEASE_TAU
    };
    mix.tension = smooth_towards(mix.tension, tension_target, dt, tau);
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
    pub law_passed: Handle<SynthClip>,
    pub law_rejected: Handle<SynthClip>,
    pub treaty_signed: Handle<SynthClip>,
    pub scandal: Handle<SynthClip>,
    pub critical_alert: Handle<SynthClip>,
    pub breaking_news: Handle<SynthClip>,
}

impl AudioAssets {
    fn clip_for(&self, kind: SfxKind) -> &Handle<SynthClip> {
        match kind {
            SfxKind::UiClick => &self.ui_click,
            SfxKind::NationSelect => &self.nation_select,
            SfxKind::Pause => &self.pause,
            SfxKind::Resume => &self.resume,
            SfxKind::Alert => &self.alert,
            SfxKind::LawPassed => &self.law_passed,
            SfxKind::LawRejected => &self.law_rejected,
            SfxKind::TreatySigned => &self.treaty_signed,
            SfxKind::Scandal => &self.scandal,
            SfxKind::CriticalAlert => &self.critical_alert,
            SfxKind::BreakingNews => &self.breaking_news,
        }
    }
}

#[derive(Component)]
struct MusicBaseAudio;

#[derive(Component)]
struct MusicTensionAudio;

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
            .init_resource::<MusicMixState>()
            .add_systems(Startup, setup_audio_assets)
            .add_systems(
                Update,
                (
                    poll_pending_music_tracks,
                    apply_audio_volumes,
                    tick_pending_sfx,
                    (detect_crisis_alert, detect_politics_stingers)
                        .chain()
                        .run_if(in_state(PlayPhase::Running)),
                    cleanup_sfx_lifetime,
                )
                    .chain(),
            )
            .add_systems(PostUpdate, drain_sfx_requests);
    }
}

type MusicTrackPair = (Vec<f32>, Vec<f32>);

/// Background music synthesis receiver so startup stays non-blocking (#155).
#[derive(Resource)]
struct PendingMusicTracks(std::sync::Mutex<Option<std::sync::mpsc::Receiver<MusicTrackPair>>>);

#[allow(clippy::too_many_arguments)]
fn poll_pending_music_tracks(
    mut commands: Commands,
    pending: Option<Res<PendingMusicTracks>>,
    mut clips: ResMut<Assets<SynthClip>>,
    settings: Option<Res<GameSettings>>,
    phase: Option<Res<State<PlayPhase>>>,
    wars: Option<Res<ActiveWars>>,
    events: Option<Res<EventState>>,
    mut mix: ResMut<MusicMixState>,
) {
    let Some(pending) = pending else {
        return;
    };
    let received = pending
        .0
        .lock()
        .ok()
        .and_then(|guard| guard.as_ref().and_then(|rx| rx.try_recv().ok()));
    let Some((base_samples, tension_samples)) = received else {
        return;
    };
    if let Ok(mut guard) = pending.0.lock() {
        *guard = None;
    }
    let score = clips.add(SynthClip::from_mono(base_samples));
    let tension = clips.add(SynthClip::from_mono(tension_samples));
    let audio = settings
        .as_deref()
        .map(|settings| settings.audio.clone())
        .unwrap_or_default();
    let phase = phase.map(|phase| **phase).unwrap_or_default();
    let at_war = wars.as_deref().is_some_and(active_war);
    let crisis = events
        .as_deref()
        .is_some_and(|events| events.pending.is_some());
    let base_presence = music_base_presence(phase);
    let tension_level = tension_intensity(phase, at_war, crisis);
    mix.base = base_presence;
    mix.tension = tension_level;
    let music_bus = drone_bus_volume(&audio);
    commands.spawn((
        Name::new("WarRoomScore"),
        MusicBaseAudio,
        AudioPlayer::<SynthClip>(score),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(music_bus * base_presence)),
    ));
    commands.spawn((
        Name::new("WarRoomTensionStem"),
        MusicTensionAudio,
        AudioPlayer::<SynthClip>(tension),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(
            music_bus * tension_level * MUSIC_TENSION_MAX_MIX,
        )),
    ));
    commands.remove_resource::<PendingMusicTracks>();
}

fn setup_audio_assets(mut commands: Commands, mut clips: ResMut<Assets<SynthClip>>) {
    // Synthesize the two 96 s music stems off the main thread so the menu
    // becomes interactive immediately (#155).
    let (tx, rx) = std::sync::mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("geonexus-music-synth".into())
        .spawn(move || {
            let base = synth_music_base(SAMPLE_RATE);
            let tension = synth_music_tension(SAMPLE_RATE);
            let _ = tx.send((base, tension));
        });
    commands.insert_resource(PendingMusicTracks(std::sync::Mutex::new(Some(rx))));

    let ui_click = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::UiClick)));
    let nation_select = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::NationSelect)));
    let pause = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::Pause)));
    let resume = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::Resume)));
    let alert = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::Alert)));
    let law_passed = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::LawPassed)));
    let law_rejected = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::LawRejected)));
    let treaty_signed = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::TreatySigned)));
    let scandal = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::Scandal)));
    let critical_alert = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::CriticalAlert)));
    let breaking_news = clips.add(SynthClip::from_mono(synth_sfx(SfxKind::BreakingNews)));
    commands.insert_resource(AudioAssets {
        ui_click,
        nation_select,
        pause,
        resume,
        alert,
        law_passed,
        law_rejected,
        treaty_signed,
        scandal,
        critical_alert,
        breaking_news,
    });
}

fn apply_audio_volumes(
    time: Res<Time>,
    settings: Option<Res<GameSettings>>,
    phase: Option<Res<State<PlayPhase>>>,
    wars: Option<Res<ActiveWars>>,
    events: Option<Res<EventState>>,
    mut mix: ResMut<MusicMixState>,
    mut sinks: Query<(
        &mut AudioSink,
        Option<&MusicBaseAudio>,
        Option<&MusicTensionAudio>,
    )>,
) {
    let audio = settings
        .map(|settings| settings.audio.clone())
        .unwrap_or_default();
    let phase = phase.map(|phase| **phase).unwrap_or_default();
    let at_war = wars.as_deref().is_some_and(active_war);
    let crisis = events
        .as_deref()
        .is_some_and(|events| events.pending.is_some());
    let base_target = music_base_presence(phase);
    let tension_target = tension_intensity(phase, at_war, crisis);
    // Clamp dt so a frame hitch cannot snap the musical crossfade.
    let dt = time.delta_secs().clamp(0.0, 0.1);
    advance_music_mix(&mut mix, base_target, tension_target, dt);

    let music_bus = drone_bus_volume(&audio);
    let base_volume = music_bus * mix.base;
    let tension_volume = music_bus * mix.tension * MUSIC_TENSION_MAX_MIX;
    let sfx_target = sfx_bus_volume(&audio);
    for (mut sink, base, tension) in &mut sinks {
        let desired = if base.is_some() {
            base_volume
        } else if tension.is_some() {
            tension_volume
        } else {
            sfx_target
        };
        if (sink.volume().to_linear() - desired).abs() > 1e-5 {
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
    events: Res<EventState>,
    mut requests: ResMut<SfxRequests>,
    mut last: Local<Option<(String, String)>>,
) {
    let key = events
        .pending
        .as_ref()
        .map(|pending| (pending.template_id.clone(), pending.title.clone()));
    match key {
        Some(key) => {
            if last.as_ref() != Some(&key) {
                requests.play(SfxKind::CriticalAlert);
            }
            *last = Some(key);
        }
        None => *last = None,
    }
}

/// Longest jump of one "advance" command; a bigger one is a loaded game.
const MAX_WATCH_GAP_DAYS: u32 = 31;

/// Last known bill and scandals of the player nation. Laws are voted and most
/// scandals break inside the daily tick, where no panel can play a sound.
#[derive(Debug, Default)]
struct PoliticsWatch {
    day: u32,
    bill: Option<String>,
    scandals: Vec<String>,
}

impl PoliticsWatch {
    fn new(nation: &NationEconomy, day: u32) -> Self {
        Self {
            day,
            bill: nation.active_bill.as_ref().map(|bill| bill.law_id.clone()),
            scandals: scandal_ids(nation).map(str::to_string).collect(),
        }
    }

    /// Stingers for what happened since the previous look: at most one per vote
    /// and one per batch of new scandals.
    fn update(
        &mut self,
        nation: &NationEconomy,
        government: bool,
        day: u32,
    ) -> (Option<SfxKind>, Option<SfxKind>) {
        let next = Self::new(nation, day);
        let previous = std::mem::replace(self, next);
        if day < previous.day || day - previous.day > MAX_WATCH_GAP_DAYS {
            return (None, None);
        }
        // Votes only happen when a day passes. A bill dropped by losing office
        // or by an occupation was never voted.
        let voted = previous
            .bill
            .filter(|bill| day > previous.day && self.bill.as_ref() != Some(bill));
        let vote = match voted {
            Some(bill) if nation.has_law(&bill) => Some(SfxKind::LawPassed),
            Some(_) if government && !nation.under_foreign_control() => Some(SfxKind::LawRejected),
            _ => None,
        };
        let scandal = self
            .scandals
            .iter()
            .any(|id| !previous.scandals.contains(id))
            .then_some(SfxKind::Scandal);
        (vote, scandal)
    }
}

fn scandal_ids(nation: &NationEconomy) -> impl Iterator<Item = &str> {
    nation
        .politicians
        .iter()
        .filter(|person| person.ministry.is_some() && person.in_scandal)
        .map(|person| person.id.as_str())
}

fn detect_politics_stingers(
    phase: Res<State<PlayPhase>>,
    clock: Res<GameClock>,
    campaign: Res<crate::campaign::CampaignState>,
    nations: Query<&NationEconomy, Changed<NationEconomy>>,
    mut requests: ResMut<SfxRequests>,
    mut watch: Local<Option<PoliticsWatch>>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player = player.iso();
    // A new game starts from its own state, not from the previous one.
    if phase.is_changed() {
        *watch = None;
    }
    let Some(nation) = nations.iter().find(|nation| nation.iso_num == player) else {
        return;
    };
    let Some(watch) = watch.as_mut() else {
        *watch = Some(PoliticsWatch::new(nation, clock.day));
        return;
    };
    let (vote, scandal) = watch.update(nation, campaign.player_government, clock.day);
    for kind in [vote, scandal].into_iter().flatten() {
        requests.play(kind);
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

    fn highpass(sample_rate: f64, freq: f64, q: f64) -> Self {
        let (sin, cos) = (TAU * freq / sample_rate).sin_cos();
        let alpha = sin / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self {
            b0: (1.0 + cos) * 0.5 / a0,
            b1: -(1.0 + cos) / a0,
            b2: (1.0 + cos) * 0.5 / a0,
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

fn triangle(phase: f64, harmonics: usize) -> f64 {
    let mut sum = 0.0;
    for i in 0..harmonics {
        let m = (2 * i + 1) as f64;
        let sign = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
        sum += sign * (m * phase).sin() / (m * m);
    }
    sum * 8.0 / (PI * PI)
}

// ---------------------------------------------------------------------------
// Music DSP: wavetables, envelopes, pure instrument renderers
// ---------------------------------------------------------------------------

const TABLE_LEN: usize = 2048;
const TABLE_MASK: usize = TABLE_LEN - 1;

/// Single-cycle band-limited-ish wavetable (phase in turns, linear interp).
#[derive(Clone)]
struct Wavetable {
    samples: Vec<f32>,
}

impl Wavetable {
    fn from_harmonics(partials: &[(f64, f64)]) -> Self {
        let mut samples = vec![0.0f32; TABLE_LEN];
        let mut peak = 0.0f64;
        for (i, slot) in samples.iter_mut().enumerate() {
            let phase = TAU * i as f64 / TABLE_LEN as f64;
            let value: f64 = partials
                .iter()
                .map(|(harmonic, amp)| amp * (harmonic * phase).sin())
                .sum();
            peak = peak.max(value.abs());
            *slot = value as f32;
        }
        let scale = if peak > 1e-12 { 1.0 / peak as f32 } else { 1.0 };
        for slot in &mut samples {
            *slot *= scale;
        }
        Self { samples }
    }

    #[inline]
    fn at(&self, phase: f64) -> f64 {
        let p = phase * TABLE_LEN as f64;
        let idx = (p as usize) & TABLE_MASK;
        let frac = p - p.floor();
        let a = self.samples[idx] as f64;
        let b = self.samples[(idx + 1) & TABLE_MASK] as f64;
        a + (b - a) * frac
    }
}

struct InstrumentTables {
    sine: Wavetable,
    warm_pad: Wavetable,
    bass: Wavetable,
    pluck: Wavetable,
    brass: Wavetable,
    dark_brass: Wavetable,
    strings: Wavetable,
}

impl InstrumentTables {
    fn new() -> Self {
        Self {
            sine: Wavetable::from_harmonics(&[(1.0, 1.0)]),
            warm_pad: Wavetable::from_harmonics(&[
                (1.0, 1.0),
                (2.0, 0.42),
                (3.0, 0.22),
                (4.0, 0.12),
                (5.0, 0.06),
            ]),
            bass: Wavetable::from_harmonics(&[(1.0, 1.0), (2.0, 0.34), (3.0, 0.11)]),
            pluck: Wavetable::from_harmonics(&[
                (1.0, 1.0),
                (2.0, 0.38),
                (3.0, 0.17),
                (4.0, 0.08),
                (5.0, 0.035),
            ]),
            brass: Wavetable::from_harmonics(&[
                (1.0, 1.0),
                (2.0, 0.62),
                (3.0, 0.42),
                (4.0, 0.24),
                (5.0, 0.14),
                (6.0, 0.08),
            ]),
            dark_brass: Wavetable::from_harmonics(&[
                (1.0, 1.0),
                (2.0, 0.42),
                (3.0, 0.22),
                (4.0, 0.09),
            ]),
            strings: Wavetable::from_harmonics(&[
                (1.0, 1.0),
                (2.0, 0.5),
                (3.0, 0.32),
                (4.0, 0.19),
                (5.0, 0.12),
                (6.0, 0.075),
                (7.0, 0.045),
            ]),
        }
    }
}

struct MusicTiming {
    sr: f64,
    beat_secs: f64,
    bar_secs: f64,
    loop_samples: usize,
    xfade_samples: usize,
    total_samples: usize,
}

impl MusicTiming {
    fn new(sample_rate: u32) -> Self {
        let sr = sample_rate as f64;
        let beat_secs = 60.0 / MUSIC_BPM;
        let bar_secs = beat_secs * MUSIC_BEATS_PER_BAR as f64;
        let loop_samples = (MUSIC_LOOP_SECONDS * sr).round() as usize;
        let xfade_samples = (beat_secs * CROSSFADE_BEATS * sr).round() as usize;
        Self {
            sr,
            beat_secs,
            bar_secs,
            loop_samples,
            xfade_samples,
            total_samples: loop_samples + xfade_samples,
        }
    }

    fn bar_start(&self, bar: usize) -> f64 {
        bar as f64 * self.bar_secs
    }
}

struct MusicCtx<'a> {
    timing: &'a MusicTiming,
    tables: &'a InstrumentTables,
}

struct Chord {
    bass: i32,
    pad: [i32; 4],
    arp: [i32; 4],
}

/// 8-bar D minor progression in eighth-bar cycles:
/// Dm – Bb – F – C – Gm – Dm – Bb – A (A major, C# leading tone).
const PROGRESSION: [Chord; MUSIC_PROGRESSION_BARS] = [
    // Dm: D F A
    Chord {
        bass: 38,
        pad: [50, 57, 62, 65],
        arp: [62, 65, 69, 74],
    },
    // Bb: Bb D F
    Chord {
        bass: 34,
        pad: [46, 53, 58, 62],
        arp: [58, 62, 65, 70],
    },
    // F: F A C
    Chord {
        bass: 41,
        pad: [53, 57, 60, 65],
        arp: [60, 65, 69, 72],
    },
    // C: C E G
    Chord {
        bass: 36,
        pad: [48, 55, 60, 64],
        arp: [60, 64, 67, 72],
    },
    // Gm: G Bb D
    Chord {
        bass: 43,
        pad: [43, 50, 55, 58],
        arp: [55, 62, 67, 70],
    },
    // Dm
    Chord {
        bass: 38,
        pad: [50, 57, 62, 65],
        arp: [62, 65, 69, 74],
    },
    // Bb
    Chord {
        bass: 34,
        pad: [46, 53, 58, 62],
        arp: [58, 62, 65, 70],
    },
    // A major: A C# E
    Chord {
        bass: 33,
        pad: [45, 52, 57, 61],
        arp: [57, 61, 64, 69],
    },
];

/// Climax horn theme, bars 17-24: (bar offset from bar 16, beat offset, length
/// in beats, MIDI note).
const CLIMAX_HORN_MELODY: [(usize, f64, f64, i32); 24] = [
    (0, 0.0, 1.5, 62),
    (0, 1.5, 0.5, 65),
    (0, 2.0, 2.0, 69),
    (1, 0.0, 1.5, 70),
    (1, 1.5, 0.5, 69),
    (1, 2.0, 2.0, 65),
    (2, 0.0, 1.0, 69),
    (2, 1.0, 1.0, 72),
    (2, 2.0, 2.0, 69),
    (3, 0.0, 1.5, 67),
    (3, 1.5, 0.5, 64),
    (3, 2.0, 2.0, 67),
    (4, 0.0, 1.0, 67),
    (4, 1.0, 1.0, 70),
    (4, 2.0, 2.0, 74),
    (5, 0.0, 1.0, 74),
    (5, 1.0, 1.0, 69),
    (5, 2.0, 2.0, 65),
    (6, 0.0, 1.0, 65),
    (6, 1.0, 1.0, 70),
    (6, 2.0, 2.0, 74),
    (7, 0.0, 1.0, 64),
    (7, 1.0, 1.0, 61),
    (7, 2.0, 1.5, 64),
];

const PAD_DETUNE_CENTS: [f64; 2] = [-5.0, 5.0];
const BELL_RATIOS: [f64; 3] = [1.0, 2.0, 2.76];
const BELL_AMPS: [f64; 3] = [1.0, 0.24, 0.20];
const BELL_DECAYS: [f64; 3] = [2.0, 3.2, 4.6];
const TREMOLO_HZ: f64 = 11.0;

#[inline]
fn midi_hz(midi: f64) -> f64 {
    440.0 * 2f64.powf((midi - 69.0) / 12.0)
}

#[inline]
fn smoothstep(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Smooth attack, flat hold, smooth release; zero outside `[0, hold + release)`.
#[inline]
fn note_envelope(t: f64, attack: f64, hold: f64, release: f64) -> f64 {
    if t < 0.0 || t >= hold + release {
        0.0
    } else if t < attack {
        smoothstep(t / attack)
    } else if t < hold {
        1.0
    } else {
        1.0 - smoothstep((t - hold) / release)
    }
}

fn start_index(timing: &MusicTiming, secs: f64) -> usize {
    (secs.max(0.0) * timing.sr).round() as usize
}

fn seconds_to_samples(timing: &MusicTiming, secs: f64) -> usize {
    (secs * timing.sr).round() as usize
}

fn section_of(bar: usize) -> usize {
    (bar / SECTION_BARS).min(3)
}

/// Deterministic white noise in [-1, 1) (xorshift64* style LCG state).
struct Noise(u64);

impl Noise {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    #[inline]
    fn next(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        let unit = (x >> 11) as f64 / (1u64 << 53) as f64;
        unit * 2.0 - 1.0
    }
}

fn snare_seed(bar: usize, step: usize) -> u64 {
    (bar as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (step as u64).wrapping_mul(0xD1B5_4A32_D192_ED03)
        ^ 0xA24B_AED4_963E_E407
}

/// Slow detuned pad chord: 4 voices x 2 oscillators, 0.55 s attack and 1.15 s
/// release overlapping the next bar.
fn add_pad_chord(buf: &mut [f64], ctx: &MusicCtx, chord: &Chord, bar: usize, gain_per_osc: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, timing.bar_start(bar));
    let hold = timing.bar_secs;
    let attack = 0.55;
    let release = 1.15;
    let len = seconds_to_samples(timing, hold + release);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let env_gain: Vec<f64> = (0..len)
        .map(|i| note_envelope(i as f64 / timing.sr, attack, hold, release) * gain_per_osc)
        .collect();
    let slice = &mut buf[start_idx..end];
    for (voice_idx, midi) in chord.pad.iter().enumerate() {
        let base_freq = midi_hz(*midi as f64);
        for (osc_idx, cents) in PAD_DETUNE_CENTS.iter().enumerate() {
            let freq = base_freq * 2f64.powf(cents / 1200.0);
            let inc = freq / timing.sr;
            let mut phase =
                (bar as f64 * 0.113 + voice_idx as f64 * 0.271 + osc_idx as f64 * 0.419).fract();
            for (i, slot) in slice.iter_mut().enumerate() {
                *slot += ctx.tables.warm_pad.at(phase) * env_gain[i];
                phase += inc;
                if phase >= 1.0 {
                    phase -= 1.0;
                }
            }
        }
    }
}

/// Deep bass root per bar: warm table, 45 ms attack, 0.32 s release.
fn add_bass_note(buf: &mut [f64], ctx: &MusicCtx, chord: &Chord, bar: usize, gain: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, timing.bar_start(bar));
    let hold = timing.bar_secs - 0.12;
    let attack = 0.045;
    let release = 0.32;
    let len = seconds_to_samples(timing, hold + release);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let inc = midi_hz(chord.bass as f64) / timing.sr;
    let mut phase = (bar as f64 * 0.093).fract();
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let env = note_envelope(i as f64 / timing.sr, attack, hold, release);
        *slot += ctx.tables.bass.at(phase) * env * gain;
        phase += inc;
        if phase >= 1.0 {
            phase -= 1.0;
        }
    }
}

/// Felt-piano / plucked arpeggio note: 6 ms attack, exponential decay ~0.26 s
/// time constant, 0.95 s total.
fn add_pluck(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, midi: f64, gain: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let dur = 0.95;
    let len = seconds_to_samples(timing, dur);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let inc = midi_hz(midi) / timing.sr;
    let decay_step = (-3.8 / timing.sr).exp();
    let attack = 0.006;
    let fade_start = dur - 0.18;
    let mut decay = 1.0f64;
    let mut phase = 0.0f64;
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let t = i as f64 / timing.sr;
        let attack_env = if t < attack {
            smoothstep(t / attack)
        } else {
            1.0
        };
        let fade = if t > fade_start {
            1.0 - smoothstep((t - fade_start) / (dur - fade_start))
        } else {
            1.0
        };
        *slot += ctx.tables.pluck.at(phase) * gain * attack_env * decay * fade;
        decay *= decay_step;
        phase += inc;
        if phase >= 1.0 {
            phase -= 1.0;
        }
    }
}

struct BellPartial {
    phase: f64,
    inc: f64,
    decay: f64,
    step: f64,
    amp: f64,
}

/// Glockenspiel / campanella: three inharmonic sine partials with faster
/// decay on the upper partials, 2.1 s.
fn add_bell(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, midi: f64, gain: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let dur = 2.1;
    let len = seconds_to_samples(timing, dur);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let freq = midi_hz(midi);
    let mut partials: [BellPartial; 3] = std::array::from_fn(|k| BellPartial {
        phase: 0.0,
        inc: freq * BELL_RATIOS[k] / timing.sr,
        decay: 1.0,
        step: (-BELL_DECAYS[k] / timing.sr).exp(),
        amp: BELL_AMPS[k],
    });
    let fade_start = dur - 0.25;
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let t = i as f64 / timing.sr;
        let attack_env = smoothstep(t / 0.004);
        let fade = if t > fade_start {
            1.0 - smoothstep((t - fade_start) / (dur - fade_start))
        } else {
            1.0
        };
        let mut tone = 0.0;
        for partial in &mut partials {
            tone += ctx.tables.sine.at(partial.phase) * partial.amp * partial.decay;
            partial.phase += partial.inc;
            if partial.phase >= 1.0 {
                partial.phase -= 1.0;
            }
            partial.decay *= partial.step;
        }
        *slot += tone * gain * attack_env * fade;
    }
}

struct BrassNote {
    midi: f64,
    hold: f64,
    attack: f64,
    release: f64,
    gain: f64,
    detune_cents: f64,
}

/// Horn/brass note; `detune_cents > 0` doubles it with two detuned voices
/// (ignored for stabs/harmony where 0 selects a single voice).
fn add_brass_voice(
    buf: &mut [f64],
    ctx: &MusicCtx,
    table: &Wavetable,
    start_secs: f64,
    note: BrassNote,
) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let len = seconds_to_samples(timing, note.hold + note.release);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let freq = midi_hz(note.midi);
    let two_voices = note.detune_cents > 0.0;
    let spread = 2f64.powf(note.detune_cents / 1200.0);
    let inc_a = if two_voices {
        freq / spread / timing.sr
    } else {
        freq / timing.sr
    };
    let inc_b = if two_voices {
        freq * spread / timing.sr
    } else {
        freq / timing.sr
    };
    let mut phase_a = 0.0f64;
    let mut phase_b = 0.37f64;
    let voice_gain = if two_voices {
        note.gain * 0.5
    } else {
        note.gain
    };
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let env = note_envelope(i as f64 / timing.sr, note.attack, note.hold, note.release);
        let mut tone = table.at(phase_a);
        phase_a += inc_a;
        if phase_a >= 1.0 {
            phase_a -= 1.0;
        }
        if two_voices {
            tone += table.at(phase_b);
            phase_b += inc_b;
            if phase_b >= 1.0 {
                phase_b -= 1.0;
            }
        }
        *slot += tone * env * voice_gain;
    }
}

fn add_horn(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, midi: f64, hold: f64, gain: f64) {
    add_brass_voice(
        buf,
        ctx,
        &ctx.tables.brass,
        start_secs,
        BrassNote {
            midi,
            hold,
            attack: 0.09,
            release: 0.22,
            gain,
            detune_cents: 4.0,
        },
    );
}

fn add_horn_pad(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, midi: f64, hold: f64, gain: f64) {
    add_brass_voice(
        buf,
        ctx,
        &ctx.tables.brass,
        start_secs,
        BrassNote {
            midi,
            hold,
            attack: 0.38,
            release: 0.65,
            gain,
            detune_cents: 0.0,
        },
    );
}

fn add_brass_stab(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, midi: f64, gain: f64) {
    add_brass_voice(
        buf,
        ctx,
        &ctx.tables.dark_brass,
        start_secs,
        BrassNote {
            midi,
            hold: 0.62,
            attack: 0.055,
            release: 0.28,
            gain,
            detune_cents: 0.0,
        },
    );
}

/// Tactical clock tick-tock: alternating 1760 Hz (tick) / 1318.5 Hz (tock)
/// sine ping with a fast inharmonic partial and a tiny noise click (~90 ms).
fn add_clock_tick(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, high: bool, gain: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let dur = 0.09;
    let len = seconds_to_samples(timing, dur);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let freq = if high { 1760.0 } else { 1318.5 };
    let inc = freq / timing.sr;
    let partial_inc = freq * 2.76 / timing.sr;
    let decay_step = (-150.0 / timing.sr).exp();
    let partial_step = (-320.0 / timing.sr).exp();
    let noise_step = (-420.0 / timing.sr).exp();
    let mut phase = 0.0f64;
    let mut partial_phase = 0.0f64;
    let mut decay = 1.0f64;
    let mut partial_decay = 1.0f64;
    let mut noise_decay = 1.0f64;
    let mut rng = Noise::new(if high { 0x51A7_3C2D } else { 0x7B2E_9F11 });
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let t = i as f64 / timing.sr;
        let attack = smoothstep(t / 0.0012);
        let tone = ctx.tables.sine.at(phase) * decay
            + ctx.tables.sine.at(partial_phase) * 0.38 * partial_decay;
        let click = rng.next() * 0.22 * noise_decay;
        *slot += (tone + click) * attack * gain;
        phase += inc;
        if phase >= 1.0 {
            phase -= 1.0;
        }
        partial_phase += partial_inc;
        if partial_phase >= 1.0 {
            partial_phase -= 1.0;
        }
        decay *= decay_step;
        partial_decay *= partial_step;
        noise_decay *= noise_step;
    }
}

/// War drum / taiko-style pitch-dropping sine thump (96*pitch -> 44*pitch,
/// 4 ms attack, exponential decay, 0.85 s).
fn add_war_drum(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, gain: f64, pitch_scale: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let dur = 0.85;
    let len = seconds_to_samples(timing, dur);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let f_start = 96.0 * pitch_scale;
    let f_end = 44.0 * pitch_scale;
    let drop_time = 0.09;
    let decay_step = (-6.5 / timing.sr).exp();
    let mut phase = 0.0f64;
    let mut decay = 1.0f64;
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let t = i as f64 / timing.sr;
        let freq = if t < drop_time {
            let u = 1.0 - t / drop_time;
            f_end + (f_start - f_end) * u * u
        } else {
            f_end
        };
        phase += freq / timing.sr;
        if phase >= 1.0 {
            phase -= 1.0;
        }
        let body = ctx.tables.sine.at(phase) + 0.22 * ctx.tables.sine.at((phase * 2.0).fract());
        let attack = smoothstep(t / 0.004);
        *slot += body * decay * attack * gain;
        decay *= decay_step;
    }
}

/// Marching snare: deterministic bandpassed noise + 182 Hz body, fast decay
/// (0.24 s).
fn add_snare(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, gain: f64, seed: u64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let dur = 0.24;
    let len = seconds_to_samples(timing, dur);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let mut rng = Noise::new(seed);
    let mut highpass = Biquad::highpass(timing.sr, 850.0, 0.7);
    let mut lowpass = Biquad::lowpass(timing.sr, 3800.0, 0.7);
    let noise_step = (-24.0 / timing.sr).exp();
    let body_step = (-34.0 / timing.sr).exp();
    let body_inc = 182.0 / timing.sr;
    let mut noise_decay = 1.0f64;
    let mut body_decay = 1.0f64;
    let mut body_phase = 0.0f64;
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let t = i as f64 / timing.sr;
        let attack = smoothstep(t / 0.0025);
        let noise = lowpass.process(highpass.process(rng.next()));
        let body = ctx.tables.sine.at(body_phase);
        *slot += (noise * noise_decay * 0.8 + body * body_decay * 0.32) * attack * gain;
        noise_decay *= noise_step;
        body_decay *= body_step;
        body_phase += body_inc;
        if body_phase >= 1.0 {
            body_phase -= 1.0;
        }
    }
}

/// Tension-stem low-string spiccato: short bowed attack, quick decay to 0.55
/// sustain, 0.32 s total.
fn add_spiccato(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, midi: f64, gain: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let attack = 0.014;
    let decay = 0.075;
    let sustain = 0.55;
    let hold = 0.20;
    let release = 0.12;
    let len = seconds_to_samples(timing, hold + release);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let inc = midi_hz(midi) / timing.sr;
    let mut phase = 0.0f64;
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let t = i as f64 / timing.sr;
        let env = if t < attack {
            smoothstep(t / attack)
        } else if t < attack + decay {
            1.0 + (sustain - 1.0) * (t - attack) / decay
        } else if t < hold {
            sustain
        } else {
            let u = (t - hold) / release;
            sustain * (1.0 - smoothstep(u))
        };
        *slot += ctx.tables.strings.at(phase) * env * gain;
        phase += inc;
        if phase >= 1.0 {
            phase -= 1.0;
        }
    }
}

/// Sustained low strings bed (cello/bass drone) per tension bar.
fn add_string_drone(
    buf: &mut [f64],
    ctx: &MusicCtx,
    start_secs: f64,
    midi: f64,
    hold: f64,
    release: f64,
    gain: f64,
) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let attack = 0.28;
    let len = seconds_to_samples(timing, hold + release);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let inc = midi_hz(midi) / timing.sr;
    let mut phase = 0.0f64;
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let env = note_envelope(i as f64 / timing.sr, attack, hold, release);
        *slot += ctx.tables.strings.at(phase) * env * gain;
        phase += inc;
        if phase >= 1.0 {
            phase -= 1.0;
        }
    }
}

/// High tremolo strings (11 Hz amplitude modulation, phase continuous across
/// bars), 0.32 s attack / 0.55 s release.
fn add_tremolo_string(buf: &mut [f64], ctx: &MusicCtx, start_secs: f64, midi: f64, gain: f64) {
    let timing = ctx.timing;
    let start_idx = start_index(timing, start_secs);
    let attack = 0.32;
    let hold = timing.bar_secs - 0.15;
    let release = 0.55;
    let len = seconds_to_samples(timing, hold + release);
    let end = (start_idx + len).min(buf.len());
    if start_idx >= end {
        return;
    }
    let inc = midi_hz(midi) / timing.sr;
    let lfo_inc = TREMOLO_HZ / timing.sr;
    let mut phase = 0.0f64;
    let mut lfo_phase = (start_secs * TREMOLO_HZ).fract();
    let slice = &mut buf[start_idx..end];
    for (i, slot) in slice.iter_mut().enumerate() {
        let env = note_envelope(i as f64 / timing.sr, attack, hold, release);
        let lfo = 0.55 + 0.45 * ctx.tables.sine.at(lfo_phase);
        *slot += ctx.tables.strings.at(phase) * env * lfo * gain;
        phase += inc;
        if phase >= 1.0 {
            phase -= 1.0;
        }
        lfo_phase += lfo_inc;
        if lfo_phase >= 1.0 {
            lfo_phase -= 1.0;
        }
    }
}

/// One bar of felt-piano eighth notes over the chord arpeggio tones.
fn add_arp_bar(
    buf: &mut [f64],
    ctx: &MusicCtx,
    chord: &Chord,
    bar: usize,
    velocity: f64,
    double_octave: bool,
    sparse: bool,
) {
    const PATTERN: [usize; 8] = [0, 1, 2, 3, 2, 1, 2, 3];
    let bar_start = ctx.timing.bar_start(bar);
    for (step, tone) in PATTERN.iter().enumerate() {
        if sparse && !step.is_multiple_of(2) {
            continue;
        }
        let start = bar_start + step as f64 * ctx.timing.beat_secs * 0.5;
        let accent = match step {
            0 | 4 => 1.0,
            2 | 6 => 0.86,
            _ => 0.72,
        };
        let gain = velocity * accent * 0.13;
        let midi = chord.arp[*tone] as f64;
        add_pluck(buf, ctx, start, midi, gain);
        if double_octave && matches!(step, 0 | 4) {
            add_pluck(buf, ctx, start, midi + 12.0, gain * 0.35);
        }
    }
}

/// Macro dynamic arc (0.84 intro -> 0.93 development -> 1.0 climax -> 0.86
/// release) applied before the master filter; periodic and flat at the seam.
fn apply_section_arc(mix: &mut [f64], timing: &MusicTiming) {
    const LEVELS: [f64; 4] = [0.84, 0.93, 1.0, 0.86];
    let section_secs = timing.bar_secs * SECTION_BARS as f64;
    for (i, sample) in mix.iter_mut().enumerate() {
        let t = i as f64 / timing.sr;
        let wrapped = if t >= MUSIC_LOOP_SECONDS {
            t - MUSIC_LOOP_SECONDS
        } else {
            t
        };
        let pos = (wrapped / section_secs).clamp(0.0, 4.0 - 1e-9);
        let idx = pos as usize;
        let u = pos - idx as f64;
        let next = (idx + 1) % 4;
        let level = LEVELS[idx] + (LEVELS[next] - LEVELS[idx]) * smoothstep(u);
        *sample *= level;
    }
}

/// Base-score master chain: 30 Hz highpass -> +2 dB low shelf @ 115 Hz ->
/// `masterTone` lowpass 6400 Hz.
fn master_base(raw: &mut [f64], sr: f64) {
    let mut highpass = Biquad::highpass(sr, 30.0, 0.7);
    let mut shelf = Biquad::lowshelf(sr, 115.0, 2.0);
    let mut lowpass = Biquad::lowpass(sr, MASTER_LOWPASS_HZ, MASTER_LOWPASS_Q);
    for sample in raw.iter_mut() {
        let v = highpass.process(*sample);
        let v = shelf.process(v);
        *sample = lowpass.process(v);
    }
}

/// Tension master chain: slow breathing resonant lowpass (0.125 Hz, 8 s
/// period = 12 exact cycles per loop, coefficients updated every 64 samples)
/// -> 32 Hz highpass -> `masterTone` lowpass.
fn master_tension(raw: &mut [f64], sr: f64) {
    const BLOCK: usize = 64;
    let mut breathe = Biquad::lowpass(sr, 2500.0, 0.8);
    for (block_idx, chunk) in raw.chunks_mut(BLOCK).enumerate() {
        let t = (block_idx * BLOCK) as f64 / sr;
        let cutoff = 2500.0 + 650.0 * (TAU * 0.125 * t).sin();
        breathe.set_lowpass(sr, cutoff, 0.8);
        for sample in chunk.iter_mut() {
            *sample = breathe.process(*sample);
        }
    }
    let mut highpass = Biquad::highpass(sr, 32.0, 0.7);
    let mut lowpass = Biquad::lowpass(sr, MASTER_LOWPASS_HZ, MASTER_LOWPASS_Q);
    for sample in raw.iter_mut() {
        let v = highpass.process(*sample);
        *sample = lowpass.process(v);
    }
}

/// Fold the rendered tail extension into the head with an equal-power
/// (sin/cos) crossfade over one beat: `out[0]` is the tail continuation of
/// `raw[loop - 1]`, and the head fades in by the end of the crossfade.
fn fold_loop_crossfade(raw: &[f64], timing: &MusicTiming) -> Vec<f64> {
    let n = timing.loop_samples;
    let x = timing.xfade_samples.min(n).max(1);
    let mut out = vec![0.0f64; n];
    for (i, slot) in out.iter_mut().enumerate() {
        if i < x {
            let theta = (i as f64 / x as f64) * (PI * 0.5);
            *slot = raw[i] * theta.sin() + raw[n + i] * theta.cos();
        } else {
            *slot = raw[i];
        }
    }
    out
}

/// Peak-normalize to `target_peak` (headroom) and convert to finite f32.
fn normalize_to_f32(samples: &[f64], target_peak: f64) -> Vec<f32> {
    let peak = samples.iter().fold(0.0f64, |acc, s| acc.max(s.abs()));
    let scale = if peak > 1e-12 {
        target_peak / peak
    } else {
        0.0
    };
    samples
        .iter()
        .map(|s| {
            let v = (*s * scale) as f32;
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        })
        .collect()
}

/// Procedural base score: 96 s 48 kHz mono loop, 80 BPM, D minor war-room
/// theme (pad, bass, arpeggio, bells, horn, clock, march percussion).
pub fn synth_music_base(sample_rate: u32) -> Vec<f32> {
    let timing = MusicTiming::new(sample_rate);
    let tables = InstrumentTables::new();
    let ctx = MusicCtx {
        timing: &timing,
        tables: &tables,
    };
    let mut mix = vec![0.0f64; timing.total_samples];

    for bar in 0..MUSIC_BARS {
        let section = section_of(bar);
        let chord = &PROGRESSION[bar % MUSIC_PROGRESSION_BARS];
        let bar_start = timing.bar_start(bar);
        let beat = timing.beat_secs;

        let pad_gain = match section {
            0 => 0.062,
            1 => 0.070,
            2 => 0.080,
            _ => 0.064,
        };
        add_pad_chord(&mut mix, &ctx, chord, bar, pad_gain);

        let bass_gain = match section {
            0 => 0.20,
            1 => 0.23,
            2 => 0.25,
            _ => 0.21,
        };
        add_bass_note(&mut mix, &ctx, chord, bar, bass_gain);

        let clock_gain = match section {
            0 => 0.030,
            1 => 0.029,
            2 => 0.022,
            _ => 0.028,
        };
        for tick in 0..MUSIC_BEATS_PER_BAR {
            let high = (bar * MUSIC_BEATS_PER_BAR + tick).is_multiple_of(2);
            add_clock_tick(
                &mut mix,
                &ctx,
                bar_start + tick as f64 * beat,
                high,
                clock_gain,
            );
        }

        match section {
            1 => add_arp_bar(&mut mix, &ctx, chord, bar, 0.55, false, false),
            2 => add_arp_bar(&mut mix, &ctx, chord, bar, 0.78, true, false),
            3 => {
                let fade = 1.0 - 0.4 * (bar - 24) as f64 / SECTION_BARS as f64;
                add_arp_bar(&mut mix, &ctx, chord, bar, 0.50 * fade, false, bar >= 30);
            }
            _ => {}
        }

        if section == 0 && bar.is_multiple_of(2) {
            add_bell(&mut mix, &ctx, bar_start, chord.arp[3] as f64, 0.055);
        } else if section == 1 && bar.is_multiple_of(2) {
            add_bell(
                &mut mix,
                &ctx,
                bar_start + 2.0 * beat,
                chord.arp[3] as f64,
                0.040,
            );
        } else if section == 2 {
            add_bell(&mut mix, &ctx, bar_start, chord.arp[3] as f64, 0.062);
            if bar.is_multiple_of(4) {
                add_bell(&mut mix, &ctx, bar_start, chord.arp[3] as f64 + 12.0, 0.028);
            }
        } else if section == 3 && bar.is_multiple_of(2) {
            add_bell(
                &mut mix,
                &ctx,
                bar_start + 2.0 * beat,
                chord.arp[3] as f64,
                0.038,
            );
        }

        match section {
            1 if bar.is_multiple_of(2) => {
                add_horn_pad(&mut mix, &ctx, bar_start, chord.pad[1] as f64, 2.1, 0.055);
                add_horn_pad(&mut mix, &ctx, bar_start, chord.pad[2] as f64, 2.1, 0.045);
            }
            2 => {
                add_horn_pad(&mut mix, &ctx, bar_start, chord.pad[1] as f64, 2.4, 0.034);
                add_horn_pad(&mut mix, &ctx, bar_start, chord.pad[2] as f64, 2.4, 0.030);
            }
            3 if bar == 24 => {
                for midi in [50, 57, 62] {
                    add_horn_pad(&mut mix, &ctx, bar_start, midi as f64, 2.2, 0.055);
                }
            }
            _ => {}
        }

        if section == 2 {
            for &(bar_offset, beat_pos, length_beats, midi) in CLIMAX_HORN_MELODY.iter() {
                if bar == 16 + bar_offset {
                    let start = bar_start + beat_pos * beat;
                    let hold = length_beats * beat * 0.92;
                    add_horn(&mut mix, &ctx, start, midi as f64, hold, 0.18);
                }
            }
        }

        match section {
            1 => {
                add_war_drum(&mut mix, &ctx, bar_start, 0.095, 1.0);
                add_war_drum(&mut mix, &ctx, bar_start + 2.0 * beat, 0.060, 1.0);
                add_snare(&mut mix, &ctx, bar_start + beat, 0.055, snare_seed(bar, 1));
                add_snare(
                    &mut mix,
                    &ctx,
                    bar_start + 3.0 * beat,
                    0.055,
                    snare_seed(bar, 3),
                );
            }
            2 => {
                add_war_drum(&mut mix, &ctx, bar_start, 0.160, 1.0);
                add_war_drum(&mut mix, &ctx, bar_start + 2.0 * beat, 0.120, 1.0);
                add_war_drum(&mut mix, &ctx, bar_start + 2.75 * beat, 0.065, 1.0);
                for (pos, gain) in [
                    (1.0, 0.095),
                    (1.5, 0.048),
                    (1.75, 0.035),
                    (3.0, 0.095),
                    (3.5, 0.048),
                    (3.75, 0.035),
                ] {
                    add_snare(
                        &mut mix,
                        &ctx,
                        bar_start + pos * beat,
                        gain,
                        snare_seed(bar, (pos * 4.0) as usize),
                    );
                }
            }
            3 if bar <= 26 => {
                let fade = 1.0 - (bar - 24) as f64 * 0.3;
                add_war_drum(&mut mix, &ctx, bar_start, 0.070 * fade, 1.0);
                if bar == 24 {
                    add_war_drum(&mut mix, &ctx, bar_start + 2.0 * beat, 0.042, 1.0);
                }
            }
            _ => {}
        }
    }

    apply_section_arc(&mut mix, &timing);
    master_base(&mut mix, timing.sr);
    let folded = fold_loop_crossfade(&mix, &timing);
    normalize_to_f32(&folded, MUSIC_BASE_PEAK)
}

/// Procedural tension stem: 96 s 48 kHz mono loop, 80 BPM, same progression;
/// driving strings, war drums, snare, tremolo pedal, brass stabs.
pub fn synth_music_tension(sample_rate: u32) -> Vec<f32> {
    let timing = MusicTiming::new(sample_rate);
    let tables = InstrumentTables::new();
    let ctx = MusicCtx {
        timing: &timing,
        tables: &tables,
    };
    let mut mix = vec![0.0f64; timing.total_samples];

    for bar in 0..MUSIC_BARS {
        let chord = &PROGRESSION[bar % MUSIC_PROGRESSION_BARS];
        let bar_start = timing.bar_start(bar);
        let beat = timing.beat_secs;
        let eighth = beat * 0.5;

        // Driving low-string spiccato ostinato in eighths (fifth on offbeats).
        for step in 0..8 {
            let accent = match step {
                0 | 4 => 1.0,
                2 | 6 => 0.72,
                _ => 0.56,
            };
            let midi = if matches!(step, 3 | 7) {
                chord.bass + 19
            } else {
                chord.bass + 12
            };
            add_spiccato(
                &mut mix,
                &ctx,
                bar_start + step as f64 * eighth,
                midi as f64,
                0.115 * accent,
            );
        }

        // Sustained low strings bed.
        add_string_drone(
            &mut mix,
            &ctx,
            bar_start,
            chord.bass as f64,
            timing.bar_secs - 0.1,
            0.45,
            0.075,
        );

        // High tremolo tension: E natural pedal + chord voice.
        add_tremolo_string(&mut mix, &ctx, bar_start, 76.0, 0.036);
        add_tremolo_string(&mut mix, &ctx, bar_start, (chord.pad[2] + 12) as f64, 0.028);

        // Dark low brass stabs: downbeat chord + syncopated push every 4 bars.
        for midi in [chord.pad[1], chord.pad[2], chord.pad[3]] {
            add_brass_stab(&mut mix, &ctx, bar_start, midi as f64, 0.052);
        }
        if bar % 4 == 3 {
            for midi in [chord.pad[1], chord.pad[2], chord.pad[3]] {
                add_brass_stab(&mut mix, &ctx, bar_start + 2.5 * beat, midi as f64, 0.040);
            }
        }

        // War-drum heartbeat + marching snare.
        for (pos, gain) in [(0.0, 0.165), (1.5, 0.070), (2.0, 0.125), (3.5, 0.080)] {
            add_war_drum(&mut mix, &ctx, bar_start + pos * beat, gain, 0.92);
        }
        for (pos, gain) in [
            (1.0, 0.085),
            (1.5, 0.040),
            (1.75, 0.030),
            (3.0, 0.085),
            (3.5, 0.040),
            (3.75, 0.030),
        ] {
            add_snare(
                &mut mix,
                &ctx,
                bar_start + pos * beat,
                gain,
                snare_seed(bar + 100, (pos * 4.0) as usize),
            );
        }
    }

    master_tension(&mut mix, timing.sr);
    let folded = fold_loop_crossfade(&mix, &timing);
    normalize_to_f32(&folded, MUSIC_TENSION_PEAK)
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
        SfxKind::LawPassed => 0.42,
        SfxKind::LawRejected => 0.36,
        SfxKind::TreatySigned => 0.52,
        SfxKind::Scandal => 0.30,
        SfxKind::CriticalAlert => 0.62,
        SfxKind::BreakingNews => 0.85,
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
        SfxKind::LawPassed => {
            let notes = [
                (523.25f64, 0.0f64, 0.16f64, 0.12f64),
                (659.25, 0.09, 0.15, 0.11),
                (783.99, 0.18, 0.22, 0.12),
            ];
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (freq, offset, dur, amp) in notes {
                    if t < offset || t > offset + dur + 0.02 {
                        continue;
                    }
                    let local = t - offset;
                    let phase = TAU * freq * local;
                    let wave = phase.sin() + 0.18 * triangle(phase, 6);
                    let env = envelope(t, offset, offset + 0.018, amp, offset + dur);
                    value += wave * env;
                }
                *sample = value as f32;
            }
        }
        SfxKind::LawRejected => {
            let notes = [
                (392.0f64, 0.0f64, 0.15f64, 0.11f64),
                (311.13, 0.11, 0.23, 0.10),
            ];
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (freq, offset, dur, amp) in notes {
                    if t < offset || t > offset + dur + 0.02 {
                        continue;
                    }
                    let local = t - offset;
                    let phase = TAU * freq * local;
                    let wave = phase.sin() + 0.16 * triangle(phase, 6);
                    let env = envelope(t, offset, offset + 0.02, amp, offset + dur);
                    value += wave * env;
                }
                *sample = value as f32;
            }
        }
        SfxKind::TreatySigned => {
            let notes = [
                (293.66f64, 0.0f64, 0.44f64, 0.085f64),
                (440.0, 0.0, 0.44, 0.075),
                (587.33, 0.06, 0.42, 0.07),
            ];
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (freq, offset, dur, amp) in notes {
                    if t < offset || t > offset + dur + 0.02 {
                        continue;
                    }
                    let local = t - offset;
                    let phase = TAU * freq * local;
                    let wave = phase.sin() + 0.22 * (2.0 * phase).sin() + 0.1 * (3.0 * phase).sin();
                    let env = envelope(t, offset, offset + 0.04, amp, offset + dur);
                    value += wave * env;
                }
                *sample = value as f32;
            }
        }
        SfxKind::Scandal => {
            let notes = [
                (130.81f64, 0.0f64, 0.28f64, 0.13f64),
                (138.59, 0.0, 0.28, 0.10),
                (196.0, 0.04, 0.18, 0.05),
            ];
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (freq, offset, dur, amp) in notes {
                    if t < offset || t > offset + dur + 0.01 {
                        continue;
                    }
                    let local = t - offset;
                    let phase = TAU * freq * local;
                    let wave = phase.sin() + 0.25 * triangle(phase, 5);
                    let env = envelope(t, offset, offset + 0.008, amp, offset + dur);
                    value += wave * env;
                }
                *sample = value as f32;
            }
        }
        SfxKind::CriticalAlert => {
            let notes = [
                (987.77f64, 0.0f64, 0.12f64, 0.11f64),
                (783.99, 0.15, 0.12, 0.10),
                (987.77, 0.30, 0.12, 0.11),
                (523.25, 0.45, 0.15, 0.09),
            ];
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (freq, offset, dur, amp) in notes {
                    if t < offset || t > offset + dur + 0.02 {
                        continue;
                    }
                    let local = t - offset;
                    let phase = TAU * freq * local;
                    let wave = phase.sin() + 0.2 * (2.0 * phase).sin();
                    let env = envelope(t, offset, offset + 0.01, amp, offset + dur);
                    value += wave * env;
                }
                *sample = value as f32;
            }
        }
        SfxKind::BreakingNews => {
            // Short original broadcast stinger (low pulse + rising brass triad).
            let notes = [
                (293.66f64, 0.0f64, 0.14f64, 0.12f64),
                (440.00, 0.14, 0.14, 0.12),
                (587.33, 0.28, 0.18, 0.13),
                (440.00, 0.48, 0.34, 0.11),
            ];
            for (i, sample) in out.iter_mut().enumerate() {
                let t = i as f64 / sr;
                let mut value = 0.0;
                for (freq, offset, dur, amp) in notes {
                    if t < offset || t > offset + dur + 0.02 {
                        continue;
                    }
                    let local = t - offset;
                    let phase = TAU * freq * local;
                    let wave =
                        phase.sin() + 0.28 * (2.0 * phase).sin() + 0.12 * (3.0 * phase).sin();
                    let env = envelope(t, offset, offset + 0.012, amp, offset + dur);
                    value += wave * env;
                }
                *sample = value.clamp(-0.95, 0.95) as f32;
            }
        }
    }
    render_master(&mut out, sample_rate);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::war::{CampaignDirective, ForceCommit, ReinforcementPriority, WarFront, WarPhase};

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0f32, |acc, s| acc.max(s.abs()))
    }

    fn rms(samples: &[f32]) -> f32 {
        let sum: f64 = samples.iter().map(|s| (*s as f64) * (*s as f64)).sum();
        (sum / samples.len().max(1) as f64).sqrt() as f32
    }

    fn min_window_rms(samples: &[f32], window: usize) -> f32 {
        samples
            .chunks_exact(window)
            .map(rms)
            .fold(f32::INFINITY, f32::min)
    }

    fn assert_loop_seamless(samples: &[f32], label: &str) {
        let n = samples.len();
        let seam = (samples[0] - samples[n - 1]).abs();
        assert!(seam < 0.02, "{label} loop seam jump {seam}");
        let local = 4096.min(n / 2);
        let local_max = samples[..local]
            .windows(2)
            .chain(samples[n - local..].windows(2))
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max);
        assert!(
            seam <= local_max.max(1e-4) * 1.25 + 1e-4,
            "{label} seam {seam} exceeds local sample slope {local_max}"
        );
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
    }

    #[test]
    fn new_stingers_have_durations_determinism_and_distinct_waveforms() {
        let expected = [
            (SfxKind::LawPassed, 20_160usize),
            (SfxKind::LawRejected, 17_280),
            (SfxKind::TreatySigned, 24_960),
            (SfxKind::Scandal, 14_400),
            (SfxKind::CriticalAlert, 29_760),
            (SfxKind::BreakingNews, 40_800),
        ];
        let mut clips: Vec<(SfxKind, Vec<f32>)> = Vec::new();
        for (kind, len) in expected {
            let clip = synth_sfx(kind);
            assert_eq!(clip.len(), len, "{kind:?} length");
            assert_eq!(clip, synth_sfx(kind), "{kind:?} not deterministic");
            let seconds = clip.len() as f32 / SAMPLE_RATE as f32;
            assert!(
                (seconds - kind.seconds()).abs() < 0.001,
                "{kind:?} seconds mismatch: {seconds} vs {}",
                kind.seconds()
            );
            assert!(rms(&clip) > 0.002, "{kind:?} too quiet");
            for existing in &clips {
                assert_ne!(
                    &existing.1, &clip,
                    "{kind:?} must differ from {:?}",
                    existing.0
                );
            }
            clips.push((kind, clip));
        }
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
    fn music_grid_is_96_seconds_at_80_bpm() {
        let timing = MusicTiming::new(SAMPLE_RATE);
        assert_eq!(timing.loop_samples, 4_608_000);
        assert_eq!(timing.xfade_samples, 36_000);
        assert_eq!(timing.total_samples, 4_644_000);
        assert!((timing.beat_secs - 0.75).abs() < 1e-12);
        assert!((timing.bar_secs - 3.0).abs() < 1e-12);
        assert_eq!(PROGRESSION.len(), 8);
        assert_eq!(MUSIC_BARS * MUSIC_BEATS_PER_BAR, 128);
        let seconds = timing.loop_samples as f64 / SAMPLE_RATE as f64;
        assert!((seconds - MUSIC_LOOP_SECONDS).abs() < 1e-12);
    }

    #[test]
    fn music_stems_are_bounded_seamless_and_distinct() {
        let base = synth_music_base(SAMPLE_RATE);
        let tension = synth_music_tension(SAMPLE_RATE);
        assert_eq!(base.len(), 4_608_000);
        assert_eq!(tension.len(), 4_608_000);
        for (label, clip, expected_peak) in [
            ("base", &base, MUSIC_BASE_PEAK as f32),
            ("tension", &tension, MUSIC_TENSION_PEAK as f32),
        ] {
            assert!(clip.iter().all(|s| s.is_finite()), "{label} non-finite");
            let p = peak(clip);
            assert!((p - expected_peak).abs() < 0.02, "{label} peak {p}");
            assert!(p < 0.9, "{label} too hot: {p}");
            let level = rms(clip);
            assert!((0.03..0.35).contains(&level), "{label} rms {level}");
            let quietest = min_window_rms(clip, SAMPLE_RATE as usize);
            assert!(quietest > 0.005, "{label} has a silent second: {quietest}");
            assert_loop_seamless(clip, label);
        }

        // The tension stem must be a different, non-empty layer, not a copy.
        let n = base.len();
        let (mut dot, mut aa, mut bb, mut diff_sum) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for i in 0..n {
            let a = base[i] as f64;
            let b = tension[i] as f64;
            dot += a * b;
            aa += a * a;
            bb += b * b;
            diff_sum += (a - b) * (a - b);
        }
        let corr = dot / (aa * bb).sqrt();
        let diff_rms = (diff_sum / n as f64).sqrt() as f32;
        assert!(corr.abs() < 0.5, "tension too correlated with base: {corr}");
        assert!(
            diff_rms > 0.4 * rms(&tension),
            "tension not distinct enough: {diff_rms}"
        );
    }

    #[test]
    fn music_stems_are_deterministic() {
        assert_eq!(
            synth_music_base(SAMPLE_RATE),
            synth_music_base(SAMPLE_RATE),
            "base score synthesis must be deterministic"
        );
        assert_eq!(
            synth_music_tension(SAMPLE_RATE),
            synth_music_tension(SAMPLE_RATE),
            "tension stem synthesis must be deterministic"
        );
    }

    fn war_front(capitulated: bool) -> WarFront {
        WarFront {
            attacker: "ITA".into(),
            defender: "FRA".into(),
            start_day: 0,
            intensity: 40.0,
            attacker_progress: 0.4,
            attacker_commit: ForceCommit {
                land: 1.0,
                air: 0.5,
                sea: 0.2,
            },
            defender_commit: ForceCommit {
                land: 1.0,
                air: 0.5,
                sea: 0.2,
            },
            attacker_directive: CampaignDirective::default(),
            defender_directive: CampaignDirective::default(),
            attacker_priority: ReinforcementPriority::default(),
            defender_priority: ReinforcementPriority::default(),
            phase: if capitulated {
                WarPhase::Capitulated
            } else {
                WarPhase::Fighting
            },
            capitulated,
            winner: String::new(),
            loser: String::new(),
            allies: Vec::new(),
            capitulated_day: None,
            log: Default::default(),
        }
    }

    #[test]
    fn music_mix_tracks_phase_war_crisis_and_glides_smoothly() {
        assert!(music_base_presence(PlayPhase::Running) > music_base_presence(PlayPhase::Menu));
        assert_eq!(tension_intensity(PlayPhase::Menu, true, true), 0.0);
        assert_eq!(tension_intensity(PlayPhase::Running, false, false), 0.0);
        let war = tension_intensity(PlayPhase::Running, true, false);
        let crisis = tension_intensity(PlayPhase::Running, false, true);
        let both = tension_intensity(PlayPhase::Running, true, true);
        assert!(war > 0.5 && crisis > war && both > crisis && both <= 1.0);

        let peace = ActiveWars::with_fronts(Vec::new());
        assert!(!active_war(&peace));
        let ended = ActiveWars::with_fronts(vec![war_front(true)]);
        assert!(!active_war(&ended));
        let fighting = ActiveWars::with_fronts(vec![war_front(true), war_front(false)]);
        assert!(active_war(&fighting));

        // Smooth glide: zero/non-finite dt holds, non-finite target ignored.
        assert_eq!(smooth_towards(0.2, 0.8, 0.0, 1.0), 0.2);
        assert_eq!(smooth_towards(0.2, 0.8, f32::NAN, 1.0), 0.2);
        assert_eq!(smooth_towards(0.2, f32::NAN, 0.016, 1.0), 0.2);
        assert_eq!(smooth_towards(0.2, 0.8, 0.016, 0.0), 0.8);

        let mut mix = MusicMixState {
            base: MENU_MUSIC_PRESENCE,
            tension: 0.0,
        };
        advance_music_mix(&mut mix, GAME_MUSIC_PRESENCE, 1.0, 0.25);
        assert!(mix.base > MENU_MUSIC_PRESENCE && mix.base < GAME_MUSIC_PRESENCE);
        assert!(mix.tension > 0.0 && mix.tension < 1.0);

        // Attack is faster than release (different time constants).
        let mut attack = MusicMixState {
            base: 1.0,
            tension: 0.0,
        };
        let mut release = MusicMixState {
            base: 1.0,
            tension: 1.0,
        };
        advance_music_mix(&mut attack, 1.0, 1.0, 1.0);
        advance_music_mix(&mut release, 1.0, 0.0, 1.0);
        assert!(
            attack.tension > 1.0 - release.tension,
            "attack should be faster than release"
        );

        // Many frames converge to targets and stay bounded.
        for _ in 0..600 {
            advance_music_mix(&mut mix, GAME_MUSIC_PRESENCE, 1.0, 0.1);
        }
        assert!((mix.base - GAME_MUSIC_PRESENCE).abs() < 1e-3);
        assert!((mix.tension - 1.0).abs() < 1e-3);

        // Worst-case headroom at full settings: base + capped tension < 1.0.
        let loudest = drone_bus_volume(&AudioSettings {
            muted: false,
            master_volume: 1.0,
            music_volume: 1.0,
            sfx_volume: 1.0,
        });
        let combined =
            loudest * (MUSIC_BASE_PEAK as f32 + MUSIC_TENSION_MAX_MIX * MUSIC_TENSION_PEAK as f32);
        assert!((combined - 0.8475).abs() < 1e-3, "combined peak {combined}");
        assert!(combined < 1.0, "music stems would clip at max volume");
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

    /// App with the two detectors only; `SfxRequests` is never drained, so it
    /// lists every stinger asked for.
    fn stinger_app(nation: NationEconomy) -> App {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_resource::<crate::economy::PlayerNation>()
            .insert_state(PlayPhase::Running)
            .init_resource::<GameClock>()
            .init_resource::<crate::campaign::CampaignState>()
            .init_resource::<EventState>()
            .init_resource::<SfxRequests>()
            .add_systems(
                Update,
                (detect_crisis_alert, detect_politics_stingers)
                    .run_if(in_state(PlayPhase::Running)),
            );
        // The test player lives on this thread only.
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        });
        app.world_mut().spawn(nation);
        app.update();
        app
    }

    fn asked(app: &App) -> Vec<SfxKind> {
        app.world()
            .resource::<SfxRequests>()
            .0
            .iter()
            .map(|request| match request {
                SfxRequest::Play(kind) | SfxRequest::Delayed { kind, .. } => *kind,
            })
            .collect()
    }

    fn set_nation(app: &mut App, day: u32, nation: &NationEconomy) {
        app.world_mut().resource_mut::<GameClock>().day = day;
        let mut query = app.world_mut().query::<&mut NationEconomy>();
        *query.single_mut(app.world_mut()).expect("player") = nation.clone();
        for _ in 0..3 {
            app.update();
        }
    }

    #[test]
    fn a_vote_plays_its_own_stinger_exactly_once() {
        use crate::{nexus::ScenarioId, sim::harness::Run};
        for (passes, expected) in [(true, SfxKind::LawPassed), (false, SfxKind::LawRejected)] {
            let mut run = Run::new("380", ScenarioId::Sandbox2026, 7);
            let italy = run
                .nations
                .iter_mut()
                .find(|nation| nation.iso_num == "380")
                .expect("Italy");
            crate::laws::introduce_bill(italy, true, "anti_corruption_digital", true, 0)
                .expect("bill");
            for party in &mut italy.parties {
                party.in_coalition = passes;
                if !passes {
                    party.econ_axis = 1.0;
                    party.social_axis = 1.0;
                    party.green_axis = -1.0;
                }
            }
            let mut app = stinger_app(run.player().clone());
            let mut votes = Vec::new();
            for _ in 0..90 {
                run.advance(1);
                set_nation(&mut app, run.clock.day, run.player());
                votes = asked(&app)
                    .into_iter()
                    .filter(|kind| matches!(kind, SfxKind::LawPassed | SfxKind::LawRejected))
                    .collect();
            }
            assert_eq!(run.player().has_law("anti_corruption_digital"), passes);
            assert_eq!(votes, vec![expected]);
        }
    }

    #[test]
    fn a_new_scandal_plays_once_and_loading_a_game_stays_silent() {
        let calm = crate::economy::economy_for("380").expect("Italy");
        let mut hit = calm.clone();
        let ministers: Vec<usize> = (0..hit.politicians.len())
            .filter(|index| hit.politicians[*index].ministry.is_some())
            .take(2)
            .collect();
        hit.politicians[ministers[0]].in_scandal = true;
        let mut both = hit.clone();
        both.politicians[ministers[1]].in_scandal = true;

        let mut app = stinger_app(calm.clone());
        set_nation(&mut app, 100, &calm);
        set_nation(&mut app, 101, &hit);
        assert_eq!(asked(&app), vec![SfxKind::Scandal]);
        set_nation(&mut app, 102, &both);
        assert_eq!(asked(&app).len(), 2);
        // One of the two is solved: no news, no sound.
        set_nation(&mut app, 103, &hit);
        set_nation(&mut app, 104, &calm);
        assert_eq!(asked(&app).len(), 2);
        // An older save, a much later one and a new game start from their state.
        set_nation(&mut app, 50, &hit);
        set_nation(&mut app, 60, &calm);
        set_nation(&mut app, 600, &hit);
        app.world_mut()
            .resource_mut::<NextState<PlayPhase>>()
            .set(PlayPhase::Menu);
        set_nation(&mut app, 600, &calm);
        app.world_mut()
            .resource_mut::<NextState<PlayPhase>>()
            .set(PlayPhase::Running);
        set_nation(&mut app, 600, &hit);
        assert_eq!(asked(&app).len(), 2);
    }

    #[test]
    fn a_bill_dropped_without_a_vote_is_silent() {
        let mut nation = crate::economy::economy_for("380").expect("Italy");
        let before = nation.clone();
        crate::laws::introduce_bill(&mut nation, true, "anti_corruption_digital", false, 10)
            .expect("bill");
        // Lost office.
        let mut watch = PoliticsWatch::new(&nation, 10);
        assert_eq!(watch.update(&before, false, 11), (None, None));
        // Same-day save loaded from before the proposal.
        let mut watch = PoliticsWatch::new(&nation, 10);
        assert_eq!(watch.update(&before, true, 10), (None, None));
    }

    #[test]
    fn a_crisis_plays_the_critical_alert_exactly_once() {
        let mut app = stinger_app(crate::economy::economy_for("380").expect("Italy"));
        assert!(asked(&app).is_empty());
        let pending = crate::events::PendingEvent {
            template_id: "test".into(),
            title: "Crisi".into(),
            description: String::new(),
            opposition: false,
            choices: Vec::new(),
        };
        app.world_mut().resource_mut::<EventState>().pending = Some(pending);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(asked(&app), vec![SfxKind::CriticalAlert]);
        app.world_mut().resource_mut::<EventState>().pending = None;
        app.update();
        assert_eq!(asked(&app).len(), 1);
    }
}
