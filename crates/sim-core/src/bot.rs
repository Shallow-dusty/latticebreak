//! Built-in deterministic Auto-Playtest Bot (for `sim-cli` Monte Carlo QA & Devin T4 GPU demos).
//! Profiles: 0=Off, 1=Casual (passive), 2=Balanced, 3=Skilled (herds & snaps big shard clusters).

use crate::config::{ARENA_H, ARENA_W};
use crate::protocol::{InputFrame, INPUT_SNAP};
use crate::world::World;

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotProfile {
    Off = 0,
    Casual = 1,
    Balanced = 2,
    Skilled = 3,
}

impl BotProfile {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Self::Casual,
            2 => Self::Balanced,
            3 => Self::Skilled,
            _ => Self::Off,
        }
    }
}

/// Computes a deterministic control vector + Snap trigger directly from live `World` state.
/// TODO(gpt): Enhance Skilled bot with enemy-bullet threat repulsion & Siphon priority targeting.
pub fn compute_bot_input(world: &World, profile: BotProfile) -> InputFrame {
    if profile == BotProfile::Off {
        return InputFrame::default();
    }

    let px = world.player_x;
    let py = world.player_y;

    // 1. Repulsion from nearby enemies + enemy bullets
    let mut rx = 0.0f32;
    let mut ry = 0.0f32;
    let danger_r = match profile {
        BotProfile::Casual => 110.0,
        BotProfile::Balanced => 150.0,
        BotProfile::Skilled => 175.0,
        BotProfile::Off => 0.0,
    };
    let danger_r2 = danger_r * danger_r;

    for i in 0..world.enemies.len {
        let dx = px - world.enemies.x[i];
        let dy = py - world.enemies.y[i];
        let d2 = dx * dx + dy * dy;
        if d2 > 1.0 && d2 < danger_r2 {
            let inv = 1.0 / d2;
            rx += dx * inv * 6000.0;
            ry += dy * inv * 6000.0;
        }
    }

    for i in 0..world.bullets.len {
        if world.bullets.team[i] == 1 {
            let dx = px - world.bullets.x[i];
            let dy = py - world.bullets.y[i];
            let d2 = dx * dx + dy * dy;
            if d2 > 1.0 && d2 < (120.0 * 120.0) {
                let inv = 1.0 / d2;
                rx += dx * inv * 9500.0;
                ry += dy * inv * 9500.0;
            }
        }
    }

    // 2. Mild pull toward arena center + shard cluster centroid
    let mut ax = (ARENA_W * 0.5 - px) * 0.0025;
    let mut ay = (ARENA_H * 0.5 - py) * 0.0025;
    if world.shards.len > 0 {
        let sample_step = (world.shards.len / 48).max(1);
        let mut sx = 0.0f32;
        let mut sy = 0.0f32;
        let mut cnt = 0.0f32;
        let mut i = 0;
        while i < world.shards.len {
            sx += world.shards.x[i];
            sy += world.shards.y[i];
            cnt += 1.0;
            i += sample_step;
        }
        if cnt > 0.0 {
            let cx = sx / cnt;
            let cy = sy / cnt;
            let pull = if profile == BotProfile::Skilled { 0.006 } else { 0.003 };
            ax += (cx - px) * pull;
            ay += (cy - py) * pull;
        }
    }

    // Combine vectors + circular drift to keep kiting fluid
    let t = world.tick as f32 * 0.018;
    let mx = rx + ax + t.cos() * 0.35;
    let my = ry + ay + t.sin() * 0.35;
    let mlen = (mx * mx + my * my).sqrt();
    let (move_x, move_y) = if mlen > 1e-4 { (mx / mlen, my / mlen) } else { (1.0, 0.0) };

    // 3. Snap decision threshold differentiates Casual vs Balanced vs Skilled!
    let snap_threshold = match profile {
        BotProfile::Casual => 9999, // Almost never snaps (tests passive curve)
        BotProfile::Balanced => 12,
        BotProfile::Skilled => 22,
        BotProfile::Off => 9999,
    };
    let mut flags = 0u32;
    if world.snap_cooldown == 0
        && (world.hud.armed_shard_count >= snap_threshold || (rx * rx + ry * ry) > 25.0)
    {
        flags |= INPUT_SNAP;
    }

    InputFrame {
        move_x,
        move_y,
        aim_x: px + move_x * 100.0,
        aim_y: py + move_y * 100.0,
        flags,
    }
}

/// Deterministic upgrade card picker for headless runs (prioritizes Evolutions & Synergies).
pub fn choose_bot_upgrade(world: &World, profile: BotProfile) -> u32 {
    if profile == BotProfile::Casual {
        return 0;
    }
    for (idx, c) in world.upgrade_choices.iter().enumerate() {
        if c.kind == 2 {
            return idx as u32; // Always grab Resonance Evolution!
        }
    }
    for (idx, c) in world.upgrade_choices.iter().enumerate() {
        if c.synergy_partner != 0 {
            return idx as u32; // Build toward active synergy!
        }
    }
    0
}
