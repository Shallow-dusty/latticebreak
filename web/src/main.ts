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
 *   ?mode=zerogun                  -> starts in the pure physics run mode
 *   ?contract=time|mirror|well|glass -> previews a signed contract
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

  let profile = Object.hasOwn(botMap, botName) ? botMap[botName] : 0;
  const contracts: Record<string, number> = { time: 301, mirror: 302, well: 303, glass: 304 };
  const contractName = params.get("contract") ?? "";
  const forcedContract = Object.hasOwn(contracts, contractName) ? contracts[contractName] : 0;
  let zeroGun = params.get("mode") === "zerogun";
  const actJump = Number(params.get("act") ?? "0");
  let launched = profile > 0 || zeroGun || forcedContract > 0 || (actJump >= 2 && actJump <= 4);
  let runSeed = initialSeed;
  let runChassis = 0;
  const initRun = () => {
    sim.init(runSeed, runChassis);
    sim.setRunMode(Number(zeroGun));
    sim.setBotMode(profile);
    if (forcedContract && launched) sim.debugSetContract(forcedContract);
  };
  initRun();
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
    initRun();
    hud.reset();
    input.clear();
  };
  const hudLayer = document.getElementById("hud")!;
  hudLayer.classList.toggle("hidden", !launched);
  hud.setFlightVisible(launched);
  const arcadeSeed = () => hasSeed ? requestedSeed : crypto.getRandomValues(new Uint32Array(1))[0];
  const menu = new LaunchMenu(!launched, arcadeSeed, (seed, chassis, physicsOnly) => {
    zeroGun = physicsOnly;
    audio.unlock(); // AudioContext must be resumed inside the user gesture.
    launched = true;
    hudLayer.classList.remove("hidden");
    hud.setFlightVisible(true);
    restart(seed, chassis);
  });
  const pause = document.querySelector<HTMLDialogElement>("#pause-menu")!;
  let paused = false;
  const mute = document.getElementById("mute-indicator")!;
  const markMute = () => { mute.textContent = audio.isMuted ? "MUTED · [M] TO UNMUTE" : "[M] TO MUTE"; };
  markMute();
  pause.addEventListener("close", () => { paused = false; input.clear(); });
  const resume = () => { pause.close(); paused = false; input.clear(); };
  document.getElementById("resume")!.onclick = resume;
  document.getElementById("pause-restart")!.onclick = () => { resume(); restart(); };
  document.getElementById("pause-title-button")!.onclick = () => {
    resume();
    launched = false;
    profile = 0;
    restart(initialSeed, 0);
    hudLayer.classList.add("hidden");
    hud.setFlightVisible(false);
    menu.setVisible(true);
  };
  for (const [id, apply] of [
    ["master-volume", (v: number) => audio.setMaster(v)],
    ["music-volume", (v: number) => audio.setMusic(v)],
  ] as const) {
    const slider = document.querySelector<HTMLInputElement>(`#${id}`)!;
    const label = document.querySelector<HTMLOutputElement>(`output[for="${id}"]`)!;
    slider.addEventListener("input", () => {
      apply(slider.valueAsNumber / 100);
      label.value = `${slider.value}%`;
    });
  }

  input.enabled = () => launched && !paused && !menu.codexOpen;
  input.onFirstInteraction = () => audio.unlock();
  input.onRestart = () => restart();
  input.onToggleTelemetry = () => hud.toggleTelemetry();

  window.addEventListener("keydown", (e) => {
    if (e.repeat || e.defaultPrevented) return;
    if (e.code === "KeyM") {
      e.preventDefault();
      if (!audio.toggleMuted()) audio.unlock();
      markMute();
    } else if (e.code === "KeyC") {
      e.preventDefault();
      menu.toggleCodex();
    } else if (e.code === "Escape" && launched && !menu.codexOpen) {
      e.preventDefault();
      if (paused) resume();
      else {
        paused = true;
        input.clear();
        pause.showModal();
        document.getElementById("resume")!.focus();
      }
    } else if (!launched) {
      menu.playFromKeyboard(e);
    } else if (!paused && !menu.codexOpen && sim.readHud().phase === 2) {
      if (e.key === "1") sim.chooseUpgrade(0);
      else if (e.key === "2") sim.chooseUpgrade(1);
      else if (e.key === "3" && sim.readUpgradeChoices()[0]?.kind !== 3) sim.chooseUpgrade(2);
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
    setBot: (p) => { profile = botMap[p] ?? 0; sim.setBotMode(profile); },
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
        openGate: sim.readArenaEventBits() & 1,
        bountySec: sim.readArenaEventBits() >>> 1,
        mode: Number(zeroGun),
        contractBits: sim.readContractBits(),
        pullEnergy: sim.readPullEnergy(),
        buildBits: sim.readBuildBits(),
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
  let lastTs: number | undefined;
  let titleTime = 0;
  let smoothAct = sim.readHud().act;

  function frame(ts: number): void {
    // Clamp dt <= 33.3ms to prevent tab-switch death spirals (verified best practice)
    const rawDt = Math.min(0.0333, Math.max(0.001, (ts - (lastTs ?? ts)) / 1000));
    lastTs = ts;
    fpsSmoothed = fpsSmoothed * 0.92 + (1 / rawDt) * 0.08;
    accum += rawDt;

    if (!launched || paused || menu.codexOpen) {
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
      if (evCount > 0) {
        audio.dispatch(audioScratch, evCount);
        const tick = sim.readHud().tick;
        for (let i = 0; i < evCount; i++) hud.arenaEvent(audioScratch[i].kind, tick);
      }
      accum -= FIXED_STEP;
      steps++;
    }
    if (steps > 0) {
      wasmMsSmoothed = wasmMsSmoothed * 0.88 + (stepMs / steps) * 0.12;
    }

    const h = sim.readHud();
    if (!launched) titleTime += rawDt;
    smoothAct += (h.act - smoothAct) * Math.min(1, rawDt * 1.8);
    input.setCameraShake(h.cameraShakeX, h.cameraShakeY);
    audio.updateScore(h.act, h.multiplier, paused || !launched || menu.codexOpen || (h.phase !== 1 && h.phase !== 5));
    if (launched) hud.updateDeck(h, profile > 0, zeroGun, sim.readBuildBits(), sim.readArenaEventBits(), sim.readContractBits(), sim.readPullEnergy());
    const lattice = sim.getLatticeVertsSlice();
    const inst = sim.getInstancesSlice();
    renderer.render(
      lattice.view,
      lattice.vertexCount,
      inst.view,
      inst.count,
      h.cameraShakeX,
      h.cameraShakeY,
      h.chromaAberration,
      smoothAct,
      launched ? h.tick / 60 : titleTime,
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
