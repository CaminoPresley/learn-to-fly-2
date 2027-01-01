//! The whole loop with real flights: shop, launch, results, and the endings.

use game_core::flight::config::{GameMode, RampConfig};
use game_core::flight::{Event, Flight, Input};
use game_core::meta::bonus::BonusItem;
use game_core::meta::cash::Budget;
use game_core::meta::equipment::{GLIDERS, PAYLOADS, SLEIGHS, Slot, Upgrade};
use game_core::meta::story::Cutscene;
use game_core::meta::{Game, SaveFile, Screen};

fn menu(save: SaveFile) -> Game {
    let mut game = Game::new(save, 3);
    game.start(false).unwrap();
    game.end_cutscene().unwrap();
    game
}

/// Flies until the end with the boost held: climbs at `climb` degrees, then glides.
fn fly(game: &mut Game, climb: f64) -> u32 {
    assert_eq!(game.screen(), Screen::Flight);
    let mut flight = Flight::new(game.flight_config(), 11);
    loop {
        let pitch = if flight.boost().fuel > 0.1 {
            climb
        } else {
            2.0
        };
        let error = pitch - flight.player().rotation;
        flight.tick(&Input {
            left: error < -2.0,
            right: error > 2.0,
            boost: true,
            boost_pressed: true,
            key_pressed: flight.slide_meter().value >= 94,
            mouse: None,
        });
        game.observe_flight(flight.stats(), flight.events());
        if let Some(result) = flight.result() {
            game.finish_flight(&result).unwrap();
            return flight.ticks();
        }
        assert!(flight.ticks() < 60_000, "{:?}", flight.stats());
    }
}

fn to_shop(game: &mut Game) {
    while game.screen() == Screen::Results {
        game.next_results_page().unwrap();
    }
}

#[test]
fn a_week_of_story() {
    let mut game = menu(SaveFile::default());
    game.new_game(GameMode::Story).unwrap();
    game.end_cutscene().unwrap();
    for day in 1..=7 {
        assert_eq!(game.run().day, day);
        let before = game.run().cash;
        let ticks = fly(&mut game, -10.0);
        assert!(ticks > 30, "day {day} lasted {ticks} ticks");
        let results = game.results().unwrap();
        let expected = before + results.grand_total(results.challenges.len());
        to_shop(&mut game);
        assert_eq!(game.run().cash, expected, "day {day}");
        // Buy the best that is affordable, like a player would.
        for slot in Slot::ALL {
            let _ = game.choose_item(slot, 1);
        }
        for upgrade in Upgrade::ALL {
            let next = game.run().upgrade_level(upgrade) + 1;
            let _ = game.buy_upgrade(upgrade, next);
        }
        game.ready().unwrap();
        game.launch().unwrap();
    }
    assert_eq!(game.profile().stats.days, 7);
    assert!(game.run().challenges_done() > 0);
    assert!(game.run().glider.owns(1), "{:?}", game.run());
}

/// A shop with the best of everything.
fn rich(mode: GameMode) -> Game {
    let mut save = SaveFile::default();
    save.profile.modes_unlocked = true;
    save.profile.bonus = BonusItem::ALL.map(BonusItem::max_level);
    let mut game = menu(save);
    game.new_game(mode).unwrap();
    if mode == GameMode::Story {
        game.end_cutscene().unwrap();
    }
    fly(&mut game, 0.0);
    to_shop(&mut game);
    let mut save = game.save_file();
    save.games[0].as_mut().unwrap().run.cash = 1_000_000;
    let mut game = menu(save);
    game.load_game(0).unwrap();
    for (slot, index) in [
        (Slot::Sleigh, 8),
        (Slot::Glider, 15),
        (Slot::Boost, 12),
        (Slot::Payload, 8),
    ] {
        if game.slots().contains(&slot) {
            game.choose_item(slot, index).unwrap();
        }
    }
    for upgrade in Upgrade::ALL {
        game.buy_upgrade(upgrade, 10).unwrap();
    }
    game
}

#[test]
fn classic_can_be_won() {
    let mut game = rich(GameMode::Classic);
    game.ready().unwrap();
    game.launch().unwrap();
    fly(&mut game, -20.0);
    let outro = Screen::Cutscene {
        scene: Cutscene::ClassicOutro,
        replay: false,
    };
    assert_eq!(game.screen(), outro);
    game.end_cutscene().unwrap();
    // Started on day -2, flew one day, won on the next.
    assert_eq!(game.ending().unwrap().days, -1);
    game.finish_ending().unwrap();
    assert!(game.profile().medals[25]);
}

#[test]
fn the_wall_can_be_flown_over() {
    let mut game = rich(GameMode::Story);
    game.ready().unwrap();
    game.launch().unwrap();
    fly(&mut game, -20.0);
    let movie = Screen::Cutscene {
        scene: Cutscene::Pacifist,
        replay: false,
    };
    assert_eq!(game.screen(), movie);
    game.end_cutscene().unwrap();
    assert!(game.results().unwrap().total > 1000);
    to_shop(&mut game);
    assert!(game.profile().medals[31]);
    assert_eq!(game.run().pacifist_days, 2);
}

