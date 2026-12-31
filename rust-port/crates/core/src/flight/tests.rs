//! Rules of single frames, checked against numbers worked out by hand from the script.

use super::config::*;
use super::obstacles::speed_kept;
use super::placement::{OBSTACLES, hitspot_on_stage};
use super::ramp::LipArt;
use super::*;
use crate::meta::equipment::{BOOSTS, GLIDERS, PAYLOADS, SLEIGHS};

/// A first-day launch in Story mode without any equipment.
fn config() -> FlightConfig {
    FlightConfig {
        mode: GameMode::Story,
        control: ControlMode::Keyboard,
        transitions: true,
        day: 1,
        sleigh: SLEIGHS[0].stats,
        glider: GLIDERS[0].stats,
        boost: BOOSTS[0].stats,
        payload: PAYLOADS[0].stats,
        ramp: RampConfig {
            length_level: 0,
            length: -85.0,
            height_level: 0,
            height: 350.0,
            jump_angle: -40.0,
            lip_frame: 1,
        },
        fuel: 30.0,
        bonus: BonusLevels::default(),
        obstacles: [ObstacleState::default(); 5],
        story_completed: false,
        mode_goal_reached: false,
        pacifist_medal: true,
        planet_crusher_medal: true,
        secret_rise_odds: 0.0,
        secret_rob_odds: 0.0,
    }
}

fn airborne(config: FlightConfig) -> Flight {
    let mut flight = Flight::new(config, 7);
    while flight.stage != Stage::Air {
        flight.tick(&Input::IDLE);
    }
    flight.tick(&Input::IDLE);
    flight
}

/// Moves the world so that the stage point `from` ends up under the player.
fn bring(flight: &mut Flight, from: Point) {
    let shift = Point::new(flight.player.x - from.x, flight.player.y - from.y);
    flight.ramp.x += shift.x;
    flight.ramp.y += shift.y;
    for obstacle in &mut flight.obstacles {
        obstacle.x += shift.x;
        obstacle.y += shift.y;
    }
    flight.scenery.shift(shift);
}

/// Puts the player on the snow, shortly behind the ramp.
fn grounded(config: FlightConfig) -> Flight {
    let mut flight = airborne(config);
    let ground = Point::new(flight.player.x, flight.scenery.ground_y() + 7.0);
    bring(&mut flight, ground);
    flight
}

/// Puts the player at the foot of an obstacle, flying right at `speed`.
fn at_obstacle(config: FlightConfig, target: usize, speed: f64) -> Flight {
    let mut flight = airborne(config);
    let place = flight.obstacles[target].point();
    let (left, _) = OBSTACLES[target].reach(place, place.y - 15.0).unwrap();
    bring(&mut flight, Point::new(place.x - left, place.y - 15.0));
    flight.player.rotation = 0.0;
    flight.glide.vx = speed;
    flight.glide.vy = 0.0;
    flight.glide.vmag = speed;
    flight.stats.speed = speed;
    flight.stats.direction = 0.0;
    flight.stats.old_x = flight.player.x - speed;
    flight.events.clear();
    flight
}

/// Puts the player just under the surface of the sea.
fn at_sea(config: FlightConfig) -> Flight {
    let mut flight = airborne(config);
    let x = flight.scenery.ground_end.x + scenery::GROUND_END_WIDTH + 500.0;
    let y = flight.scenery.sea_y() + 0.001;
    bring(&mut flight, Point::new(x, y));
    flight
}

/// The boost key held down, with the keyboard's repeat.
const HOLD: Input = Input {
    boost: true,
    boost_pressed: true,
    ..Input::IDLE
};

/// Ticks until the flight is over, and in which of them `event` was sent.
fn play_out(flight: &mut Flight, event: impl Fn(&Event) -> bool) -> (Option<u32>, u32) {
    let mut seen = None;
    for tick in 1..1000 {
        flight.tick(&Input::IDLE);
        if flight.events.iter().any(&event) {
            seen = Some(tick);
        }
        if flight.ending.is_some() {
            return (seen, tick);
        }
    }
    panic!("the flight never ended");
}

#[track_caller]
fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 0.002,
        "{actual} instead of {expected}"
    );
}

mod ramp_and_slide {
    use super::*;

    #[test]
    fn the_player_starts_near_the_edge_of_the_platform() {
        let flight = Flight::new(config(), 1);
        // 260 px left of the wall: 380 - 260. Surface: 380 - 172 * sqrt(1 - (40/300)^2).
        close(flight.player.x, 120.0);
        close(flight.player.y, 209.536);
        assert_eq!(flight.obstacles.len(), 5);
        // The snowman stands 90 ft of 60 px behind the ramp.
        close(flight.obstacles[0].x - flight.ramp_end(), 90.0 * FOOT);
    }

    #[test]
    fn the_first_camera_move_does_not_know_the_sleigh_yet() {
        for sleigh in [0, 8] {
            let mut flight = Flight::new(
                FlightConfig {
                    sleigh: SLEIGHS[sleigh].stats,
                    ..config()
                },
                1,
            );
            flight.tick(&Input::IDLE);
            // 200 and 30.464 px off centre, more than 200 px in all: 0.3 * 3 of each. The 80 px
            // limit adds 0.3 * 1.5 of the horizontal part again.
            close(flight.camera.vx, 180.0 * 1.45);
            close(flight.camera.vy, 27.418);
            // Then the slide lifts the player by the height of the sleigh.
            let surface = flight.ramp.y + flight.profile.surface(-258.5);
            close(surface - flight.player.y, flight.sleigh_bottom());
        }
    }

