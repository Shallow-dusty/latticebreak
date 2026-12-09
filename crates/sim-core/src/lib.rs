//! `sim-core` — Pure deterministic, zero-dependency Rust simulation engine for LATTICEBREAK.

mod arena_events;
pub mod bot;
pub mod builds;
pub mod chain;
mod combat;
pub mod config;
pub mod director;
pub mod entities;
pub mod lattice;
pub mod protocol;
pub mod render_pack;
pub mod rng;
pub mod spatial_hash;
mod trails;
pub mod world;

#[cfg(test)]
mod tests {
    use core::mem::size_of;
    use crate::bot::BotProfile;
    use crate::builds::ChassisId;
    use crate::config::{CHAIN_MAX_PER_TICK, COL_THREAT_CRIMSON, LATTICE_MAX_DISP};
    use crate::entities::{BulletTeam, EnemyKind};
    use crate::protocol::{
        AudioEvent, GamePhase, GpuInstance, HudSnapshot, InputFrame, ShapeId, UpgradeChoice,
    };
    use crate::rng::Rng;
    use crate::spatial_hash::SpatialHash;
    use crate::world::World;

    #[test]
    fn protocol_abi_sizes() {
        assert_eq!(size_of::<GpuInstance>(), 32, "GpuInstance must stay exactly 32 bytes for WebGL2!");
        assert_eq!(size_of::<AudioEvent>(), 12);
        assert_eq!(size_of::<UpgradeChoice>(), 20);
        assert_eq!(size_of::<HudSnapshot>(), 104);
    }

    #[test]
    fn deterministic_replay_bit_exact() {
        let mut w1 = World::new(20261209, ChassisId::Vectra01);
        let mut w2 = World::new(20261209, ChassisId::Vectra01);
        w1.bot_profile = BotProfile::Skilled;
        w2.bot_profile = BotProfile::Skilled;

        for _ in 0..1800 {
            w1.step(InputFrame::default(), false);
            w2.step(InputFrame::default(), false);
        }
        assert_eq!(w1.state_checksum(), w2.state_checksum());
        assert_eq!(w1.score, w2.score);
        assert_eq!(w1.level, w2.level);
    }

    #[test]
    fn warping_lattice_extreme_stress_zero_nan() {
        let mut world = World::new(42, ChassisId::Vectra01);
        let mut rng = Rng::from_seed(77);
        for tick in 0..240 {
            if tick == 10 || tick == 90 {
                for _ in 0..20 {
                    world.lattice.apply_explosive_force(
                        960.0 + rng.range_f32(-220.0, 220.0),
                        540.0 + rng.range_f32(-140.0, 140.0),
                        55.0,
                        260.0,
                    );
                }
            }
            if (45..=75).contains(&tick) {
                world.lattice.apply_implosive_force(960.0, 540.0, 18.0, 260.0);
            }
            world.lattice.step();
            assert!(!world.lattice.max_strain.is_nan());
            assert!(world.lattice.max_strain <= LATTICE_MAX_DISP + 0.01);
        }
        assert!(world.lattice.max_strain < 10.0, "Lattice must settle cleanly: {}", world.lattice.max_strain);
    }

    #[test]
    fn spatial_hash_exact_radius_coverage() {
        let mut hash = SpatialHash::with_capacity(64);
        let xs = [100.0, 130.0, 500.0, 108.0];
        let ys = [100.0, 120.0, 500.0, 95.0];
        hash.rebuild(&xs, &ys, 4);

        let mut found = Vec::new();
        hash.query_rect_for_radius(100.0, 100.0, 40.0, |idx| {
            let dx = xs[idx] - 100.0;
            let dy = ys[idx] - 100.0;
            if dx * dx + dy * dy <= 40.0 * 40.0 {
                found.push(idx);
            }
        });
        found.sort_unstable();
        assert_eq!(found, vec![0, 1, 3]);
    }

    #[test]
    fn chain_detonation_percolates_and_respects_64_cap() {
        let mut world = World::new(99, ChassisId::Vectra01);
        world.debug_spawn_shard_cluster(960.0, 540.0, 800);
        world.shard_hash.rebuild(&world.shards.x, &world.shards.y, world.shards.len);

        let ignited = world.chain.ignite_snap(
            960.0,
            540.0,
            130.0,
            world.tick,
            &mut world.shards,
            &world.shard_hash,
        );
        assert!(ignited > 10, "Should ignite central cluster");

        let mut total_detonated = 0usize;
        let mut peak_fractures = 0usize;
        for step in 0..90 {
            world.shard_hash.rebuild(&world.shards.x, &world.shards.y, world.shards.len);
            world.chain.step(world.tick + step, 84.0, &mut world.shards, &world.shard_hash);
            assert!(
                world.chain.fired_this_tick.len() <= CHAIN_MAX_PER_TICK,
                "Must never exceed hard per-tick cap"
            );
            total_detonated += world.chain.fired_this_tick.len();
            let active = world
                .chain
                .fractures
                .iter()
                .filter(|arc| arc.expires > world.tick + step)
                .count();
            peak_fractures = peak_fractures.max(active);
        }
        assert!(total_detonated >= 400, "Dense cluster should cascade widely, got {total_detonated}");
        assert_eq!(peak_fractures, 48);
        assert!(world
            .chain
            .fractures
            .iter()
            .all(|arc| arc.expires <= world.tick + 90));
    }