/// The impact also carries the player past 100 ft: the challenge is checked before the medal.
#[test]
fn breaking_the_planet_does_not_cost_a_challenge() {
    let mut game = menu(SaveFile::default());
    game.new_game(GameMode::Story).unwrap();
    game.end_cutscene().unwrap();
    let mut config = game.flight_config();
    config.sleigh = SLEIGHS[9].stats;
    config.glider = GLIDERS[15].stats;
    config.payload = PAYLOADS[8].stats;
    config.ramp = RampConfig {
        length_level: 8,
        length: Upgrade::RampLength.value(8),
        height_level: 8,
        height: Upgrade::RampHeight.value(8),
        jump_angle: 38.0,
        ..config.ramp
    };
    let mut flight = Flight::new(config, 7);
    let mut before = 0.0;
    while !flight.events().contains(&Event::PlanetCrusher) {
        before = flight.stats().distance;
        let error = 85.0 - flight.player().rotation;
        flight.tick(&Input {
            left: error < -2.0,
            right: error > 2.0,
            key_pressed: flight.slide_meter().value >= 94,
            ..Input::IDLE
        });
        game.observe_flight(flight.stats(), flight.events());
        assert!(flight.result().is_none());
    }
    assert!(before < 100.0 && flight.stats().distance >= 100.0);
    assert!(game.run().challenges[0]);
}

#[test]
fn an_arcade_run_scores() {
    let mut save = SaveFile::default();
    save.profile.modes_unlocked = true;
    let mut game = menu(save);
    game.new_game(GameMode::Arcade).unwrap();
    game.pick_budget(Budget::Large).unwrap();
    game.choose_item(Slot::Glider, 3).unwrap();
    game.choose_item(Slot::Boost, 3).unwrap();
    game.buy_upgrade(Upgrade::RampHeight, 5).unwrap();
    game.ready().unwrap();
    fly(&mut game, -10.0);
    let score = game.results().unwrap().total;
    to_shop(&mut game);
    assert_eq!(game.profile().stats.arcade_scores, [0, 0, score]);
    assert!(score > 0 && game.profile().points > 0);
}

#[test]
fn nothing_is_earned_on_the_ramp() {
    let mut game = rich(GameMode::Story);
    game.ready().unwrap();
    game.launch().unwrap();
    let mut flight = Flight::new(game.flight_config(), 5);
    let medals = game.profile().medals.clone();
    loop {
        flight.tick(&Input::IDLE);
        game.observe_flight(flight.stats(), flight.events());
        let airborne = flight
            .events()
            .iter()
            .any(|event| matches!(event, Event::Takeoff { .. }));
        if airborne {
            break;
        }
        assert_eq!(game.profile().medals, medals);
    }
}

#[test]
fn a_worked_payout() {
    let mut game = menu(SaveFile::default());
    game.new_game(GameMode::Story).unwrap();
    game.end_cutscene().unwrap();
    fly(&mut game, -10.0);
    to_shop(&mut game);
    let mut save = game.save_file();
    save.games[0].as_mut().unwrap().run.cash = 1000;
    let mut game = menu(save);
    game.load_game(0).unwrap();
    for (slot, index) in [(Slot::Sleigh, 2), (Slot::Glider, 2), (Slot::Boost, 1)] {
        game.choose_item(slot, index).unwrap();
    }
    assert_eq!(game.run().cash, 1000 - 125 - 200 - 100);
    game.ready().unwrap();
    game.launch().unwrap();
    fly(&mut game, -10.0);

    let rows = game.results().unwrap().rows.clone();
    let texts: Vec<_> = rows.iter().map(|row| row.value_text(99)).collect();
    assert_eq!(texts, ["104.7", "9.7", "8.4", "35.2", "0.0"]);
    // Distance: 104.7 x 0.58 x 1.1 = 66.80
    // Altitude: (0.5 x 9.7 + 0.0021 x 9.7^2) x 1.1 = 5.0476 x 1.1 = 5.55
    // Duration: (0.95 x 8.4 + 0.02 x 8.4^2) x 1.1 = 9.3912 x 1.1 = 10.33
    // Speed: (35.2 + 0.002 x 35.2^2) x 1.1 - 21 = 41.45 - 21 = 20.45
    let pay: Vec<_> = rows.iter().map(|row| row.cash).collect();
    assert_eq!(pay, [67, 6, 11, 21, 0]);
    // Two challenges paid 30 $ each on the way: 100 ft and 35 mph.
    assert_eq!(game.run().cash, 575 + 60);
    to_shop(&mut game);
    assert_eq!(game.run().cash, 575 + 60 + 105);
}
