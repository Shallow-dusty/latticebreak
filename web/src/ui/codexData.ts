/**
 * Declarative In-Game Resonance Codex metadata mirroring `crates/sim-core/src/builds.rs`.
 * Vital Shell lesson: zero need to leave the game to look up synergy recipes!
 */

export interface CodexEntry {
  id: number;
  name: string;
  tag: "WEAPON" | "MODULE" | "RESONANCE";
  desc: string;
}

export const CODEX: Record<number, CodexEntry> = {
  // 5 Core Weapons
  1: { id: 1, name: "Prism Lance", tag: "WEAPON", desc: "High-velocity piercing crystal needle." },
  2: { id: 2, name: "Orbit Saw", tag: "WEAPON", desc: "Rotating perimeter blades slicing incoming swarms." },
  3: { id: 3, name: "Arc Whip", tag: "WEAPON", desc: "Auto-chaining lightning arcs across close targets." },
  4: { id: 4, name: "Pulse Mortar", tag: "WEAPON", desc: "Heavy shock shells warping the lattice on impact." },
  5: { id: 5, name: "Flak Scatter", tag: "WEAPON", desc: "Short-range kinetic spread with heavy knockback." },

  // 15 Transformative Modules
  101: { id: 101, name: "Refractor Split", tag: "MODULE", desc: "Projectiles hitting volatile shards split into lasers." },
  102: { id: 102, name: "Gravity Tether", tag: "MODULE", desc: "Drags nearby shards into a dense comet wake behind you." },
  103: { id: 103, name: "Static Overload", tag: "MODULE", desc: "+8% chain hop radius & arc damage per rank." },
  104: { id: 104, name: "Implosion Core", tag: "MODULE", desc: "Explosions pull enemies inward before detonating." },
  105: { id: 105, name: "Kinetic Rebound", tag: "MODULE", desc: "Projectiles ricochet off arena walls and elites." },
  106: { id: 106, name: "Chrono Fracture", tag: "MODULE", desc: "Chain detonations briefly slow nearby enemy fire." },
  107: { id: 107, name: "Siphon Bane", tag: "MODULE", desc: "Volatile shards persist longer & deal bonus chain burst." },
  108: { id: 108, name: "Mirror Aegis", tag: "MODULE", desc: "Grazing charges shield repair & counter-pulses." },
  109: { id: 109, name: "Snap Capacitor", tag: "MODULE", desc: "Reduces Phase-Snap cooldown & widens ignition ring." },
  110: { id: 110, name: "Chain Amplifier", tag: "MODULE", desc: "+14% Snap trigger radius & +12% chain percolation range." },
  111: { id: 111, name: "Shard Prism Mag", tag: "MODULE", desc: "Wider Orbit absorption radius & faster XP pull." },
  112: { id: 112, name: "Overclock Drive", tag: "MODULE", desc: "Accelerates multiplier climb on chains & grazes." },
  113: { id: 113, name: "Pierce Lens", tag: "MODULE", desc: "+1 projectile pierce per rank through dense hordes." },
  114: { id: 114, name: "Velocity Coil", tag: "MODULE", desc: "+12% fire rate & faster shard wake momentum." },
  115: { id: 115, name: "Vortex Wake", tag: "MODULE", desc: "Phase-Snap leaves a brief implosive gravity lane." },

  // 8 Resonance Evolutions
  201: { id: 201, name: "Kaleidoscope Ray", tag: "RESONANCE", desc: "Prism Lance refracts off shards into 3 instant beams." },
  202: { id: 202, name: "Event Horizon", tag: "RESONANCE", desc: "Orbiting shards form a shield thrown out on Phase-Snap." },
  203: { id: 203, name: "Tesla Lattice", tag: "RESONANCE", desc: "Every chain detonation hop arcs lightning to nearby foes." },
  204: { id: 204, name: "Singularity Collapse", tag: "RESONANCE", desc: "Mortars collapse lattice inward then erupt in secondary nova." },
  205: { id: 205, name: "Ricochet Storm", tag: "RESONANCE", desc: "Flak shrapnel destroys bullets & rebounds at 1.4× speed." },
  206: { id: 206, name: "Bullet Time Ripple", tag: "RESONANCE", desc: "Chains ≥30 slow enemy projectiles to 35% for 0.7s." },
  207: { id: 207, name: "Supercritical Halo", tag: "RESONANCE", desc: "At ×25+ multiplier, ionized aura vaporizes drifters." },
  208: { id: 208, name: "Aegis Nova", tag: "RESONANCE", desc: "20 grazes restore 1 shield; shield break clears all bullets." },
};
