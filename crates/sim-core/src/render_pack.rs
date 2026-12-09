//! Packs live SoA world state into the flat `#[repr(C)] GpuInstance` array
//! in strict visual-readability Z-order:
//!   Layer 0: Decay juice particles & shock rings (Tier 1, alpha capped)
//!   Layer 1: Volatile Shards (Tier 2 cyan dormant -> gold armed/chaining)
//!   Layer 2: Player Prism, Snap Halo & Friendly Projectiles (Tier 2 ivory/cyan)
//!   Layer 3: Enemies, Bosses, >=600ms Telegraphs & White-Core Crimson Bullets (Tier 3 HIGHEST!)

use crate::config::{
    COL_BOSS_CORE, COL_ENEMY_DRIFTER, COL_ENEMY_SIPHON, COL_ENEMY_SPLITTER, COL_FRIENDLY_BOLT,
    COL_PLAYER_CORE, COL_SHARD_ARMED, COL_SHARD_DORMANT, COL_THREAT_CRIMSON, MAX_GPU_INSTANCES,
    MAX_PARTICLES, PLAYER_VISUAL_R,
};
use crate::entities::EnemyKind;
use crate::protocol::{
    pack_shape_flags, GpuInstance, ShapeId, FLAG_DASHED, FLAG_HIT_FLASH, FLAG_HOLLOW,
    FLAG_WHITE_CORE,
};
use crate::world::World;

#[inline]
fn push_inst(buf: &mut [GpuInstance], len: &mut usize, inst: GpuInstance) {
    if *len < MAX_GPU_INSTANCES {
        buf[*len] = inst;
        *len += 1;
    }
}