    fn combat_test_world() -> World {
        let mut world = World::new(42, ChassisId::Vectra01);
        world.weapon_fire_cd = f32::INFINITY;
        world.player_iframes = 1000;
        world
    }

    fn shoot_enemy(world: &mut World, i: usize, damage: f32) {
        world
            .bullets
            .spawn(
                BulletTeam::Player,
                0,
                world.enemies.x[i],
                world.enemies.y[i],
                0.0,
                0.0,
                damage,
                5.0,
                1,
                1,
            )
            .unwrap();
    }

    fn queue_shard(world: &mut World, x: f32, y: f32, xp: f32, fire_tick: u32) {
        let i = world.shards.spawn(x, y, 0.0, 0.0, xp).unwrap();
        world.shards.state[i] = 2;
        world.shards.chain_fire_tick[i] = fire_tick;
    }

    #[test]
    fn beam_lancer_telegraph_at_least_600ms() {
        let mut world = combat_test_world();
        let (x, y) = (600.0, world.player_y);
        let i = world
            .enemies
            .spawn(EnemyKind::BeamLancer, x, y, 100.0, 0.0, 13.0)
            .unwrap();
        world.step(InputFrame::default(), true);
        assert_eq!(world.enemies.ai_state[i], 1);
        assert!(world.gpu_instances[..world.gpu_instance_len]
            .iter()
            .any(|inst| {
                inst.shape_flags & 0xff == ShapeId::TelegraphBeam as u32
                    && inst.shape_flags >> 16 == 3
                    && inst.rgba_packed == COL_THREAT_CRIMSON
            }));
        let locked = world.enemies.aux_angle[i].to_bits();
        world.player_y += 250.0; // Moving off the ray must not reset or redirect the charge.

        let mut warning_ticks = 0;
        while world.enemies.ai_state[i] == 1 && warning_ticks < 60 {
            assert_eq!((world.enemies.x[i], world.enemies.y[i]), (x, y));
            assert_eq!(world.enemies.aux_angle[i].to_bits(), locked);
            warning_ticks += 1;
            world.step(InputFrame::default(), false);
        }
        assert!(warning_ticks >= 36, "only {warning_ticks} warning ticks");
        assert_eq!(world.enemies.ai_state[i], 2);
        assert_eq!(world.enemies.vx[i], 950.0);
        assert_eq!(world.enemies.vy[i], 0.0);

        let mut dash_ticks = 0;
        let mut dash_end_x = x;
        while world.enemies.ai_state[i] == 2 && dash_ticks < 40 {
            dash_ticks += 1;
            assert_eq!(world.enemies.vx[i], 950.0);
            assert_eq!(world.enemies.y[i], y);
            dash_end_x = world.enemies.x[i];
            world.step(InputFrame::default(), false);
        }
        assert_eq!(dash_ticks, 27);
        assert!((dash_end_x - x - 427.5).abs() < 0.01);
        assert!(world.particles.active_count > 0);
        for _ in 0..84 {
            assert_eq!(world.enemies.ai_state[i], 0);
            world.step(InputFrame::default(), false);
        }
        assert_eq!(
            world.enemies.ai_state[i], 1,
            "must rearm after the 1.4s cooldown"
        );
    }

    #[test]
    fn shard_siphon_steals_shards_and_refunds_on_death() {
        for (meal, expected_drops) in [(10, 19), (18, 28)] {
            let mut world = combat_test_world();
            let (x, y) = (500.0, 500.0);
            let i = world
                .enemies
                .spawn(EnemyKind::ShardSiphon, x, y, 100.0, 0.0, 19.0)
                .unwrap();
            world.enemies.hp[i] = 20.0;
            // A distant detonation swap-removes the tail shard across hash buckets this tick.
            queue_shard(&mut world, 1400.0, y, 0.0, 1);
            queue_shard(&mut world, x, y, 1.0, 1000);
            world.shards.spawn(x + 70.0, y, 0.0, 0.0, 1.0).unwrap();
            for _ in 0..meal {
                world.shards.spawn(x, y + 5.0, 0.0, 0.0, 1.0).unwrap();
            }

            world.step(InputFrame::default(), false);
            assert_eq!(world.enemies.eaten_shards[i], meal);
            assert_eq!(world.enemies.hp[i], 20.0 + 4.0 * meal as f32);
            assert!(world.enemies.radius[i] > 19.0 && world.enemies.radius[i] < 32.0);
            assert_eq!(
                world.shards.len, 2,
                "queued shard and distant shard must survive"
            );
            let pulled = (0..world.shards.len)
                .find(|&j| world.shards.state[j] != 2)
                .unwrap();
            assert!(world.shards.vx[pulled] < 0.0);
            assert!(world.enemies.vx[i] > 0.0);
            assert_eq!(world.bullets.len, 8);
            assert!(world.bullets.team[..8]
                .iter()
                .all(|&team| team == BulletTeam::Enemy as u8));

            shoot_enemy(&mut world, i, 200.0);
            world.step(InputFrame::default(), false);
            assert_eq!(world.enemies.len, 0);
            assert_eq!(world.shards.len, 2 + expected_drops); // 4 base + floor(150%), capped at 24.
        }
    }

