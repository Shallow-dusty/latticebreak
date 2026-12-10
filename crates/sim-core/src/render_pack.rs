//! Packs live SoA world state into the flat `#[repr(C)] GpuInstance` array
//! in strict visual-readability Z-order:
//!   Layer 0: Decay juice particles & shock rings (Tier 1, alpha capped)
//!   Layer 1: Volatile Shards (Tier 2 cyan dormant -> gold armed/chaining)
//!   Layer 2: Player Prism, Snap Halo & Friendly Projectiles (Tier 2 ivory/cyan)
//!   Layer 3: Enemies, Bosses, >=600ms Telegraphs & White-Core Crimson Bullets (Tier 3 HIGHEST!)

use crate::arena_events::{ArenaEvents, BOUNTY_R, EVENT_LIFE, GATE_HALF};
use crate::builds::{CONTRACT_MIRROR, CONTRACT_WELL, EVO_SUPERCRITICAL_HALO};
use crate::combat::{ring_position, EVENT_SHIELD_RADIUS, MORTAR, SAW_RADIUS, SINGULARITY};
use crate::config::{
    rgba, COL_BOSS_CORE, COL_ENEMY_DRIFTER, COL_ENEMY_SIPHON, COL_ENEMY_SPLITTER,
    COL_FRIENDLY_BOLT, COL_PLAYER_CORE, COL_SHARD_ARMED, COL_SHARD_DORMANT, COL_THREAT_CRIMSON,
    ARENA_H, ARENA_W, FIXED_DT, MAX_GPU_INSTANCES, MAX_PARTICLES, PLAYER_GRAZE_R, PLAYER_VISUAL_R,
};
use crate::entities::EnemyKind;
use crate::fracture::WELL_CENTER;
use crate::protocol::{
    pack_shape_flags, GpuInstance, ShapeId, FLAG_DASHED, FLAG_FRACTURE, FLAG_HIT_FLASH, FLAG_HOLLOW,
    FLAG_WHITE_CORE,
};
use crate::trails::SNAP_SLASH_TICKS;
use crate::world::{
    monolith_warning_ticks, World, CHARGE_WARNING_TICKS, LANCER_DASH_LENGTH, MONOLITH_DASH_LENGTH,
    ORBITER_CHARGE_TICKS,
};

const PLAYER_INSTANCES: usize = 11; // Includes the pull strand and two rings.
const MAX_SNAP_LINKS: usize = 96;
const ARENA_EVENT_INSTANCES: usize = 18; // Three gates, bounty, four walls and two well rings.

#[inline]
fn push_inst(buf: &mut [GpuInstance], len: &mut usize, inst: GpuInstance) {
    if *len < buf.len() {
        buf[*len] = inst;
        *len += 1;
    }
}