    #[test]
    fn the_first_frame_of_the_slide() {
        let mut flight = Flight::new(config(), 1);
        flight.tick(&Input::IDLE);
        // 1.5 px along the flat; the surface 10 px ahead is 0.8995 px lower, and the script divides
        // by 11: atan(0.0818) = 4.676 degrees. Speed: 1.5 * 0.9905 + 0.29 * sin-ish 0.08161.
        close(flight.player.x - flight.ramp.x, -258.5);
        close(flight.slide.direction, 4.676);
        close(flight.slide.speed, 1.5094);
    }

    #[test]
    fn the_slide_passes_platform_wall_and_slope() {
        let mut flight = Flight::new(config(), 1);
        let mut stages = vec![flight.stage];
        while flight.stage != Stage::Air {
            flight.tick(&Input::IDLE);
            if stages.last() != Some(&flight.stage) {
                stages.push(flight.stage);
            }
            assert!(flight.ticks < 1000);
        }
        assert_eq!(
            stages,
            [Stage::Platform, Stage::Wall, Stage::Slope, Stage::Air]
        );
    }

    #[test]
    fn takeoff_multiplies_the_speed_and_throws_the_sleigh() {
        let mut flight = Flight::new(
            FlightConfig {
                sleigh: SLEIGHS[1].stats,
                ..config()
            },
            1,
        );
        flight.slide.speed = 50.0;
        flight.jump(-40.0, 0.0);
        // 50 * (0.000007 * 50^2 + 1) = 50.875 at 40 degrees.
        close(flight.glide.vx, 38.972);
        close(flight.glide.vy, -32.702);
        // The plank leaves with twice vx and 0.9 of vy.
        close(flight.sleigh.vx, 77.945);
        close(flight.sleigh.vy, -29.432);
        assert_eq!(
            flight.tasks[..4],
            [Task::Propeller, Task::Glide, Task::Rotate, Task::Camera]
        );
        assert!(!flight.tasks.contains(&Task::Slide));
    }

    fn springy() -> FlightConfig {
        let mut config = config();
        config.sleigh.jump = 20.0;
        config
    }

    #[test]
    fn the_slide_meter_measures_the_way_to_the_lip() {
        let mut flight = Flight::new(springy(), 1);
        let lip = flight.lip();
        let mut value = |x: f64| {
            flight.player.x = lip.x + x;
            flight.player.y = lip.y;
            flight.run_slide_meter();
            flight.slide_meter.value
        };
        // The shortest ramp has a window of 700 px, behind the lip it is always 100 px.
        assert_eq!(value(-701.0), 1);
        assert_eq!(value(-350.0), 50);
        assert_eq!(value(-35.0), 95);
        assert_eq!(value(9.5), 90);
    }

    #[test]
    fn a_jump_on_the_ramp_kicks_fifty_degrees_steeper() {
        let mut flight = Flight::new(springy(), 1);
        flight.slide.speed = 50.0;
        flight.player.rotation = -20.0;
        flight.slide_jump(80.0);
        // Power 20 * 80 % = 16. 50 at -20 degrees plus 16 at -70 degrees.
        close(flight.glide.vx, 46.985 + 5.472);
        close(flight.glide.vy, -17.101 - 15.035);
        assert_eq!(flight.stage, Stage::Air);
        assert!(!flight.jump_pending);
    }

    #[test]
    fn a_late_jump_kicks_thirty_five_degrees_steeper_with_at_least_a_fifth() {
        let mut flight = airborne(springy());
        flight.jump_pending = true;
        flight.glide.vx = 30.0;
        flight.glide.vy = 0.0;
        flight.glide.direction = 0.0;
        flight.slide_jump(10.0);
        // 20 * 20 % = 4 at -35 degrees.
        close(flight.glide.vx, 33.277);
        close(flight.glide.vy, -2.294);
        flight.slide_jump(100.0);
        close(flight.glide.vx, 33.277);
    }

    #[test]
    fn pressing_a_key_in_the_window_jumps_with_the_right_tier() {
        for (threshold, tier) in [
            (94, JumpTier::Level3),
            (85, JumpTier::Level2),
            (64, JumpTier::Level1),
            (20, JumpTier::Miss),
        ] {
            let mut flight = Flight::new(springy(), 1);
            let jump = loop {
                let key_pressed = flight.slide_meter.value >= threshold;
                flight.tick(&Input {
                    key_pressed,
                    ..Input::IDLE
                });
                let jump = flight.events.iter().find_map(|event| match event {
                    Event::SlideJump { tier, .. } => Some(*tier),
                    _ => None,
                });
                if jump.is_some() || flight.ticks > 1000 {
                    break jump;
                }
            };
            assert_eq!(jump, Some(tier));
        }
    }

