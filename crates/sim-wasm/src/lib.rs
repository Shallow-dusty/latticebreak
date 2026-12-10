//! Zero-dependency, zero-copy raw `extern "C"` WebAssembly FFI bridge.
//! Single-threaded + SIMD128 (no SharedArrayBuffer -> 100% Safari/Chrome/Firefox/itch.io compatible).

use core::cell::UnsafeCell;
use sim_core::bot::BotProfile;
use sim_core::builds::ChassisId;
use sim_core::protocol::{AudioEvent, GpuInstance, HudSnapshot, InputFrame, UpgradeChoice};
use sim_core::world::{RunMode, World};

struct WorldSlot(UnsafeCell<Option<World>>);
unsafe impl Sync for WorldSlot {}

static WORLD: WorldSlot = WorldSlot(UnsafeCell::new(None));

#[inline]
fn world_mut() -> &'static mut World {
    // SAFETY: WASM execution is strictly single-threaded; no re-entrancy across FFI calls.
    let slot = unsafe { &mut *WORLD.0.get() };
    slot.get_or_insert_with(|| World::new(20261209, ChassisId::Vectra01))
}

#[no_mangle]
pub extern "C" fn sim_init(seed_lo: u32, seed_hi: u32, chassis_id: u32) {
    let seed = (seed_lo as u64) | ((seed_hi as u64) << 32);
    world_mut().reset(seed, ChassisId::from_u32(chassis_id));
}

#[no_mangle]
pub extern "C" fn sim_step(
    move_x: f32,
    move_y: f32,
    aim_x: f32,
    aim_y: f32,
    input_flags: u32,
) {
    world_mut().step(
        InputFrame {
            move_x,
            move_y,
            aim_x,
            aim_y,
            flags: input_flags,
        },
        true,
    );
}

#[no_mangle]
pub extern "C" fn sim_choose_upgrade(slot_idx: u32) {
    world_mut().choose_upgrade(slot_idx);
}

#[no_mangle]
pub extern "C" fn sim_enter_endless() {
    world_mut().enter_endless();
}

#[no_mangle]
pub extern "C" fn sim_set_bot_mode(profile: u32) {
    world_mut().bot_profile = BotProfile::from_u32(profile);
}

#[no_mangle]
pub extern "C" fn sim_debug_jump_wave(act: u32) {
    world_mut().debug_jump_wave(act);
}

#[no_mangle]
pub extern "C" fn sim_debug_spawn_shard_cluster(x: f32, y: f32, count: u32) {
    world_mut().debug_spawn_shard_cluster(x, y, count);
}

#[no_mangle]
pub extern "C" fn sim_set_run_mode(mode: u32) {
    world_mut().set_run_mode(if mode == 1 { RunMode::ZeroGun } else { RunMode::Arcade });
}

#[no_mangle]
pub extern "C" fn sim_contract_bits() -> u32 {
    world_mut().contract_bits()
}

#[no_mangle]
pub extern "C" fn sim_pull_energy() -> f32 {
    world_mut().pull_energy
}

#[no_mangle]
pub extern "C" fn sim_debug_set_contract(id: u32) {
    world_mut().debug_set_contract(id);
}

/// Five three-bit weapon ranks followed by the eight equipped evolution bits.
#[no_mangle]
pub extern "C" fn sim_build_bits() -> u32 {
    let loadout = &world_mut().loadout;
    let mut bits = u32::from(loadout.evolutions_mask) << 15;
    for (i, &rank) in loadout.weapon_ranks.iter().enumerate() {
        bits |= u32::from(rank) << (i * 3);
    }
    bits
}

#[no_mangle]
pub extern "C" fn sim_arena_event_bits() -> u32 {
    world_mut().arena_event_bits()
}

// --- Zero-Copy Linear Memory Pointers ---

#[no_mangle]
pub extern "C" fn sim_instances_ptr() -> *const GpuInstance {
    world_mut().gpu_instances.as_ptr()
}

#[no_mangle]
pub extern "C" fn sim_instances_len() -> u32 {
    world_mut().gpu_instance_len as u32
}

#[no_mangle]
pub extern "C" fn sim_lattice_verts_ptr() -> *const f32 {
    world_mut().lattice.gpu_line_verts.as_ptr()
}

#[no_mangle]
pub extern "C" fn sim_lattice_verts_len() -> u32 {
    world_mut().lattice.gpu_line_verts.len() as u32
}

#[no_mangle]
pub extern "C" fn sim_hud_ptr() -> *const HudSnapshot {
    &world_mut().hud as *const HudSnapshot
}

#[no_mangle]
pub extern "C" fn sim_audio_events_ptr() -> *const AudioEvent {
    world_mut().audio_events.as_ptr()
}

#[no_mangle]
pub extern "C" fn sim_audio_events_len() -> u32 {
    world_mut().audio_event_len as u32
}

#[no_mangle]
pub extern "C" fn sim_upgrade_choices_ptr() -> *const UpgradeChoice {
    world_mut().upgrade_choices.as_ptr()
}