pub fn pack_world_instances(world: &mut World) {
    let mut n = 0usize;
    let buf = &mut world.gpu_instances;

    // -------------------------------------------------------------------------
    // LAYER 0: Non-lethal decay particles & shockwave rings (Tier 1)
    // -------------------------------------------------------------------------
    for i in 0..MAX_PARTICLES {
        let life = world.particles.life[i];
        if life <= 0.0 {
            continue;
        }
        let frac = (life / world.particles.max_life[i]).clamp(0.0, 1.0);
        let raw_col = world.particles.rgba[i];
        let base_a = ((raw_col >> 24) & 0xFF) as f32;
        let faded_a = (base_a * frac) as u32;
        let rgba = (raw_col & 0x00FF_FFFF) | (faded_a << 24);
        let shape = match world.particles.shape_id[i] {
            7 => ShapeId::ShockRing,
            1 => ShapeId::Diamond,
            _ => ShapeId::Circle,
        };
        let scale = if shape == ShapeId::ShockRing {
            world.particles.size[i] * (1.0 + (1.0 - frac) * 2.2)
        } else {
            world.particles.size[i] * (0.4 + 0.6 * frac)
        };
        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.particles.x[i],
                y: world.particles.y[i],
                rot: world.particles.rot[i],
                scale,
                rgba_packed: rgba,
                shape_flags: pack_shape_flags(shape, 0, 0),
                glow_param: if shape == ShapeId::ShockRing { 1.35 * frac } else { 0.35 * frac },
                aux_param: 1.0 - frac,
            },
        );
    }

    // -------------------------------------------------------------------------
    // LAYER 1: Volatile Shards (Tier 2: cyan dormant -> molten gold armed/chaining)
    // -------------------------------------------------------------------------
    let pulse = (world.tick as f32 * 0.14).sin() * 0.5 + 0.5;
    for i in 0..world.shards.len {
        let st = world.shards.state[i];
        let (col, scale, glow) = match st {
            2 => (COL_SHARD_ARMED, 9.5 + pulse * 2.5, 2.0),
            1 => (COL_SHARD_ARMED, 7.0 + pulse * 1.4, 1.25),
            _ => {
                // Blink during final 1.5s before expiring
                let ttl = world.shards.ttl[i];
                let blink = if ttl < 90 && (ttl / 5) % 2 == 0 { 0.35 } else { 1.0 };
                (COL_SHARD_DORMANT, 5.8 * blink, 0.75 * blink)
            }
        };
        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.shards.x[i],
                y: world.shards.y[i],
                rot: (i as f32 * 0.7) + world.tick as f32 * 0.03,
                scale,
                rgba_packed: col,
                shape_flags: pack_shape_flags(ShapeId::Diamond, 0, 1),
                glow_param: glow,
                aux_param: pulse,
            },
        );
    }

    // -------------------------------------------------------------------------
    // LAYER 2: Player Prism, Snap Halo & Friendly Projectiles (Tier 2)
    // -------------------------------------------------------------------------
    // Subtle dashed Snap trigger ring when Phase-Snap is ready
    if world.snap_cooldown == 0 {
        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.player_x,
                y: world.player_y,
                rot: world.tick as f32 * 0.01,
                scale: world.loadout.snap_radius(),
                rgba_packed: crate::config::rgba(0x5E, 0xEA, 0xD4, 0x55),
                shape_flags: pack_shape_flags(ShapeId::ShockRing, FLAG_DASHED | FLAG_HOLLOW, 2),
                glow_param: 0.4,
                aux_param: 0.02,
            },
        );
    }

    // Friendly projectiles
    for i in 0..world.bullets.len {
        if world.bullets.team[i] != 0 {
            continue;
        }
        let rot = world.bullets.vy[i].atan2(world.bullets.vx[i]);
        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.bullets.x[i],
                y: world.bullets.y[i],
                rot,
                scale: world.bullets.radius[i] * 1.6,
                rgba_packed: COL_FRIENDLY_BOLT,
                shape_flags: pack_shape_flags(ShapeId::Needle, 0, 2),
                glow_param: 0.95,
                aux_param: 0.0,
            },
        );
    }

    // Player faceted prism core
    let player_flags = if world.player_iframes > 0 && (world.tick % 4) < 2 {
        FLAG_HIT_FLASH
    } else {
        0
    };
    push_inst(
        buf,
        &mut n,
        GpuInstance {
            x: world.player_x,
            y: world.player_y,
            rot: world.player_aim_angle,
            scale: PLAYER_VISUAL_R,
            rgba_packed: COL_PLAYER_CORE,
            shape_flags: pack_shape_flags(ShapeId::Diamond, player_flags, 2),
            glow_param: 1.35,
            aux_param: 0.0,
        },
    );

    // -------------------------------------------------------------------------
    // LAYER 3: Lethal Threats (Enemies, Bosses, Telegraphs & Crimson Bullets)
    // Always drawn LAST so explosions/shards can NEVER obscure lethal threats!
    // -------------------------------------------------------------------------
    for i in 0..world.enemies.len {
        let kind = EnemyKind::from_u8(world.enemies.kind[i]);
        let hit_flag = if world.enemies.hit_flash[i] > 0 { FLAG_HIT_FLASH } else { 0 };

        // Lancer >=600ms telegraph beam preview
        if kind == EnemyKind::BeamLancer && world.enemies.ai_state[i] == 1 {
            push_inst(
                buf,
                &mut n,
                GpuInstance {
                    x: world.enemies.x[i],
                    y: world.enemies.y[i],
                    rot: world.enemies.aux_angle[i],
                    scale: 320.0,
                    rgba_packed: COL_THREAT_CRIMSON,
                    shape_flags: pack_shape_flags(ShapeId::TelegraphBeam, FLAG_DASHED, 3),
                    glow_param: 1.4,
                    aux_param: (world.enemies.state_timer[i] / 0.60).clamp(0.0, 1.0),
                },
            );
        }

        let (shape, col, flags, glow) = match kind {
            EnemyKind::SwarmDrifter => (ShapeId::Chevron, COL_ENEMY_DRIFTER, hit_flag, 0.85),
            EnemyKind::HexOrbiter => (
                ShapeId::HexRing,
                COL_THREAT_CRIMSON,
                hit_flag | FLAG_HOLLOW | FLAG_WHITE_CORE,
                1.2,
            ),
            EnemyKind::PrismSplitter => (ShapeId::DualRhombus, COL_ENEMY_SPLITTER, hit_flag, 1.05),
            EnemyKind::BeamLancer => (
                ShapeId::Needle,
                COL_THREAT_CRIMSON,
                hit_flag | FLAG_WHITE_CORE,
                1.3,
            ),
            EnemyKind::ShardSiphon => (
                ShapeId::OctagonVortex,
                COL_ENEMY_SIPHON,
                hit_flag | FLAG_HOLLOW,
                1.35,
            ),
            EnemyKind::MidBossHexWeaver | EnemyKind::FinalBossMonolith => (
                ShapeId::HexRing,
                COL_BOSS_CORE,
                hit_flag | FLAG_HOLLOW | FLAG_WHITE_CORE,
                1.75,
            ),
        };

        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.enemies.x[i],
                y: world.enemies.y[i],
                rot: world.enemies.rot[i],
                scale: world.enemies.radius[i],
                rgba_packed: col,
                shape_flags: pack_shape_flags(shape, flags, 3),
                glow_param: glow,
                aux_param: if world.enemies.max_shield[i] > 0.0 {
                    world.enemies.shield[i] / world.enemies.max_shield[i]
                } else {
                    0.0
                },
            },
        );
    }

    // Enemy bullets — EXCLUSIVE Laser Crimson + Blazing White Core (>=7.2:1 contrast!)
    for i in 0..world.bullets.len {
        if world.bullets.team[i] != 1 {
            continue;
        }
        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.bullets.x[i],
                y: world.bullets.y[i],
                rot: 0.0,
                scale: world.bullets.radius[i] * 1.45,
                rgba_packed: COL_THREAT_CRIMSON,
                shape_flags: pack_shape_flags(ShapeId::Circle, FLAG_WHITE_CORE, 3),
                glow_param: 1.85,
                aux_param: 0.0,
            },
        );
    }

    world.gpu_instance_len = n;
    world.hud.gpu_instance_count = n as u32;
}
