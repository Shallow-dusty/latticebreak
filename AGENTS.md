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

## Multi-Agent Division & Workflow

Aligned with `~/03.AI-Zenith/10.OpenSource/WORKFLOW.md` (project-local details in
[docs/workflow.md](docs/workflow.md)):

- **Architect / Coordinator**: Owns architecture, invariants, task specs under
  `docs/tasks/`, diff review, SSH-signed main commits, and `STATUS.md` /
  `ROADMAP.md` / `CHANGELOG.md` updates. Avoid heavy multi-round coding inside
  the coordinator thread.
- **Implementation (GPT / Sol / Codex)**: Works in an isolated `git worktree`
  (outside the repo root, e.g. `../25.Latticebreak-worktrees/<slug>`) strictly
  per `docs/tasks/<WP>.md`, adds regression tests, and runs the tiered gate
  `node scripts/check.mjs quick|full`. If a worker cannot reach the 1Password
  SSH Agent, never use `--no-verify` or bypass signing—leave clean staged/local
  changes for coordinator verification and signing.
- **Independent Read-Only Audit (Astra)**: Audits a fixed commit SHA inside a
  `git archive` physical copy; never mutates worktrees or commits. Final audit
  round before merging/pushing must explicitly return `PASS`.
- **Devin (on-demand verification & GPU playtest only)**: Follows the dual-branch
  protocol via `scripts/devin-handoff.sh` (`review/<slug>` code-only snapshot +
  Devin `--orphan` `artifacts/<slug>` returning `SUMMARY.md`, `logs/`,
  `screenshots/` / recordings). Never mix review artifacts into code branches.
- **Circuit breakers**: Local self-audit rework (`[自审打回]`) allows up to `R4`
  before stopping for user decision; external/CI rejection stops at `R2`.
- **Execution channels never mix**: External coordinator sessions (e.g.
  Antigravity) output direct copy-paste prompts for standalone dev/audit windows
  (no `pi_messenger` mentions); Pi sessions dispatch via `pi_messenger`. Audit
  prompts state exact SHA, scope, and read-only rules directly—no role-play
  headers.

## Development & Documentation Layout

- Read `STATUS.md`, `ROADMAP.md`, and the target `docs/tasks/` spec before
  editing.
- Use `node scripts/check.mjs quick|full|release` as the single shared local/CI
  gate runner.
- `STATUS.md` owns current version, verified baseline, and open limits;
  `ROADMAP.md` owns pending work; `CHANGELOG.md` owns completed history;
  `README.md` stays static (no rolling counts or dynamic SHAs).
- Current topic guides stay in `docs/`; ADRs in `docs/decisions/`; dated
  research/audit/acceptance records in `docs/records/`; active task specs in
  `docs/tasks/`; superseded material in `docs/90.Archive/` with `ARCHIVE_NOTE.md`.
- Local commits use 1Password SSH signing; creating remotes, pushing, or
  publishing to GitHub / itch.io requires explicit user authorization.