    #[test]
    fn ramp_art_lines_up_with_the_surface() {
        for level in 0..=10 {
            for (angle, lip) in [
                (-40.0, LipArt::Default),
                (-58.0, LipArt::Up),
                (40.0, LipArt::Down),
            ] {
                let profile = RampProfile::new(&RampConfig {
                    length_level: level,
                    jump_angle: angle,
                    ..config().ramp
                });
                assert_eq!(profile.frame, (level as usize).clamp(1, 10));
                let fall = profile.fall_art().target;
                close(fall.y, profile.wall_top - 180.0);
                let slope = profile.slope_art().target;
                assert!((slope.x + slope.width - profile.end_x()).abs() < 12.0);
                let lip = profile.lip_art(lip).target;
                close(lip.x + lip.width, profile.end_x());
                let tip = profile.target().y;
                // The steepest art ends 13 px short of its nominal 58 degrees.
                assert!(lip.y - 18.0 < tip && tip < lip.y + lip.height);
                let outline = profile.outline();
                assert_eq!(outline.last(), Some(&profile.target()));
                assert!(outline.windows(2).all(|pair| pair[0].x <= pair[1].x));
            }
        }
    }
}

mod gliding {
    use super::super::glide::{lift_ratio, pitch_factor, red_zone_excess, turn_speed};
    use super::*;

    #[test]
    fn pitch_trades_speed() {
        // -85 degrees costs exactly 10 % of upcatch, diving 42.5 degrees gains 5 % of catch.
        close(pitch_factor(-85.0, 0.7, 0.6), 0.94);
        close(pitch_factor(42.5, 0.7, 0.6), 1.035);
        // Upside down: 95 degrees short of level either way.
        close(pitch_factor(95.0, 0.7, 0.6), 1.07);
        close(pitch_factor(-95.0, 0.7, 0.6), 0.94);
        close(pitch_factor(180.0, 0.7, 0.6), 1.0);
    }

    #[test]
    fn steering_is_quick_when_slow_and_never_below_seventy_percent() {
        close(turn_speed(1.0, 0.0, 40.0), 4.0);
        // 10 below 40: 1 + 1.25 * 0.25.
        close(turn_speed(1.0, 30.0, 40.0), 2.625);
        close(turn_speed(1.0, 40.0, 40.0), 2.0);
        close(turn_speed(1.0, 200.0, 40.0), 1.4);
    }

    #[test]
    fn red_zone_is_counted_in_multiples_of_its_start() {
        close(red_zone_excess(40.0, 50.0), 0.0);
        close(red_zone_excess(75.0, 50.0), 0.5);
        close(red_zone_excess(900.0, 50.0), 5.0);
    }

    #[test]
    fn lift_grows_from_falling_to_gliding_speed() {
        close(lift_ratio(1.0, 2.0, 10.0), 0.0);
        close(lift_ratio(10.0, 2.0, 10.0), 1.0);
        close(lift_ratio(99.0, 2.0, 10.0), 1.0);
        // Halfway is frame 200: t = 199/399, 2t - t^2.
        close(lift_ratio(6.0, 2.0, 10.0), 0.7487);
    }

    #[test]
    fn one_frame_without_a_glider() {
        let mut flight = airborne(config());
        flight.player.rotation = 0.0;
        flight.stats.speed = 20.0;
        flight.glide = Glide {
            vx: 20.0,
            ..Glide::default()
        };
        let before = flight.player;
        flight.run_glide();
        // Air resistance 0.9965, gravity 0.4 without any lift.
        close(flight.player.x - before.x, 19.93);
        close(flight.player.y - before.y, 0.4);

        // Speed 100 is once beyond the red zone at 50: 5 % more drag.
        flight.stats.speed = 100.0;
        flight.glide = Glide {
            vx: 100.0,
            ..Glide::default()
        };
        flight.run_glide();
        close(flight.glide.vx, 100.0 * 0.95 * 0.9965);
    }

    #[test]
    fn speed_is_rounded_like_the_original() {
        let mut flight = airborne(config());
        flight.glide = Glide {
            vx: 29.4,
            vy: 39.2,
            ..Glide::default()
        };
        flight.run_stats();
        // 864.36 + 1536.64 = 49^2. A hair more would be shown as 49.1.
        assert_eq!(flight.stats.speed, 49.0);
    }

    #[test]
    fn the_glider_turns_the_flight_towards_the_nose() {
        let mut flight = airborne(FlightConfig {
            glider: GLIDERS[1].stats,
            ..config()
        });
        flight.stats.speed = 20.0;
        flight.player.rotation = -30.0;
        flight.glide = Glide {
            vx: 20.0,
            ..Glide::default()
        };
        flight.run_glide();
        // Control 0.1: a tenth of the 30 degrees. Speed 20 is above the kite's gliding speed, so
        // the lift is 0.3 against a gravity of 0.4.
        close(flight.glide.direction, -3.0);
        close(flight.glide.gravity, 0.1);
        // 20 * (1 - 30/85 * 0.1 * 0.6) * 0.9965
        close(flight.glide.vmag, 19.508);
    }

    #[test]
    fn bonus_items_reduce_drag_red_zone_and_gravity() {
        let mut config = config();
        config.bonus = BonusLevels {
            air_resistance: 2,
            red_zone: 3,
            gravity: 1,
            ..BonusLevels::default()
        };
        let tuning = Tuning::new(&config);
        close(tuning.air_resistance, 0.9972);
        close(tuning.red_zone_resistance, 0.035);
        close(tuning.gravity, 0.38668);
    }

