import { CODEX } from "./codexData";

const recipes = [
  [1,101,201], [2,102,202], [3,103,203], [4,104,204],
  [5,105,205], [109,106,206], [112,107,207], [108,110,208],
] as const;

declare const __HAS_TITLE_ART__: boolean;
declare const __CHASSIS_ART__: readonly boolean[];

function saved(): { chassis: number; visited: number } {
  try {
    const record = JSON.parse(localStorage.getItem("latticebreak.demo") ?? "{}");
    return { chassis: [0, 1, 2].includes(record?.chassis) ? record.chassis : 0, visited: Number(record?.visited) & 7 };
  } catch { return { chassis: 0, visited: 0 }; }
}

function installArt(img: HTMLImageElement, src: string): void {
  img.addEventListener("error", () => img.removeAttribute("src"), { once: true });
  img.src = src;
}

export class LaunchMenu {
  private readonly title = document.querySelector<HTMLElement>("#title")!;
  private readonly dialog = document.querySelector<HTMLDialogElement>("#codex")!;
  private readonly launch = document.querySelector<HTMLButtonElement>("#launch")!;
  private readonly chassisCards = this.title.querySelectorAll<HTMLButtonElement>("[data-chassis]");
  private readonly modeCards = this.title.querySelectorAll<HTMLButtonElement>("[data-mode]");
  private readonly data = saved();
  private mode: "arcade" | "zerogun" | "daily" = "arcade";

  constructor(visible: boolean, arcadeSeed: () => number, onLaunch: (seed: number, chassis: number, zeroGun: boolean) => void) {
    // Calendar input selects a seed before a run; it never advances the simulation.
    const daily = Number(new Date().toISOString().slice(0, 10).replaceAll("-", ""));
    document.querySelector("#recipes")!.innerHTML = recipes.map(([a,b,evo], i) => `
      <article class="recipe"><span class="card-glyph" aria-hidden="true">${String(i+1).padStart(2,"0")}</span>
        <strong>${CODEX[evo].name}</strong><span class="recipe-items">${CODEX[a].name} + ${CODEX[b].name}</span>
        <p>${CODEX[evo].desc}</p>
      </article>`).join("");
    document.querySelector("#daily-seed")!.textContent = String(daily);
    if (__HAS_TITLE_ART__) installArt(document.querySelector<HTMLImageElement>("#title-art")!, "./art/title-bg.jpg");
    this.chassisCards.forEach((card) => {
      const id = Number(card.dataset.chassis);
      if (__CHASSIS_ART__[id]) installArt(card.querySelector("img")!, `./art/chassis-${id}.jpg`);
      card.onclick = () => { this.data.chassis = id; this.updateSelection(); };
    });
    this.modeCards.forEach((card) => {
      card.onclick = () => {
        const mode = card.dataset.mode;
        this.mode = mode === "daily" || mode === "zerogun" ? mode : "arcade";
        this.updateSelection();
      };
    });
    this.updateSelection();
    this.setVisible(visible);
    document.querySelector<HTMLButtonElement>("#title-codex")!.onclick = () => this.openCodex();
    this.launch.onclick = () => {
      if (this.title.classList.contains("hidden")) return;
      this.data.visited |= 1 << this.data.chassis;
      try { localStorage.setItem("latticebreak.demo", JSON.stringify(this.data)); } catch { /* private embed */ }
      this.setVisible(false);
      onLaunch(this.mode === "daily" ? daily : arcadeSeed(), this.data.chassis, this.mode === "zerogun");
    };
  }

  setVisible(visible: boolean): void {
    this.title.classList.toggle("hidden", !visible);
    document.body.classList.toggle("at-title", visible);
    if (visible) { this.updateSelection(); this.launch.focus(); }
  }

  private updateSelection(): void {
    this.chassisCards.forEach((card) => {
      const id = Number(card.dataset.chassis);
      const label = card.querySelector<HTMLElement>("[data-visit]")!;
      label.textContent = this.data.visited & (1 << id) ? "TESTED" : label.dataset.default!;
      card.setAttribute("aria-pressed", String(id === this.data.chassis));
    });
    this.modeCards.forEach((card) => card.setAttribute("aria-pressed", String(card.dataset.mode === this.mode)));
  }

  get codexOpen(): boolean { return this.dialog.open; }

  toggleCodex(): void { if (this.dialog.open) this.dialog.close(); else this.openCodex(); }

  openCodex(): void { if (!this.dialog.open) this.dialog.showModal(); }

  playFromKeyboard(e: KeyboardEvent): void {
    if (this.codexOpen || this.title.classList.contains("hidden") ||
        (e.code !== "Enter" && e.code !== "Space")) return;
    const target = e.target;
    // Space activates the focused option. Enter launches from chassis/mode selectors.
    if (target instanceof HTMLElement && (target.id === "title-codex" ||
        (e.code === "Space" && target.matches("button:not(#launch)")))) return;
    e.preventDefault();
    this.launch.click();
  }
}
