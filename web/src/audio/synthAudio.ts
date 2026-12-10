import type { AudioEvent } from "../wasmBridge";

const PENTA = [293.66, 349.23, 392, 440, 523.25, 587.33, 698.46, 783.99, 880, 1046.50, 1174.66];
const MIDI = (note: number): number => 440 * 2 ** ((note - 69) / 12);
const BASS = [38, 38, 41, 43, 33, 38, 41, 33]; // D2–D2–F2–G2, with A1 turnaround.
const LEAD = [62, 69, 65, 72, 69, 65, 67, 64, 65, 72, 69, 74, 69, 65, 64, 57];
const STEP = 60 / 124 / 4;
const LOOKAHEAD = 0.100;
const MAX_VOICES = 32;
const SFX_VOICES = 25; // Leave room for kick, hat, bass and melody during a large cascade.
const CURVE_FLOOR = 0.0001;

type Envelope = [dur: number, peak: number, start: number];

/** Real-time synthesis only: twelve-byte sim events feed SFX; the score uses AudioContext time. */
export class SynthAudio {
  private ctx: AudioContext | null = null;
  private master!: GainNode;
  private sfx!: GainNode;
  private music!: GainNode;
  private lowpass!: BiquadFilterNode;
  private scoreBuses!: [GainNode, GainNode, GainNode];
  private sharedNoise!: AudioBuffer;
  private activeVoices = 0;
  private nextStep = 0;
  private beatStep = 0;
  private mixFlags = -1;
  private readonly recent = new Float64Array(13).fill(-Infinity);
  private masterVolume = .78;
  private musicVolume = .52;
  private muted = false;

  unlock(): void {
    if (this.ctx) {
      if (this.ctx.state === "suspended") void this.ctx.resume().catch(() => {});
      return;
    }
    const AC = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AC) return;
    this.ctx = new AC();
    const ctx = this.ctx;

    const comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -13; comp.knee.value = 18; comp.ratio.value = 8;
    comp.attack.value = .003; comp.release.value = .12;
    this.master = ctx.createGain();
    this.master.gain.value = this.muted ? 0 : this.masterVolume * .72;
    comp.connect(this.master).connect(ctx.destination);
    this.sfx = ctx.createGain(); this.sfx.gain.value = .70; this.sfx.connect(comp);
    this.music = ctx.createGain(); this.music.gain.value = this.musicVolume * .66; this.music.connect(comp);
    this.lowpass = ctx.createBiquadFilter(); this.lowpass.type = "lowpass";
    this.lowpass.frequency.value = 350; this.lowpass.Q.value = .55; this.lowpass.connect(this.music);
    this.scoreBuses = [ctx.createGain(),ctx.createGain(),ctx.createGain()];
    for (const [i, bus] of this.scoreBuses.entries()) {
      bus.gain.value = i === 0 ? .56 : 0;
      bus.connect(this.lowpass);
    }