    #[test]
    fn keyboard_and_mouse_steering() {
        let mut flight = airborne(config());
        flight.player.rotation = 0.0;
        flight.stats.speed = 25.0;
        // Spin 0.7 at the spin red zone: 1.4 degrees per frame.
        let right = Input {
            right: true,
            ..Input::IDLE
        };
        flight.run_rotate(&right);
        close(flight.player.rotation, 1.4);

        flight.config.control = ControlMode::Mouse;
        flight.player.rotation = 0.0;
        let mouse = |flight: &Flight, angle: f64| Input {
            mouse: Some(Point::new(
                flight.player.x + (angle * RADS).cos() * 100.0,
                flight.player.y + (angle * RADS).sin() * 100.0,
            )),
            ..Input::IDLE
        };
        // Far away the turn is capped, close by it takes a third of the way.
        for (angle, turn) in [(90.0, 1.4), (-90.0, -1.4), (3.0, 1.0), (0.9, 0.0)] {
            flight.player.rotation = 0.0;
            let input = mouse(&flight, angle);
            flight.handle_keys(&input);
            flight.run_rotate(&input);
            close(flight.player.rotation, turn);
        }
    }

    #[test]
    fn propellers_run_on_full_power_then_fade() {
        let mut config = config();
        config.glider.prop_lift = 1.0;
        config.glider.prop_fuel = 2.0;
        config.glider.prop_decay = 2.0;
        let mut flight = airborne(config);
        flight.propeller = Propeller::new(&config);
        flight.player.rotation = 0.0;
        flight.glide.vy = 0.0;
        for _ in 0..10 {
            flight.run_propeller();
        }
        // Fuel 2, 1 and 0 lift fully; decay 2, 1 and 0 by 1, 1/2 and nothing.
        close(flight.glide.vy, -4.5);
    }
}

mod landing_and_sea {
    use super::*;

    #[test]
    fn steep_landings_cost_speed_and_count_as_crash() {
        let mut flight = grounded(config());
        flight.player.rotation = 0.0;
        flight.glide.vx = 40.0;
        flight.glide.vy = 0.0;
        flight.glide.vmag = 40.0;
        flight.stats.speed = 40.0;
        flight.stats.direction = 45.0;
        flight.run_landing();
        // Half of 40 * 0.985, less the fixed 0.3. Strength: 40 * payload 0.5 * half.
        close(flight.glide.vx, 19.4);
        close(flight.stats.crash_strength, 10.0);

        flight.glide.vx = 40.0;
        flight.stats.direction = 5.0;
        flight.run_landing();
        close(flight.glide.vx, 39.1);
    }

    #[test]
    fn the_day_ends_after_thirty_frames_at_rest() {
        let mut flight = grounded(config());
        flight.glide = Glide::default();
        flight.stats.speed = 0.0;
        for _ in 0..30 {
            flight.run_landing();
            assert_eq!(flight.ending, None);
        }
        flight.run_landing();
        assert_eq!(flight.ending, Some(Ending::Results));
    }

    #[test]
    fn flat_hits_skip_off_the_water_at_any_speed() {
        for speed in [3.0, 60.0] {
            let mut flight = at_sea(config());
            flight.sea_bounce_wait = 0;
            flight.stats.speed = speed;
            flight.stats.direction = 1.0;
            flight.glide.vx = speed;
            flight.glide.vy = 2.0;
            flight.run_sea();
            assert_eq!(flight.stats.sea_bounces, 1);
            close(flight.glide.vx, 0.85 * speed);
            close(flight.glide.vy, -1.7);
            // Halfway between -15 and 17 degrees.
            close(flight.player.rotation, -30.0);
            close(flight.scenery.sea_y() - flight.player.y, 3.0);
        }
    }

    #[test]
    fn steep_hits_dive_and_the_day_ends_forty_frames_after_sinking_stops() {
        let mut flight = at_sea(config());
        flight.sea_bounce_wait = 0;
        flight.stats.direction = 40.0;
        flight.stats.speed_y = 5.0;
        flight.stats.old_speed_y = 4.0;
        flight.glide.vx = 10.0;
        flight.glide.gravity = 0.0;
        flight.run_sea();
        assert!(flight.events.contains(&Event::Dive));
        assert!(!flight.boost.enabled);
        // 0.9 * payload 0.82; buoyancy 0.88 + 0.15.
        close(flight.glide.vx, 7.38);
        close(flight.glide.gravity, -1.03);

        flight.player.y += 5000.0;
        flight.stats.old_speed_y = 5.0;
        flight.run_sea();
        assert_eq!(flight.tasks, [Task::Camera, Task::SeaFinish]);
        // The first of the 40 frames is the one that decided it.
        for _ in 0..38 {
            flight.run_sea_finish();
        }
        assert_eq!(flight.ending, None);
        flight.run_sea_finish();
        assert_eq!(flight.ending, Some(Ending::Results));
    }
}

mod boosting {
    use super::super::boost::climb_factor;
    use super::*;

    fn boosting(index: usize, fuel: f64, speed: f64) -> Flight {
        let mut flight = airborne(FlightConfig {
            boost: BOOSTS[index].stats,
            fuel,
            ..config()
        });
        flight.boost.enabled = true;
        flight.player.rotation = 0.0;
        flight.stats.speed = speed;
        flight.glide = Glide::default();
        flight
    }

    /// Holds the key until the boost is spent. Returns (frame of the first thrust, frames with
    /// thrust, speed gained).
    fn burn(flight: &mut Flight) -> (u32, u32, f64) {
        let (mut first, mut firing) = (0, 0);
        for frame in 1..1000 {
            flight.keys.boost = true;
            flight.boost.firing = false;
            flight.run_boost();
            if flight.boost.firing {
                firing += 1;
                if first == 0 {
                    first = frame;
                }
            }
        }
        (first, firing, flight.glide.vx)
    }

