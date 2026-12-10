//! Strict #[repr(C)] ABI contracts shared between sim-core, sim-wasm, and TypeScript WebGL2/Audio.
//! DO NOT reorder fields without updating `web/src/wasmBridge.ts` and `protocol_abi_sizes` test.

/// Procedural 2D SDF shape IDs decoded inside `web/src/renderer/shaders.ts`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeId {
    Circle = 0,          // Enemy bullets (with white-hot core flag), particles
    Diamond = 1,         // Player Prism, Volatile Shards
    Chevron = 2,         // Swarm Drifter
    HexRing = 3,         // Hex Orbiter, Monolith outer shell
    DualRhombus = 4,     // Prism Splitter
    Needle = 5,          // Beam Lancer
    OctagonVortex = 6,   // Shard Siphon
    ShockRing = 7,       // Expanding chain detonation ring / snap halo
    TelegraphBeam = 8,   // >=600ms crimson lock-on dashed laser preview
    MirrorEdge = 9,      // Thin Layer 1 arena boundary
}

/// Bitflags packed into `GpuInstance.shape_flags` (bits 8..15).
pub const FLAG_WHITE_CORE: u32 = 1 << 8;     // Lethal Tier-3 white-hot center
pub const FLAG_HOLLOW: u32 = 1 << 9;         // Ring / wireframe silhouette
pub const FLAG_DASHED: u32 = 1 << 10;        // Telegraph dashed ray or orbit ring
pub const FLAG_HIT_FLASH: u32 = 1 << 11;     // Brief white damage flash
pub const FLAG_FRACTURE: u32 = 1 << 14;      // Lattice-pull strand or rotating well ring

#[inline]
pub const fn pack_shape_flags(shape: ShapeId, flags: u32, layer: u32) -> u32 {
    (shape as u32 & 0xFF) | (flags & 0xFF00) | ((layer & 0xFF) << 16)
}

/// Interleaved 32-byte WebGL2 per-instance vertex attribute layout.
/// Uploaded directly from WASM linear memory via zero-copy `gl.bufferSubData`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct GpuInstance {
    pub x: f32,
    pub y: f32,
    pub rot: f32,
    pub scale: f32,
    pub rgba_packed: u32, // 0xAABBGGRR
    pub shape_flags: u32, // bits 0..7 shape_id, 8..15 flags, 16..23 layer
    pub glow_param: f32,  // Bloom intensity multiplier (0.0 .. 2.5)
    pub aux_param: f32,   // Secondary SDF parameter (length ratio, thickness, pulse phase)
}

/// Input bitflags passed every 60Hz tick from JS or automated Bot.
pub const INPUT_SNAP: u32 = 1 << 0;
pub const INPUT_MANUAL_AIM: u32 = 1 << 1;
pub const INPUT_FIRE_HOLD: u32 = 1 << 2;
pub const INPUT_PULL: u32 = 1 << 3;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct InputFrame {
    pub move_x: f32,
    pub move_y: f32,
    pub aim_x: f32,
    pub aim_y: f32,
    pub flags: u32,
}

/// Game phase states read by TypeScript UI.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamePhase {
    Title = 0,
    Playing = 1,
    LevelUp = 2,
    Victory = 3,
    GameOver = 4,
    Endless = 5,
}

/// Single flat HUD & Telemetry snapshot read zero-copy by JS every frame.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct HudSnapshot {
    pub tick: u32,
    pub phase: u32,
    pub act: u32,                // 1..=4 (5 = Endless)
    pub level: u32,
    pub hp: u32,
    pub max_hp: u32,
    pub xp: f32,
    pub xp_next: f32,
    pub score: u32,
    pub multiplier: f32,         // 1.0 .. 99.0 Overclock multiplier
    pub snap_cooldown_frac: f32, // 0.0 = ready, 1.0 = full cooldown
    pub active_chain_count: u32,
    pub max_chain_record: u32,
    pub armed_shard_count: u32,  // Shards currently inside Snap range
    pub active_enemies: u32,
    pub active_shards: u32,
    pub active_bullets: u32,
    pub active_particles: u32,
    pub gpu_instance_count: u32,
    pub camera_shake_x: f32,
    pub camera_shake_y: f32,
    pub chroma_aberration: f32,  // 0.0 .. 1.0 post-FX pulse
    pub hitstop_ticks: u32,
    pub boss_hp_frac: f32,       // < 0.0 when no boss active
    pub boss_shield_frac: f32,   // Monolith Prism fracture shield
    pub lattice_max_strain: f32, // Telemetry & debug verification
}

/// Discrete audio trigger written into a flat ring buffer for `web/src/audio/synthAudio.ts`.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioEventKind {
    WeaponFire = 1,
    EnemyHit = 2,
    EnemyKill = 3,
    ShardAbsorb = 4,
    PhaseSnap = 5,
    ChainHop = 6,      // param0 = hop depth -> maps directly to D-minor pentatonic scale!
    PlayerGraze = 7,
    PlayerHurt = 8,
    LevelUp = 9,
    BossBreak = 10,
    GateShattered = 11,
    BountyHarvested = 12,
    LatticePull = 13,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct AudioEvent {
    pub kind: u32,
    pub param0: f32, // e.g., pentatonic note index or chain count
    pub param1: f32, // e.g., intensity 0..1 or stereo pan -1..1
}

/// Upgrade card offered during `GamePhase::LevelUp` (3 cards max).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct UpgradeChoice {
    pub item_id: u32,          // Maps to BuildItemId in builds.rs & web codex
    pub kind: u32,             // 0 = Weapon, 1 = Module, 2 = Resonance Evolution, 3 = Contract
    pub next_rank: u32,
    pub synergy_partner: u32,  // 0 = none, else item_id that triggers a Resonance Evolution!
    pub evolution_id: u32,     // 0 = none, else resulting Evolution ID
}
