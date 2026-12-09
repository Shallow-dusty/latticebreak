import type { AudioEvent } from "../wasmBridge";

/**
 * Zero-asset procedural Web Audio API synthesizer:
 *   - 3 buses (SFX / Harmonic Arp / Sub) routed into shared DynamicsCompressorNode + 0.72 cap
 *   - 32-voice cap with 35ms same-kind retrigger guard (prevents buzz/clipping at 1000 kills/s)
 *   - Strict zero-start / zero-end envelopes (No-Click Rule)
 *   - D-Minor Pentatonic ascending crystal chime for Chain Detonation wavefront hops!
 */

const PENTATONIC_HZ = [
  293.66, // D4
  349.23, // F4
  392.00, // G4
  440.00, // A4
  523.25, // C5
  587.33, // D5
  698.46, // F5
  783.99, // G5
  880.00, // A5
  1046.50, // C6
  1174.66, // D6
];

export class SynthAudio {
  private ctx: AudioContext | null = null;
  private sfxBus!: GainNode;
  private arpBus!: GainNode;
  private subBus!: GainNode;
  private activeVoices = 0;
  private readonly maxVoices = 32;
  private readonly lastTriggerMs = new Map<number, number>();
  private muted = false;

  unlock(): void {
    if (this.ctx) {
      if (this.ctx.state === "suspended") void this.ctx.resume();
      return;
    }
    const AC = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AC) return;
    const ctx = new AC();
    this.ctx = ctx;

    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -12;
    comp.knee.value = 18;
    comp.ratio.value = 8;
    comp.attack.value = 0.003;
    comp.release.value = 0.12;

    const master = ctx.createGain();
    master.gain.value = 0.72;
    comp.connect(master);
    master.connect(ctx.destination);

    this.sfxBus = ctx.createGain();
    this.sfxBus.gain.value = 0.55;
    this.sfxBus.connect(comp);

    this.arpBus = ctx.createGain();
    this.arpBus.gain.value = 0.72;
    this.arpBus.connect(comp);

    this.subBus = ctx.createGain();
    this.subBus.gain.value = 0.65;
    this.subBus.connect(comp);
  }

  setMuted(m: boolean): void {
    this.muted = m;
  }

  dispatch(events: AudioEvent[], count: number): void {
    if (this.muted || !this.ctx || this.ctx.state !== "running") return;
    const nowMs = performance.now();
    for (let i = 0; i < count; i++) {
      const ev = events[i];
      // 35ms retrigger guard on high-frequency events (WeaponFire, EnemyKill, ShardAbsorb)
      if (ev.kind <= 4) {
        const prev = this.lastTriggerMs.get(ev.kind) ?? 0;
        if (nowMs - prev < 35) continue;
        this.lastTriggerMs.set(ev.kind, nowMs);
      }
      this.playOne(ev);
    }
  }

  private playOne(ev: AudioEvent): void {
    if (!this.ctx || this.activeVoices >= this.maxVoices) return;
    const t = this.ctx.currentTime;

    switch (ev.kind) {
      case 1: // WeaponFire — crisp high-tech pulse
        this.tone(this.sfxBus, "triangle", 720, 260, 0.045, 0.08, t);
        break;
      case 3: // EnemyKill — short glassy crack
        this.tone(this.sfxBus, "sawtooth", 310, 110, 0.07, 0.11, t);
        break;
      case 4: { // ShardAbsorb — gentle pentatonic ping
        const idx = Math.floor(ev.param0) % PENTATONIC_HZ.length;
        this.tone(this.arpBus, "sine", PENTATONIC_HZ[idx], PENTATONIC_HZ[idx] * 1.01, 0.08, 0.09, t);
        break;
      }
      case 5: // PhaseSnap — kinetic warp whoosh + sub punch
        this.tone(this.subBus, "sine", 140, 42, 0.18, 0.32, t);
        this.tone(this.sfxBus, "triangle", 480, 960, 0.11, 0.16, t);
        break;
      case 6: { // ChainHop — signature ascending D-minor pentatonic crystal arpeggio!
        const hop = Math.min(Math.floor(ev.param0), PENTATONIC_HZ.length - 1);
        const f = PENTATONIC_HZ[hop];
        const amp = 0.14 + 0.12 * ev.param1;
        this.tone(this.arpBus, "sine", f, f * 1.005, 0.24, amp, t);
        this.tone(this.arpBus, "triangle", f * 2.76, f * 2.72, 0.12, amp * 0.28, t);
        if (hop === 0) {
          this.tone(this.subBus, "sine", 78, 28, 0.28, 0.42, t);
        }
        break;
      }
      case 7: // PlayerGraze — crisp metallic tick
        this.tone(this.sfxBus, "sine", 1420, 1860, 0.04, 0.1, t);
        break;
      case 8: // PlayerHurt — heavy low drop
        this.tone(this.subBus, "sawtooth", 120, 32, 0.26, 0.45, t);
        break;
      case 9: // LevelUp — D minor triad flourish
        this.tone(this.arpBus, "triangle", 587.33, 587.33, 0.22, 0.18, t);
        this.tone(this.arpBus, "triangle", 698.46, 698.46, 0.24, 0.18, t + 0.06);
        this.tone(this.arpBus, "triangle", 880.0, 880.0, 0.32, 0.2, t + 0.12);
        break;
      case 10: // BossBreak — monumental sub + high shimmer
        this.tone(this.subBus, "sine", 95, 24, 0.45, 0.55, t);
        this.tone(this.arpBus, "triangle", 880, 1174.66, 0.4, 0.22, t + 0.04);
        break;
    }
  }

  private tone(
    bus: GainNode,
    type: OscillatorType,
    f0: number,
    f1: number,
    dur: number,
    peakGain: number,
    t: number
  ): void {
    const ctx = this.ctx!;
    const osc = ctx.createOscillator();
    const g = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(f0, t);
    osc.frequency.exponentialRampToValueAtTime(Math.max(20, f1), t + dur);

    // Strict No-Click Rule: envelope starts at 0.0001 and finishes at 0.0001
    g.gain.setValueAtTime(0.0001, t);
    g.gain.linearRampToValueAtTime(peakGain, t + 0.004);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);

    osc.connect(g);
    g.connect(bus);
    this.activeVoices++;
    osc.start(t);
    osc.stop(t + dur + 0.01);
    window.setTimeout(() => {
      this.activeVoices = Math.max(0, this.activeVoices - 1);
    }, Math.ceil((dur + 0.02) * 1000));
  }
}