    #[test]
    fn climbing_gets_less_thrust() {
        close(climb_factor(-90.0), 0.85);
        close(climb_factor(-45.0), 0.925);
        close(climb_factor(0.0), 1.0);
        close(climb_factor(60.0), 1.0);
    }

    #[test]
    fn every_boost_burns_a_tank_of_thirty() {
        // (boost, speed, first thrust, frames of thrust, speed gained)
        let table = [
            (1, 100.0, 1, 30, 30.0 * 0.8),
            (2, 100.0, 1, 30, 30.0 * 1.5),
            (3, 100.0, 1, 30, 30.0 * 2.4),
            (4, 100.0, 1, 30, 30.0 * 4.0),
            // Slow ramjets burn 0.6 + 0.4 * 25/50 and give half the thrust + 0.35 * 25/50.
            (4, 25.0, 1, 38, 38.0 * 2.175),
            // One frame to open, which takes 0.1 fuel; then 1.5 per frame until 0.1 is left.
            (5, 100.0, 2, 20, 20.0 * 0.5),
            (6, 100.0, 1, 30, 30.0 * 1.2),
            // Lit on frame 1, the fuse runs from frame 2 to 86 of its clip.
            (7, 100.0, 86, 25, 25.0 * 2.8),
            // 51 frames at 30 % burn 25.5, the other 4.5 last for 5 frames.
            (8, 100.0, 2, 56, 51.0 * 1.65 + 5.0 * 5.5),
            // Four stages with a full tank each.
            (9, 100.0, 1, 40, 40.0),
            (10, 100.0, 1, 32, 32.0 * 2.0),
            (11, 100.0, 1, 36, 36.0 * 3.6),
            (12, 100.0, 1, 30, 30.0 * 6.0),
            (12, 25.0, 1, 38, 38.0 * 3.175),
            (13, 100.0, 2, 25, 25.0 * 8.0),
            // The first frame of a stage burns 4, the others 3.6.
            (14, 100.0, 1, 36, 36.0 * 7.0),
        ];
        for (index, speed, first, frames, gained) in table {
            let mut flight = boosting(index, 30.0, speed);
            let (first_seen, frames_seen, gained_seen) = burn(&mut flight);
            assert_eq!(
                (first_seen, frames_seen),
                (first, frames),
                "boost {index} at speed {speed}"
            );
            close(gained_seen, gained);
        }
    }

    /// High enough to burn everything before landing.
    fn high_up(index: usize) -> Flight {
        let mut flight = boosting(index, 30.0, 0.0);
        let high = Point::new(flight.player.x, flight.player.y - 20_000.0);
        bring(&mut flight, high);
        flight
    }

    #[test]
    fn whistle_rockets_light_one_stage_per_key_press() {
        let mut flight = high_up(9);
        let mut firing = |input: Input, ticks: u32| {
            (0..ticks)
                .filter(|_| {
                    flight.tick(&input);
                    flight.boost.firing
                })
                .count()
        };
        // A tank of 30 at 3 per frame lasts 10 frames, whether the key is held or not.
        assert_eq!(firing(HOLD, 1), 1);
        assert_eq!(firing(Input::IDLE, 30), 9);
        // Held, each stage takes one more frame to run out before the next one lights.
        assert_eq!(firing(HOLD, 11), 10);
        assert_eq!(firing(HOLD, 11), 10);
        assert_eq!(firing(HOLD, 11), 10);
        assert_eq!(firing(HOLD, 30), 0);
        assert_eq!((flight.boost.stage, flight.boost.frame), (5, 5));
    }

    /// The script only looks at the stage when the key is still down (L5620), so a press that is
    /// over within the frame burns a tank without using one up.
    #[test]
    fn a_very_short_tap_burns_a_tank_for_free() {
        let mut flight = high_up(9);
        flight.tick(&Input {
            boost_pressed: true,
            ..Input::IDLE
        });
        assert!(flight.boost.firing);
        for _ in 0..10 {
            flight.tick(&Input::IDLE);
        }
        assert!(!flight.boost.firing);
        assert_eq!((flight.boost.stage, flight.boost.fuel), (0, 30.0));
    }

    #[test]
    fn the_propulsor_can_be_pressed_again_while_it_winds_down() {
        let mut flight = high_up(1);
        let mut frames = |input: Input, ticks: u32| -> Vec<u32> {
            (0..ticks)
                .map(|_| {
                    flight.tick(&input);
                    flight.boost.frame
                })
                .collect()
        };
        assert_eq!(frames(HOLD, 6), [2, 3, 4, 5, 2, 3]);
        assert_eq!(frames(Input::IDLE, 14).last(), Some(&19));
        // The clip moves to 20 by itself once more. Frame 23 sends it back to 1.
        assert_eq!(frames(HOLD, 8), [21, 22, 1, 2, 3, 4, 5, 2]);
    }

    #[test]
    fn missile_flames_keep_the_transparency_of_the_warm_up() {
        let mut flight = high_up(8);
        flight.tick(&HOLD);
        let alphas = |flight: &Flight| flight.boost.jets.map(|jet| jet.alpha);
        assert_eq!(alphas(&flight), [0.6, 0.0]);
        // 51 frames of warm-up, the last one with 25 fuel used.
        for _ in 0..51 {
            flight.tick(&Input::IDLE);
        }
        close(alphas(&flight)[0], 0.975);
        close(alphas(&flight)[1], 0.75);
        flight.tick(&Input::IDLE);
        // Full power: the long flame.
        assert!(flight.boost.jets[0].scale_y >= 5.0);
        close(alphas(&flight)[0], 0.975);
        close(alphas(&flight)[1], 0.75);
    }