    #[test]
    fn monolith_prism_three_phases_and_chain_shield_break() {
        let mut world = combat_test_world();
        let i = world
            .enemies
            .spawn(
                EnemyKind::FinalBossMonolith,
                475.0,
                400.0,
                1000.0,
                200.0,
                46.0,
            )
            .unwrap();
        world.step(InputFrame::default(), false);
        assert_eq!(world.enemies.ai_state[i], 1);
        for _ in 1..126 {
            world.step(InputFrame::default(), false);
        }
        assert_eq!(world.bullets.len, 12, "phase 1 rotating ring");

        // Hit the real collision and detonation paths with the same raw damage.
        let raw =
            42.0 * world.loadout.damage_multiplier(world.level) * (1.0 + 0.03 * world.multiplier);
        shoot_enemy(&mut world, i, raw);
        world.step(InputFrame::default(), false);
        let before_chain = world.enemies.shield[i];
        let bullet_loss = 200.0 - before_chain;
        let (x, y, tick) = (world.enemies.x[i], world.enemies.y[i], world.tick);
        queue_shard(&mut world, x, y, 0.0, tick + 1);
        world.step(InputFrame::default(), false);
        let chain_loss = before_chain - world.enemies.shield[i];
        assert!((bullet_loss - 0.4 * raw).abs() < 0.001);
        assert!((chain_loss / bullet_loss - 7.5).abs() < 0.001);
        assert_eq!(world.enemies.hp[i], 1000.0);
        assert_eq!(world.enemies.ai_state[i], 1);

        let (x, y, tick) = (world.enemies.x[i], world.enemies.y[i], world.tick);
        queue_shard(&mut world, x, y, 0.0, tick + 1);
        world.step(InputFrame::default(), false);
        assert_eq!(world.enemies.shield[i], 0.0);
        assert_eq!(world.enemies.ai_state[i], 2);
        while world.hitstop_ticks > 0 {
            world.step(InputFrame::default(), false);
        }
        for _ in 1..180 {
            world.step(InputFrame::default(), false);
        }
        let count_kind = |kind| {
            world.enemies.kind[..world.enemies.len]
                .iter()
                .filter(|&&k| k == kind as u8)
                .count()
        };
        assert_eq!(count_kind(EnemyKind::ShardSiphon), 1);
        assert_eq!(count_kind(EnemyKind::PrismSplitter), 2);

        shoot_enemy(&mut world, i, 550.0);
        world.step(InputFrame::default(), false);
        assert_eq!(world.enemies.hp[i], 450.0);
        assert_eq!(world.enemies.ai_state[i], 3);
        world.bullets.clear();
        for _ in 0..30 - world.tick % 30 {
            world.step(InputFrame::default(), false);
        }
        assert_eq!(world.bullets.len, 12, "phase 3 spiral volley");

        // Phase 3 also locks a stationary >=600ms warning before its faster dash.
        for _ in 0..60 {
            if world.enemies.vx[i] == 0.0 && world.enemies.vy[i] == 0.0 {
                break;
            }
            world.step(InputFrame::default(), true);
        }
        assert!(world.gpu_instances[..world.gpu_instance_len]
            .iter()
            .any(|inst| {
                inst.shape_flags & 0xff == ShapeId::TelegraphBeam as u32
                    && inst.rgba_packed == COL_THREAT_CRIMSON
            }));
        let warning_tick = world.tick;
        let (x, y) = (world.enemies.x[i], world.enemies.y[i]);
        for _ in 0..36 {
            assert_eq!((world.enemies.x[i], world.enemies.y[i]), (x, y));
            world.step(InputFrame::default(), false);
        }
        assert_eq!(world.tick - warning_tick, 36);
        assert!((world.enemies.vx[i].hypot(world.enemies.vy[i]) - 1050.0).abs() < 0.001);

        // A lethal detonation can award an upgrade on the same tick; victory must win.
        world.enemies.hp[i] = 1.0;
        world.xp = world.xp_next - 1.0;
        let (x, y, tick) = (world.enemies.x[i], world.enemies.y[i], world.tick);
        queue_shard(&mut world, x, y, 2.0, tick + 1);
        world.step(InputFrame::default(), false);
        assert_eq!(world.phase, GamePhase::Victory);
        assert_eq!(world.hud.phase, GamePhase::Victory as u32);
    }

    #[test]
    fn simultaneous_monolith_and_player_death_keeps_game_over() {
        let mut w = combat_test_world();
        w.player_iframes = 0;
        w.hp = 1;
        let i = w
            .enemies
            .spawn(EnemyKind::FinalBossMonolith, 400.0, 400.0, 1.0, 0.0, 46.0)
            .unwrap();
        shoot_enemy(&mut w, i, 2.0);
        w.bullets
            .spawn(
                BulletTeam::Enemy,
                3,
                w.player_x,
                w.player_y,
                0.0,
                0.0,
                1.0,
                4.0,
                5,
                1,
            )
            .unwrap();
        w.step(InputFrame::default(), false);
        assert_eq!(w.enemies.len, 0);
        assert_eq!(w.hp, 0);
        assert_eq!(w.phase, GamePhase::GameOver);
        w.enter_endless();
        assert_eq!(w.phase, GamePhase::GameOver);
    }

