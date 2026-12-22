import { DEFAULT_SETTINGS, GameSettings } from './settings';

type AudioSettings = GameSettings['audio'];

interface AmbientNodes {
  masterBus: GainNode;
  musicBus: GainNode;
  sfxBus: GainNode;
  oscillators: OscillatorNode[];
  lfo: OscillatorNode;
}

class OfflineWarRoomAudioEngine {
  private ctx: AudioContext | null = null;
  private nodes: AmbientNodes | null = null;
  private settings: AudioSettings = { ...DEFAULT_SETTINGS.audio };
  private gestureListenersBound = false;
  private initialized = false;

  private getAudioContextCtor(): (new () => AudioContext) | null {
    if (typeof window === 'undefined') return null;
    const w = window as unknown as {
      AudioContext?: new () => AudioContext;
      webkitAudioContext?: new () => AudioContext;
    };
    return w.AudioContext ?? w.webkitAudioContext ?? null;
  }

  private ensureContext(): AudioContext | null {
    if (this.ctx) return this.ctx;
    const Ctor = this.getAudioContextCtor();
    if (!Ctor) return null;
    try {
      this.ctx = new Ctor();
      return this.ctx;
    } catch {
      return null;
    }
  }

  private buildGraph(ctx: AudioContext): AmbientNodes | null {
    if (this.nodes) return this.nodes;
    try {
      const masterBus = ctx.createGain();
      const musicBus = ctx.createGain();
      const sfxBus = ctx.createGain();

      // Gentle master limiter/soft lowpass to avoid harsh digital highs
      const masterTone = ctx.createBiquadFilter();
      masterTone.type = 'lowpass';
      masterTone.frequency.value = 6400;
      masterTone.Q.value = 0.5;

      const initialMaster = this.settings.muted
        ? 0
        : Math.max(0, Math.min(1, this.settings.masterVolume));
      const initialSfx = Math.max(0, Math.min(1, this.settings.sfxVolume));

      masterBus.gain.value = initialMaster;
      musicBus.gain.value = 0.0001; // Fade ambient drone in smoothly
      sfxBus.gain.value = initialSfx; // Keep first click / SFX immediately audible

      musicBus.connect(masterBus);
      sfxBus.connect(masterBus);
      masterBus.connect(masterTone);
      masterTone.connect(ctx.destination);

      // Warm understated grand-strategy war-room chord drone (D minor 9th open voicing)
      const droneFilter = ctx.createBiquadFilter();
      droneFilter.type = 'lowpass';
      droneFilter.frequency.value = 340;
      droneFilter.Q.value = 0.7;

      const droneShelf = ctx.createBiquadFilter();
      droneShelf.type = 'lowshelf';
      droneShelf.frequency.value = 130;
      droneShelf.gain.value = 2.5;

      const droneGain = ctx.createGain();
      droneGain.gain.value = 0.14; // Keeps ambience warm and unobtrusive

      droneFilter.connect(droneShelf);
      droneShelf.connect(droneGain);
      droneGain.connect(musicBus);

      // Slow breathing LFO modulating the warm low-pass filter cutoff
      const lfo = ctx.createOscillator();
      const lfoDepth = ctx.createGain();
      lfo.type = 'sine';
      lfo.frequency.value = 0.065; // ~15s gentle sweep
      lfoDepth.gain.value = 95;
      lfo.connect(lfoDepth);
      lfoDepth.connect(droneFilter.frequency);

      const voices: Array<{ freq: number; type: OscillatorType; gain: number; detune: number }> = [
        { freq: 73.42, type: 'sine', gain: 0.42, detune: -2 }, // D2 foundation
        { freq: 110.0, type: 'triangle', gain: 0.24, detune: 3 }, // A2 fifth
        { freq: 146.83, type: 'sine', gain: 0.22, detune: -4 }, // D3 octave
        { freq: 174.61, type: 'triangle', gain: 0.13, detune: 5 }, // F3 minor third
        { freq: 164.81, type: 'sine', gain: 0.1, detune: -5 }, // E3 subtle 9th tension
      ];

      const oscillators: OscillatorNode[] = [];
      for (const v of voices) {
        const osc = ctx.createOscillator();
        const vGain = ctx.createGain();
        osc.type = v.type;
        osc.frequency.value = v.freq;
        osc.detune.value = v.detune;
        vGain.gain.value = v.gain;
        osc.connect(vGain);
        vGain.connect(droneFilter);
        osc.start();
        oscillators.push(osc);
      }
      lfo.start();

      this.nodes = { masterBus, musicBus, sfxBus, oscillators, lfo };
      this.initialized = true;
      this.applyGainsSmooth(0.45);
      return this.nodes;
    } catch {
      return null;
    }
  }