    #[test]
    fn other_flames_are_opaque() {
        for index in [2, 3, 7, 9, 10, 11, 14] {
            let mut flight = boosting(index, 30.0, 100.0);
            burn(&mut flight);
            assert_eq!(flight.boost.jets[0].alpha, 1.0, "boost {index}");
        }
    }

    #[test]
    fn the_missile_warms_up_beyond_an_empty_tank() {
        let (_, frames, gained) = burn(&mut boosting(8, 23.0, 100.0));
        assert_eq!(frames, 51);
        close(gained, 51.0 * 1.65);
    }

    #[test]
    fn held_boosts_stop_with_the_key_and_one_shots_do_not() {
        for (index, fuel_after) in [(2, 29.0), (6, 25.0)] {
            let mut flight = boosting(index, 30.0, 100.0);
            flight.keys.boost = true;
            flight.run_boost();
            for _ in 0..4 {
                flight.keys.boost = false;
                flight.run_boost();
            }
            close(flight.boost.fuel, fuel_after);
        }
    }

    #[test]
    fn bonus_items_add_fuel_and_power() {
        let mut config = config();
        config.boost = BOOSTS[2].stats;
        config.bonus.fuel = 2;
        config.bonus.boost_power = 4;
        let boost = Flight::fresh_boost(&config);
        close(boost.fuel_max, 33.0);
        close(boost.power, 1.8);
    }
}

mod obstacles_and_endings {
    use super::*;

    fn with_payload(index: usize) -> FlightConfig {
        FlightConfig {
            payload: PAYLOADS[index].stats,
            ..config()
        }
    }

    #[test]
    fn a_player_above_an_obstacle_does_not_touch_it() {
        let hits = |x: f64, y: f64| {
            let area = hitspot_on_stage(Point::new(x, y), 0.0, 1);
            OBSTACLES[1].hits_body(Point::default(), &area)
        };
        // The snowpile's top edge is at -138 between x = -39 and -24. The belly line at y + 5 is
        // on the same height, but 137 px further right.
        assert!(!hits(135.0, -143.0));
        assert!(hits(-30.0, -143.0));
        assert!(!hits(-30.0, -143.5));
    }

    #[test]
    fn the_results_come_44_frames_after_getting_stuck() {
        let mut flight = at_obstacle(with_payload(2), 1, 60.0);
        flight.tick(&Input::IDLE);
        assert!(flight.touched_obstacle && !flight.stats.destroyed[1]);
        // The timer of 45 already runs in the frame of the impact.
        assert_eq!(play_out(&mut flight, |_| false).1, 44);
    }

    #[test]
    fn dyna_might_explodes_29_frames_after_the_impact() {
        let mut flight = at_obstacle(with_payload(5), 1, 50.0);
        flight.tick(&Input::IDLE);
        assert!(flight.touched_obstacle);
        // The fuse of 30 burns in the frame of the impact too; the timer of 55 starts one frame
        // after the explosion, because removing the fuse moves it out of the way.
        let (explosion, results) = play_out(&mut flight, |event| *event == Event::Explosion);
        assert_eq!((explosion, results), (Some(29), 84));
    }

    #[test]
    fn breaking_through_keeps_more_speed_the_harder_the_hit() {
        close(speed_kept(1.0), 0.48);
        close(speed_kept(3.0), 0.73);
        close(speed_kept(5.0), 0.98);
        close(speed_kept(6.0), 0.98);
    }

    #[test]
    fn a_kill_pays_the_bounty_and_an_overkill_a_quarter_more() {
        // Snowpile: 250 health, payload 2.5.
        let mut flight = at_obstacle(with_payload(2), 1, 120.0);
        flight.collide();
        assert_eq!(flight.obstacles[1].frame, ObstacleFrame::Kill);
        close(flight.obstacles[1].health, -50.0);
        close(flight.stats.destruction, 150.0);
        // Hit ratio 1.2: 0.98 - 0.5 * 3.8 / 4.
        close(flight.glide.vx, 120.0 * 0.505);

        let mut flight = at_obstacle(with_payload(2), 1, 200.0);
        flight.collide();
        assert_eq!(flight.obstacles[1].frame, ObstacleFrame::Overkill);
        close(flight.stats.destruction, 187.5);
    }

    #[test]
    fn a_weak_hit_sticks_and_ends_the_day() {
        let mut flight = at_obstacle(with_payload(2), 1, 60.0);
        flight.collide();
        close(flight.obstacles[1].health, 100.0);
        // 150 * 0.45 * 150/250.
        close(flight.stats.destruction, 40.5);
        assert!(!flight.tasks.contains(&Task::Glide));
        let x = flight.player.x - flight.obstacles[1].x;
        flight.ticks = 0;
        while flight.result().is_none() {
            flight.tick(&Input::IDLE);
            close(flight.player.x - flight.obstacles[1].x, x);
        }
        assert_eq!(flight.ticks, 45);
        let result = flight.result().unwrap();
        assert!(result.touched_obstacle);
        close(result.obstacle_health[1], 100.0);
        assert!(!result.obstacle_ever_destroyed[1]);
    }

