import { CODEX } from "./codexData";
import type { HudSnapshot, UpgradeChoice } from "../wasmBridge";

const ACT_ROMAN = ["I", "II", "III", "IV", "∞"];

export class HudController {
  private readonly hpPips = document.getElementById("hp-pips")!;
  private readonly multEl = document.getElementById("hud-mult")!;
  private readonly snapEl = document.getElementById("hud-snap")!;
  private readonly clockEl = document.getElementById("hud-clock")!;
  private readonly xpEl = document.getElementById("hud-xp")!;
  private readonly telEl = document.getElementById("hud-telemetry")!;
  private readonly bossBar = document.getElementById("boss-bar")!;
  private readonly bossHp = document.getElementById("boss-hp")!;
  private readonly bossShield = document.getElementById("boss-shield")!;
  private readonly overlay = document.getElementById("overlay")!;
  private readonly modalBody = document.getElementById("modal-body")!;

  private lastPhase = -1;
  private chainTick = -1;
  private lastTick = -1;
  private lastChain = 0;
  private readonly banner = document.getElementById("chain-banner")!;
  private telemetryVisible = true;

  setTelemetryVisible(visible: boolean): void {
    this.telemetryVisible = visible;
    this.telEl.classList.toggle("hidden", !visible);
  }

  toggleTelemetry(): void {
    this.setTelemetryVisible(!this.telemetryVisible);
  }

  update(
    h: HudSnapshot,
    fps: number,
    wasmMs: number,
    choices: UpgradeChoice[],
    onPickUpgrade: (slot: number) => void,
    onRestart: () => void,
    onEndless: () => void,
    onCodex: () => void
  ): void {
    // Integrity pips
    if (this.hpPips.childElementCount !== h.maxHp) {
      this.hpPips.innerHTML = "";
      for (let i = 0; i < h.maxHp; i++) {
        const pip = document.createElement("div");
        pip.className = "pip";
        this.hpPips.appendChild(pip);
      }
    }
    for (let i = 0; i < h.maxHp; i++) {
      this.hpPips.children[i].classList.toggle("on", i < h.hp);
    }

    this.multEl.textContent = `×${h.multiplier.toFixed(1)}`;
    if (h.snapCooldownFrac <= 0.001) {
      const armed = h.armedShardCount > 0 ? ` · ${h.armedShardCount} ARMED` : "";
      this.snapEl.textContent = `SNAP READY [SPACE]${armed}`;
      this.snapEl.style.color = h.armedShardCount >= 10 ? "#f0c674" : "#5eead4";
    } else {
      const pct = Math.round((1 - h.snapCooldownFrac) * 100);
      this.snapEl.textContent = `RECHARGING ${pct}%`;
      this.snapEl.style.color = "#8e9bb8";
    }

    const totalSec = Math.floor(h.tick / 60);
    const mm = String(Math.floor(totalSec / 60)).padStart(2, "0");
    const ss = String(totalSec % 60).padStart(2, "0");
    const actLbl = ACT_ROMAN[Math.max(0, Math.min(4, h.act - 1))];
    this.clockEl.textContent = `${mm}:${ss}  ·  ACT ${actLbl}  ·  LV ${h.level}`;
    const xpPct = Math.min(100, (h.xp / Math.max(1, h.xpNext)) * 100);
    this.xpEl.style.width = `${xpPct.toFixed(1)}%`;

    if (this.telemetryVisible) {
      const totalEnt = h.activeEnemies + h.activeShards + h.activeBullets + h.activeParticles;
      this.telEl.textContent = `${fps.toFixed(1)} FPS · ${totalEnt} ENT · ${wasmMs.toFixed(2)}ms WASM`;
    }

    // Boss bar
    if (h.bossHpFrac >= 0) {
      this.bossBar.classList.remove("hidden");
      this.bossHp.style.width = `${(h.bossHpFrac * 100).toFixed(1)}%`;
      if (h.bossShieldFrac > 0) {
        this.bossShield.classList.remove("hidden");
        this.bossShield.style.width = `${(h.bossShieldFrac * 100).toFixed(1)}%`;
      } else {
        this.bossShield.classList.add("hidden");
      }
    } else {
      this.bossBar.classList.add("hidden");
    }

    if (h.tick < this.lastTick) {
      this.chainTick = -1;
      this.lastChain = 0;
    }
    if (h.activeChainCount >= 15 && h.activeChainCount !== this.lastChain) {
      this.chainTick = h.tick;
      this.banner.textContent = `×${h.activeChainCount} CHAIN DETONATION`;
    }
    this.lastTick = h.tick;
    this.lastChain = h.activeChainCount;
    this.banner.classList.toggle("hidden", this.chainTick < 0 || h.tick - this.chainTick > 68 || h.phase === 3 || h.phase === 4);

    // Phase-change driven overlays (LevelUp=2, Victory=3, GameOver=4)
    if (h.phase !== this.lastPhase) {
      this.lastPhase = h.phase;
      if (h.phase === 2) {
        this.renderLevelUp(h.level, choices, onPickUpgrade, onCodex);
      } else if (h.phase === 3 || h.phase === 4) {
        this.renderEndModal(h, onRestart, onEndless);
      } else {
        this.overlay.classList.add("hidden");
      }
    }
  }