  private applyGainsSmooth(timeConstant = 0.08): void {
    if (!this.ctx || !this.nodes) return;
    const now = this.ctx.currentTime;
    const masterTarget = this.settings.muted ? 0 : Math.max(0, Math.min(1, this.settings.masterVolume));
    const musicTarget = Math.max(0, Math.min(1, this.settings.musicVolume));
    const sfxTarget = Math.max(0, Math.min(1, this.settings.sfxVolume));

    try {
      this.nodes.masterBus.gain.cancelScheduledValues(now);
      this.nodes.musicBus.gain.cancelScheduledValues(now);
      this.nodes.sfxBus.gain.cancelScheduledValues(now);

      this.nodes.masterBus.gain.setTargetAtTime(masterTarget, now, timeConstant);
      this.nodes.musicBus.gain.setTargetAtTime(musicTarget, now, timeConstant);
      this.nodes.sfxBus.gain.setTargetAtTime(sfxTarget, now, timeConstant);
    } catch {
      // Ignore scheduling errors if context is closing
    }
  }

  public bindGestureUnlock(): void {
    if (this.gestureListenersBound || typeof window === 'undefined') return;
    this.gestureListenersBound = true;

    const unlock = () => {
      this.unlock();
      if (this.ctx && this.ctx.state === 'running') {
        window.removeEventListener('pointerdown', unlock, true);
        window.removeEventListener('keydown', unlock, true);
      }
    };

    window.addEventListener('pointerdown', unlock, true);
    window.addEventListener('keydown', unlock, true);
  }

  public unlock(): void {
    const ctx = this.ensureContext();
    if (!ctx) return;

    if (!this.initialized) {
      this.buildGraph(ctx);
    }

    if (ctx.state === 'suspended') {
      ctx.resume().then(() => {
        this.applyGainsSmooth(0.15);
      }).catch(() => {
        // Autoplay restriction still active; will retry on next gesture
      });
    } else {
      this.applyGainsSmooth(0.08);
    }
  }

  public updateSettings(audio: AudioSettings): void {
    this.settings = { ...audio };
    if (this.ctx && this.nodes) {
      this.applyGainsSmooth(0.06);
    }
  }

  private getSfxReady(): { ctx: AudioContext; sfxBus: GainNode } | null {
    if (this.settings.muted) return null;
    if (this.settings.masterVolume <= 0.001 || this.settings.sfxVolume <= 0.001) return null;

    const ctx = this.ensureContext();
    if (!ctx) return null;
    const nodes = this.nodes ?? this.buildGraph(ctx);
    if (!nodes) return null;

    if (ctx.state === 'suspended') {
      ctx.resume().catch(() => {
        // Ignore if not yet inside a user gesture
      });
    }
    this.applyGainsSmooth(0.05);
    return { ctx, sfxBus: nodes.sfxBus };
  }

  public playUiClick(): void {
    const ready = this.getSfxReady();
    if (!ready) return;
    const { ctx, sfxBus } = ready;
    try {
      const now = ctx.currentTime;
      const osc = ctx.createOscillator();
      const filter = ctx.createBiquadFilter();
      const env = ctx.createGain();

      osc.type = 'triangle';
      osc.frequency.setValueAtTime(540, now);
      osc.frequency.exponentialRampToValueAtTime(340, now + 0.038);

      filter.type = 'lowpass';
      filter.frequency.value = 1800;

      env.gain.setValueAtTime(0.0001, now);
      env.gain.linearRampToValueAtTime(0.14, now + 0.004);
      env.gain.exponentialRampToValueAtTime(0.0001, now + 0.042);

      osc.connect(filter);
      filter.connect(env);
      env.connect(sfxBus);

      osc.start(now);
      osc.stop(now + 0.048);
    } catch {
      // Ignore audio synthesis failure
    }
  }