pub fn pack_world_instances(world: &mut World) {
    let mut n = 0usize;
    let mirror = world.has_contract(CONTRACT_MIRROR);
    let well = world.has_contract(CONTRACT_WELL);
    let hop_radius = world.chain_hop_radius();
    // Reserve room for every lethal object even if lower layers saturate.
    let threats = world.enemies.len
        + (0..world.bullets.len)
            .filter(|&i| world.bullets.team[i] == 1 && world.bullets.ttl[i] > 0)
            .count()
        + (0..world.enemies.len)
            .filter(|&i| warning(world, i).is_some())
            .count();
    let boss_overlays = 3 * world.enemies.kind[..world.enemies.len]
        .iter()
        .filter(|&&kind| kind == EnemyKind::FinalBossMonolith as u8)
        .count();
    let player_cap = MAX_GPU_INSTANCES.saturating_sub(threats + boss_overlays);
    let scene_cap = player_cap.saturating_sub(PLAYER_INSTANCES);
    let shard_cap = scene_cap.saturating_sub(world.shards.len);
    let link_cap = shard_cap.saturating_sub(if world.snap_cooldown == 0 {
        MAX_SNAP_LINKS
    } else {
        0
    });
    let buf = &mut world.gpu_instances[..link_cap.saturating_sub(ARENA_EVENT_INSTANCES)];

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
    let buf = &mut world.gpu_instances[..link_cap];
    let pulse = (world.tick as f32 * 0.14).sin() * 0.5 + 0.5;
    pack_arena_events(&world.arena_events, world.tick, pulse, buf, &mut n);
    if mirror {
        let corners = [(6.0, 6.0), (ARENA_W - 6.0, 6.0), (ARENA_W - 6.0, ARENA_H - 6.0), (6.0, ARENA_H - 6.0)];
        for i in 0..4 {
            let (x, y) = corners[i];
            let (ex, ey) = corners[(i + 1) % 4];
            let (dx, dy) = (ex - x, ey - y);
            push_inst(buf, &mut n, GpuInstance {
                x, y, rot: dy.atan2(dx), scale: dx.hypot(dy),
                rgba_packed: rgba(0x86, 0xE9, 0xD7, 0x5C),
                shape_flags: pack_shape_flags(ShapeId::MirrorEdge, 0, 1),
                glow_param: 0.0,
                aux_param: 0.0,
            });
        }
    }
    if well {
        pack_well(buf, &mut n, WELL_CENTER, world.tick, 1, 65.0, 0.0);
    }
    for (trail, life, peak, flash) in [
        (&world.trail.history[..], 10, 74.0, false),
        (&world.trail.snap_path[..], 15, 170.0, true),
    ] {
        for g in trail {
            let age = world.tick.saturating_sub(g.tick);
            if g.tick == 0 || age >= life {
                continue;
            }
            let fade = 1.0 - age as f32 / life as f32;
            let alpha = (peak * fade * fade) as u8;
            push_inst(
                buf,
                &mut n,
                GpuInstance {
                    x: g.x,
                    y: g.y,
                    rot: g.angle,
                    scale: 11.0 + 4.0 * fade,
                    rgba_packed: if flash {
                        rgba(0xCC, 0xF9, 0xF5, alpha)
                    } else {
                        rgba(0x5E, 0xEA, 0xD4, alpha)
                    },
                    shape_flags: pack_shape_flags(ShapeId::Diamond, 0, 1),
                    glow_param: 0.3 + 0.7 * fade,
                    aux_param: 0.0,
                },
            );
        }
    }
    for arc in &world.chain.fractures {
        if arc.expires <= world.tick {
            continue;
        }
        let fade = (arc.expires - world.tick) as f32 / 10.0;
        pack_beam(
            buf,
            &mut n,
            arc.from,
            arc.to,
            rgba(0xF0, 0xC6, 0x74, (160.0 * fade) as u8),
            2.0 + fade,
        );
    }
    let in_snap_range = if world.snap_cooldown == 0 {
        pack_snap_links(
            &world.shards,
            (world.player_x, world.player_y),
            world.loadout.snap_radius(),
            hop_radius,
            pulse,
            &mut world.gpu_instances[..shard_cap],
            &mut n,
        )
    } else {
        0
    };
    let buf = &mut world.gpu_instances[..scene_cap];
    for i in 0..world.shards.len {
        let st = world.shards.state[i];
        let (col, scale, glow) = match st {
            2 => (COL_SHARD_ARMED, 9.5 + pulse * 2.5, 2.0),
            1 => (COL_SHARD_ARMED, 7.0 + pulse * 1.4, 1.25),
            _ => {
                // Blink during final 1.5s before expiring
                let ttl = world.shards.ttl[i];
                let blink = if ttl < 90 && (ttl / 5) % 2 == 0 {
                    0.35
                } else {
                    1.0
                };
                let color = if world.shards.gold[i] {
                    COL_SHARD_ARMED
                } else {
                    COL_SHARD_DORMANT
                };
                (color, 6.6 * blink, 0.88 * blink)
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
    // Friendly projectiles
    for i in 0..world.bullets.len {
        if world.bullets.team[i] != 0 {
            continue;
        }
        let rot = world.bullets.vy[i].atan2(world.bullets.vx[i]);
        let (shape, scale) = match world.bullets.kind[i] {
            MORTAR => (ShapeId::Circle, world.bullets.radius[i] * 1.5),
            SINGULARITY => (ShapeId::ShockRing, 48.0 + world.bullets.ttl[i] as f32),
            _ => (ShapeId::Needle, world.bullets.radius[i] * 2.15),
        };
        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.bullets.x[i],
                y: world.bullets.y[i],
                rot,
                scale,
                rgba_packed: COL_FRIENDLY_BOLT,
                shape_flags: pack_shape_flags(shape, 0, 2),
                glow_param: 1.25,
                aux_param: 0.0,
            },
        );
    }

    let (px, py) = (world.player_x, world.player_y);
    let saw = world.loadout.weapon_ranks[1];
    for (count, radius, scale, dir, color) in [
        (
            if saw > 0 { saw + 1 } else { 0 },
            SAW_RADIUS,
            13.0,
            1.0,
            COL_FRIENDLY_BOLT,
        ),
        (
            world.stored_shards,
            EVENT_SHIELD_RADIUS,
            5.0,
            -1.0,
            COL_SHARD_ARMED,
        ),
    ] {
        for k in 0..count {
            let a = world.orbit_angle * dir + k as f32 * (core::f32::consts::TAU / count as f32);
            let (x, y) = ring_position(px, py, a, radius);
            push_inst(
                buf,
                &mut n,
                GpuInstance {
                    x,
                    y,
                    rot: a,
                    scale,
                    rgba_packed: color,
                    shape_flags: pack_shape_flags(ShapeId::Diamond, 0, 2),
                    glow_param: 0.87,
                    aux_param: 0.0,
                },
            );
        }
    }
    // Anchor, rings and the slash always have room, even if lower layers saturate.
    let buf = &mut world.gpu_instances[..player_cap];
    if world.fracture.pull_hold_ticks > 0 {
        let anchor = world.fracture.pull_anchor;
        let (dx, dy) = (anchor.0 - px, anchor.1 - py);
        push_inst(buf, &mut n, GpuInstance {
            x: px, y: py, rot: dy.atan2(dx), scale: dx.hypot(dy),
            rgba_packed: rgba(0x73, 0xF3, 0xF1, 0xDA),
            shape_flags: pack_shape_flags(ShapeId::TelegraphBeam, FLAG_FRACTURE, 2),
            glow_param: 1.12,
            aux_param: world.tick as f32 * 0.15,
        });
        pack_well(buf, &mut n, anchor, world.tick, 2, 49.0, world.fracture.pull_hold_ticks as f32);
    }
    if world.multiplier >= 25.0 && world.loadout.has_evolution(EVO_SUPERCRITICAL_HALO) {
        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: px,
                y: py,
                rot: world.orbit_angle,
                scale: 88.0 / 0.92,
                rgba_packed: rgba(0x5E, 0xEA, 0xD4, 0x60),
                shape_flags: pack_shape_flags(ShapeId::ShockRing, FLAG_DASHED, 2),
                glow_param: 0.45,
                aux_param: 0.016,
            },
        );
    }

    pack_player(world, &mut n, player_cap, in_snap_range > 0, pulse);

    // -------------------------------------------------------------------------
    // LAYER 3: Lethal Threats (Enemies, Bosses, Telegraphs & Crimson Bullets)
    // Always drawn LAST so explosions/shards can NEVER obscure lethal threats!
    // -------------------------------------------------------------------------
    // Compute only the copyable warning data before reborrowing the instance buffer.
    for i in 0..world.enemies.len {
        let warning = warning(world, i);
        let buf = &mut world.gpu_instances[..];
        let kind = EnemyKind::from_u8(world.enemies.kind[i]);
        let hit_flag = if world.enemies.hit_flash[i] > 0 { FLAG_HIT_FLASH } else { 0 };

        let state = world.enemies.ai_state[i];
        let timer = world.enemies.state_timer[i];

        if let Some((ticks, length)) = warning {
            push_inst(
                buf,
                &mut n,
                GpuInstance {
                    x: world.enemies.x[i],
                    y: world.enemies.y[i],
                    rot: world.enemies.aux_angle[i],
                    scale: length,
                    rgba_packed: COL_THREAT_CRIMSON,
                    shape_flags: pack_shape_flags(ShapeId::TelegraphBeam, FLAG_DASHED, 3),
                    glow_param: 1.4,
                    aux_param: (ticks / CHARGE_WARNING_TICKS as f32).clamp(0.0, 1.0),
                },
            );
        }

        let (shape, col, flags, mut glow) = match kind {
            EnemyKind::SwarmDrifter => (ShapeId::Chevron, COL_ENEMY_DRIFTER, hit_flag, 0.85),
            EnemyKind::HexOrbiter => (
                ShapeId::HexRing,
                COL_THREAT_CRIMSON,
                hit_flag | FLAG_HOLLOW | FLAG_WHITE_CORE,
                1.2,
            ),
            EnemyKind::PrismSplitter => (ShapeId::DualRhombus, COL_ENEMY_SPLITTER, 0, 0.80),
            EnemyKind::BeamLancer => (
                ShapeId::Needle,
                COL_THREAT_CRIMSON,
                hit_flag | FLAG_WHITE_CORE,
                1.3,
            ),
            EnemyKind::ShardSiphon => (ShapeId::OctagonVortex, COL_ENEMY_SIPHON, FLAG_HOLLOW, 0.78),
            EnemyKind::MidBossHexWeaver | EnemyKind::FinalBossMonolith => (
                ShapeId::HexRing,
                COL_BOSS_CORE,
                hit_flag | FLAG_HOLLOW | FLAG_WHITE_CORE,
                1.75,
            ),
        };

        let mut rot = world.enemies.rot[i];
        let mut scale = world.enemies.radius[i];
        match kind {
            EnemyKind::FinalBossMonolith => {
                let shield = world.enemies.shield[i] / world.enemies.max_shield[i].max(1.0);
                pack_monolith(
                    buf,
                    &mut n,
                    (world.enemies.x[i], world.enemies.y[i]),
                    scale,
                    world.tick,
                    state.max(1),
                    shield,
                );
                continue;
            }
            EnemyKind::PrismSplitter => {
                let damage = 1.0 - (world.enemies.hp[i] / world.enemies.max_hp[i]).clamp(0.0, 1.0);
                rot += (pulse * 2.0 - 1.0) * (0.12 + 0.25 * damage);
                scale *= 1.0 + 0.06 * pulse;
            }
            EnemyKind::HexOrbiter if state == 1 => {
                let charge = (timer / (ORBITER_CHARGE_TICKS as f32 * FIXED_DT)).clamp(0.0, 1.0);
                scale *= 1.0 + 0.18 * charge;
                glow += 0.75 * charge;
            }
            _ => {}
        }

        push_inst(
            buf,
            &mut n,
            GpuInstance {
                x: world.enemies.x[i],
                y: world.enemies.y[i],
                rot,
                scale,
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

    let buf = &mut world.gpu_instances[..];
    // Enemy bullets — EXCLUSIVE Laser Crimson + Blazing White Core (>=7.2:1 contrast!)
    for i in 0..world.bullets.len {
        if world.bullets.team[i] != 1 || world.bullets.ttl[i] == 0 {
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

fn pack_player(world: &mut World, n: &mut usize, cap: usize, primed: bool, pulse: f32) {
    let buf = &mut world.gpu_instances[..cap];
    let (x, y) = (world.player_x, world.player_y);
    let (aim, tick) = (world.player_aim_angle, world.tick);
    let cooldown = world.snap_cooldown as f32 / world.loadout.snap_cooldown_ticks() as f32;
    let snap_radius = world.loadout.snap_radius();
    let hit_flash = world.player_iframes > 0 && tick % 4 < 2;
    if let Some(slash) = world.trail.last_snap {
        let age = tick.saturating_sub(slash.tick);
        if age < SNAP_SLASH_TICKS {
            let t = age as f32 / SNAP_SLASH_TICKS as f32;
            let fade = 1.0 - t;
            let tint = |alpha| {
                if slash.detonated {
                    rgba(0xF7, 0xD7, 0x86, alpha)
                } else {
                    rgba(0x8A, 0xFB, 0xEF, alpha)
                }
            };
            let dx = slash.to.0 - slash.from.0;
            let dy = slash.to.1 - slash.from.1;
            let length = dx.hypot(dy);
            if length > 0.01 {
                push_inst(
                    buf,
                    n,
                    GpuInstance {
                        x: slash.from.0,
                        y: slash.from.1,
                        rot: dy.atan2(dx),
                        scale: length,
                        rgba_packed: tint((255.0 * fade.sqrt()) as u8),
                        shape_flags: pack_shape_flags(ShapeId::TelegraphBeam, FLAG_WHITE_CORE, 2),
                        glow_param: 1.15 * fade,
                        aux_param: 0.10 + 0.60 * fade * fade,
                    },
                );
            }
            push_inst(
                buf,
                n,
                GpuInstance {
                    x: slash.to.0,
                    y: slash.to.1,
                    rot: 0.0,
                    scale: 23.0 + t * 99.0,
                    rgba_packed: tint((180.0 * fade) as u8),
                    shape_flags: pack_shape_flags(ShapeId::ShockRing, FLAG_HOLLOW, 2),
                    glow_param: 0.55 * fade,
                    aux_param: 0.04 - 0.03 * t,
                },
            );
        }
    }

    let (scale, color, flags, glow, width) = if cooldown > 0.0 {
        (
            30.0 + 26.0 * cooldown,
            rgba(0x5E, 0xEA, 0xD4, 0x66),
            FLAG_HOLLOW,
            0.18,
            0.023,
        )
    } else if primed {
        (
            snap_radius,
            rgba(0xF0, 0xC6, 0x74, (168.0 + 32.0 * pulse) as u8),
            FLAG_HOLLOW | FLAG_DASHED,
            0.19 + 0.22 * pulse,
            0.014,
        )
    } else {
        (
            snap_radius,
            rgba(0x5E, 0xEA, 0xD4, 0x88),
            FLAG_HOLLOW | FLAG_DASHED,
            0.18,
            0.013,
        )
    };
    push_inst(
        buf,
        n,
        GpuInstance {
            x,
            y,
            rot: tick as f32 * 0.01,
            scale,
            rgba_packed: color,
            shape_flags: pack_shape_flags(ShapeId::ShockRing, flags, 2),
            glow_param: glow,
            aux_param: width,
        },
    );

    let breath = (1.0 - world.fracture.time_scale) * (0.5 + 0.5 * (tick as f32 * 0.065).sin());
    let (ax, ay) = ring_position(x, y, aim, 0.86 * PLAYER_VISUAL_R);
    for (x, y, shape, flags, scale, color, glow, aux) in [
        (
            x,
            y,
            ShapeId::ShockRing,
            FLAG_HOLLOW,
            PLAYER_GRAZE_R,
            rgba(0x5E, 0xEA, 0xD4, 0xC8),
            0.42 + 1.0 * breath,
            0.048,
        ),
        (
            ax,
            ay,
            ShapeId::TelegraphBeam,
            FLAG_DASHED,
            58.0,
            rgba(0x5E, 0xEA, 0xD4, 0x9E),
            0.0,
            0.0,
        ),
        (
            x,
            y,
            ShapeId::Chevron,
            FLAG_WHITE_CORE | if hit_flash { FLAG_HIT_FLASH } else { 0 },
            PLAYER_VISUAL_R,
            rgba(0x96, 0xFC, 0xF0, 0xFF),
            1.45,
            0.0,
        ),
        (
            x,
            y,
            ShapeId::Circle,
            FLAG_WHITE_CORE,
            5.5,
            COL_PLAYER_CORE,
            0.85,
            0.0,
        ),
    ] {
        push_inst(
            buf,
            n,
            GpuInstance {
                x,
                y,
                rot: aim,
                scale,
                rgba_packed: color,
                shape_flags: pack_shape_flags(shape, flags, 2),
                glow_param: glow,
                aux_param: aux,
            },
        );
    }
}

fn pack_monolith(
    buf: &mut [GpuInstance],
    n: &mut usize,
    (x, y): (f32, f32),
    radius: f32,
    tick: u32,
    phase: u8,
    shield: f32,
) {
    // Local SDF flag: cut-crystal hull and tighter bevel glows on shield/armor.
    const FACETED: u32 = 1 << 13;
    let turn = tick as f32 * (0.009 + 0.004 * (phase - 1) as f32);
    let breath = 0.5 + 0.5 * (tick as f32 * (0.11 + 0.075 * phase as f32)).sin();
    let armor = if shield > 0.0 {
        rgba(0xD5, 0xA2, 0x5D, (170.0 + 60.0 * breath) as u8)
    } else {
        COL_THREAT_CRIMSON
    };
    for (shape, flags, scale, rot, color, glow, aux) in [
        (
            ShapeId::DualRhombus,
            FACETED,
            radius * 1.45,
            -turn,
            rgba(0x8D, 0x24, 0x48, 0xFF),
            1.05,
            shield,
        ),
        (
            ShapeId::HexRing,
            FLAG_HOLLOW | FACETED | (1 << 12),
            radius,
            turn * 0.7,
            rgba(0x93, 0x39, 0x56, 0x74),
            0.26,
            shield,
        ),
        (
            ShapeId::Diamond,
            FLAG_HOLLOW | FACETED,
            radius * 1.05,
            turn,
            armor,
            0.44 + 0.35 * breath,
            0.0,
        ),
        (
            ShapeId::Diamond,
            FLAG_WHITE_CORE,
            radius * 0.42,
            -turn,
            rgba(0xEE, 0x35, 0x65, 0xFF),
            0.75 + 0.6 * breath,
            0.0,
        ),
    ] {
        push_inst(
            buf,
            n,
            GpuInstance {
                x,
                y,
                rot,
                scale,
                rgba_packed: color,
                shape_flags: pack_shape_flags(shape, flags, 3),
                glow_param: glow,
                aux_param: aux,
            },
        );
    }
}

fn pack_arena_events(
    events: &ArenaEvents,
    tick: u32,
    pulse: f32,
    buf: &mut [GpuInstance],
    n: &mut usize,
) {
    let turn = tick as f32 * 0.045;
    for g in events.gates.iter().filter(|g| g.expires > tick) {
        let blink = if g.expires - tick <= 4 * 60 && tick / 7 % 2 == 0 {
            0.27
        } else {
            1.0
        };
        let (s, c) = g.angle.sin_cos();
        let a = (g.x - c * GATE_HALF, g.y - s * GATE_HALF);
        let b = (g.x + c * GATE_HALF, g.y + s * GATE_HALF);
        pack_beam(
            buf,
            n,
            a,
            b,
            rgba(0x6D, 0xE9, 0xD4, (205.0 * blink) as u8),
            1.0 + pulse * 0.3,
        );
        for ((x, y), angle) in [(a, turn), (b, -turn)] {
            push_inst(
                buf,
                n,
                GpuInstance {
                    x,
                    y,
                    rot: angle,
                    scale: 22.0 + 2.0 * pulse,
                    rgba_packed: rgba(0xF0, 0xC6, 0x74, (255.0 * blink) as u8),
                    shape_flags: pack_shape_flags(ShapeId::Diamond, FLAG_HOLLOW, 1),
                    glow_param: 1.30,
                    aux_param: 0.0,
                },
            );
        }
    }
    if let Some(b) = events.bounty {
        let time = b.expires.saturating_sub(tick) as f32 / EVENT_LIFE as f32;
        let hp = (b.hp / b.max_hp).clamp(0.0, 1.0);
        for (shape, flags, scale, color, rotation) in [
            (
                ShapeId::ShockRing,
                FLAG_DASHED,
                44.0 + 54.0 * time,
                rgba(0xF0, 0xC6, 0x74, 0xD0),
                0.0,
            ),
            (
                ShapeId::DualRhombus,
                0,
                BOUNTY_R,
                rgba(0xF0, 0xC6, 0x74, 0xFF),
                turn,
            ),
            (
                ShapeId::Diamond,
                0,
                8.0 + hp * 14.0,
                rgba(0xF9, 0xE9, 0xCC, 0xF0),
                -turn,
            ),
        ] {
            push_inst(
                buf,
                n,
                GpuInstance {
                    x: b.x,
                    y: b.y,
                    rot: rotation,
                    scale,
                    rgba_packed: color,
                    shape_flags: pack_shape_flags(shape, flags, 1),
                    glow_param: 0.95,
                    aux_param: 0.026,
                },
            );
        }
    }
}

fn pack_well(buf: &mut [GpuInstance], n: &mut usize, (x, y): (f32, f32), tick: u32, layer: u32, scale: f32, held: f32) {
    let t = tick as f32;
    let contraction = 0.88 + 0.12 * (-held * 0.09).exp();
    for (radius, turn, color) in [
        (scale, t * 0.039, rgba(0x60, 0xEB, 0xEC, 0xD9)),
        (scale * 0.64, -t * 0.058, rgba(0xB0, 0x7D, 0xFF, 0xE0)),
    ] {
        push_inst(buf, n, GpuInstance {
            x, y, rot: turn,
            scale: radius * contraction,
            rgba_packed: color,
            shape_flags: pack_shape_flags(ShapeId::ShockRing, FLAG_HOLLOW | FLAG_FRACTURE, layer),
            glow_param: 0.79,
            aux_param: 0.034,
        });
    }
}

fn pack_beam(
    buf: &mut [GpuInstance],
    n: &mut usize,
    a: (f32, f32),
    b: (f32, f32),
    color: u32,
    variant: f32,
) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    push_inst(
        buf,
        n,
        GpuInstance {
            x: a.0,
            y: a.1,
            rot: dy.atan2(dx),
            scale: (dx * dx + dy * dy).sqrt(),
            rgba_packed: color,
            shape_flags: pack_shape_flags(ShapeId::TelegraphBeam, 0, 1),
            glow_param: 0.0,
            aux_param: variant,
        },
    );
}

fn warning(world: &World, i: usize) -> Option<(f32, f32)> {
    let kind = EnemyKind::from_u8(world.enemies.kind[i]);
    let timer = world.enemies.state_timer[i];
    match (kind, world.enemies.ai_state[i]) {
        (EnemyKind::BeamLancer, 1) => Some((timer / FIXED_DT, LANCER_DASH_LENGTH)),
        (EnemyKind::FinalBossMonolith, 3) => {
            monolith_warning_ticks(timer).map(|ticks| (ticks as f32, MONOLITH_DASH_LENGTH))
        }
        _ => None,
    }
}

fn pack_snap_links(
    shards: &crate::entities::ShardPool,
    p: (f32, f32),
    snap: f32,
    hop: f32,
    pulse: f32,
    buf: &mut [GpuInstance],
    n: &mut usize,
) -> usize {
    let mut candidates = [0; MAX_SNAP_LINKS];
    let mut count = 0;
    let snap2 = snap * snap;
    for i in 0..shards.len {
        if shards.state[i] != 2
            && shards.ttl[i] > 0
            && (shards.x[i] - p.0).powi(2) + (shards.y[i] - p.1).powi(2) <= snap2
        {
            candidates[count] = i;
            count += 1;
            if count == candidates.len() {
                break;
            }
        }
    }
    let alpha = if count >= 4 {
        (175.0 + pulse * 40.0) as u8
    } else {
        0x46
    };
    let mut links = 0;
    for a in 0..count {
        let i = candidates[a];
        for &j in &candidates[a + 1..count] {
            let (dx, dy) = (shards.x[j] - shards.x[i], shards.y[j] - shards.y[i]);
            let d2 = dx * dx + dy * dy;
            if d2 >= 16.0 && d2 <= hop * hop {
                push_inst(
                    buf,
                    n,
                    GpuInstance {
                        x: shards.x[i],
                        y: shards.y[i],
                        rot: dy.atan2(dx),
                        scale: d2.sqrt(),
                        rgba_packed: rgba(0xF0, 0xC6, 0x74, alpha),
                        shape_flags: pack_shape_flags(ShapeId::TelegraphBeam, 0, 1),
                        glow_param: 0.0,
                        aux_param: 0.0,
                    },
                );
                links += 1;
                if links >= MAX_SNAP_LINKS {
                    return count;
                }
            }
        }
    }
    count
}