    #[test]
    fn all_five_weapons_deal_damage() {
        for weapon in 0..5 {
            for rank in 1..=5 {
                let mut w = combat_test_world();
                w.disable_visuals();
                w.loadout.weapon_ranks = [0; 5];
                w.loadout.weapon_ranks[weapon] = rank;
                w.weapon_fire_cd = 0.0;
                let x = w.player_x + if weapon == 1 { 68.0 } else { 135.0 };
                let y = w.player_y;
                let i = w
                    .enemies
                    .spawn(EnemyKind::SwarmDrifter, x, y, 20_000.0, 0.0, 11.0)
                    .unwrap();
                for _ in 0..180 {
                    w.enemies.x[i] = x;
                    w.enemies.y[i] = y;
                    w.step(InputFrame::default(), false);
                }
                assert!(
                    w.enemies.hp[i] < 20_000.0,
                    "weapon {} rank {rank} dealt no damage",
                    weapon + 1
                );
            }
        }
    }

    #[test]
    fn all_eight_evolutions_unlock_and_activate() {
        use crate::builds::*;
        use crate::combat::{FLAK, LANCE, MORTAR, SINGULARITY};
        use crate::protocol::INPUT_SNAP;
        for recipe in EVOLUTION_RECIPES {
            let mut w = combat_test_world();
            w.weapon_cooldowns = [f32::INFINITY; 4];
            for id in [recipe.item_a, recipe.item_b] {
                for _ in 0..recipe.min_rank {
                    w.loadout.apply_upgrade(id);
                }
            }
            let choices = w.loadout.roll_choices(&mut w.rng);
            let slot = choices
                .iter()
                .position(|c| c.item_id == recipe.evolution_id)
                .unwrap();
            w.upgrade_choices = choices;
            w.phase = GamePhase::LevelUp;
            w.choose_upgrade(slot as u32);
            assert!(w.loadout.has_evolution(recipe.evolution_id));
            let (px, py) = (w.player_x, w.player_y);
            let step = |w: &mut World| w.step(InputFrame::default(), false);
            match recipe.evolution_id {
                EVO_KALEIDOSCOPE_RAY => {
                    w.shards.spawn(px + 70.0, py, 0.0, 0.0, 0.0).unwrap();
                    w.bullets
                        .spawn(
                            BulletTeam::Player,
                            LANCE,
                            px + 70.0,
                            py,
                            0.0,
                            0.0,
                            15.0,
                            5.0,
                            20,
                            1,
                        )
                        .unwrap();
                    let i = w
                        .enemies
                        .spawn(EnemyKind::SwarmDrifter, px + 145.0, py, 100.0, 0.0, 11.0)
                        .unwrap();
                    step(&mut w);
                    assert_eq!(w.shards.state[0], 2);
                    assert!((w.enemies.hp[i] - 80.8).abs() < 0.001);
                }
                EVO_EVENT_HORIZON => {
                    w.shards.spawn(px, py, 0.0, 0.0, 1.0).unwrap();
                    step(&mut w);
                    assert_eq!(w.stored_shards, 1);
                    w.step(
                        InputFrame {
                            flags: INPUT_SNAP,
                            ..InputFrame::default()
                        },
                        false,
                    );
                    assert_eq!(w.stored_shards, 0);
                    assert_eq!(w.shards.state[0], 2);
                }
                EVO_TESLA_LATTICE => {
                    queue_shard(&mut w, 350.0, 350.0, 0.0, 1);
                    let i = w
                        .enemies
                        .spawn(EnemyKind::SwarmDrifter, 465.0, 350.0, 100.0, 0.0, 11.0)
                        .unwrap();
                    step(&mut w);
                    assert!(w.enemies.hp[i] < 100.0);
                }
                EVO_SINGULARITY_COLLAPSE => {
                    let i = w
                        .enemies
                        .spawn(EnemyKind::SwarmDrifter, 400.0, 400.0, 100.0, 0.0, 11.0)
                        .unwrap();
                    w.bullets
                        .spawn(
                            BulletTeam::Player,
                            MORTAR,
                            400.0,
                            400.0,
                            0.0,
                            0.0,
                            20.0,
                            11.0,
                            0,
                            1,
                        )
                        .unwrap();
                    step(&mut w);
                    assert_eq!(w.bullets.kind[0], SINGULARITY);
                    assert_eq!(w.enemies.hp[i], 80.0);
                    for _ in 0..36 {
                        step(&mut w);
                    }
                    assert_eq!(w.bullets.len, 0);
                    assert_eq!(w.enemies.hp[i], 44.0);
                }
                EVO_RICOCHET_STORM => {
                    w.bullets
                        .spawn(
                            BulletTeam::Player,
                            FLAK,
                            500.0,
                            500.0,
                            0.0,
                            0.0,
                            10.0,
                            4.0,
                            20,
                            1,
                        )
                        .unwrap();
                    w.bullets
                        .spawn(
                            BulletTeam::Enemy,
                            3,
                            500.0,
                            500.0,
                            0.0,
                            0.0,
                            1.0,
                            4.0,
                            20,
                            1,
                        )
                        .unwrap();
                    step(&mut w);
                    assert_eq!(w.bullets.len, 0);
                    let i = w
                        .bullets
                        .spawn(
                            BulletTeam::Player,
                            FLAK,
                            1.0,
                            100.0,
                            -600.0,
                            0.0,
                            10.0,
                            4.0,
                            20,
                            1,
                        )
                        .unwrap();
                    w.bullets.rebounds[i] = 2;
                    step(&mut w);
                    assert_eq!(w.bullets.vx[i], 840.0);
                    assert_eq!(w.bullets.rebounds[i], 1);
                }
                EVO_BULLET_TIME_RIPPLE => {
                    for _ in 0..30 {
                        queue_shard(&mut w, 250.0, 250.0, 0.0, 1);
                    }
                    w.bullets
                        .spawn(
                            BulletTeam::Enemy,
                            3,
                            500.0,
                            500.0,
                            60.0,
                            0.0,
                            1.0,
                            4.0,
                            100,
                            1,
                        )
                        .unwrap();
                    step(&mut w);
                    assert_eq!(w.bullet_time, 42);
                    assert!((w.bullets.x[0] - 500.35).abs() < 0.001);
                }
                EVO_SUPERCRITICAL_HALO => {
                    w.tick = 5;
                    w.multiplier = 25.0;
                    w.enemies
                        .spawn(EnemyKind::SwarmDrifter, px + 55.0, py, 1.0, 0.0, 11.0)
                        .unwrap();
                    step(&mut w);
                    assert_eq!(w.enemies.len, 0);
                    assert_eq!(w.shards.len, 2);
                }
                EVO_AEGIS_NOVA => {
                    w.hp = 2;
                    for _ in 0..20 {
                        w.bullets
                            .spawn(
                                BulletTeam::Enemy,
                                3,
                                px + 22.0,
                                py,
                                0.0,
                                0.0,
                                1.0,
                                4.0,
                                20,
                                1,
                            )
                            .unwrap();
                    }
                    step(&mut w);
                    assert_eq!(w.hp, 3);
                    w.player_iframes = 0;
                    w.bullets
                        .spawn(BulletTeam::Enemy, 3, px, py, 0.0, 0.0, 1.0, 4.0, 20, 1)
                        .unwrap();
                    step(&mut w);
                    assert_eq!(w.hp, 2);
                    assert!(w.bullets.ttl[..w.bullets.len].iter().all(|&ttl| ttl == 0));
                }
                _ => unreachable!(),
            }
            assert!(w.combat_state_is_finite());
        }
    }

