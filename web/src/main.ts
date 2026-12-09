import { SynthAudio } from "./audio/synthAudio";
import { InputController } from "./input";
import { Gl2Renderer } from "./renderer/gl2Renderer";
import { HudController } from "./ui/hud";
import { LaunchMenu } from "./ui/launch";
import { SimBridge, type AudioEvent } from "./wasmBridge";

/**
 * LATTICEBREAK Web Entrypoint
 * Supports URL automation flags for CI & Devin T4 GPU Playtest Recordings:
 *   ?bot=casual|balanced|skilled   -> launches built-in deterministic Auto-Playtest Bot
 *   ?seed=20261209                 -> explicit deterministic run seed
 *   ?act=1|2|3|4                   -> jumps directly into target Act for testing/clips
 *   ?hud=telemetry|clean           -> shows/hides FPS/ENT/WASM telemetry pill
 *   ?mute=1                        -> starts muted
 */

declare global {
  interface Window {
    __LATTICE_DEBUG__?: {
      jumpToWave(act: number): void;
      spawnTestCluster(count: number, x?: number, y?: number): void;
      setBot(profile: "off" | "casual" | "balanced" | "skilled"): void;
      restart(seed?: number, chassis?: number): void;
      getTelemetry(): Record<string, number>;
    };
  }
}

async function boot(): Promise<void> {
  const params = new URLSearchParams(window.location.search);
  const canvas = document.getElementById("gl-canvas") as HTMLCanvasElement;
  const renderer = new Gl2Renderer(canvas);
  const sim = await SimBridge.load("./wasm/latticebreak_sim.wasm");
  const audio = new SynthAudio();
  const hud = new HudController();
  const input = new InputController(canvas);

  const requestedSeed = Number(params.get("seed"));
  const hasSeed = params.has("seed") && Number.isSafeInteger(requestedSeed) && requestedSeed >= 0;
  const initialSeed = hasSeed ? requestedSeed : 20261209;
  const botName = (params.get("bot") ?? "off").toLowerCase();
  const botMap: Record<string, number> = { off: 0, casual: 1, balanced: 2, skilled: 3 };

  let launched = Object.hasOwn(botMap, botName) && botMap[botName] > 0;
  let runSeed = initialSeed;
  let runChassis = 0;
  sim.init(runSeed, runChassis);
  if (launched) sim.setBotMode(botMap[botName]);
  const actJump = Number(params.get("act") ?? "0");
  if (launched && actJump >= 2 && actJump <= 4) sim.debugJumpWave(actJump);
  const prestep = Number(params.get("prestep") ?? "0");
  if (launched && prestep > 0) {
    for (let i = 0; i < Math.min(prestep, 3600); i++) {
      sim.step(0, 0, 960, 540, 0);
    }
  }
  if (params.get("hud") === "clean") hud.setTelemetryVisible(false);
  if (params.get("mute") === "1") audio.setMuted(true);

  const restart = (seed = runSeed, chassis = runChassis) => {
    runSeed = seed;
    runChassis = chassis;
    sim.init(seed, chassis);
    if (Object.hasOwn(botMap, botName)) sim.setBotMode(botMap[botName]);
    input.clear();
  };
  const hudLayer = document.getElementById("hud")!;
  hudLayer.classList.toggle("hidden", !launched);
  const menu = new LaunchMenu(!launched, () => hasSeed ? requestedSeed : Date.now(), (seed, chassis) => {
    audio.unlock(); // Keep the AudioContext unlock inside the user gesture.
    launched = true;
    hudLayer.classList.remove("hidden");
    restart(seed, chassis);
  });

  input.enabled = () => launched && !menu.codexOpen;
  input.onFirstInteraction = () => audio.unlock();
  input.onRestart = () => restart();
  input.onToggleTelemetry = () => hud.toggleTelemetry();

  // Keyboard shortcuts 1/2/3 during LevelUp card selection
  window.addEventListener("keydown", (e) => {
    if (launched && !menu.codexOpen && sim.readHud().phase === 2) {
      if (e.key === "1") sim.chooseUpgrade(0);
      else if (e.key === "2") sim.chooseUpgrade(1);
      else if (e.key === "3") sim.chooseUpgrade(2);
    }
  });

  window.addEventListener("resize", () => renderer.resize());

  let fpsSmoothed = 60.0;
  let wasmMsSmoothed = 0.0;
  const audioScratch: AudioEvent[] = [];

  // Structured automation hook for Devin T4 GPU & Playwright QA
  window.__LATTICE_DEBUG__ = {
    jumpToWave: (act) => sim.debugJumpWave(act),
    spawnTestCluster: (count, x = 960, y = 540) => sim.debugSpawnShardCluster(x, y, count),
    setBot: (p) => sim.setBotMode(botMap[p] ?? 0),
    restart,
    getTelemetry: () => {
      const h = sim.readHud();
      return {
        phase: h.phase,
        hp: h.hp,
        maxHp: h.maxHp,
        seed: runSeed,
        fps: Number(fpsSmoothed.toFixed(2)),
        wasmSimMs: Number(wasmMsSmoothed.toFixed(3)),
        tick: h.tick,
        act: h.act,
        level: h.level,
        score: h.score,
        maxChain: h.maxChainRecord,
        activeEnemies: h.activeEnemies,
        activeShards: h.activeShards,
        activeBullets: h.activeBullets,
        activeParticles: h.activeParticles,
        gpuInstances: h.gpuInstanceCount,
        latticeMaxStrain: Number(h.latticeMaxStrain.toFixed(2)),
      };
    },
  };

  const FIXED_STEP = 1 / 60;
  let accum = 0;
  let lastTs = performance.now();

  function frame(ts: number): void {
    // Clamp dt <= 33.3ms to prevent tab-switch death spirals (verified best practice)
    const rawDt = Math.min(0.0333, Math.max(0.001, (ts - lastTs) / 1000));
    lastTs = ts;
    fpsSmoothed = fpsSmoothed * 0.92 + (1 / rawDt) * 0.08;
    accum += rawDt;

    if (!launched || menu.codexOpen) {
      accum = 0;
      input.clear();
    }
    let stepMs = 0;
    let steps = 0;
    while (accum >= FIXED_STEP && steps < 3) {
      const polled = input.poll();
      const t0 = performance.now();
      sim.step(polled.moveX, polled.moveY, polled.aimX, polled.aimY, polled.flags);
      stepMs += performance.now() - t0;
      const evCount = sim.readAudioEvents(audioScratch);
      if (evCount > 0) audio.dispatch(audioScratch, evCount);
      accum -= FIXED_STEP;
      steps++;
    }
    if (steps > 0) {
      wasmMsSmoothed = wasmMsSmoothed * 0.88 + (stepMs / steps) * 0.12;
    }

    const h = sim.readHud();
    input.setCameraShake(h.cameraShakeX, h.cameraShakeY);
    const lattice = sim.getLatticeVertsSlice();
    const inst = sim.getInstancesSlice();
    renderer.render(
      lattice.view,
      lattice.vertexCount,
      inst.view,
      inst.count,
      h.cameraShakeX,
      h.cameraShakeY,
      h.chromaAberration
    );

    hud.update(
      h,
      fpsSmoothed,
      wasmMsSmoothed,
      h.phase === 2 ? sim.readUpgradeChoices() : [],
      (slot) => sim.chooseUpgrade(slot),
      () => restart(),
      () => sim.enterEndless(),
      () => menu.openCodex()
    );

    requestAnimationFrame(frame);
  }

  requestAnimationFrame(frame);
}

void boot();
