/**
 * Zero-copy WebAssembly linear-memory bridge for `crates/sim-wasm`.
 * Strict binary match with `crates/sim-core/src/protocol.rs` (#[repr(C)]).
 */

export const ARENA_W = 1920;
export const ARENA_H = 1080;
export const FLOATS_PER_INSTANCE = 8; // 32 bytes

export interface HudSnapshot {
  tick: number;
  phase: number;
  act: number;
  level: number;
  hp: number;
  maxHp: number;
  xp: number;
  xpNext: number;
  score: number;
  multiplier: number;
  snapCooldownFrac: number;
  activeChainCount: number;
  maxChainRecord: number;
  armedShardCount: number;
  activeEnemies: number;
  activeShards: number;
  activeBullets: number;
  activeParticles: number;
  gpuInstanceCount: number;
  cameraShakeX: number;
  cameraShakeY: number;
  chromaAberration: number;
  hitstopTicks: number;
  bossHpFrac: number;
  bossShieldFrac: number;
  latticeMaxStrain: number;
}

export interface AudioEvent {
  kind: number;
  param0: number;
  param1: number;
}

export interface UpgradeChoice {
  itemId: number;
  kind: number;
  nextRank: number;
  synergyPartner: number;
  evolutionId: number;
}

interface RawWasmExports {
  memory: WebAssembly.Memory;
  sim_init(seedLo: number, seedHi: number, chassisId: number): void;
  sim_step(moveX: number, moveY: number, aimX: number, aimY: number, flags: number): void;
  sim_choose_upgrade(slotIdx: number): void;
  sim_enter_endless(): void;
  sim_build_bits(): number;
  sim_set_run_mode(mode: number): void;
  sim_contract_bits(): number;
  sim_pull_energy(): number;
  sim_debug_set_contract(id: number): void;
  sim_arena_event_bits(): number;
  sim_set_bot_mode(profile: number): void;
  sim_debug_jump_wave(act: number): void;
  sim_debug_spawn_shard_cluster(x: number, y: number, count: number): void;
  sim_instances_ptr(): number;
  sim_instances_len(): number;
  sim_lattice_verts_ptr(): number;
  sim_lattice_verts_len(): number;
  sim_hud_ptr(): number;
  sim_audio_events_ptr(): number;
  sim_audio_events_len(): number;
  sim_upgrade_choices_ptr(): number;
}

export class SimBridge {
  private readonly ex: RawWasmExports;
  private cachedBuffer: ArrayBuffer | null = null;
  private f32View!: Float32Array;
  private u32View!: Uint32Array;
  private hudScratch: HudSnapshot = {
    tick: 0, phase: 1, act: 1, level: 1, hp: 4, maxHp: 4, xp: 0, xpNext: 38,
    score: 0, multiplier: 1, snapCooldownFrac: 0, activeChainCount: 0,
    maxChainRecord: 0, armedShardCount: 0, activeEnemies: 0, activeShards: 0,
    activeBullets: 0, activeParticles: 0, gpuInstanceCount: 0,
    cameraShakeX: 0, cameraShakeY: 0, chromaAberration: 0, hitstopTicks: 0,
    bossHpFrac: -1, bossShieldFrac: 0, latticeMaxStrain: 0,
  };

  private constructor(exports: RawWasmExports) {
    this.ex = exports;
    this.ensureViews();
  }

  static async load(wasmUrl = "./wasm/latticebreak_sim.wasm"): Promise<SimBridge> {
    let instance: WebAssembly.Instance;
    if (typeof WebAssembly.instantiateStreaming === "function") {
      try {
        const res = await fetch(wasmUrl);
        const out = await WebAssembly.instantiateStreaming(res, {});
        instance = out.instance;
      } catch {
        // Fallback when host serves `.wasm` as application/octet-stream (known itch.io quirk!)
        const bytes = await (await fetch(wasmUrl)).arrayBuffer();
        const out = await WebAssembly.instantiate(bytes, {});
        instance = out.instance;
      }
    } else {
      const bytes = await (await fetch(wasmUrl)).arrayBuffer();
      const out = await WebAssembly.instantiate(bytes, {});
      instance = out.instance;
    }
    return new SimBridge(instance.exports as unknown as RawWasmExports);
  }

  private ensureViews(): void {
    const buf = this.ex.memory.buffer;
    if (buf !== this.cachedBuffer) {
      this.cachedBuffer = buf;
      this.f32View = new Float32Array(buf);
      this.u32View = new Uint32Array(buf);
    }
  }

  init(seed: number, chassisId = 0): void {
    this.ex.sim_init(seed >>> 0, Math.floor(seed / 0x100000000) >>> 0, chassisId >>> 0);
    this.ensureViews();
  }