    #[test]
    fn damage_carries_over_and_the_bonus_shop_weakens_obstacles() {
        let mut config = with_payload(2);
        config.obstacles[1].health_left = 100.0;
        config.bonus.obstacle_health = 2;
        let mut flight = at_obstacle(config, 1, 60.0);
        close(flight.obstacles[1].health_max, 175.0);
        close(flight.obstacles[2].health, 525.0);
        flight.collide();
        assert!(flight.stats.destroyed[1]);
    }

    #[test]
    fn explosives_go_off_thirty_frames_after_the_impact() {
        // Payload 5: power 0.6, explosion 250, 55 frames until the results.
        let mut flight = at_obstacle(with_payload(5), 1, 50.0);
        flight.collide();
        close(flight.obstacles[1].health, 220.0);
        close(flight.stats.destruction, 0.0);
        for _ in 0..29 {
            flight.run_delayed_boom();
        }
        assert!(flight.player.visible);
        flight.run_delayed_boom();
        assert!(!flight.player.visible);
        assert!(flight.events.contains(&Event::ObstacleDestroyed {
            obstacle: 1,
            overkill: false,
            by_explosion: true
        }));
        close(flight.stats.destruction, 150.0);
        close(flight.timer_out, 55.0);

        // The hill survives: 1000 * 0.45 * (30/750 + 250/720).
        let mut flight = at_obstacle(with_payload(5), 2, 50.0);
        flight.collide();
        for _ in 0..30 {
            flight.run_delayed_boom();
        }
        close(flight.stats.destruction, 174.25);
    }

    #[test]
    fn the_snowman_only_loses_its_hat_to_high_hits() {
        // Sliding on the snow (origin 7 px below the ground line) and flying 15 px up.
        for (y, frame) in [(7.0, ObstacleFrame::Idle), (-15.0, ObstacleFrame::NoHat)] {
            let mut flight = at_obstacle(config(), 0, 20.0);
            flight.player.y = flight.obstacles[0].y + y;
            flight.collide();
            assert!(flight.touched_obstacle);
            assert_eq!(flight.obstacles[0].frame, frame);
        }
    }

    #[test]
    fn the_wall_leads_to_the_outro_once() {
        for (story_completed, ending) in [
            (false, Ending::Cutscene(Cutscene::StoryOutro)),
            (true, Ending::Results),
        ] {
            let config = FlightConfig {
                story_completed,
                ..with_payload(4)
            };
            let mut flight = at_obstacle(config, 4, 600.0);
            flight.tick(&Input::IDLE);
            assert!(flight.stats.destroyed[4]);
            while flight.result().is_none() {
                flight.tick(&Input::IDLE);
                assert!(flight.ticks < 20_000);
            }
            assert_eq!(flight.result().unwrap().ending, ending);
        }
    }

    #[test]
    fn without_transitions_a_cutscene_starts_at_once() {
        let config = FlightConfig {
            transitions: false,
            ..with_payload(4)
        };
        let mut flight = at_obstacle(config, 4, 600.0);
        flight.tick(&Input::IDLE);
        let result = flight.result().unwrap();
        assert_eq!(result.ending, Ending::Cutscene(Cutscene::StoryOutro));
        assert!(result.stats.destroyed[4] && result.stats.destruction >= 10_000.0);
        assert_eq!(flight.fade, None);
        assert!(
            !flight
                .events
                .iter()
                .any(|event| matches!(event, Event::FadeTo(_)))
        );

        let mut flight = airborne(FlightConfig {
            mode: GameMode::Classic,
            transitions: false,
            ..super::config()
        });
        flight.stats.distance = 6000.0;
        flight.check_mode_goal();
        // Even if the day ends in the same frame.
        flight.end_day();
        assert_eq!(
            flight.ending,
            Some(Ending::Cutscene(Cutscene::ClassicOutro))
        );
    }

    #[test]
    fn classic_ends_at_six_thousand_feet() {
        let mut flight = airborne(FlightConfig {
            mode: GameMode::Classic,
            ..config()
        });
        assert!(flight.obstacles.is_empty());
        flight.stats.distance = 5999.9;
        flight.check_mode_goal();
        assert_eq!(flight.fade, None);
        flight.stats.distance = 6000.0;
        flight.check_mode_goal();
        for _ in 0..17 {
            flight.step_fade();
        }
        assert_eq!(flight.ending, None);
        flight.step_fade();
        assert_eq!(
            flight.ending,
            Some(Ending::Cutscene(Cutscene::ClassicOutro))
        );
        assert!(flight.result().unwrap().mode_goal_reached);
    }

    #[test]
    fn flying_over_the_wall_is_the_pacifist_ending() {
        for (medal, fade) in [(false, Some((Cutscene::Pacifist, 0))), (true, None)] {
            let mut flight = airborne(FlightConfig {
                pacifist_medal: medal,
                ..config()
            });
            let wall = flight.obstacles[4].point();
            bring(&mut flight, Point::new(wall.x + 1498.0, wall.y - 4000.0));
            flight.check_mode_goal();
            assert_eq!(flight.fade, None);
            flight.player.x += 3.0;
            flight.check_mode_goal();
            assert_eq!(flight.fade, fade);
        }
    }

