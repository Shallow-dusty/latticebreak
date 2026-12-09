# Repository Working Agreement

Personal original indie game project (`25.Latticebreak`): Rust + WASM (SIMD128)
deterministic simulation core with a zero-copy WebGL2 2D SDF renderer and
zero-asset procedural Web Audio synthesizer.

## Architecture & Safety Contracts

- **Pure deterministic core**: `crates/sim-core` and `crates/sim-wasm` keep zero
  external crates and zero DOM/WebGL/Audio dependencies. All randomness comes
  from `World.rng` (`Xoshiro256++`); never read wall-clock time or OS entropy in
  simulation code.
- **No `SharedArrayBuffer`**: Web target runs single-threaded WASM + SIMD128 so
  itch.io HTML5 embeds work cleanly on Safari, Chrome, and Firefox without
  `COEP: credentialless` breakage.
- **Zero runtime heap growth & frozen `#[repr(C)]` ABI**: Never grow entity pools
  inside `World::step()`. Keep `size_of::<GpuInstance>() == 32`,
  `size_of::<HudSnapshot>() == 104`, `size_of::<AudioEvent>() == 12`, and
  `size_of::<UpgradeChoice>() == 20`. Any ABI change must update
  `crates/sim-core/src/protocol.rs`, `protocol_abi_sizes`, and
  `web/src/wasmBridge.ts` in the same commit.
- **Four-tier visual readability law**: Laser crimson (`#FF2E5B` + white core)
  is exclusively reserved for lethal enemy threats, `>= 600ms` telegraphs, and
  enemy bullets. Layer 3 (threats) is always packed last in `render_pack.rs`.
  Never trigger camera trauma on ordinary weapon fire.
- **Bounded chain CPU**: Keep 2-tick staggered wavefront propagation and
  `CHAIN_MAX_PER_TICK = 64` so 1,500-shard cascades remain `O(64)/tick`.
- **No secrets or raw artifacts in source**: Never commit API keys, tokens,
  logs, raw benchmark dumps, or review screenshots into code branches. Generated
  outputs stay under ignored `build/`, `dist/`, `target/`, and `web/dist/`.

## Fast-Track Milestone Workflow (Owned Repo)

Because this is our own greenfield repository (not an upstream OSS PR), we use a
**high-velocity milestone sprint loop** (details in [docs/workflow.md](docs/workflow.md)):

- **Architect / Coordinator**: Defines architecture, invariants, and milestone
  task specs under `docs/tasks/M*.md`; takes over at **major milestone
  checkpoints** (playable demo / major feature release) for holistic diff audit,
  1Password SSH-signed merge to `main`, push, and `STATUS.md` / `ROADMAP.md` /
  `CHANGELOG.md` updates.
- **Implementation + Self-Audit (GPT / Codex)**: Works autonomously across an
  entire milestone inside an isolated `git worktree` (e.g.
  `../25.Latticebreak-worktrees/<slug>`), implementing all milestone steps,
  writing regression tests, running its own adversarial self-audit checklist,
  fixing any issues internally (up to 4 self-audit rounds), and passing
  `node scripts/check.mjs release` before handing back to the coordinator.
  If the worker cannot reach the 1Password SSH Agent, never use `--no-verify` or
  bypass signing—keep clean staged changes or unsigned local commits for
  coordinator verification and signing.
- **Devin (milestone GPU verification & trailer capture)**: Triggered on major
  milestones via `scripts/devin-handoff.sh` (`review/<slug>` code-only snapshot
  + Devin `--orphan` `artifacts/<slug>`). Never mix review artifacts into code
  branches.
- **Execution channels never mix**: External coordinator sessions (Antigravity)
  output direct copy-paste prompts for standalone dev windows; Pi sessions
  dispatch via `pi_messenger`.

## Development & Documentation Layout

- Read `STATUS.md`, `ROADMAP.md`, and the active `docs/tasks/M*.md` milestone
  spec before editing.
- Use `node scripts/check.mjs quick|full|release` as the single shared gate.
- `STATUS.md` owns current version, verified baseline, and open limits;
  `ROADMAP.md` owns pending work; `CHANGELOG.md` owns completed history;
  `README.md` stays static.
- Local commits on `main` use 1Password SSH signing; public visibility changes
  or itch.io publishing require explicit user confirmation.
