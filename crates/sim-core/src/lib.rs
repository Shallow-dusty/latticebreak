//! `sim-core` — Pure deterministic, zero-dependency Rust simulation engine for LATTICEBREAK.

pub mod bot;
pub mod builds;
pub mod chain;
pub mod config;
pub mod director;
pub mod entities;
pub mod lattice;
pub mod protocol;
pub mod render_pack;
pub mod rng;
pub mod spatial_hash;
pub mod world;

#[cfg(test)]
mod tests {
    use core::mem::size_of;
    use crate::bot::BotProfile;
    use crate::builds::ChassisId;
    use crate::config::{CHAIN_MAX_PER_TICK, LATTICE_MAX_DISP};
    use crate::protocol::{AudioEvent, GpuInstance, HudSnapshot, InputFrame, UpgradeChoice};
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
        for step in 0..90 {
            world.shard_hash.rebuild(&world.shards.x, &world.shards.y, world.shards.len);
            world.chain.step(world.tick + step, 84.0, &mut world.shards, &world.shard_hash);
            assert!(
                world.chain.fired_this_tick.len() <= CHAIN_MAX_PER_TICK,
                "Must never exceed hard per-tick cap"
            );
            total_detonated += world.chain.fired_this_tick.len();
        }
        assert!(total_detonated >= 400, "Dense cluster should cascade widely, got {total_detonated}");
    }
}
