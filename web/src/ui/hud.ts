import { CODEX, CONTRACTS } from "./codexData";
import type { HudSnapshot, UpgradeChoice } from "../wasmBridge";

const ACT_ROMAN = ["I", "II", "III", "IV", "∞"];
const ONBOARDING_LIMIT = 45 * 60;
const ONBOARDING_TEXT = {
  collect: "WASD MOVE · AIM TO SHOOT · DEFEAT FOES TO DROP CYAN SHARDS",
  linked: "RMB / SHIFT · HERD SHARDS   /   [SPACE] · PHASE-SNAP TO DETONATE",
  confirmed: "CHAIN DETONATION ARMED — CLEAR BULLETS & BUILD OVERCLOCK",
};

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
  private confirmUntil = -1;
  private eventUntil = -1;
  private lastLevel = -1;
  private lastContractOffer = 0;
  private contractBits = -1;
  private zeroGun = false;
  private buildBits = -1;
  private arenaBits = -1;
  private lastTick = -1;
  private lastChain = 0;
  private readonly banner = document.getElementById("chain-banner")!;
  private telemetryVisible = true;
  private readonly flight = document.getElementById("flight-deck")!;
  private readonly hints = document.getElementById("onboarding")!;
  private readonly build = document.getElementById("build-strip")!;
  private readonly signal = document.getElementById("arena-signal")!;

  reset(): void {
    this.chainTick = this.eventUntil = this.lastTick = this.lastPhase = this.lastLevel = -1;
    this.lastChain = 0;
    this.banner.classList.add("hidden");
    this.banner.classList.remove("flash");
    this.confirmUntil = -1;
    this.hints.classList.add("dismissed");
    delete this.hints.dataset.stage;
  }

  setFlightVisible(visible: boolean): void {
    this.flight.classList.toggle("hidden", !visible);
    if (!visible) this.signal.classList.add("hidden");
    this.arenaBits = -1;
  }

  updateDeck(h: HudSnapshot, demo: boolean, zeroGun: boolean, buildBits: number, arenaBits: number, contractBits: number, pullEnergy: number): void {
    const flying = h.phase === 1 || h.phase === 5;
    if (!demo && h.tick < ONBOARDING_LIMIT && h.maxChainRecord >= 6 && this.confirmUntil < 0) {
      this.confirmUntil = h.tick + 120;
    }
    const stage = this.confirmUntil >= 0 ? "confirmed" : h.activeShards >= 5 ? "linked" : "collect";
    const expired = h.tick >= (this.confirmUntil >= 0 ? this.confirmUntil : ONBOARDING_LIMIT);
    this.hints.classList.toggle("dismissed", demo || !flying || expired);
    if (this.hints.dataset.stage !== stage || this.zeroGun !== zeroGun) {
      this.hints.dataset.stage = stage;
      this.hints.textContent = stage === "collect" && zeroGun
        ? "RMB / SHIFT · PULL SHARDS TOGETHER   /   CROSS GATES TO SHATTER"
        : ONBOARDING_TEXT[stage];
    }
    if (this.buildBits !== buildBits || this.contractBits !== contractBits || this.zeroGun !== zeroGun) {
      this.buildBits = buildBits;
      this.contractBits = contractBits;
      this.zeroGun = zeroGun;
      const names = ["LN","SW","AW","MT","FK"];
      const build: string[] = zeroGun ? ['<span class="build-token physics">ZERO-GUN</span>'] : [];
      for (let i = 0; i < 5; i++) {
        const rank = (buildBits >>> (i * 3)) & 7;
        if (rank) build.push(`<span class="build-token" title="${CODEX[i+1].name} · Rank ${rank}">◇ ${names[i]} <b>${rank}</b></span>`);
      }
      for (let i = 0; i < 8; i++) {
        if (buildBits & (1 << (15 + i))) build.push(`<span class="build-token evo" title="${CODEX[201+i].name}">✦ ${String(i+1).padStart(2,"0")}</span>`);
      }
      for (let i = 0; i < 4; i++) {
        if (contractBits & (1 << i)) {
          const c = CONTRACTS[301 + i];
          build.push(`<span class="build-token contract-badge" title="${c.name}">${c.glyph} ${c.badge}</span>`);
        }
      }
      this.build.innerHTML = '<span class="pull-readout">PULL <meter id="pull-charge" min="0" max="1" value="1" aria-label="Lattice Pull energy"></meter></span>' + build.join("");
    }
    this.build.querySelector<HTMLMeterElement>("#pull-charge")!.value = pullEnergy;
    if (arenaBits !== this.arenaBits) {
      this.arenaBits = arenaBits;
      const parts: string[] = [];
      if (arenaBits & 1) parts.push("GATE · CROSS TO SHATTER");
      if (arenaBits >>> 1) parts.push(`BOUNTY · ${arenaBits >>> 1}s`);
      this.signal.textContent = parts.join("  /  ");
    }
    this.signal.classList.toggle("hidden", !flying || arenaBits === 0);
  }

  arenaEvent(kind: number, tick: number): void {
    const text = kind === 11 ? "REFRACTION GATE SHATTERED" : kind === 12 ? "ANOMALY CORE HARVESTED" : "";
    if (!text) return;
    this.eventUntil = tick + 115;
    this.showBanner(text);
  }

  private showBanner(text: string): void {
    this.banner.textContent = text;
    this.banner.classList.remove("hidden", "flash");
    // Restart the short entrance animation only at a new event, not on every hop.
    void this.banner.offsetWidth;
    this.banner.classList.add("flash");
  }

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

    if (h.tick < this.lastTick) this.reset();
    if (h.activeChainCount >= 25 && h.activeChainCount !== this.lastChain) {
      const text = `×${h.activeChainCount} CHAIN DETONATION`;
      if (h.tick > this.eventUntil) {
        if (this.lastChain < 25 || this.chainTick < 0) this.showBanner(text);
        else this.banner.textContent = text;
        this.chainTick = h.tick;
      }
    }
    this.lastTick = h.tick;
    this.lastChain = h.activeChainCount;
    const expired = h.tick > this.eventUntil && (this.chainTick < 0 || h.tick - this.chainTick > 68);
    this.banner.classList.toggle("hidden", expired || h.phase === 3 || h.phase === 4);

    // Signing a contract can immediately open an XP choice without a phase change.
    const contractOffer = choices[0]?.kind === 3 ? choices[0].itemId : 0;
    if (h.phase !== this.lastPhase || (h.phase === 2 && (h.level !== this.lastLevel || contractOffer !== this.lastContractOffer))) {
      this.lastContractOffer = contractOffer;
      this.modalBody.classList.toggle("fracture-modal", contractOffer !== 0);
      this.lastPhase = h.phase;
      this.lastLevel = h.level;
      if (h.phase === 2) {
        if (contractOffer) this.renderContract(h.act, choices, onPickUpgrade);
        else this.renderLevelUp(h.level, choices, onPickUpgrade, onCodex);
      } else if (h.phase === 3 || h.phase === 4) {
        this.renderEndModal(h, onRestart, onEndless);
      } else {
        this.overlay.classList.add("hidden");
      }
    }
  }

  private renderContract(act: number, choices: UpgradeChoice[], onPick: (slot: number) => void): void {
    this.overlay.classList.remove("hidden");
    this.modalBody.innerHTML = `<div class="eyebrow fracture-kicker"><span>ACT ${ACT_ROMAN[act - 1]} / FRACTURE EVENT</span><span>PERMANENT LAW</span></div>
      <h2>ACT FRACTURE CONTRACT</h2>
      <div class="fracture-subtitle">// REWRITE ARENA RULES</div>
      <div class="cards contract-grid" id="contract-grid"></div>`;
    const grid = document.getElementById("contract-grid")!;
    choices.forEach((choice, idx) => {
      const entry = CONTRACTS[choice.itemId];
      if (!entry || choice.kind !== 3) return;
      const card = document.createElement("button");
      card.type = "button";
      card.className = "card contract-card";
      card.innerHTML = `<span class="contract-mark" aria-hidden="true">${entry.glyph}</span>
        <span class="card-tag"><kbd>${idx + 1}</kbd> LAW / ${choice.itemId}</span>
        <span class="card-title">${entry.name}</span>
        <span class="contract-rule"><b>EFFECT</b>${entry.effect}</span>
        <span class="contract-rule risk"><b>RISK</b>${entry.risk}</span>`;
      card.onclick = () => onPick(idx);
      grid.appendChild(card);
    });
    grid.querySelector("button")?.focus();
  }

  private renderLevelUp(
    level: number,
    choices: UpgradeChoice[],
    onPick: (slot: number) => void,
    onCodex: () => void
  ): void {
    this.overlay.classList.remove("hidden");
    this.modalBody.innerHTML = `<div class="eyebrow">FLIGHT BUILD / LV ${level}</div>
      <h2>CHOOSE A RESONANCE</h2><div class="cards" id="card-grid"></div>
      <div class="end-actions"><button class="btn" id="upgrade-codex">RESONANCE CODEX [C]</button></div>`;
    document.getElementById("upgrade-codex")!.onclick = onCodex;
    const grid = document.getElementById("card-grid")!;
    choices.forEach((c, idx) => {
      const entry = CODEX[c.itemId] ?? {
        id: c.itemId,
        name: c.itemId ? `Module #${c.itemId}` : "Continue",
        tag: "MODULE",
        desc: c.itemId ? "Upgrade kinetic matrix." : "Return to the arena.",
      };
      const btn = document.createElement("button");
      btn.className = `card ${c.kind === 2 ? "evo" : c.kind === 0 ? "weapon" : "module"}`;
      let synHtml = "";
      if (c.evolutionId > 0 && c.kind !== 2) {
        const evo = CODEX[c.evolutionId];
        const partner = CODEX[c.synergyPartner];
        synHtml = `<div class="card-syn">⚡ SYNERGY WITH ${partner?.name ?? "?"} → ${evo?.name ?? "?"}</div>`;
      } else if (c.kind === 2) {
        synHtml = `<div class="card-syn">★ RESONANCE EVOLUTION READY</div>`;
      }
      btn.innerHTML = `
        <span class="card-glyph" aria-hidden="true">${c.kind === 2 ? "✦" : c.kind === 0 ? "◇" : "⬡"}</span>
        <div class="card-tag"><kbd>${idx + 1}</kbd> ${entry.tag} ${c.itemId ? `· R${c.nextRank}` : ""}</div>
        <div class="card-title">${entry.name}</div>
        <div class="card-desc">${entry.desc}</div>
        ${synHtml}
      `;
      btn.onclick = () => onPick(idx);
      grid.appendChild(btn);
    });
    grid.querySelector("button")?.focus();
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