    #[test]
    fn the_planet_crusher_stops_the_flight_for_its_cutscene() {
        let mut flight = airborne(FlightConfig {
            planet_crusher_medal: false,
            ..config()
        });
        flight.stats.crash_strength = 2499.0;
        flight.check_planet_crusher();
        assert_eq!(flight.overlay, None);
        flight.stats.crash_strength = 2500.0;
        flight.check_planet_crusher();
        close(flight.stats.destruction, 666.0);
        let mut medal = 0;
        let mut frames = 0;
        while flight.overlay.is_some() {
            flight.tick(&Input::IDLE);
            frames += 1;
            medal += flight.events.contains(&Event::PlanetCrusherMedal) as u32;
        }
        assert_eq!((frames, medal), (276, 1));
        // 45 more frames until the results.
        for _ in 0..45 {
            assert_eq!(flight.ending, None);
            flight.tick(&Input::IDLE);
        }
        assert_eq!(flight.ending, Some(Ending::Results));
    }

    #[test]
    fn the_planet_crusher_takes_as_long_with_a_bonus_hud() {
        for hud in 0..=3 {
            let mut config = FlightConfig {
                planet_crusher_medal: false,
                ..with_payload(8)
            };
            config.bonus.hud = hud;
            let mut flight = grounded(config);
            // Straight down at 200 with a payload of 15: a strength of 3000.
            flight.player.y -= 100.0;
            flight.player.rotation = 85.0;
            flight.glide.vx = 0.0;
            flight.glide.vy = 200.0;
            flight.stats.speed = 200.0;
            flight.stats.direction = 90.0;
            flight.tick(&Input::IDLE);
            assert!(flight.events.contains(&Event::PlanetCrusher));
            assert!(flight.tasks.contains(&Task::SnowPiling));
            assert_eq!(flight.tasks.contains(&Task::BonusHud), hud > 0);
            close(flight.stats.best_crash, 3000.0);
            // 275 frames of cutscene and the timer of 45. Four functions leave the list in front of
            // the medal check, which hides the new timer from the frame of the crash.
            let medal = |event: &Event| *event == Event::PlanetCrusherMedal;
            let results = play_out(&mut flight, medal);
            assert_eq!(results, (Some(210), 320), "bonus HUD {hud}");
        }
    }

    #[test]
    fn rising_from_the_grave_throws_the_player_back_up() {
        let mut flight = grounded(FlightConfig {
            day: 6,
            secret_rise_odds: 1.0,
            ..config()
        });
        flight.stage_finished(false);
        assert_eq!(flight.ending, None);
        while flight.overlay.is_some() {
            flight.tick(&Input::IDLE);
        }
        assert!(flight.events.contains(&Event::SecretRiseLaunch));
        close(flight.scenery.ground_behind[0].y - flight.player.y, 7000.0);
        assert!(flight.glide.vx > 0.0 && flight.glide.vy < -100.0);
        // Only once per flight.
        flight.stage_finished(false);
        assert_eq!(flight.ending, Some(Ending::Results));
    }

    #[test]
    fn rob_refills_an_empty_boost_high_up() {
        let mut flight = airborne(FlightConfig {
            boost: BOOSTS[3].stats,
            secret_rob_odds: 1.0,
            ..config()
        });
        let high = Point::new(flight.player.x, flight.player.y - 5000.0);
        bring(&mut flight, high);
        flight.boost.fuel = 1.0;
        let hold = Input {
            boost: true,
            boost_pressed: true,
            ..Input::IDLE
        };
        let mut called = false;
        for _ in 0..400 {
            flight.glide.gravity = 0.0;
            flight.tick(&if called { Input::IDLE } else { hold });
            called |= flight.events.contains(&Event::SecretRob);
            if flight.events.contains(&Event::SupplyBoxOpened) {
                break;
            }
        }
        assert!(called);
        close(flight.boost.fuel, 30.0);
    }
}

mod displays {
    use super::*;

    #[test]
    fn instruments_follow_the_panel() {
        let stats = FlightStats {
            altitude: 10.0,
            speed: 75.0,
            distance: 500.0,
            ..FlightStats::default()
        };
        let gauges = Gauges {
            fuel: 15.0,
            fuel_max: 30.0,
            propeller: -1.0,
            propeller_max: 100.0,
            rotation: -20.0,
        };
        let mut hud = Hud {
            layout: 4,
            ..Hud::default()
        };
        hud.update(&stats, &gauges);
        assert_eq!(hud.altitude, 220);
        assert_eq!(hud.speed, 150);
        assert_eq!(hud.fuel, Some(201));
        assert_eq!(hud.propeller, Some(401));
        assert_eq!(hud.map, Some(200));
        assert_eq!(hud.compass, Some(-20.0));
        assert_eq!(hud.speed_text, None);

        // The plain panel gets a fuel gauge with the first boost.
        assert_eq!(Hud::show(&config()).layout, 1);
        let boosted = FlightConfig {
            boost: BOOSTS[1].stats,
            ..config()
        };
        assert_eq!(Hud::show(&boosted).layout, 8);
    }

    #[test]
    fn a_default_cloud_has_a_size() {
        assert_eq!(scenery::Cloud::default().size(), (0.0, 0.0));
    }

    #[test]
    fn the_indicator_points_at_the_next_obstacle_in_range() {
        let mut flight = airborne(config());
        let snowman = flight.obstacles[0];
        bring(
            &mut flight,
            Point::new(snowman.x - 40.0 * FOOT, snowman.y - 55.0),
        );
        flight.indicator.update(
            GameMode::Story,
            flight.player.point(),
            &flight.obstacles,
            &[false; 5],
        );
        assert!(flight.indicator.active);
        assert_eq!(flight.indicator.target, 0);
        assert_eq!(flight.indicator.feet, Some(40));
        assert!(flight.indicator.rotation.abs() < 0.1);
    }
}