    #[test]
    fn determinism_holds_with_full_build_matrix() {
        for chassis in [
            ChassisId::Vectra01,
            ChassisId::AetherVortex,
            ChassisId::GlassEdge,
        ] {
            let make = || {
                let mut w = World::new(0xa71e_2026 ^ chassis as u64, chassis);
                w.disable_visuals();
                w.bot_profile = BotProfile::Skilled;
                w.debug_jump_wave(4);
                w.loadout.weapon_ranks = [5; 5];
                w.loadout.module_ranks = [5; 15];
                w.loadout.evolutions_mask = 0xff;
                w.player_iframes = 1801;
                w.debug_spawn_shard_cluster(1100.0, 540.0, 128);
                w
            };
            let (mut a, mut b) = (make(), make());
            for t in 0..1800 {
                a.step(InputFrame::default(), false);
                b.step(InputFrame::default(), false);
                a.enter_endless();
                b.enter_endless();
                if t % 60 == 0 {
                    assert!(a.combat_state_is_finite());
                    assert_eq!(a.state_checksum(), b.state_checksum());
                }
            }
            assert_eq!(a.state_checksum(), b.state_checksum());
        }
    }

    #[test]
    fn endless_stays_endless_across_boss_cleanup_and_upgrade() {
        let mut w = combat_test_world();
        w.phase = GamePhase::Victory;
        w.enter_endless();
        assert_eq!(w.hud.act, 5);
        let i = w
            .enemies
            .spawn(EnemyKind::FinalBossMonolith, 400.0, 400.0, 1.0, 0.0, 46.0)
            .unwrap();
        shoot_enemy(&mut w, i, 2.0);
        w.step(InputFrame::default(), false);
        assert_eq!(w.phase, GamePhase::Endless);
        let next = w.xp_next;
        queue_shard(&mut w, 400.0, 400.0, next, 2);
        w.step(InputFrame::default(), false);
        assert_eq!(w.phase, GamePhase::LevelUp);
        w.choose_upgrade(0);
        assert_eq!(w.phase, GamePhase::Endless);
        assert_eq!(w.hud.act, 5);
    }

    #[test]
    fn snap_preview_is_bounded_and_preserves_threat_layer() {
        use crate::config::{MAX_BULLETS, MAX_PARTICLES, MAX_SHARDS};
        let mut w = combat_test_world();
        for j in 0..MAX_SHARDS {
            w.shards
                .spawn(
                    w.player_x + (j % 16) as f32 * 6.0,
                    w.player_y + (j / 16 % 16) as f32 * 6.0,
                    0.0,
                    0.0,
                    1.0,
                )
                .unwrap();
        }
        crate::render_pack::pack_world_instances(&mut w);
        let links = w.gpu_instances[..w.gpu_instance_len]
            .iter()
            .filter(|inst| {
                inst.shape_flags >> 16 == 1
                    && inst.shape_flags & 0xff == ShapeId::TelegraphBeam as u32
            })
            .count();
        assert_eq!(links, 96);
        for _ in 0..MAX_PARTICLES {
            w.particles
                .emit(500.0, 500.0, 0.0, 0.0, 5.0, 1.0, 0.0, 0x30808080, 1);
        }
        for _ in 0..MAX_BULLETS {
            w.bullets
                .spawn(
                    BulletTeam::Enemy,
                    3,
                    500.0,
                    500.0,
                    0.0,
                    0.0,
                    1.0,
                    5.0,
                    20,
                    1,
                )
                .unwrap();
        }
        w.enemies
            .spawn(EnemyKind::BeamLancer, 500.0, 500.0, 10.0, 0.0, 13.0)
            .unwrap();
        w.enemies.ai_state[0] = 1;
        w.enemies
            .spawn(
                EnemyKind::FinalBossMonolith,
                500.0,
                210.0,
                85000.0,
                75000.0,
                46.0,
            )
            .unwrap();
        crate::render_pack::pack_world_instances(&mut w);
        let instances = &w.gpu_instances[..w.gpu_instance_len];
        assert_eq!(
            instances
                .iter()
                .filter(|g| {
                    g.shape_flags >> 16 == 1 && g.shape_flags & 255 == ShapeId::TelegraphBeam as u32
                })
                .count(),
            96
        );
        assert!(instances.iter().any(|g| {
            g.shape_flags >> 16 == 2 && g.shape_flags & 255 == ShapeId::Chevron as u32
        }));
        assert_eq!(
            instances
                .iter()
                .filter(|i| i.shape_flags >> 16 == 3)
                .count(),
            MAX_BULLETS + 2 + 4
        );
        assert!(instances
            .windows(2)
            .all(|pair| pair[0].shape_flags >> 16 <= pair[1].shape_flags >> 16));
        assert!(instances
            .iter()
            .all(|i| i.rgba_packed & 0xFF_FFFF != COL_THREAT_CRIMSON & 0xFF_FFFF
                || i.shape_flags >> 16 == 3));
    }