  public playNationSelect(): void {
    const ready = this.getSfxReady();
    if (!ready) return;
    const { ctx, sfxBus } = ready;
    try {
      const now = ctx.currentTime;
      const freqs = [329.63, 493.88]; // E4 + B4 warm diplomatic fifth
      freqs.forEach((freq, idx) => {
        const start = now + idx * 0.022;
        const osc = ctx.createOscillator();
        const env = ctx.createGain();
        osc.type = idx === 0 ? 'triangle' : 'sine';
        osc.frequency.setValueAtTime(freq, start);
        osc.frequency.exponentialRampToValueAtTime(freq * 1.01, start + 0.09);

        env.gain.setValueAtTime(0.0001, start);
        env.gain.linearRampToValueAtTime(idx === 0 ? 0.13 : 0.09, start + 0.008);
        env.gain.exponentialRampToValueAtTime(0.0001, start + 0.11);

        osc.connect(env);
        env.connect(sfxBus);
        osc.start(start);
        osc.stop(start + 0.12);
      });
    } catch {
      // Ignore audio synthesis failure
    }
  }

  public playPauseToggle(willPause?: boolean): void {
    const ready = this.getSfxReady();
    if (!ready) return;
    const { ctx, sfxBus } = ready;
    try {
      const now = ctx.currentTime;
      const osc = ctx.createOscillator();
      const env = ctx.createGain();

      osc.type = 'sine';
      if (willPause === true) {
        osc.frequency.setValueAtTime(440, now);
        osc.frequency.exponentialRampToValueAtTime(293.66, now + 0.085);
      } else {
        osc.frequency.setValueAtTime(329.63, now);
        osc.frequency.exponentialRampToValueAtTime(440, now + 0.08);
      }

      env.gain.setValueAtTime(0.0001, now);
      env.gain.linearRampToValueAtTime(0.14, now + 0.007);
      env.gain.exponentialRampToValueAtTime(0.0001, now + 0.095);

      osc.connect(env);
      env.connect(sfxBus);
      osc.start(now);
      osc.stop(now + 0.105);
    } catch {
      // Ignore audio synthesis failure
    }
  }

  public playAlert(): void {
    const ready = this.getSfxReady();
    if (!ready) return;
    const { ctx, sfxBus } = ready;
    try {
      const now = ctx.currentTime;
      // Subtle war-room dispatch chime (D5 -> A4)
      const notes = [
        { freq: 587.33, offset: 0, dur: 0.14, amp: 0.14 },
        { freq: 440.0, offset: 0.11, dur: 0.24, amp: 0.13 },
      ];
      for (const n of notes) {
        const t0 = now + n.offset;
        const osc = ctx.createOscillator();
        const overtone = ctx.createOscillator();
        const env = ctx.createGain();

        osc.type = 'triangle';
        osc.frequency.setValueAtTime(n.freq, t0);

        overtone.type = 'sine';
        overtone.frequency.setValueAtTime(n.freq * 1.5, t0);

        const overtoneGain = ctx.createGain();
        overtoneGain.gain.value = 0.25;

        env.gain.setValueAtTime(0.0001, t0);
        env.gain.linearRampToValueAtTime(n.amp, t0 + 0.01);
        env.gain.exponentialRampToValueAtTime(0.0001, t0 + n.dur);

        osc.connect(env);
        overtone.connect(overtoneGain);
        overtoneGain.connect(env);
        env.connect(sfxBus);

        osc.start(t0);
        overtone.start(t0);
        osc.stop(t0 + n.dur + 0.02);
        overtone.stop(t0 + n.dur + 0.02);
      }
    } catch {
      // Ignore audio synthesis failure
    }
  }

  public playTestSound(): void {
    this.unlock();
    this.playNationSelect();
    if (typeof window !== 'undefined') {
      window.setTimeout(() => {
        this.playAlert();
      }, 150);
    }
  }
}

export const audioEngine = new OfflineWarRoomAudioEngine();

export function initAudioEngine(settings: AudioSettings): void {
  audioEngine.updateSettings(settings);
  audioEngine.bindGestureUnlock();
}

export function applyAudioSettings(settings: AudioSettings): void {
  audioEngine.updateSettings(settings);
}

export function unlockAudioEngine(): void {
  audioEngine.unlock();
}

export function playUiClick(): void {
  audioEngine.playUiClick();
}

export function playNationSelect(): void {
  audioEngine.playNationSelect();
}

export function playPauseToggle(willPause?: boolean): void {
  audioEngine.playPauseToggle(willPause);
}

export function playAlert(): void {
  audioEngine.playAlert();
}

export function playTestSound(): void {
  audioEngine.playTestSound();
}