  private renderLevelUp(
    level: number,
    choices: UpgradeChoice[],
    onPick: (slot: number) => void,
    onCodex: () => void
  ): void {
    this.overlay.classList.remove("hidden");
    this.modalBody.innerHTML = `<h2>LEVEL ${level} // SELECT RESONANCE MODULE</h2><div class="cards" id="card-grid"></div>
      <div class="end-actions"><button class="btn" id="upgrade-codex">RESONANCE CODEX [C]</button></div>`;
    document.getElementById("upgrade-codex")!.onclick = onCodex;
    const grid = document.getElementById("card-grid")!;
    choices.forEach((c, idx) => {
      const entry = CODEX[c.itemId] ?? {
        id: c.itemId,
        name: `Module #${c.itemId}`,
        tag: "MODULE",
        desc: "Upgrade kinetic matrix.",
      };
      const btn = document.createElement("button");
      btn.className = `card ${c.kind === 2 ? "evo" : ""}`;
      let synHtml = "";
      if (c.evolutionId > 0 && c.kind !== 2) {
        const evo = CODEX[c.evolutionId];
        const partner = CODEX[c.synergyPartner];
        synHtml = `<div class="card-syn">⚡ SYNERGY WITH ${partner?.name ?? "?"} → ${evo?.name ?? "?"}</div>`;
      } else if (c.kind === 2) {
        synHtml = `<div class="card-syn">★ RESONANCE EVOLUTION READY</div>`;
      }
      btn.innerHTML = `
        <div class="card-tag">[${idx + 1}] ${entry.tag} · RANK ${c.nextRank}</div>
        <div class="card-title">${entry.name}</div>
        <div class="card-desc">${entry.desc}</div>
        ${synHtml}
      `;
      btn.onclick = () => onPick(idx);
      grid.appendChild(btn);
    });
  }

  private renderEndModal(h: HudSnapshot, onRestart: () => void, onEndless: () => void): void {
    const won = h.phase === 3;
    this.overlay.classList.remove("hidden");
    this.modalBody.innerHTML = `
      <h2 style="color:${won ? "#5eead4" : "#f4a9b5"}">
        ${won ? "LATTICE SHATTERED // VICTORY" : "SIGNAL LOST // RUN TERMINATED"}
      </h2>
      <div style="font-size:13px; line-height:1.8; color:#f4f2ec;">
        SCORE: <b>${h.score.toLocaleString()}</b> &nbsp;·&nbsp;
        MAX CHAIN: <b style="color:#f0c674">${h.maxChainRecord}</b> &nbsp;·&nbsp;
        LEVEL: <b>${h.level}</b> &nbsp;·&nbsp;
        PEAK STRAIN: <b>${h.latticeMaxStrain.toFixed(1)}px</b>
      </div>
      <div class="end-actions">
        ${won ? '<button class="btn" id="btn-endless">ENTER ENDLESS OVERCLOCK</button>' : ""}
        <button class="btn" id="btn-retry">INSTANT RESTART [R]</button>
      </div>
    `;
    document.getElementById("btn-retry")!.onclick = onRestart;
    const end = document.getElementById("btn-endless");
    if (end) end.onclick = onEndless;
  }
}