    #[test]
    fn boss_stays_clear_of_top_hud_band() {
        use crate::config::{ARENA_H, ARENA_W, FIXED_DT};
        let mut w = combat_test_world();
        w.player_y = 24.0;
        let mid = w
            .enemies
            .spawn(EnemyKind::MidBossHexWeaver, 5.0, 80.0, 3200.0, 0.0, 34.0)
            .unwrap();
        let boss = w
            .enemies
            .spawn(
                EnemyKind::FinalBossMonolith,
                ARENA_W - 5.0,
                215.0,
                900.0,
                0.0,
                46.0,
            )
            .unwrap();
        assert_eq!((w.enemies.x[mid], w.enemies.y[mid]), (150.0, 210.0));
        assert_eq!(w.enemies.x[boss], ARENA_W - 150.0);

        // Force a real phase-3 dash over the top boundary; it must end on impact.
        w.enemies.hp[boss] = 400.0;
        w.enemies.ai_state[boss] = 3;
        w.enemies.aux_angle[boss] = -core::f32::consts::FRAC_PI_2;
        w.enemies.state_timer[boss] = 107.0 * FIXED_DT;
        w.step(InputFrame::default(), true);
        assert_eq!(w.enemies.y[boss], 210.0);
        assert_eq!(w.enemies.state_timer[boss], 0.0);
        assert_eq!(
            w.gpu_instances[..w.gpu_instance_len]
                .iter()
                .filter(|g| {
                    g.shape_flags >> 16 == 3 && (g.x, g.y) == (w.enemies.x[boss], w.enemies.y[boss])
                })
                .count(),
            4
        );

        for tick in 0..480 {
            // Alternate chasing the top and bottom corners; also test shielded cruise.
            if tick == 240 {
                w.player_x = ARENA_W - 24.0;
                w.player_y = ARENA_H - 24.0;
                w.enemies.shield[boss] = 1.0;
            }
            w.step(InputFrame::default(), false);
            for i in [mid, boss] {
                assert!((150.0..=ARENA_W - 150.0).contains(&w.enemies.x[i]));
                assert!((210.0..=ARENA_H - 130.0).contains(&w.enemies.y[i]));
            }
        }
    }

    #[test]
    fn opening_calibration_cluster_enables_early_chain() {
        use crate::protocol::INPUT_SNAP;
        let mut w = World::new(20261209, ChassisId::Vectra01);
        let mut snapped = false;
        for _ in 0..1250 {
            let mut input = InputFrame::default();
            // Strafe briefly, use default player auto-fire, then Snap toward the
            // cluster of actual drops. No injected enemies, shards or XP.
            if w.tick < 19 {
                input.move_y = -1.0;
            }
            if !snapped && w.shards.len >= 6 {
                let (x, y) = (w.player_x, w.player_y);
                let mut target = None;
                for i in 0..w.shards.len {
                    let (sx, sy) = (w.shards.x[i], w.shards.y[i]);
                    if (sx - x).hypot(sy - y) > 280.0 {
                        continue;
                    }
                    let close = (0..w.shards.len)
                        .filter(|&j| (w.shards.x[j] - sx).hypot(w.shards.y[j] - sy) <= 82.0)
                        .count();
                    if close >= 6 {
                        target = Some((sx - x, sy - y));
                        break;
                    }
                }
                if let Some((dx, dy)) = target {
                    let d = dx.hypot(dy);
                    input.move_x = dx / d;
                    input.move_y = dy / d;
                    input.flags = INPUT_SNAP;
                    snapped = true;
                }
            }
            let old_tick = w.tick;
            w.step(input, false);
            if w.phase == GamePhase::LevelUp {
                w.choose_upgrade(0);
            }
            if old_tick == w.tick {
                continue;
            }
            if w.tick == 12 {
                assert!(w.lattice.max_strain > 0.0);
            }
            if w.tick == 90 || w.tick == 300 {
                let fresh = (0..w.enemies.len).filter(|&i| w.enemies.max_hp[i] == 8.0);
                assert!(fresh.clone().count() >= 7);
                let in_comfort_zone = fresh
                    .filter(|&i| {
                        let distance =
                            (w.enemies.x[i] - w.player_x).hypot(w.enemies.y[i] - w.player_y);
                        (260.0..=340.0).contains(&distance)
                    })
                    .count();
                assert_eq!(in_comfort_zone, 7);
            }
            if w.tick == 15 * 60 {
                assert!(
                    snapped && w.hud.max_chain_record >= 6,
                    "chain record: {}",
                    w.hud.max_chain_record
                );
            }
            if w.tick == 16 * 60 - 1 {
                assert_eq!(w.arena_event_bits(), 0);
            }
            if w.tick == 16 * 60 {
                assert_eq!(w.arena_event_bits(), 1);
                return;
            }
        }
        panic!("opening run ended at tick {}", w.tick);
    }

