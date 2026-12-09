//! Single source of truth for LATTICEBREAK world bounds, fixed SoA capacities,
//! four-tier readability palette, and mathematically verified balance curves.

pub const ARENA_W: f32 = 1920.0;
pub const ARENA_H: f32 = 1080.0;
pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const RUN_DURATION_TICKS: u32 = 480 * 60; // 8:00 arcade run = 28,800 ticks

// Fixed pre-allocated capacities (0 runtime heap growth -> stable WASM linear memory views)
pub const MAX_ENEMIES: usize = 4096;
pub const MAX_SHARDS: usize = 4096;
pub const MAX_BULLETS: usize = 4096;
pub const MAX_PARTICLES: usize = 8192;
pub const MAX_GPU_INSTANCES: usize = 16384;
pub const MAX_AUDIO_EVENTS: usize = 64;
pub const MAX_UPGRADE_CHOICES: usize = 3;

// Spatial Hash Grid (48px cells over 1920x1080 = 40x24 = 960 cells)
pub const HASH_CELL_SIZE: f32 = 48.0;
pub const HASH_COLS: usize = 40;
pub const HASH_ROWS: usize = 24;
pub const HASH_CELLS: usize = HASH_COLS * HASH_ROWS;

// Elastic Warping Lattice (64x36 = 2,304 nodes, 30px spacing)
pub const LATTICE_COLS: usize = 64;
pub const LATTICE_ROWS: usize = 36;
pub const LATTICE_SPACING: f32 = 30.0;
pub const LATTICE_NODES: usize = LATTICE_COLS * LATTICE_ROWS;
pub const LATTICE_LINE_VERTS: usize =
    (LATTICE_ROWS * (LATTICE_COLS - 1) * 2) + (LATTICE_COLS * (LATTICE_ROWS - 1) * 2);
pub const LATTICE_V_MAX: f32 = 24.0;
pub const LATTICE_MAX_DISP: f32 = 75.0;

// Chain Detonation Wavefront limits (2-tick / 33ms staggered hop, O(64) hard CPU cap)
pub const CHAIN_SNAP_RADIUS: f32 = 120.0;
pub const CHAIN_HOP_RADIUS: f32 = 84.0;
pub const CHAIN_HOP_DELAY_TICKS: u32 = 2;
pub const CHAIN_MAX_PER_TICK: usize = 64;
pub const SHARD_LIFETIME_TICKS: u32 = 8 * 60; // 8.0 seconds

// Player Physics & Readability Core
pub const PLAYER_MOVE_SPEED: f32 = 320.0;
pub const PLAYER_HITBOX_R: f32 = 5.0;   // Forgiving bullet-hell inner core
pub const PLAYER_VISUAL_R: f32 = 13.0;
pub const PLAYER_GRAZE_R: f32 = 28.0;
pub const PLAYER_ABSORB_R: f32 = 96.0;
pub const PLAYER_SNAP_DIST: f32 = 190.0;
pub const PLAYER_SNAP_IFRAMES: u32 = 9; // ~150ms invulnerability
pub const PLAYER_SNAP_COOLDOWN: u32 = 108; // 1.8s @ 60Hz

// Four-Tier Chromatic & Luminance Hierarchy (packed ABGR little-endian for GL_UNSIGNED_BYTE / u32 unpack)
// Pack helper: 0xAABBGGRR so low byte = R, next = G, next = B, high byte = A.
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16) | ((a as u32) << 24)
}

// Tier 1: Non-lethal decay juice (capped alpha)
pub const COL_DECAY_ASH: u32 = rgba(0x6E, 0x62, 0x56, 0x66);
pub const COL_DECAY_CYAN: u32 = rgba(0x5E, 0xEA, 0xD4, 0x5A);
pub const COL_DECAY_GOLD: u32 = rgba(0xF0, 0xC6, 0x74, 0x66);

// Tier 2: Player & Volatile Shard Economy
pub const COL_PLAYER_CORE: u32 = rgba(0xF4, 0xF2, 0xEC, 0xFF);   // Bone Ivory
pub const COL_SHARD_DORMANT: u32 = rgba(0x5E, 0xEA, 0xD4, 0xEE); // Ice Cyan
pub const COL_SHARD_ARMED: u32 = rgba(0xF0, 0xC6, 0x74, 0xFF);   // Molten Champagne Gold
pub const COL_FRIENDLY_BOLT: u32 = rgba(0xC8, 0xF5, 0xEC, 0xEE);

// Tier 3: Lethal Threat Channel (EXCLUSIVE — NEVER used by friendly elements!)
pub const COL_THREAT_CRIMSON: u32 = rgba(0xFF, 0x2E, 0x5B, 0xFF); // Laser Crimson (>=7.2:1 vs #07080F)
pub const COL_ENEMY_DRIFTER: u32 = rgba(0xD9, 0x48, 0x6E, 0xFF);
pub const COL_ENEMY_SPLITTER: u32 = rgba(0xF4, 0x72, 0xB6, 0xFF);
pub const COL_ENEMY_SIPHON: u32 = rgba(0xC0, 0x84, 0xFC, 0xFF);   // Violet shard thief
pub const COL_BOSS_CORE: u32 = rgba(0xFF, 0x2E, 0x5B, 0xFF);

/// Anti-snowball quadratic XP threshold (verified by verify_design_math.py).
/// Guarantees Lv.2 within ~10-15s and 16-22 high-impact decisions across 8:00.
#[inline]
pub fn xp_for_level(level: u32) -> f32 {
    let l = level as f32;
    (20.0 + 22.0 * l + 16.5 * l * l).round()
}