  step(moveX: number, moveY: number, aimX: number, aimY: number, flags: number): void {
    this.ex.sim_step(moveX, moveY, aimX, aimY, flags >>> 0);
    this.ensureViews();
  }

  chooseUpgrade(slotIdx: number): void {
    this.ex.sim_choose_upgrade(slotIdx >>> 0);
  }

  enterEndless(): void {
    this.ex.sim_enter_endless();
  }

  readBuildBits(): number { return this.ex.sim_build_bits(); }
  setRunMode(mode: number): void { this.ex.sim_set_run_mode(mode); }
  readContractBits(): number { return this.ex.sim_contract_bits(); }
  readPullEnergy(): number { return this.ex.sim_pull_energy(); }
  debugSetContract(id: number): void { this.ex.sim_debug_set_contract(id); }

  readArenaEventBits(): number { return this.ex.sim_arena_event_bits(); }

  setBotMode(profile: number): void {
    this.ex.sim_set_bot_mode(profile >>> 0);
  }

  debugJumpWave(act: number): void {
    this.ex.sim_debug_jump_wave(act >>> 0);
  }

  debugSpawnShardCluster(x: number, y: number, count: number): void {
    this.ex.sim_debug_spawn_shard_cluster(x, y, count >>> 0);
  }

  /** Zero-copy subarray view directly over WASM `GpuInstance` buffer (NO copy!). */
  getInstancesSlice(): { view: Float32Array; count: number } {
    this.ensureViews();
    const ptr = this.ex.sim_instances_ptr();
    const count = this.ex.sim_instances_len();
    const start = ptr >>> 2;
    return {
      view: this.f32View.subarray(start, start + count * FLOATS_PER_INSTANCE),
      count,
    };
  }

  /** Zero-copy subarray view directly over WASM `WarpingLattice.gpu_line_verts` ([x,y,strain]). */
  getLatticeVertsSlice(): { view: Float32Array; vertexCount: number } {
    this.ensureViews();
    const ptr = this.ex.sim_lattice_verts_ptr();
    const floatLen = this.ex.sim_lattice_verts_len();
    const start = ptr >>> 2;
    return {
      view: this.f32View.subarray(start, start + floatLen),
      vertexCount: Math.floor(floatLen / 3),
    };
  }

  readHud(): HudSnapshot {
    this.ensureViews();
    const base = this.ex.sim_hud_ptr() >>> 2;
    const u = this.u32View;
    const f = this.f32View;
    const h = this.hudScratch;
    h.tick = u[base + 0];
    h.phase = u[base + 1];
    h.act = u[base + 2];
    h.level = u[base + 3];
    h.hp = u[base + 4];
    h.maxHp = u[base + 5];
    h.xp = f[base + 6];
    h.xpNext = f[base + 7];
    h.score = u[base + 8];
    h.multiplier = f[base + 9];
    h.snapCooldownFrac = f[base + 10];
    h.activeChainCount = u[base + 11];
    h.maxChainRecord = u[base + 12];
    h.armedShardCount = u[base + 13];
    h.activeEnemies = u[base + 14];
    h.activeShards = u[base + 15];
    h.activeBullets = u[base + 16];
    h.activeParticles = u[base + 17];
    h.gpuInstanceCount = u[base + 18];
    h.cameraShakeX = f[base + 19];
    h.cameraShakeY = f[base + 20];
    h.chromaAberration = f[base + 21];
    h.hitstopTicks = u[base + 22];
    h.bossHpFrac = f[base + 23];
    h.bossShieldFrac = f[base + 24];
    h.latticeMaxStrain = f[base + 25];
    return h;
  }

  readAudioEvents(out: AudioEvent[]): number {
    this.ensureViews();
    const count = this.ex.sim_audio_events_len();
    const base = this.ex.sim_audio_events_ptr() >>> 2;
    const u = this.u32View;
    const f = this.f32View;
    for (let i = 0; i < count; i++) {
      const o = base + i * 3;
      if (!out[i]) {
        out[i] = { kind: 0, param0: 0, param1: 0 };
      }
      out[i].kind = u[o];
      out[i].param0 = f[o + 1];
      out[i].param1 = f[o + 2];
    }
    return count;
  }

  readUpgradeChoices(): UpgradeChoice[] {
    this.ensureViews();
    const base = this.ex.sim_upgrade_choices_ptr() >>> 2;
    const u = this.u32View;
    const out: UpgradeChoice[] = [];
    for (let i = 0; i < 3; i++) {
      const o = base + i * 5;
      out.push({
        itemId: u[o],
        kind: u[o + 1],
        nextRank: u[o + 2],
        synergyPartner: u[o + 3],
        evolutionId: u[o + 4],
      });
    }
    return out;
  }
}