    this.sharedNoise = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * .58), ctx.sampleRate);
    const data = this.sharedNoise.getChannelData(0);
    let s = 0x71ad402b;
    for (let i = 0; i < data.length; i++) {
      s ^= s << 13; s ^= s >>> 17; s ^= s << 5;
      data[i] = (s >>> 0) / 2147483648 - 1;
    }
    if (ctx.state === "suspended") void ctx.resume().catch(() => {});
  }

  setMuted(muted: boolean): void { this.muted = muted; this.updateMaster(); }
  toggleMuted(): boolean { this.setMuted(!this.muted); return this.muted; }
  get isMuted(): boolean { return this.muted; }
  setMaster(volume: number): void { this.masterVolume = volume; this.updateMaster(); }
  setMusic(volume: number): void {
    this.musicVolume = volume;
    if (this.ctx) this.music.gain.setTargetAtTime(volume * .66, this.ctx.currentTime, .048);
  }
  private updateMaster(): void {
    if (this.ctx) this.master.gain.setTargetAtTime(this.muted ? 0 : this.masterVolume * .72, this.ctx.currentTime, .036);
  }

  updateScore(act: number, multiplier: number, subdued: boolean): void {
    const ctx = this.ctx;
    if (!ctx || ctx.state !== "running") return;
    const t = ctx.currentTime;
    const drive = act >= 2 || multiplier >= 8;
    const overclock = act >= 3 || multiplier >= 20;
    const flags = Number(subdued) + 2 * Number(drive) + 4 * Number(overclock);
    if (this.mixFlags !== flags) {
      this.mixFlags = flags;
      this.lowpass.frequency.setTargetAtTime(subdued ? 350 : 9300, t, .13);
      this.scoreBuses[0].gain.setTargetAtTime(subdued ? .43 : .80, t, .18);
      this.scoreBuses[1].gain.setTargetAtTime(drive ? (subdued ? .27 : .84) : 0, t, .24);
      this.scoreBuses[2].gain.setTargetAtTime(overclock ? (subdued ? .18 : .72) : 0, t, .34);
    }
    // Resume after animation throttling without queuing a burst of missed notes.
    if (this.nextStep < t) this.nextStep = t + .012;
    for (let i = 0; i < 4 && this.nextStep < t + LOOKAHEAD; i++) {
      this.scheduleBeat(this.beatStep, this.nextStep, drive, overclock);
      this.beatStep = (this.beatStep + 1) % 64;
      this.nextStep += STEP;
    }
  }

  private scheduleBeat(step: number, t: number, drive: boolean, overclock: boolean): void {
    const [bass, percussion, melody] = this.scoreBuses;
    const pos = step % 16;
    const note = MIDI(BASS[Math.floor(step / 8)]);
    const pulse = pos % 4 === 0 ? .27 : pos % 2 === 0 ? .19 : .12;
    this.tone(bass, "triangle", note, note * .995, [STEP * .93, pulse, t], 0, true, 490);
    if (drive && pos % 4 === 0) this.tone(percussion,"sine",138,42,[.22,.36,t],0,true);
    if (drive && pos % 4 === 2) this.noise(percussion,8600,6400,[.058,.096,t],pos % 8 === 2 ? -.36 : .36,true);
    if (overclock && [0,3,6,9,12,14].includes(pos)) {
      const f = MIDI(LEAD[(Math.floor(step / 4) + pos) % LEAD.length]);
      this.tone(melody,"triangle",f,f*.998,[.24,.14,t],pos % 2 === 0 ? -.28 : .28,true,2300);
    }
  }

  dispatch(events: AudioEvent[], count: number): void {
    if (this.muted || !this.ctx || this.ctx.state !== "running") return;
    const t = this.ctx.currentTime;
    for (let i = 0; i < count; i++) {
      const ev = events[i];
      if (ev.kind <= 7) {
        if (t - this.recent[ev.kind] < .035) continue;
        this.recent[ev.kind] = t;
      }
      this.playOne(ev,t);
    }
  }

  private playOne(ev: AudioEvent,t: number): void {
    const sfx = this.sfx;
    switch (ev.kind) {
      case 1: this.tone(sfx,"triangle",720,260,[.045,.077,t],ev.param1); break;
      case 3: this.tone(sfx,"triangle",320,114,[.073,.12,t],ev.param1); break;
      case 4: {
        const f = PENTA[Math.floor(ev.param0) % PENTA.length];
        this.tone(sfx,"sine",f,f*1.01,[.10,.095,t]);
        break;
      }
      case 5:
        this.tone(sfx,"sine",132,42,[.21,.32,t],ev.param1);
        this.noise(sfx,460,4100,[.21,.19,t],ev.param1);
        break;
      case 6: {
        const hop = Math.floor(ev.param0);
        const f = PENTA[Math.min(hop,PENTA.length-1)];
        const amp = .14 + .27 * (ev.param0-hop);
        this.tone(sfx,"sine",f,f*1.005,[.24,amp,t],ev.param1);
        this.tone(sfx,"triangle",f*2.76,f*2.72,[.12,amp*.28,t],ev.param1);
        if (hop === 0) this.tone(sfx,"sine",78,28,[.25,.28,t],ev.param1);
        break;
      }
      case 13: {
        const stretch = Math.min(1.55, Math.max(1, ev.param0));
        this.tone(sfx,"sine",65,134,[.31,.28,t],ev.param1);
        this.tone(sfx,"triangle",236 * stretch,53,[.23,.14,t+.026],ev.param1,false,940);
        break;
      }
      case 7: this.tone(sfx,"sine",1420,1860,[.042,.095,t]); break;
      case 8: this.tone(sfx,"sawtooth",120,32,[.26,.36,t],0,false,1150); break;
      case 9:
        [587.33,698.46,880].forEach((f,i) => this.tone(sfx,"triangle",f,f,[.24,.16,t+i*.06]));
        break;
      case 10:
      case 11:
      case 12: {
        const pan = ev.kind === 10 ? 0 : ev.param1;
        this.tone(sfx,"sine",103,25,[.46,.52,t],pan);
        this.noise(sfx,2600,220,[.43,.34,t],pan);
        this.tone(sfx,"triangle",ev.kind === 12 ? 698 : 880,1174.66,[.37,.18,t+.036],pan);
        break;
      }
    }
  }

  private tone(bus: GainNode, type: OscillatorType, f0: number, f1: number,
    envelope: Envelope, pan = 0, score = false, cutoff = 0): void {
    if (this.activeVoices >= (score ? MAX_VOICES : SFX_VOICES)) return;
    const ctx = this.ctx!;
    const osc = ctx.createOscillator();
    const [duration, , t] = envelope;
    osc.type = type;
    osc.frequency.setValueAtTime(f0,t);
    osc.frequency.exponentialRampToValueAtTime(Math.max(20,f1),t+duration);
    const filter = cutoff ? ctx.createBiquadFilter() : null;
    if (filter) { filter.type = "lowpass"; filter.frequency.value = cutoff; }
    this.voice(osc,bus,envelope,pan,filter);
  }

  private noise(bus: GainNode, f0: number, f1: number, envelope: Envelope, pan: number, score = false): void {
    if (this.activeVoices >= (score ? MAX_VOICES : SFX_VOICES)) return;
    const ctx = this.ctx!;
    const source = ctx.createBufferSource(); source.buffer = this.sharedNoise;
    const filter = ctx.createBiquadFilter(); filter.type = "bandpass"; filter.Q.value = score ? 1.5 : .85;
    const [duration, , t] = envelope;
    filter.frequency.setValueAtTime(f0,t);
    filter.frequency.exponentialRampToValueAtTime(f1,t+duration);
    this.voice(source,bus,envelope,pan,filter);
  }

  private voice(source: AudioScheduledSourceNode, bus: GainNode, [duration, peak, t]: Envelope,
    pan: number, filter: BiquadFilterNode | null): void {
    const ctx = this.ctx!;
    const gain = ctx.createGain();
    gain.gain.value = 0;
    gain.gain.setValueAtTime(0,t);
    gain.gain.linearRampToValueAtTime(peak,t+.005);
    gain.gain.exponentialRampToValueAtTime(CURVE_FLOOR,t+duration-.004);
    gain.gain.linearRampToValueAtTime(0,t+duration);
    if (filter) source.connect(filter).connect(gain); else source.connect(gain);
    const stereo = pan !== 0 && typeof ctx.createStereoPanner === "function" ? ctx.createStereoPanner() : null;
    if (stereo) { stereo.pan.value = Math.max(-.9,Math.min(.9,pan)); gain.connect(stereo).connect(bus); }
    else gain.connect(bus);

    this.activeVoices++;
    source.onended = () => {
      source.disconnect(); filter?.disconnect(); gain.disconnect(); stereo?.disconnect();
      this.activeVoices--;
    };
    source.start(t);
    source.stop(t+duration+.005);
  }
}
