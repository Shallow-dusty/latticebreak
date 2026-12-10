import { ARENA_H, ARENA_W } from "./wasmBridge";

export const INPUT_SNAP = 1 << 0;
export const INPUT_MANUAL_AIM = 1 << 1;
export const INPUT_FIRE_HOLD = 1 << 2;
export const INPUT_PULL = 1 << 3;

export interface PolledInput {
  moveX: number;
  moveY: number;
  aimX: number;
  aimY: number;
  flags: number;
}

export class InputController {
  private readonly keys = new Set<string>();
  private snapQueued = false;
  private manualAim = false;
  private mouseDown = false;
  private rightDown = false;
  private padSnapDown = false;
  private aimX = ARENA_W * 0.5;
  private aimY = ARENA_H * 0.5;

  onRestart?: () => void;
  onToggleTelemetry?: () => void;
  onFirstInteraction?: () => void;
  private interacted = false;
  enabled = () => true;
  private aimClient: [number, number] | undefined;
  private shakeX = 0;
  private shakeY = 0;

  constructor(private readonly canvas: HTMLCanvasElement) {
    window.addEventListener("keydown", (e) => {
      if (!this.enabled() || e.defaultPrevented) return;
      this.notifyInteract();
      const code = e.code;
      if (e.target instanceof HTMLElement && e.target.matches("button, input") &&
          (code === "Space" || code === "Tab" || code.startsWith("Arrow"))) return;
      this.keys.add(code);
      if (code === "Space") {
        if (!e.repeat) this.snapQueued = true;
        e.preventDefault();
      } else if (code === "Tab") {
        this.manualAim = !this.manualAim;
        e.preventDefault();
      } else if (code === "KeyR") {
        this.onRestart?.();
      } else if (code === "F3") {
        this.onToggleTelemetry?.();
        e.preventDefault();
      }
    });

    window.addEventListener("keyup", (e) => {
      this.keys.delete(e.code);
    });

    const track = (e: MouseEvent) => { this.aimClient = [e.clientX, e.clientY]; };
    window.addEventListener("mousemove", track);

    canvas.addEventListener("mousedown", (e) => {
      if (!this.enabled()) return;
      track(e);
      this.notifyInteract();
      if (e.button === 2) {
        this.rightDown = true;
        e.preventDefault();
      } else if (e.button === 0) {
        this.mouseDown = true;
        this.manualAim = true;
      }
    });

    window.addEventListener("mouseup", (e) => {
      if (e.button === 0) this.mouseDown = false;
      if (e.button === 2) this.rightDown = false;
    });

    canvas.addEventListener("contextmenu", (e) => e.preventDefault());
    window.addEventListener("blur", () => this.clear());
  }

  setCameraShake(x: number, y: number): void { this.shakeX = x; this.shakeY = y; }

  clear(): void {
    this.keys.clear();
    this.snapQueued = false;
    this.mouseDown = false;
    this.rightDown = false;
  }

  private notifyInteract(): void {
    if (!this.interacted) {
      this.interacted = true;
      this.onFirstInteraction?.();
    }
  }

  poll(): PolledInput {
    let mx = 0;
    let my = 0;
    if (this.keys.has("KeyW") || this.keys.has("ArrowUp")) my -= 1;
    if (this.keys.has("KeyS") || this.keys.has("ArrowDown")) my += 1;
    if (this.keys.has("KeyA") || this.keys.has("ArrowLeft")) mx -= 1;
    if (this.keys.has("KeyD") || this.keys.has("ArrowRight")) mx += 1;

    let flags = 0;
    if (this.snapQueued) {
      flags |= INPUT_SNAP;
      this.snapQueued = false;
    }
    if (this.rightDown || this.keys.has("ShiftLeft") || this.keys.has("ShiftRight")) flags |= INPUT_PULL;
    if (this.mouseDown) flags |= INPUT_FIRE_HOLD;

    // Optional Gamepad polling
    const pads = navigator.getGamepads?.();
    const gp = pads?.[0];
    if (gp) {
      if (Math.abs(gp.axes[0]) > 0.18) mx = gp.axes[0];
      if (Math.abs(gp.axes[1]) > 0.18) my = gp.axes[1];
      if (gp.buttons[1]?.pressed || gp.buttons[6]?.pressed) flags |= INPUT_PULL;
    }
    const padSnap = !!(gp?.buttons[0]?.pressed || gp?.buttons[7]?.pressed);
    if (padSnap && !this.padSnapDown) flags |= INPUT_SNAP;
    this.padSnapDown = padSnap;

    if (this.manualAim || (this.aimClient && flags & INPUT_PULL)) flags |= INPUT_MANUAL_AIM;
    if (this.aimClient && flags & INPUT_MANUAL_AIM) {
      const rect = this.canvas.getBoundingClientRect();
      const project = (position: number, origin: number, extent: number, logical: number, shake: number) =>
        Math.min(logical, Math.max(0, ((position - origin) / Math.max(1, extent)) * logical - shake));
      this.aimX = project(this.aimClient[0], rect.left, rect.width, ARENA_W, this.shakeX);
      this.aimY = project(this.aimClient[1], rect.top, rect.height, ARENA_H, this.shakeY);
    }
    return { moveX: mx, moveY: my, aimX: this.aimX, aimY: this.aimY, flags };
  }
}