    #[test]
    fn skilled_bot_interacts_with_refraction_gate() {
        use crate::protocol::AudioEventKind;
        let mut w = World::new(20261209, ChassisId::Vectra01);
        w.disable_visuals();
        w.bot_profile = BotProfile::Skilled;
        for _ in 0..60 * 180 {
            w.step(InputFrame::default(), false);
            if w.audio_events[..w.audio_event_len]
                .iter()
                .any(|ev| ev.kind == AudioEventKind::GateShattered as u32)
            {
                assert!(w.tick > 960 && w.tick < 960 + crate::arena_events::EVENT_LIFE);
                return;
            }
        }
        panic!("Skilled missed the first gate on seed 20261209");
    }

    #[test]
    fn skilled_bounty_aim_respects_danger_and_expiry() {
        use crate::arena_events::Bounty;
        use crate::bot::compute_bot_input;
        let mut w = combat_test_world();
        w.tick = 1000;
        let (x, y) = (w.player_x, w.player_y);
        let b = Bounty {
            x: x + 300.0,
            y,
            hp: 100.0,
            max_hp: 100.0,
            expires: w.tick + 10,
        };
        w.arena_events.bounty = Some(b);
        let input = compute_bot_input(&w, BotProfile::Skilled);
        assert_eq!((input.aim_x, input.aim_y), (b.x, b.y));
        assert!(input.move_x > 0.9);
        w.bullets
            .spawn(
                BulletTeam::Enemy,
                0,
                x + 74.0,
                y,
                -320.0,
                0.0,
                1.0,
                4.0,
                20,
                1,
            )
            .unwrap();
        let input = compute_bot_input(&w, BotProfile::Skilled);
        assert_ne!((input.aim_x, input.aim_y), (b.x, b.y));
        w.bullets.clear();
        w.tick = b.expires;
        let input = compute_bot_input(&w, BotProfile::Skilled);
        assert_ne!((input.aim_x, input.aim_y), (b.x, b.y));
    }

    #[test]
    fn snap_slash_distinguishes_ignition_and_expires() {
        use crate::config::PLAYER_GRAZE_R;
        use crate::protocol::{pack_shape_flags, FLAG_HOLLOW, INPUT_SNAP};
        use crate::render_pack::pack_world_instances;
        use crate::trails::SNAP_SLASH_TICKS;

        for detonated in [false, true] {
            let mut w = combat_test_world();
            let (x, y) = (w.player_x, w.player_y);
            if detonated {
                w.shards.spawn(x + 110.0, y, 0.0, 0.0, 1.0).unwrap();
                pack_world_instances(&mut w);
                assert!(w.gpu_instances[..w.gpu_instance_len].iter().any(|g| {
                    g.shape_flags >> 16 == 2
                        && g.scale == w.loadout.snap_radius()
                        && g.rgba_packed & 0xFFFFFF == 0x74C6F0
                }));
            }
            w.step(
                InputFrame {
                    move_x: 1.0,
                    flags: INPUT_SNAP,
                    ..InputFrame::default()
                },
                true,
            );
            let slash = w.trail.last_snap.unwrap();
            assert_eq!(slash.detonated, detonated);
            assert_eq!(slash.to, (w.player_x, w.player_y));
            let beam = |w: &World| {
                w.gpu_instances[..w.gpu_instance_len]
                    .iter()
                    .find(|g| {
                        g.shape_flags >> 16 == 2
                            && g.shape_flags & 255 == ShapeId::TelegraphBeam as u32
                            && g.scale > 58.0
                    })
                    .copied()
            };
            assert_eq!(
                beam(&w).unwrap().rgba_packed & 0xFFFFFF,
                if detonated { 0x86D7F7 } else { 0xEFFB8A }
            );
            w.tick = slash.tick + SNAP_SLASH_TICKS - 1;
            pack_world_instances(&mut w);
            assert!(beam(&w).is_some());
            w.tick += 1;
            pack_world_instances(&mut w);
            assert!(beam(&w).is_none());
            assert!(w.gpu_instances[..w.gpu_instance_len].iter().any(|g| {
                g.scale == PLAYER_GRAZE_R
                    && g.shape_flags == pack_shape_flags(ShapeId::ShockRing, FLAG_HOLLOW, 2)
            }));
        }
    }

