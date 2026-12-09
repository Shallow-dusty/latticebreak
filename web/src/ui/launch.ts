import { CODEX } from "./codexData";

const recipes = [
  [1, 101, 201], [2, 102, 202], [3, 103, 203], [4, 104, 204],
  [5, 105, 205], [109, 106, 206], [112, 107, 207], [108, 110, 208],
] as const;

declare const __HAS_TITLE_ART__: boolean;

function saved(): { chassis: number; visited: number } {
  try {
    const record = JSON.parse(localStorage.getItem("latticebreak.demo") ?? "{}");
    return { chassis: [0, 1, 2].includes(record?.chassis) ? record.chassis : 0, visited: Number(record?.visited) & 7 };
  } catch { return { chassis: 0, visited: 0 }; }
}

export class LaunchMenu {
  private readonly title = document.querySelector<HTMLElement>("#title")!;
  private readonly dialog = document.querySelector<HTMLDialogElement>("#codex")!;
  private readonly launch = document.querySelector<HTMLButtonElement>("#launch")!;
  private readonly data = saved();
  private readonly daily = Number(new Date().toISOString().slice(0, 10).replaceAll("-", ""));

  constructor(visible: boolean, arcadeSeed: () => number, onLaunch: (seed: number, chassis: number) => void) {
    document.querySelector("#recipes")!.innerHTML = recipes.map(([a, b, evo]) => `
      <article class="card"><div class="card-tag">${CODEX[a].name} + ${CODEX[b].name}</div>
      <h3 class="card-title"><b>${CODEX[evo].name}</b></h3><p>${CODEX[evo].desc}</p></article>`).join("");
    document.querySelector("#daily-seed")!.textContent = String(this.daily);
    document.querySelector<HTMLInputElement>(`input[name=chassis][value="${this.data.chassis}"]`)!.checked = true;
    this.title.querySelectorAll<HTMLElement>("[data-visit]").forEach((label) => {
      label.textContent = this.data.visited & (1 << Number(label.dataset.visit)) ? "TESTED" : "AVAILABLE";
    });
    if (__HAS_TITLE_ART__) this.title.style.setProperty("--title-art", 'url("./art/title-bg.webp")');
    this.title.classList.toggle("hidden", !visible);
    document.body.classList.toggle("at-title", visible);
    document.querySelector<HTMLButtonElement>("#title-codex")!.onclick = () => this.openCodex();
    this.launch.onclick = () => {
      const mode = document.querySelector<HTMLInputElement>("input[name=run-mode]:checked")!.value;
      const chassis = Number(document.querySelector<HTMLInputElement>("input[name=chassis]:checked")!.value);
      this.data.chassis = chassis;
      this.data.visited |= 1 << chassis;
      try { localStorage.setItem("latticebreak.demo", JSON.stringify(this.data)); } catch { /* private embed */ }
      this.title.classList.add("hidden");
      document.body.classList.remove("at-title");
      onLaunch(mode === "daily" ? this.daily : arcadeSeed(), chassis);
    };
    if (visible) this.launch.focus();
    window.addEventListener("keydown", (e) => {
      if (e.repeat || e.defaultPrevented) return;
      if (e.code === "KeyC") {
        e.preventDefault();
        if (this.dialog.open) this.dialog.close();
        else this.openCodex();
      } else if (visible && !this.title.classList.contains("hidden") && !this.dialog.open &&
          (e.code === "Enter" || e.code === "Space") &&
          !(e.target instanceof HTMLElement &&
            (e.target.matches("button:not(#launch)") || (e.code === "Space" && e.target.matches("input"))))) {
        e.preventDefault();
        this.launch.click();
      }
    });
  }

  get codexOpen(): boolean { return this.dialog.open; }

  openCodex(): void {
    if (!this.dialog.open) this.dialog.showModal();
  }
}
