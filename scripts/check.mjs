#!/usr/bin/env node
/**
 * Shared local / CI gate runner for 25.Latticebreak.
 * Usage:
 *   node scripts/check.mjs quick    # Rust workspace tests + TS typecheck (<=15s)
 *   node scripts/check.mjs full     # quick + WASM SIMD128 build + sim-cli replay/sweep + Vite build
 *   node scripts/check.mjs release  # full + itch.io ZIP packaging & bundle size gate
 */

import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const rootDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const mode = process.argv[2] ?? "quick";

if (!["quick", "full", "release"].includes(mode)) {
  console.error(`Unknown mode: ${mode}. Expected: quick | full | release`);
  process.exit(2);
}

const env = {
  ...process.env,
  PATH: `/opt/homebrew/bin:/usr/local/bin:${process.env.HOME}/.cargo/bin:${process.env.PATH ?? ""}`,
};

function run(label, cmd, args, cwd = rootDir) {
  console.log(`\n==> [${mode}] ${label}`);
  const t0 = performance.now();
  const res = spawnSync(cmd, args, { cwd, env, stdio: "inherit" });
  const sec = ((performance.now() - t0) / 1000).toFixed(2);
  if (res.status !== 0) {
    console.error(`FAILED: ${label} (exit ${res.status ?? 1}, ${sec}s)`);
    process.exit(res.status ?? 1);
  }
  console.log(`PASS: ${label} (${sec}s)`);
}

// --- QUICK ---
run("Rust workspace unit & invariant tests", "cargo", ["test", "--workspace"]);
run("TypeScript strict typecheck", "npm", ["run", "typecheck"], path.join(rootDir, "web"));

if (mode === "quick") {
  console.log("\nALL QUICK GATES PASSED.");
  process.exit(0);
}

// --- FULL ---
run("Build WASM (+simd128)", "bash", ["scripts/build-wasm.sh"]);
run("Headless bit-exact determinism check", "cargo", [
  "run",
  "--release",
  "-p",
  "sim-cli",
  "--",
  "replay-check",
]);
run("Headless Monte Carlo smoke sweep (10 runs)", "cargo", [
  "run",
  "--release",
  "-p",
  "sim-cli",
  "--",
  "sweep",
  "--runs",
  "10",
  "--profile",
  "skilled",
]);
if (mode === "release") {
  run("Headless balance corridors (20 seeds × 3 profiles)", "cargo", [
    "run", "--release", "-p", "sim-cli", "--", "sweep",
    "--runs", "20", "--profile", "all", "--assert-balance",
  ]);
}

run("Vite production build", "npm", ["run", "build"], path.join(rootDir, "web"));

if (mode === "full") {
  console.log("\nALL FULL GATES PASSED.");
  process.exit(0);
}

// --- RELEASE ---
run("Package itch.io HTML5 ZIP", "bash", ["scripts/pack-itch.sh"]);
const zipPath = path.join(rootDir, "dist", "latticebreak-itch.zip");
const zipKb = Math.ceil(fs.statSync(zipPath).size / 1024);
const maxKb = 1800;
const wasmPath = path.join(rootDir, "web/public/wasm/latticebreak_sim.wasm");
const wasmKb = (await import("node:zlib")).gzipSync(fs.readFileSync(wasmPath)).length / 1024;
if (wasmKb >= 150) {
  console.error(`FAILED: WASM gzip is ${wasmKb.toFixed(1)} KB (budget < 150 KB).`);
  process.exit(1);
}
if (fs.statSync(zipPath).size >= maxKb * 1024) {
  console.error(`FAILED: itch.io ZIP ${zipKb} KB exceeds ${maxKb} KB gate.`);
  process.exit(1);
}
console.log(`\nALL RELEASE GATES PASSED (itch.io ZIP: ${zipKb} KB < ${maxKb} KB; WASM gzip: ${wasmKb.toFixed(1)} KB).`);