    #[test]
    fn refraction_gate_spawns_and_detonates_on_pass() {
        use crate::arena_events::EVENT_LIFE;
        use crate::config::{ARENA_H, ARENA_W, FIXED_DT};
        use crate::protocol::{AudioEventKind, INPUT_SNAP};
        let mut w = combat_test_world();
        w.tick = 16 * 60 - 1;
        w.step(InputFrame::default(), true);
        let g = w.arena_events.gates[0];
        assert_eq!(g.expires, w.tick + EVENT_LIFE);
        assert!(
            (285.0..=ARENA_W - 285.0).contains(&g.x) && (285.0..=ARENA_H - 285.0).contains(&g.y)
        );
        assert!((g.x - w.player_x).hypot(g.y - w.player_y) >= 240.0);
        assert!((38 * 60..=44 * 60).contains(&(w.arena_events.next_gate - w.tick)));
        assert_eq!(w.arena_event_bits(), 1);
        let normal = (-g.angle.sin(), g.angle.cos());
        w.player_x = g.x - normal.0 * 56.0;
        w.player_y = g.y - normal.1 * 56.0;
        let i = w
            .enemies
            .spawn(EnemyKind::SwarmDrifter, g.x, g.y, 300.0, 0.0, 11.0)
            .unwrap();
        for (team, x) in [
            (BulletTeam::Enemy, g.x),
            (BulletTeam::Enemy, g.x - 281.0),
            (BulletTeam::Player, g.x - 180.0),
        ] {
            w.bullets
                .spawn(
                    team,
                    if team == BulletTeam::Enemy { 3 } else { 0 },
                    x,
                    g.y,
                    0.0,
                    0.0,
                    1.0,
                    4.0,
                    20,
                    1,
                )
                .unwrap();
        }
        w.step(
            InputFrame {
                move_x: normal.0,
                move_y: normal.1,
                flags: INPUT_SNAP,
                ..InputFrame::default()
            },
            true,
        );
        assert_eq!(w.arena_events.gates[0].expires, 0);
        assert_eq!(w.bullets.len, 2);
        assert_eq!(w.shards.len, 14);
        assert!(w.shards.gold[..14].iter().all(|&gold| gold));
        assert_eq!(w.multiplier, 3.0);
        assert_eq!(w.hitstop_ticks, 2);
        assert!(w.enemies.hp[i] < 100.0);
        assert!(w.lattice.max_strain > 0.0);
        assert!(w.audio_events[..w.audio_event_len]
            .iter()
            .any(|ev| ev.kind == AudioEventKind::GateShattered as u32));
        assert!(
            w.gpu_instances[..w.gpu_instance_len]
                .iter()
                .filter(|g| g.shape_flags >> 16 == 1 && g.shape_flags & 255 == 1 && g.scale >= 11.0)
                .count()
                >= 6
        );

        // Ordinary motion can enter the 24 px trigger capsule, not just a dash.
        w.hitstop_ticks = 0;
        w.arena_events.gates[0] = crate::arena_events::Gate {
            x: g.x,
            y: g.y,
            angle: 0.0,
            expires: w.tick + 10,
        };
        w.player_x = g.x;
        w.player_y = g.y - 24.0 - 0.5 * crate::config::PLAYER_MOVE_SPEED * FIXED_DT;
        w.step(
            InputFrame {
                move_y: 1.0,
                ..InputFrame::default()
            },
            false,
        );
        assert_eq!(w.arena_events.gates[0].expires, 0);
    }

    #[test]
    fn anomaly_bounty_core_grants_reward_on_kill() {
        use crate::arena_events::EVENT_LIFE;
        use crate::protocol::AudioEventKind;
        let mut w = combat_test_world();
        w.tick = 165 * 60 - 1;
        w.step(InputFrame::default(), true);
        let first = w.arena_events.bounty.unwrap();
        assert_eq!(first.expires - w.tick, EVENT_LIFE);
        assert_eq!(w.arena_event_bits() >> 1, 22);
        w.tick = first.expires - 1;
        w.step(InputFrame::default(), false);
        assert!(w.arena_events.bounty.is_none());
        assert_eq!((w.shards.len, w.level, w.score), (0, 1, 0));

        w.tick = 300 * 60 - 1;
        w.step(InputFrame::default(), true);
        let b = w.arena_events.bounty.unwrap();
        let raw = w.loadout.chain_damage(w.level, w.multiplier);
        w.bullets
            .spawn(BulletTeam::Player, 0, b.x, b.y, 0.0, 0.0, raw, 4.0, 4, 1)
            .unwrap();
        w.step(InputFrame::default(), false);
        let normal_loss = b.hp - w.arena_events.bounty.unwrap().hp;
        let tick = w.tick;
        queue_shard(&mut w, b.x, b.y, 0.0, tick + 1);
        w.step(InputFrame::default(), false);
        let chain_loss = b.hp - normal_loss - w.arena_events.bounty.unwrap().hp;
        assert!((chain_loss / normal_loss - 2.5).abs() < 0.001);
        assert!(w.arena_events.bounty.is_some());
        let score = w.score;
        w.bullets
            .spawn(
                BulletTeam::Player,
                0,
                b.x,
                b.y,
                0.0,
                0.0,
                b.max_hp,
                4.0,
                4,
                1,
            )
            .unwrap();
        w.step(InputFrame::default(), false);
        assert!(w.arena_events.bounty.is_none());
        assert_eq!(w.shards.len, 24);
        assert_eq!(w.level, 2);
        assert_eq!(w.phase, GamePhase::LevelUp);
        assert!(w.upgrade_choices.iter().any(|card| card.item_id != 0));
        assert!(w.score >= score + 7500);
        assert!(w.audio_events[..w.audio_event_len]
            .iter()
            .any(|ev| ev.kind == AudioEventKind::BountyHarvested as u32));
    }
}
