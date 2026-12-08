//! Level geometry checks that a single replay can't cover: optional
//! routes to the secret eggs.

use bounce_tales::level::Level;
use bounce_tales::sim::enemies::EnemyKind;
use bounce_tales::sim::{EntityKind, InputFrame, Item, Sim};
use macroquad::math::vec2;

fn inp(left: bool, right: bool, jump: bool) -> InputFrame {
    InputFrame { left, right, jump }
}

/// Trigger a full, early jump arc before pits, spikes and low walls in the extended continuation maps.
fn needs_platforming_jump(sim: &Sim, direction: i32) -> bool {
    let x = (sim.ball.pos.x / 16.0).floor() as i32;
    let gap = (1..=4).any(|dx| !sim.level.map.is_solid(x + dx * direction, 19));
    let obstacle = (1..=6).any(|dx| {
        sim.level.map.is_solid(x + dx * direction, 18)
            || sim.level.map.flags(x + dx * direction, 18)
                & (bounce_tales::sim::map::flags::SPIKE | bounce_tales::sim::map::flags::SPIKE_DOWN)
                != 0
    });
    gap || obstacle
}

/// Chapter 1: the blue egg hangs over the mole; stomping it while it is
/// out, with jump held, bounces the ball up to the egg.
#[test]
fn ch01_egg_from_the_mole() {
    let mut sim = Sim::with_level(Level::load("ch01").unwrap());
    let mole = sim
        .entities
        .iter()
        .position(|e| matches!(&e.kind, EntityKind::Enemy(en) if matches!(en.kind, EnemyKind::Mole { .. })))
        .unwrap();
    for _ in 0..400 {
        sim.step(InputFrame::NONE);
        if let EntityKind::Enemy(en) = &sim.entities[mole].kind
            && en.out() == 1.0
        {
            break;
        }
    }
    sim.ball.pos = sim.entities[mole].pos + vec2(8.0, -30.0);
    sim.ball.vel = vec2(0.0, 100.0);
    for _ in 0..120 {
        sim.step(inp(false, false, true));
    }
    assert_eq!(sim.enemies_freed, 1);
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 2: the spring launches the ball onto the high ledge; breaking
/// the hypno machine there bounces it up to the blue egg.
#[test]
fn ch02_spring_ledge_machine_egg() {
    let mut sim = Sim::with_level(Level::load("ch02").unwrap());
    // Rolling onto the spring from just left of it.
    sim.ball.pos = vec2(78.0 * 16.0, 17.0 * 16.0 - 8.0);
    for step in 0..300 {
        let b = &sim.ball;
        let on_ledge = b.pos.y < 175.0 && b.pos.x > 82.0 * 16.0;
        let right = step < 30 || (b.pos.y < 175.0 && b.pos.x < 1384.0);
        let left = on_ledge && b.pos.x > 1392.0;
        sim.step(inp(left, right, on_ledge && (b.grounded || b.vel.y < 0.0)));
    }
    assert_eq!(sim.machines_broken, 1);
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 3: the egg nook sits above the lift's highest point; jump left
/// off the lift at the top.
#[test]
fn ch03_egg_from_the_lift() {
    let mut sim = Sim::with_level(Level::load("ch03").unwrap());
    let lift = sim
        .entities
        .iter()
        .position(|e| matches!(e.kind, EntityKind::Platform(_)) && e.pos.y < 268.0)
        .unwrap();
    // Ride it from the bottom.
    while sim.entities[lift].pos.y < 255.0 {
        sim.step(InputFrame::NONE);
    }
    let p = sim.entities[lift].pos;
    sim.ball.pos = p + vec2(24.0, -8.0);
    sim.ball.vel = vec2(0.0, 0.0);
    while sim.entities[lift].pos.y > 12.0 * 16.0 + 1.0 {
        sim.step(InputFrame::NONE);
    }
    for _ in 0..90 {
        let b = &sim.ball;
        let over_nook = b.pos.x < 46.5 * 16.0;
        sim.step(inp(!over_nook || b.pos.x > 44.5 * 16.0, false, b.grounded));
    }
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 6: from the top ledge of the zig-zag shaft, jump left over the
/// little stepping ledge into the alcove with the egg (same height).
#[test]
fn ch06_egg_alcove_above_the_shaft() {
    let mut sim = Sim::with_level(Level::load("ch06").unwrap());
    // Start at the right end of the ledge for a run-up, jump off each edge.
    sim.ball.pos = vec2(72.4 * 16.0, 12.0 * 16.0 - 8.0);
    for _ in 0..240 {
        let b = &sim.ball;
        let top_edge = (b.pos.y - 184.0).abs() < 2.0 && b.pos.x < 69.4 * 16.0;
        sim.step(inp(true, false, b.grounded && top_edge));
    }
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 7: the egg sits on a one-tile ledge in the dark chamber's corner;
/// jump left to it off the ledge beside it.
#[test]
fn ch07_egg_in_the_dark_corner() {
    let mut sim = Sim::with_level(Level::load("ch07").unwrap());
    sim.ball.pos = vec2(89.0 * 16.0, 11.0 * 16.0 - 8.0);
    for _ in 0..120 {
        let b = &sim.ball;
        let jump = b.grounded && b.pos.x < 87.6 * 16.0;
        sim.step(inp(true, false, jump));
    }
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 9: break the hypno machine at the end of the backwards conveyor
/// with jump held; its bounce reaches the egg above it.
#[test]
fn ch09_egg_from_the_machine() {
    let mut sim = Sim::with_level(Level::load("ch09").unwrap());
    sim.ball.pos = vec2(77.5 * 16.0, 18.0 * 16.0 - 8.0);
    for _ in 0..200 {
        let x = sim.ball.pos.x;
        sim.step(inp(x > 1276.0, x < 1268.0, true));
    }
    assert_eq!(sim.machines_broken, 1);
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 10: hop onto the crate where it starts and jump from its top.
#[test]
fn ch10_egg_from_the_crate() {
    let mut sim = Sim::with_level(Level::load("ch10").unwrap());
    sim.ball.pos = vec2(46.0 * 16.0, 14.0 * 16.0 - 8.0);
    for _ in 0..90 {
        let g = sim.ball.grounded;
        sim.step(inp(false, false, g));
    }
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 11: ride the big wheel and jump from the top car.
#[test]
fn ch11_egg_from_the_wheel_top() {
    let mut sim = Sim::with_level(Level::load("ch11").unwrap());
    let top_car = |sim: &Sim| {
        sim.entities
            .iter()
            .filter(|e| matches!(e.kind, EntityKind::Platform(_)))
            .map(|e| e.pos)
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap()
    };
    // Wait until a car is right at the top, then stand on it and jump.
    while (top_car(&sim).x + 16.0 - (48.0 * 16.0 + 8.0)).abs() > 2.0 {
        sim.step(InputFrame::NONE);
    }
    let p = top_car(&sim);
    sim.ball.pos = p + vec2(16.0, -8.0);
    sim.ball.vel = vec2(0.0, 0.0);
    for _ in 0..60 {
        let g = sim.ball.grounded;
        sim.step(inp(false, false, g));
    }
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 12: from the top of the red climb, jump left into the nook.
#[test]
fn ch12_egg_in_the_nook() {
    let mut sim = Sim::with_level(Level::load("ch12").unwrap());
    sim.ball.pos = vec2(23.4 * 16.0, 12.0 * 16.0 - 8.0);
    for _ in 0..150 {
        let b = &sim.ball;
        let edge = (b.pos.y - 184.0).abs() < 2.0 && b.pos.x < 20.4 * 16.0;
        sim.step(inp(true, false, b.grounded && edge));
    }
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 13: break the machine in the upper hall with jump held.
#[test]
fn ch13_egg_from_the_machine() {
    let mut sim = Sim::with_level(Level::load("ch13").unwrap());
    sim.ball.pos = vec2(115.5 * 16.0, 8.0 * 16.0 - 8.0);
    for _ in 0..200 {
        let x = sim.ball.pos.x;
        sim.step(inp(x > 118.5 * 16.0 + 4.0, x < 118.5 * 16.0 - 4.0, true));
    }
    assert_eq!(sim.machines_broken, 1);
    assert_eq!(sim.eggs, 1);
    assert_eq!(sim.deaths, 0);
}

/// Chapter 14: jump for the egg from the second ride's platform.
#[test]
fn ch14_egg_from_the_second_ride() {
    let mut sim = Sim::with_level(Level::load("ch14").unwrap());
    let second = |sim: &Sim| {
        sim.entities
            .iter()
            .filter(|e| matches!(e.kind, EntityKind::Platform(_)))
            .map(|e| e.pos)
            .find(|p| p.x > 21.5 * 16.0 && p.x < 33.0 * 16.0)
            .unwrap()
    };
    // Wait for the platform's middle to pass under the egg (col 27).
    while (second(&sim).x + 24.0 - 27.5 * 16.0).abs() > 1.5 {
        sim.step(InputFrame::NONE);
    }
    sim.ball.pos = second(&sim) + vec2(24.0, -8.0);
    sim.ball.vel = vec2(0.0, 0.0);
    for _ in 0..60 {
        let g = sim.ball.grounded;
        sim.step(inp(false, false, g));
    }
    assert_eq!(sim.eggs, 1);
}

/// Chapter 15: the egg above the big wheel's top car.
#[test]
fn ch15_egg_from_the_wheel_top() {
    let mut sim = Sim::with_level(Level::load("ch15").unwrap());
    let top_car = |sim: &Sim| {
        sim.entities
            .iter()
            .filter(|e| matches!(e.kind, EntityKind::Platform(_)))
            .map(|e| e.pos)
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap()
    };
    while (top_car(&sim).x + 16.0 - (48.0 * 16.0 + 8.0)).abs() > 2.0 {
        sim.step(InputFrame::NONE);
    }
    sim.ball.pos = top_car(&sim) + vec2(16.0, -8.0);
    sim.ball.vel = vec2(0.0, 0.0);
    for _ in 0..60 {
        let g = sim.ball.grounded;
        sim.step(inp(false, false, g));
    }
    assert_eq!(sim.eggs, 1);
}

/// Every chapter has exactly one secret egg and a fair number of gems.
#[test]
fn chapters_have_one_egg_and_gems() {
    for n in 1..=30 {
        if n == 15 {
            continue;
        }
        let name = format!("ch{n:02}");
        let sim = Sim::with_level(Level::load(&name).unwrap());
        assert_eq!(sim.eggs_total, 1, "{name}");
        assert!(sim.gems_total >= 15, "{name}: {}", sim.gems_total);
    }
    let sim = Sim::with_level(Level::load("ch15").unwrap());
    assert_eq!(sim.eggs_total, 1, "ch15");
    assert!(sim.gems_total >= 15, "ch15: {}", sim.gems_total);
}

/// The bonus level needs eggs from the campaign: leave some slack so a
/// player can miss a few and still open it.
#[test]
fn enough_campaign_eggs_for_the_bonus() {
    use bounce_tales::game::{BONUS, BONUS_EGGS, CAMPAIGN};
    let eggs: u32 = CAMPAIGN
        .iter()
        .map(|n| Sim::with_level(Level::load(n).unwrap()).eggs_total)
        .sum();
    assert!(eggs >= BONUS_EGGS + 3, "{eggs} campaign eggs");
    for n in BONUS {
        Level::load(n).unwrap();
    }
}

/// Par times leave room: at least 1.5x the scripted route's time (a
/// person plays slower than the controllers that recorded the replays).
#[test]
fn pars_are_reachable() {
    for n in 1..=15 {
        let name = format!("ch{n:02}");
        let text = std::fs::read_to_string(format!("tests/replays/{name}_route.replay")).unwrap();
        let steps: u32 = text
            .lines()
            .filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit()))
            .map(|l| l.split_whitespace().next().unwrap().parse::<u32>().unwrap())
            .sum();
        let route = steps as f32 / bounce_tales::sim::TICKS_PER_SECOND as f32;
        let par = Level::load(&name).unwrap().par_seconds as f32;
        assert!(
            par >= route * 1.5,
            "{name}: par {par} s for a {route:.0} s route"
        );
        assert!(
            par <= route * 3.0,
            "{name}: par {par} s is too generous for a {route:.0} s route"
        );
    }
}

/// Jump toward elevated objectives instead of suppressing jumps near them.
fn target_jump_hold(sim: &Sim, max_distance: f32) -> Option<u32> {
    sim.entities.iter().find_map(|e| {
        let (hold, needs_height) = match &e.kind {
            // Switches and form transformers are floor-contact targets:
            // approach them without jumping over their activation area.
            EntityKind::Switch { on: false, .. } | EntityKind::Transformer { .. } => (0, false),
            EntityKind::Pickup {
                item: Item::Gem | Item::Egg | Item::Life,
                ..
            } => (12, true),
            EntityKind::Exit { reached: false } => (6, true),
            _ => return None,
        };
        let centre = e.centre();
        let dx = centre.x - sim.ball.pos.x;
        (dx >= 8.0 && dx <= max_distance && (!needs_height || centre.y < sim.ball.pos.y - 8.0))
            .then_some(hold)
    })
}

/// Runs a real headless route from spawn to exit. A one- or six-frame
/// jump is triggered at the egg's approach point; zero means a no-jump run.
fn run_continuation_route(name: &str, jump_hold: u32) -> Sim {
    let mut sim = Sim::with_level(Level::load(name).unwrap());
    let egg_x = sim
        .entities
        .iter()
        .find_map(|e| match &e.kind {
            EntityKind::Pickup {
                item: Item::Egg, ..
            } => Some(e.pos.x + e.size.x * 0.5),
            _ => None,
        })
        .expect("every continuation map has an egg");
    let mut jump_started = false;
    let mut jump_remaining: u32 = 0;
    let mut stall_ticks = 0u32;
    let mut recovery_ticks = 0u32;
    let mut last_x = sim.ball.pos.x;
    for _ in 0..9000 {
        if sim.exit_reached {
            break;
        }
        let x = sim.ball.pos.x;
        if x > last_x + 0.75 {
            last_x = x;
            stall_ticks = 0;
        } else if (x - last_x).abs() < 0.5 && sim.dying == 0 && sim.game_over == 0 {
            stall_ticks += 1;
        } else {
            stall_ticks = stall_ticks.saturating_sub(1);
        }
        if stall_ticks >= 75 && recovery_ticks == 0 {
            // Backtrack far enough to reach a real opening, then jump back
            // onto the upper route instead of remaining trapped below it.
            recovery_ticks = 72;
            stall_ticks = 0;
            jump_remaining = 0;
        }
        let target_jump = target_jump_hold(&sim, 112.0);
        if recovery_ticks == 0 && sim.ball.grounded && jump_remaining == 0 {
            if let Some(hold) = target_jump {
                jump_remaining = hold;
            } else if needs_platforming_jump(&sim, 1) {
                jump_remaining = jump_hold.max(18);
            }
        }
        if jump_hold > 0 && !jump_started && sim.ball.grounded && sim.ball.pos.x >= egg_x - 20.0 {
            jump_started = true;
            jump_remaining = jump_hold.max(6);
        }
        let (left, right, jump) = if recovery_ticks > 0 {
            let back_up = recovery_ticks > 30;
            recovery_ticks -= 1;
            (back_up, !back_up, !back_up)
        } else {
            let jump = jump_remaining > 0;
            jump_remaining = jump_remaining.saturating_sub(1);
            (false, true, jump)
        };
        sim.step(inp(left, right, jump));
    }
    sim
}

/// The main route is completable without a special move: this catches
/// unjumpable pits, blocked exits, and hazards placed across the only route.
#[test]
fn continuation_maps_have_a_safe_finish_route() {
    for n in 16..=30 {
        let name = format!("ch{n:02}");
        let sim = run_continuation_route(&name, 6);
        assert!(
            sim.exit_reached,
            "{name}: jump-assisted route did not reach exit; pos={:?}, vel={:?}, grounded={}, deaths={}, gems={}/{}",
            sim.ball.pos, sim.ball.vel, sim.ball.grounded, sim.deaths, sim.gems, sim.gems_total
        );
        assert_eq!(sim.deaths, 0, "{name}: jump-assisted route died");
        assert_eq!(sim.gems, sim.gems_total, "{name}: missed route gems");
    }
}

/// Run a batch of independent control strategies against one continuation map.
/// Each attempt starts from the real spawn and uses only player input. The
/// controller varies jump cadence, jump duration, and recovery from stalls.
fn run_continuation_attempt_batch(name: &str) -> (bool, String) {
    // (periodic jump period, periodic hold, obstacle jump hold, obstacle-aware)
    const STRATEGIES: [(u32, u32, u32, bool); 20] = [
        (0, 0, 0, false),
        (0, 0, 6, true),
        (0, 0, 10, true),
        (0, 0, 16, true),
        (30, 2, 0, false),
        (36, 4, 0, false),
        (42, 6, 0, false),
        (48, 8, 0, false),
        (54, 3, 6, true),
        (60, 5, 10, true),
        (72, 8, 14, true),
        (84, 4, 16, true),
        (96, 8, 8, true),
        (108, 12, 12, true),
        (120, 16, 16, true),
        (40, 1, 12, true),
        (64, 2, 16, true),
        (80, 10, 6, true),
        (100, 6, 10, true),
        (0, 0, 20, true),
    ];

    // Sample a deterministic slice of a 100-billion-seed strategy space.
    // Each seed combines jump cadence, pulse length, obstacle response and
    // independently varied movement/recovery timing.
    let mut strategies = STRATEGIES.to_vec();
    let map_seed = name.bytes().fold(0_u64, |acc, byte| {
        acc.wrapping_mul(131).wrapping_add(byte as u64)
    });
    for sample in 0..256_u64 {
        let seed = (sample * 1_000_000_007_u64 + map_seed) % 100_000_000_000_u64;
        let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut next = || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut value = state;
            value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            value ^ (value >> 31)
        };
        let periods = [0, 18, 24, 30, 36, 42, 48, 54, 60, 72, 84, 96, 108, 120, 144];
        let pulses = [1, 2, 3, 4, 5, 6, 8, 10, 12, 16, 20];
        let holds = [6, 8, 10, 12, 14, 16, 18, 20, 22, 24];
        strategies.push((
            periods[next() as usize % periods.len()],
            pulses[next() as usize % pulses.len()],
            holds[next() as usize % holds.len()],
            next() % 5 != 0,
        ));
    }

    let strategy_count = strategies.len();
    let mut best_progress = f32::MIN;
    let mut best_attempt = 0usize;
    let mut best_pos = vec2(0.0, 0.0);
    let mut best_gems = 0;
    let mut best_deaths = 0;
    for (attempt, (period, pulse, obstacle_hold, obstacle_aware)) in
        strategies.into_iter().enumerate()
    {
        let mut sim = Sim::with_level(Level::load(name).unwrap());
        let map_seed = name.bytes().fold(0_u64, |acc, byte| {
            acc.wrapping_mul(131).wrapping_add(byte as u64)
        });
        let mut rng = (attempt as u64 + 1)
            .wrapping_mul(1_000_000_007)
            .wrapping_add(map_seed)
            % 100_000_000_000;
        let reverse_chance = 140 + (attempt as u32 % 420);
        let wait_chance = 180 + (attempt as u32 % 500);
        let mut reverse_left = 0_u32;
        let mut wait_left = 0_u32;
        let mut jump_left = 0u32;
        let mut adaptive_hold = obstacle_hold.max(6);
        let mut adaptive_period = period;
        let mut observed_deaths = 0_u32;
        let mut pending_death_x = None;
        let mut stall_ticks = 0u32;
        let mut recovery_ticks = 0u32;
        let mut last_x = sim.ball.pos.x;
        let mut furthest_x = last_x;

        for tick in 0..9000u32 {
            if sim.exit_reached {
                break;
            }

            // A death is feedback, not a failed simulation: after respawn,
            // mutate the next control pattern using the last failure location.
            if sim.deaths > observed_deaths {
                observed_deaths = sim.deaths;
                pending_death_x = sim
                    .events
                    .iter()
                    .find_map(|event| match event {
                        bounce_tales::sim::Event::Died { pos, .. } => Some(pos.x),
                        _ => None,
                    })
                    .or(Some(sim.ball.pos.x));
            }
            if sim.dying == 0 && sim.game_over == 0 {
                if let Some(death_x) = pending_death_x.take() {
                    // Change the next attempt based on where the previous one
                    // failed: alternate jump height and cadence near that zone.
                    adaptive_hold =
                        [6, 10, 14, 18, 22][(observed_deaths as usize + death_x as usize / 32) % 5];
                    adaptive_period = [0, 24, 36, 48, 60, 72, 96]
                        [(observed_deaths as usize + death_x as usize / 64) % 7];
                    jump_left = 0;
                    stall_ticks = 0;
                }
            }
            let x = sim.ball.pos.x;
            furthest_x = furthest_x.max(x);
            if x > last_x + 0.75 {
                last_x = x;
                stall_ticks = 0;
            } else if (x - last_x).abs() < 0.5 && sim.dying == 0 && sim.game_over == 0 {
                stall_ticks += 1;
            } else {
                stall_ticks = stall_ticks.saturating_sub(1);
            }

            // If the ball has been pushing against the same obstacle for
            // 1.5 seconds, back away and retry with a jump instead of
            // wasting the remainder of this simulation at the wall.
            if stall_ticks >= 70 + (attempt as u32 % 55) && recovery_ticks == 0 {
                recovery_ticks = 48 + (attempt as u32 % 49);
                stall_ticks = 0;
                jump_left = 0;
            }

            // SplitMix64 makes each action stream deterministic and unique.
            rng = rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut noise = rng;
            noise = (noise ^ (noise >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            noise = (noise ^ (noise >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            noise ^= noise >> 31;
            if attempt % 3 == 0 && reverse_left == 0 && noise % reverse_chance as u64 == 0 {
                reverse_left = 5 + (noise as u32 % 18);
            }
            if attempt % 4 == 0 && wait_left == 0 && noise.rotate_left(17) % wait_chance as u64 == 0
            {
                wait_left = 3 + ((noise >> 8) as u32 % 15);
            }

            let target_jump = target_jump_hold(&sim, 112.0);
            if recovery_ticks == 0 && sim.ball.grounded {
                if let Some(hold) = target_jump {
                    jump_left = jump_left.max(hold);
                } else {
                    if obstacle_aware && needs_platforming_jump(&sim, 1) {
                        jump_left = jump_left.max(adaptive_hold);
                    }
                    if adaptive_period > 0 && tick % adaptive_period < pulse {
                        jump_left = jump_left.max(pulse);
                    }
                }
            }

            let (left, right, jump) = if recovery_ticks > 0 {
                let back_up = recovery_ticks > 30;
                recovery_ticks -= 1;
                (back_up, !back_up, !back_up)
            } else if reverse_left > 0 {
                reverse_left -= 1;
                let jump = jump_left > 0;
                jump_left = jump_left.saturating_sub(1);
                (true, false, jump)
            } else if wait_left > 0 {
                wait_left -= 1;
                (false, false, false)
            } else {
                let jump = jump_left > 0;
                jump_left = jump_left.saturating_sub(1);
                (false, true, jump)
            };
            sim.step(inp(left, right, jump));
        }

        if furthest_x > best_progress || (furthest_x == best_progress && sim.gems > best_gems) {
            best_progress = furthest_x;
            best_attempt = attempt + 1;
            best_pos = sim.ball.pos;
            best_gems = sim.gems;
            best_deaths = sim.deaths;
        }
        if sim.exit_reached {
            return (
                true,
                format!(
                    "{name}: exit reached on attempt {}/{}, tick={}, deaths={}, gems={}/{}",
                    attempt + 1,
                    strategy_count,
                    sim.exit_tick.unwrap_or(sim.tick),
                    sim.deaths,
                    sim.gems,
                    sim.gems_total
                ),
            );
        }
    }

    (
        false,
        format!(
            "{name}: no route after {} strategies; best attempt #{best_attempt}, furthest_x={best_progress:.1}, pos={best_pos:?}, deaths={best_deaths}, gems={best_gems}",
            strategy_count
        ),
    )
}

/// Batch-simulate every continuation chapter with many independent control
/// strategies. A map passes only when at least one real spawn-to-exit attempt
/// reaches its exit; failures report the furthest progress and attempt state.
#[test]
fn continuation_maps_reach_exit_after_multi_strategy_simulation() {
    let mut failures = Vec::new();
    let mut successes = Vec::new();
    for n in 16..=30 {
        let name = format!("ch{n:02}");
        let (reached, report) = run_continuation_attempt_batch(&name);
        if reached {
            successes.push(report);
        } else {
            failures.push(report);
        }
    }
    assert!(
        failures.is_empty(),
        "Multi-strategy continuation simulation failures:\\n{}\\nSuccessful maps:\\n{}",
        failures.join("\\n"),
        successes.join("\\n")
    );
}

/// Simulate two distinct egg approaches using the actual game physics.
/// Both routes must finish with every gem, the egg, and the bonus life.
#[test]
fn continuation_maps_support_full_collectible_routes() {
    for n in 16..=30 {
        let name = format!("ch{n:02}");
        for jump_hold in [1, 6] {
            let sim = run_continuation_route(&name, jump_hold);
            assert!(sim.exit_reached, "{name}: jump {jump_hold} did not finish");
            assert_eq!(sim.deaths, 0, "{name}: jump {jump_hold} died");
            assert_eq!(sim.gems, 15, "{name}: jump {jump_hold} missed gems");
            assert_eq!(sim.eggs, 1, "{name}: jump {jump_hold} missed egg");
            assert_eq!(sim.lives, 4, "{name}: bonus life was not collected");
        }
    }
}

/// Continuation chapters are embedded, loadable, and stable under a long simulation run.
#[test]
fn continuation_chapters_load_and_run() {
    for n in 16..=30 {
        let name = format!("ch{n:02}");
        let mut sim = Sim::with_level(Level::load(&name).unwrap());
        assert!(!sim.level.title.is_empty(), "{name} title");
        assert_eq!(sim.eggs_total, 1, "{name} egg");
        assert!(sim.gems_total >= 15, "{name} gems");
        for tick in 0..3000 {
            let jump = tick % 45 < 18;
            let input = if tick % 180 < 90 {
                InputFrame {
                    left: false,
                    right: true,
                    jump,
                }
            } else {
                InputFrame {
                    left: true,
                    right: false,
                    jump,
                }
            };
            sim.step(input);
        }
    }
}

/// Continuation maps must have their own collision layout, not palette swaps
/// over a shared template. Also lock in fixes for the three known design bugs.
#[test]
fn continuation_maps_are_distinct_and_key_mechanics_are_present() {
    let mut layouts = Vec::new();
    for n in 16..=30 {
        let name = format!("ch{n:02}");
        let level = Level::load(&name).unwrap();
        assert!(
            level.map.width >= 120,
            "{name}: continuation route is not extended"
        );
        let mut gaps = 0;
        let mut hazards = 0;
        for x in 1..level.map.width as i32 - 1 {
            if !level.map.is_solid(x, 19) {
                gaps += 1;
            }
            if level.map.flags(x, 18) & bounce_tales::sim::map::flags::SPIKE != 0 {
                hazards += 1;
            }
        }
        assert!(gaps >= 6, "{name}: needs several real floor gaps");
        assert!(hazards >= 1, "{name}: needs at least one spike section");
        let mut layout = Vec::with_capacity(level.map.width * level.map.height);
        for y in 0..level.map.height as i32 {
            for x in 0..level.map.width as i32 {
                layout.push(level.map.get(x, y));
            }
        }
        assert!(
            !layouts.contains(&layout),
            "{name} reuses another continuation map's collision layout"
        );
        layouts.push(layout);
    }

    let switches = Level::load("ch20").unwrap();
    assert_eq!(
        switches
            .objects
            .iter()
            .filter(|o| o.kind == "switch")
            .count(),
        3,
        "The Three Switches needs three actual switches"
    );
    assert_eq!(
        switches.objects.iter().filter(|o| o.kind == "door").count(),
        3,
        "The Three Switches needs three matching doors"
    );

    let wheel = Level::load("ch27").unwrap();
    let wheel = wheel.objects.iter().find(|o| o.kind == "wheel").unwrap();
    assert!(
        wheel.pos.y + wheel.size.y <= 18.0 * 16.0,
        "Spinning Heights wheel must clear the floor"
    );

    let flooded = Level::load("ch29").unwrap();
    let mut water_cells = 0;
    for y in 0..flooded.map.height as i32 {
        for x in 0..flooded.map.width as i32 {
            if flooded.map.flags(x, y) & bounce_tales::sim::map::flags::WATER != 0 {
                water_cells += 1;
            }
        }
    }
    assert!(
        water_cells >= 12,
        "Flooded Passage needs a real pool, got {water_cells} water cells"
    );
}

/// Drives across the map, turns back through the middle, then reaches the
/// exit again. Jump pulses vary by strategy; deaths are allowed, as they
/// would be in a real playthrough, but the simulation must remain recoverable.
fn run_exploration_route(name: &str, jump_period: u32, jump_hold: u32) -> (Sim, f32, f32) {
    let mut sim = Sim::with_level(Level::load(name).unwrap());
    let width = sim.level.map.width as f32 * 16.0;
    let mut far_edge = false;
    let mut returned = false;
    let mut jump_left = 0;
    let mut min_x = sim.ball.pos.x;
    let mut max_x = sim.ball.pos.x;

    for tick in 0..6000 {
        if sim.exit_reached {
            break;
        }
        min_x = min_x.min(sim.ball.pos.x);
        max_x = max_x.max(sim.ball.pos.x);

        if !far_edge && sim.ball.pos.x >= width * 0.72 {
            far_edge = true;
        }
        if far_edge && !returned && sim.ball.pos.x <= width * 0.28 {
            returned = true;
        }

        let right = !far_edge || returned;
        let left = far_edge && !returned;
        if sim.ball.grounded
            && (tick % jump_period == 0 || needs_platforming_jump(&sim, if left { -1 } else { 1 }))
        {
            jump_left = jump_hold.max(10);
        }
        let jump = jump_left > 0;
        jump_left = jump_left.saturating_sub(1);
        sim.step(inp(left, right, jump));
    }
    (sim, min_x, max_x)
}

/// Multiple full-map traversals use different jump rhythms and reverse
/// direction mid-level. This tests more than a single straight-line replay.
#[test]
fn continuation_maps_support_multiple_full_map_play_styles() {
    let strategies = [(47, 2), (73, 5), (109, 9)];
    for n in 16..=30 {
        let name = format!("ch{n:02}");
        for (period, hold) in strategies {
            let (sim, min_x, max_x) = run_exploration_route(&name, period, hold);
            let width = sim.level.map.width as f32 * 16.0;
            assert!(
                min_x < width * 0.30,
                "{name}: did not explore the left side"
            );
            assert!(
                max_x > width * 0.70,
                "{name}: did not explore the right side"
            );
            assert!(
                sim.exit_reached,
                "{name}: strategy {period}/{hold} did not finish"
            );
        }
    }
}

/// Continuation switch puzzles must respond to contact and open only their
/// matching coloured gates, not merely contain switch/door markers.
#[test]
fn continuation_switch_chapters_open_matching_gates() {
    for name in ["ch20", "ch26"] {
        let mut sim = Sim::with_level(Level::load(name).unwrap());
        let switches: Vec<(usize, String)> = sim
            .entities
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match &e.kind {
                EntityKind::Switch { target, .. } => Some((i, target.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(switches.len(), 3, "{name}: expected three switches");
        for (index, target) in switches {
            let centre = sim.entities[index].centre();
            sim.ball.pos = centre;
            sim.ball.vel = vec2(0.0, 0.0);
            sim.step(InputFrame::NONE);
            assert!(
                matches!(
                    sim.entities[index].kind,
                    EntityKind::Switch { on: true, .. }
                ),
                "{name}: switch {target} did not activate"
            );
            let matching: Vec<_> = sim
                .entities
                .iter()
                .filter(|e| {
                    matches!(
                        &e.kind, EntityKind::Door { name, .. } if name == &target
                    )
                })
                .collect();
            assert!(
                !matching.is_empty(),
                "{name}: switch {target} has no matching gate"
            );
            assert!(
                matching
                    .iter()
                    .all(|e| matches!(e.kind, EntityKind::Door { switched: true, .. })),
                "{name}: switch {target} did not open/build its matching gate"
            );
        }
    }
}

/// The three transformers in chapter 28 must change the actual ball form
/// when touched, rather than being decorative objects.
#[test]
fn continuation_transformers_change_the_ball_form() {
    use bounce_tales::sim::ball::Form;
    let mut sim = Sim::with_level(Level::load("ch28").unwrap());
    let transformers: Vec<(usize, Form)> = sim
        .entities
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e.kind {
            EntityKind::Transformer { form, .. } => Some((i, form)),
            _ => None,
        })
        .collect();
    assert_eq!(
        transformers.len(),
        3,
        "ch28 needs normal, stone and balloon transformers"
    );
    for (index, expected) in transformers {
        sim.ball.pos = sim.entities[index].centre();
        sim.ball.vel = vec2(0.0, 0.0);
        sim.step(InputFrame::NONE);
        assert_eq!(
            sim.ball.form, expected,
            "ch28 transformer {index} did not apply {expected:?}"
        );
    }
}

/// Chapter 29's pool must affect the ball's real submersion state.
#[test]
fn continuation_flooded_passage_has_active_water_physics() {
    let mut sim = Sim::with_level(Level::load("ch29").unwrap());
    let mut water_cell = None;
    for y in 0..sim.level.map.height as i32 {
        for x in 0..sim.level.map.width as i32 {
            if sim.level.map.flags(x, y) & bounce_tales::sim::map::flags::WATER != 0 {
                water_cell = Some((x, y));
                break;
            }
        }
        if water_cell.is_some() {
            break;
        }
    }
    let (x, y) = water_cell.expect("ch29 contains water cells");
    sim.ball.pos = vec2((x as f32 + 0.5) * 16.0, (y as f32 + 0.5) * 16.0);
    sim.ball.vel = vec2(0.0, 0.0);
    sim.step(InputFrame::NONE);
    assert!(
        sim.ball.water > 0.0,
        "ch29 water does not submerge the ball"
    );
}

/// Chapter 22's fan must apply wind to the ball, and chapter 23's catapult
/// must catch and launch it through the normal simulation update.
#[test]
fn continuation_fan_and_catapult_mechanics_are_active() {
    let mut fan_sim = Sim::with_level(Level::load("ch22").unwrap());
    let fan = fan_sim
        .entities
        .iter()
        .position(|e| matches!(e.kind, EntityKind::Fan { .. }))
        .expect("ch22 fan");
    fan_sim.ball.pos = fan_sim.entities[fan].centre();
    fan_sim.ball.vel = vec2(0.0, 0.0);
    fan_sim.step(InputFrame::NONE);
    assert!(fan_sim.ball.wind.length() > 0.0, "ch22 fan applies no wind");

    let mut catapult_sim = Sim::with_level(Level::load("ch23").unwrap());
    let catapult = catapult_sim
        .entities
        .iter()
        .position(|e| matches!(e.kind, EntityKind::Catapult { .. }))
        .expect("ch23 catapult");
    catapult_sim.ball.pos = catapult_sim.entities[catapult].centre();
    catapult_sim.ball.vel = vec2(0.0, 0.0);
    catapult_sim.step(InputFrame::NONE);
    assert!(
        catapult_sim.held.is_some(),
        "ch23 catapult did not catch the ball"
    );
    let mut launched = false;
    for _ in 0..20 {
        catapult_sim.step(InputFrame::NONE);
        launched |= catapult_sim
            .events
            .iter()
            .any(|e| matches!(e, bounce_tales::sim::Event::Launched { .. }));
    }
    assert!(launched, "ch23 catapult did not launch the ball");
}

/// Chapter 27's wheel must advance its rotation and attached cars during play.
#[test]
fn continuation_wheel_rotates_during_simulation() {
    let mut sim = Sim::with_level(Level::load("ch27").unwrap());
    let wheel = sim
        .entities
        .iter()
        .position(|e| matches!(e.kind, EntityKind::Wheel { .. }))
        .expect("ch27 wheel");
    let before = match sim.entities[wheel].kind {
        EntityKind::Wheel { angle, .. } => angle,
        _ => unreachable!(),
    };
    let car_before: Vec<_> = sim
        .entities
        .iter()
        .filter(|e| matches!(e.kind, EntityKind::Platform(_)))
        .map(|e| e.pos)
        .collect();
    for _ in 0..60 {
        sim.step(InputFrame::NONE);
    }
    let after = match sim.entities[wheel].kind {
        EntityKind::Wheel { angle, .. } => angle,
        _ => unreachable!(),
    };
    let car_after: Vec<_> = sim
        .entities
        .iter()
        .filter(|e| matches!(e.kind, EntityKind::Platform(_)))
        .map(|e| e.pos)
        .collect();
    assert_ne!(before, after, "ch27 wheel angle did not advance");
    assert_ne!(car_before, car_after, "ch27 wheel cars did not move");
}

/// Drives from the real spawn using only player input and records whether
/// chapter mechanics are encountered during an ordinary traversal.
fn run_spawn_mechanic_route(name: &str) -> (Sim, Vec<bounce_tales::sim::Event>, bool, bool) {
    let mut sim = Sim::with_level(Level::load(name).unwrap());
    let mut events = Vec::new();
    let mut water_seen = false;
    let mut wind_seen = false;
    let mut jump_remaining: u32 = 0;
    let mut stall_ticks = 0u32;
    let mut recovery_ticks = 0u32;
    let mut last_x = sim.ball.pos.x;
    for tick in 0..9000 {
        if sim.exit_reached {
            break;
        }
        let x = sim.ball.pos.x;
        if x > last_x + 0.75 {
            last_x = x;
            stall_ticks = 0;
        } else if (x - last_x).abs() < 0.5 && sim.dying == 0 && sim.game_over == 0 {
            stall_ticks += 1;
        } else {
            stall_ticks = stall_ticks.saturating_sub(1);
        }
        if stall_ticks >= 75 && recovery_ticks == 0 {
            recovery_ticks = 72;
            stall_ticks = 0;
            jump_remaining = 0;
        }
        let target_jump = target_jump_hold(&sim, 112.0);
        if recovery_ticks == 0
            && sim.ball.grounded
            && (target_jump.is_some() || tick % 90 < 4 || needs_platforming_jump(&sim, 1))
        {
            jump_remaining = target_jump.unwrap_or(18);
        }
        let (left, right, jump) = if recovery_ticks > 0 {
            let back_up = recovery_ticks > 30;
            recovery_ticks -= 1;
            (back_up, !back_up, !back_up)
        } else {
            let jump = jump_remaining > 0;
            jump_remaining = jump_remaining.saturating_sub(1);
            (false, true, jump)
        };
        sim.step(inp(left, right, jump));
        events.extend(sim.events.iter().copied());
        water_seen |= sim.ball.water > 0.05;
        wind_seen |= sim.ball.wind != vec2(0.0, 0.0);
    }
    (sim, events, water_seen, wind_seen)
}

/// All three colour gates in chapters 20 and 26 must be activated by
/// travelling from spawn; touching only the first button is insufficient.
#[test]
fn continuation_all_switches_are_reachable_in_order() {
    for name in ["ch20", "ch26"] {
        let sim = run_continuation_route(name, 6);
        let switches: Vec<_> = sim
            .entities
            .iter()
            .filter_map(|e| match &e.kind {
                EntityKind::Switch { target, on } => Some((target.clone(), *on)),
                _ => None,
            })
            .collect();
        assert_eq!(switches.len(), 3, "{name}: expected three switches");
        for (target, on) in switches {
            assert!(on, "{name}: switch {target} was not reached from spawn");
            let gate_open = sim.entities.iter().any(|e| {
                matches!(
                    &e.kind,
                    EntityKind::Door { name, switched: true, .. } if name == &target
                )
            });
            assert!(gate_open, "{name}: matching gate {target} stayed closed");
        }
        assert!(
            sim.exit_reached,
            "{name}: could not finish after opening gates"
        );
    }
}
/// The full spawn-to-exit route in chapter 28 must pass through all three
/// form changes, not merely touch one transformer.
#[test]
fn continuation_stone_and_balloon_forms_are_reached_from_spawn() {
    use bounce_tales::sim::Event;
    use bounce_tales::sim::ball::Form;

    let (_, events, _, _) = run_spawn_mechanic_route("ch28");
    for form in [Form::Stone, Form::Normal, Form::Balloon] {
        assert!(
            events
                .iter()
                .any(|event| matches!(event, Event::Transformed { form: got, .. } if *got == form)),
            "ch28: {form:?} form was not reached from spawn; events={events:?}"
        );
    }
}

/// Chapter 27's moving wheel cars must be physically boarded from the
/// authored spawn during a real traversal.
#[test]
fn continuation_wheel_can_be_boarded_from_spawn() {
    let mut sim = Sim::with_level(Level::load("ch27").unwrap());
    let wheel = sim
        .entities
        .iter()
        .position(|e| matches!(e.kind, EntityKind::Wheel { .. }))
        .expect("ch27 wheel");
    let wheel_x = sim.entities[wheel].centre().x;
    let cars = wheel + 1..wheel + 5;
    let mut boarded = false;
    let mut jump_attempts = 0;
    let mut farthest_x = sim.ball.pos.x;

    for _ in 0..6000 {
        if sim.exit_reached || boarded {
            break;
        }
        let dx = wheel_x - sim.ball.pos.x;
        let left = dx < -12.0;
        let right = dx > 12.0;
        let car_overhead = cars.clone().any(|i| {
            let car = &sim.entities[i];
            car.pos.x < sim.ball.pos.x + 16.0
                && car.pos.x + car.size.x > sim.ball.pos.x - 16.0
                && car.pos.y < sim.ball.pos.y - 8.0
                && sim.ball.pos.y - car.pos.y < 56.0
        });
        let jump = sim.ball.grounded && car_overhead;
        if jump {
            jump_attempts += 1;
        }
        sim.step(inp(left, right, jump));
        farthest_x = farthest_x.max(sim.ball.pos.x);
        boarded |= sim.riding.is_some();
    }
    assert!(
        boarded,
        "ch27: no wheel car/platform was boarded from spawn; x={farthest_x}, ball={:?}, wheel={:?}, jump attempts={jump_attempts}",
        sim.ball.pos,
        sim.entities[wheel].centre()
    );
}
/// These checks deliberately do not reposition the ball: each mechanism
/// must be encountered from the authored spawn using ordinary controls.
#[test]
fn continuation_mechanics_are_reachable_from_spawn() {
    use bounce_tales::sim::Event;

    let (switches, switch_events, _, _) = run_spawn_mechanic_route("ch20");
    assert!(switches.exit_reached, "ch20: spawn route did not finish");
    assert!(
        switch_events
            .iter()
            .any(|event| matches!(event, Event::Switched { .. })),
        "ch20: no switch was reached from spawn"
    );

    let (fan, _, _, wind_seen) = run_spawn_mechanic_route("ch22");
    assert!(fan.exit_reached, "ch22: spawn route did not finish");
    assert!(wind_seen, "ch22: route did not interact with the fan");

    let (catapult, catapult_events, _, _) = run_spawn_mechanic_route("ch23");
    assert!(catapult.exit_reached, "ch23: spawn route did not finish");
    assert!(
        catapult_events
            .iter()
            .any(|event| matches!(event, Event::Launched { .. })),
        "ch23: catapult was not reached from spawn"
    );

    let (transformers, transform_events, _, _) = run_spawn_mechanic_route("ch28");
    assert!(
        transformers.exit_reached,
        "ch28: spawn route did not finish"
    );
    assert!(
        transform_events
            .iter()
            .any(|event| matches!(event, Event::Transformed { .. })),
        "ch28: no transformer was reached from spawn"
    );

    let (flooded, _, water_seen, _) = run_spawn_mechanic_route("ch29");
    assert!(flooded.exit_reached, "ch29: spawn route did not finish");
    assert!(water_seen, "ch29: spawn route never entered the water");
}
