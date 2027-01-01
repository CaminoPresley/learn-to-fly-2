//! Plays through the menus, shops and days with made-up flights.

use game_core::flight::config::{ControlMode, GameMode};
use game_core::flight::{Cutscene as FlightCutscene, Ending, Event, FlightResult, FlightStats};
use game_core::meta::bonus::{BonusItem, MUSIC_COST, MusicPack, RampAngle, SPENDING_CAP};
use game_core::meta::cash::Budget;
use game_core::meta::catalog::CardState;
use game_core::meta::equipment::{BRICK, NUCLEAR_WARHEAD, Slot, Upgrade};
use game_core::meta::medals::{MEDALS, event, medal_box};
use game_core::meta::results::{Figure, Jingle, ResultsPage};
use game_core::meta::save::{RunId, SAVE_VERSION, SlotList};
use game_core::meta::story::Cutscene;
use game_core::meta::text::Tutorial;
use game_core::meta::{
    BonusAction, DayNote, Game, Music, Popup, Profile, Purchase, Refusal, SaveFile, Screen,
};

const TAKEOFF: Event = Event::Takeoff { speed: 10.0 };

/// 350 ft, 100 ft high, 10 s, 50 mph and 50 points of destruction.
/// In Story that is 224 + 79 + 13 + 40 + 50 = 406 $.
fn figures() -> FlightStats {
    FlightStats {
        distance: 350.0,
        max_distance: 350.0,
        max_altitude: 100.0,
        duration: 10.0,
        max_speed: 50.0,
        destruction: 50.0,
        ..FlightStats::default()
    }
}

fn result(ending: Ending, stats: FlightStats) -> FlightResult {
    FlightResult {
        ending,
        stats,
        obstacle_health: [60.0, 250.0, 750.0, 2000.0, 7000.0],
        obstacle_ever_destroyed: [false; 5],
        touched_obstacle: false,
        mode_goal_reached: false,
    }
}

fn menu(save: SaveFile) -> Game {
    let mut game = Game::new(save, 1);
    game.start(false).unwrap();
    game.end_cutscene().unwrap();
    assert_eq!(game.screen(), Screen::MainMenu);
    game
}

/// A new game of `mode` in its first flight.
fn first_flight(mode: GameMode) -> Game {
    let mut save = SaveFile::default();
    save.profile.modes_unlocked = true;
    let mut game = menu(save);
    game.new_game(mode).unwrap();
    if mode == GameMode::Story {
        game.end_cutscene().unwrap();
    }
    game
}

/// Finishes the current flight and clicks through to the shop.
fn end_day(game: &mut Game, stats: FlightStats) {
    game.finish_flight(&result(Ending::Results, stats)).unwrap();
    while game.screen() == Screen::Results {
        game.next_results_page().unwrap();
    }
}

fn next_flight(game: &mut Game) {
    game.ready().unwrap();
    if game.screen() == Screen::Map {
        game.launch().unwrap();
    }
    assert_eq!(game.screen(), Screen::Flight);
}

/// The shop on day 2, with `cash` and after `edit` changed the save.
fn shop(mode: GameMode, cash: i64, edit: impl FnOnce(&mut SaveFile)) -> Game {
    let mut game = first_flight(mode);
    end_day(&mut game, FlightStats::default());
    let mut save = game.save_file();
    save.games[0].as_mut().unwrap().run.cash = cash;
    edit(&mut save);
    let mut game = menu(save);
    game.load_game(0).unwrap();
    game.take_popups();
    game
}

fn earned(game: &mut Game) -> Vec<&'static str> {
    game.take_popups()
        .into_iter()
        .filter_map(|popup| match popup {
            Popup::Challenge { name, .. } | Popup::Medal { name, .. } => Some(name),
            Popup::BonusPoints { .. } => None,
        })
        .collect()
}

#[test]
fn the_first_minutes_of_a_story_game() {
    let mut game = Game::new(SaveFile::default(), 7);
    assert_eq!(game.screen(), Screen::Loading);
    game.start(true).unwrap();
    assert!(game.options().muted);
    let intro = Screen::Cutscene {
        scene: Cutscene::Intro,
        replay: false,
    };
    assert_eq!(game.screen(), intro);
    assert!(!game.skip_cutscene(15));
    assert!(game.skip_cutscene(16));

    assert_eq!(game.new_game(GameMode::Classic), Err(Refusal::Locked));
    game.new_game(GameMode::Story).unwrap();
    game.end_cutscene().unwrap();
    // Straight into the first flight, without a shop.
    assert_eq!(game.screen(), Screen::Flight);
    assert_eq!(game.tutorial(), Some(Tutorial::Story));
    game.close_tutorial();
    assert_eq!(game.music(), Music::Flight(["basic1", "basic2", "basic3"]));
    let config = game.flight_config();
    assert_eq!((config.day, config.sleigh.index, config.fuel), (1, 0, 23.0));
    assert_eq!((config.ramp.length, config.ramp.height), (-85.0, 350.0));
    assert_eq!((config.ramp.jump_angle, config.ramp.lip_frame), (-40.0, 1));

    end_day(&mut game, figures());
    assert_eq!(game.screen(), Screen::Shop);
    assert_eq!(game.tutorial(), Some(Tutorial::Shop));
    assert_eq!((game.run().day, game.run().cash), (2, 406));
    let [left, right] = game.shop_notes();
    assert_ne!(left, right);

    game.ready().unwrap();
    let map = game.map().unwrap();
    assert_eq!(map.target.unwrap().name, "Snowman");
    assert_eq!(map.day, DayNote::Plain(2));
    game.back().unwrap();
    assert_eq!(game.screen(), Screen::Shop);
    // Every tutorial comes once.
    assert_eq!(game.tutorial(), None);
}

#[test]
fn results_figures() {
    let mut game = first_flight(GameMode::Story);
    game.finish_flight(&result(Ending::Results, figures()))
        .unwrap();
    let results = game.results().unwrap();
    assert_eq!((results.day, results.total), (1, 406));
    assert_eq!(results.jingle, Jingle::Small);
    let rows: Vec<_> = results
        .rows
        .iter()
        .map(|row| (row.figure, row.cash))
        .collect();
    assert_eq!(
        rows,
        [
            (Figure::Distance, 224),
            (Figure::Altitude, 79),
            (Figure::Duration, 13),
            (Figure::Speed, 40),
            (Figure::Destruction, 50),
        ]
    );
    // Halfway through its 20 ticks the first row shows half; the second starts at tick 10.
    let [distance, altitude, ..] = &results.rows[..] else {
        unreachable!()
    };
    assert_eq!(distance.value_text(10), "175.0");
    assert_eq!(distance.cash_text(5), "56 $");
    assert_eq!(distance.cash_text(99), "224 $");
    assert_eq!(altitude.value_text(9), "");
    assert_eq!(altitude.cash_text(9), "0 $");
    assert_eq!(altitude.value_text(30), "100.0");
    assert!(distance.is_record());
    assert_eq!(results.total_text(0), "0 $");
    assert_eq!(results.total_text(20), "406 $");

    game.next_results_page().unwrap();
    // The next day misses the record of 350: 1 + 200/351 x 400 = 228.9
    next_flight(&mut game);
    let mut shorter = figures();
    shorter.max_distance = 200.0;
    game.finish_flight(&result(Ending::Results, shorter))
        .unwrap();
    let row = game.results().unwrap().rows[0];
    assert_eq!((row.meter(20), row.is_record()), (228, false));
}

#[test]
fn a_crash_on_the_ramp_can_cost_money() {
    let mut game = first_flight(GameMode::Story);
    let broken = FlightStats {
        max_altitude: f64::NAN,
        ..FlightStats::default()
    };
    end_day(&mut game, broken);
    // Speed 0 pays 0 x 1.1 - 21.
    assert_eq!(game.run().cash, -21);
    assert_eq!(reloaded(&game), game.save_file());
}

/// Written to disk and read back.
fn reloaded(game: &Game) -> SaveFile {
    let json = serde_json::to_string(&game.save_file()).unwrap();
    serde_json::from_str(&json).unwrap()
}

#[test]
fn a_figure_that_is_not_a_number_pays_nothing() {
    for (mode, pay) in [(GameMode::Story, 406 - 40), (GameMode::Classic, 491 - 54)] {
        for broken in [f64::NAN, f64::INFINITY] {
            let mut game = first_flight(mode);
            let mut stats = figures();
            stats.max_speed = broken;
            game.finish_flight(&result(Ending::Results, stats)).unwrap();
            let results = game.results().unwrap();
            // Not the -21 $ of a speed of 0.
            assert_eq!((results.rows[3].cash, results.total), (0, pay));
            assert_eq!(results.rows[3].value_text(99), "0.0");
        }
    }
}

#[test]
fn no_flight_can_break_the_save() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX, 1e14] {
        for mode in [GameMode::Story, GameMode::Classic, GameMode::Arcade] {
            let mut game = first_flight(mode);
            if mode == GameMode::Arcade {
                game.pick_budget(Budget::Large).unwrap();
                next_flight(&mut game);
            }
            let stats = FlightStats {
                altitude: value,
                speed: value,
                distance: value,
                duration: value,
                max_altitude: value,
                max_depth: -value,
                max_speed: value,
                max_distance: value,
                destruction: value,
                crash_strength: value,
                best_crash: value,
                sea_bounces: u32::MAX,
                ..FlightStats::default()
            };
            for _ in 0..2 {
                game.observe_flight(&stats, &[TAKEOFF]);
                let mut end = result(Ending::Results, stats);
                end.obstacle_health = [value; 5];
                game.finish_flight(&end).unwrap();
                while game.screen() == Screen::Results {
                    game.next_results_page().unwrap();
                }
                next_flight(&mut game);
            }
            let back = reloaded(&game);
            assert_eq!(back, game.save_file(), "{mode:?} {value}");
            menu(back);
        }
    }
}

#[test]
fn an_unknown_obstacle_is_survived() {
    let mut game = first_flight(GameMode::Story);
    let hit = Event::ObstacleHit {
        obstacle: 5,
        damage: 1.0,
    };
    game.observe_flight(&figures(), &[TAKEOFF, hit]);
    // It doesn't hold the player either: 350 ft and 10 s still count.
    assert_eq!(
        earned(&mut game),
        ["Distance 1", "Distance 2", "Duration 1"]
    );
}

#[test]
fn challenges_pay_in_flight_and_are_listed_afterwards() {
    let mut game = first_flight(GameMode::Story);
    let mut now = figures();
    now.distance = 120.0;
    now.duration = 1.0;
    // On the ramp nothing counts.
    game.observe_flight(&now, &[]);
    assert!(earned(&mut game).is_empty());
    game.observe_flight(&now, &[TAKEOFF]);
    game.observe_flight(&now, &[]);
    assert_eq!(earned(&mut game), ["Distance 1"]);
    assert_eq!(game.run().cash, 30);

    // The snowman: the kill first, then everything else the tick has to offer.
    now.altitude = 12.0;
    now.destroyed[0] = true;
    now.destroyed_count = 1;
    let hit = Event::ObstacleHit {
        obstacle: 0,
        damage: 80.0,
    };
    game.observe_flight(&now, &[hit]);
    assert_eq!(
        earned(&mut game),
        ["Destruction 1", "Altitude 1", "Destruction 1"]
    );
    // 30 + 75 + 30, and the medal's 50 points
    assert_eq!((game.run().cash, game.profile().points), (135, 50));

    // Stuck in the snowmound: time no longer counts for challenges.
    let hit = Event::ObstacleHit {
        obstacle: 1,
        damage: 10.0,
    };
    now.duration = 11.0;
    game.observe_flight(&now, &[hit]);
    assert!(earned(&mut game).is_empty());

    game.finish_flight(&result(Ending::Results, figures()))
        .unwrap();
    game.next_results_page().unwrap();
    let results = game.results().unwrap();
    assert_eq!(results.page, ResultsPage::Challenges);
    assert_eq!(results.challenges.len(), 3);
    assert_eq!((results.grand_total(1), results.grand_total(3)), (436, 541));
    game.next_results_page().unwrap();
    assert_eq!(game.run().cash, 541);
    // The streak was broken today, and today doesn't count for the next one.
    assert_eq!(game.run().pacifist_days, 0);

    let board = game.challenge_board();
    assert_eq!(
        (board.len(), board[0].reward, board[1].reward),
        (35, Some(30), None)
    );
    assert_eq!((board[24].difficulty, board[24].stars), ("Impossible", 7));
}

#[test]
fn classic_has_fewer_and_better_paid_challenges() {
    let mut game = first_flight(GameMode::Classic);
    assert_eq!(game.tutorial(), Some(Tutorial::Classic));
    let mut now = figures();
    now.altitude = 40.0;
    game.observe_flight(&now, &[TAKEOFF]);
    // Distance 1+2, Altitude 1+2, Duration 1: 45 + 90 + 45 + 90 + 45
    assert_eq!(game.run().cash, 315);
    game.finish_flight(&result(Ending::Results, now)).unwrap();
    let results = game.results().unwrap();
    // 275 + 96 + ceil(15.525) + ceil(53.25), and the 50 points of destruction that aren't shown
    assert_eq!(
        (results.rows.len(), results.total),
        (4, 275 + 96 + 16 + 54 + 50)
    );
    while game.screen() == Screen::Results {
        game.next_results_page().unwrap();
    }
    let board = game.challenge_board();
    // The board shows Story money although 45 $ were paid.
    assert_eq!((board.len(), board[0].reward), (26, Some(30)));
    assert_eq!(game.slots(), [Slot::Sleigh, Slot::Glider, Slot::Boost]);
    assert_eq!(game.choose_item(Slot::Payload, 1), Err(Refusal::NotForSale));
    game.ready().unwrap();
    assert_eq!(game.map().unwrap().target, None);
}

#[test]
fn arcade_from_budget_to_bonus_points() {
    let mut game = first_flight(GameMode::Arcade);
    assert_eq!(game.screen(), Screen::ArcadeBudget);
    game.pick_budget(Budget::Small).unwrap();
    assert_eq!((game.screen(), game.run().cash), (Screen::ArcadeShop, 1000));
    game.choose_item(Slot::Sleigh, 1).unwrap();
    assert_eq!(game.save_game(1, false), Err(Refusal::WrongScreen));
    next_flight(&mut game);
    // No challenges here, but medals.
    let mut now = figures();
    now.speed = 100.0;
    game.observe_flight(&now, &[TAKEOFF]);
    assert_eq!(earned(&mut game), ["Speedster 1"]);

    game.finish_flight(&result(Ending::Results, figures()))
        .unwrap();
    let results = game.results().unwrap();
    // 528 + 185 + 30 + 89 = 832 points, 832 x 0.022 = 18.3
    assert_eq!((results.total, results.bonus_points), (832, 18));
    assert_eq!(results.rows.len(), 4);
    assert_eq!(results.total_text(20), "832");
    // Twice the cash thresholds.
    assert_eq!(results.jingle, Jingle::Small);
    game.next_results_page().unwrap();
    assert_eq!(game.results().unwrap().page, ResultsPage::BonusPoints);
    assert_eq!(game.results().unwrap().bonus_points_shown(99), 18);
    assert_eq!(game.profile().points, 50 + 18);
    game.next_results_page().unwrap();
    assert_eq!(game.screen(), Screen::ArcadeShop);
    // The loadout stays, scores and leftover cash too; no file is touched.
    assert_eq!((game.run().cash, game.run().sleigh.equipped()), (975, 1));
    let stats = &game.profile().stats;
    assert_eq!(stats.arcade_score_text(Budget::Small), "832 points");
    assert_eq!(stats.arcade_score_text(Budget::Large), "(No score yet)");
    assert_eq!((stats.days, game.run().day), (1, 1));
    assert!(game.save_file().games.iter().all(Option::is_none));

    game.change_budget().unwrap();
    game.pick_budget(Budget::Medium).unwrap();
    assert_eq!((game.run().cash, game.run().sleigh.equipped()), (5000, 0));
}

#[test]
fn arcade_medal_needs_12500_points_in_total() {
    let mut game = first_flight(GameMode::Arcade);
    let mut save = game.save_file();
    save.profile.stats.arcade_scores = [500, 2000, 9999];
    game = menu(save.clone());
    game.new_game(GameMode::Arcade).unwrap();
    game.pick_budget(Budget::Small).unwrap();
    assert!(earned(&mut game).is_empty());
    save.profile.stats.arcade_scores = [501, 2000, 9999];
    game = menu(save);
    game.new_game(GameMode::Arcade).unwrap();
    game.pick_budget(Budget::Small).unwrap();
    assert_eq!(earned(&mut game), ["Arcade Mode"]);
}

#[test]
fn the_budget_screen_gives_the_arcade_medal_at_15000() {
    for (score, medals) in [(4999, &[][..]), (5000, &["Arcade Mode"][..])] {
        let mut save = SaveFile::default();
        save.profile.modes_unlocked = true;
        save.profile.stats.arcade_scores = [1000, score, 9000];
        let mut game = menu(save);
        game.new_game(GameMode::Arcade).unwrap();
        assert_eq!(game.screen(), Screen::ArcadeBudget);
        assert_eq!(earned(&mut game), medals);
    }
}

#[test]
fn upgrades_skip_levels() {
    let mut game = shop(GameMode::Story, 160, |_| {});
    let preview = game.preview_upgrade(Upgrade::RampLength, 3).unwrap();
    // 10, 40 and 150 are affordable, 250 isn't.
    assert_eq!(
        (preview.cost, preview.cash_after, preview.reachable),
        (150, 10, 3)
    );
    let too_much = game.preview_upgrade(Upgrade::RampLength, 5).unwrap();
    assert_eq!((too_much.cash_after, too_much.affordable), (-340, false));
    assert_eq!(
        game.buy_upgrade(Upgrade::RampLength, 5),
        Err(Refusal::NotEnoughCash)
    );
    game.buy_upgrade(Upgrade::RampLength, 3).unwrap();
    assert_eq!((game.run().cash, game.run().ramp_length), (10, 3));
    assert_eq!(game.preview_upgrade(Upgrade::RampLength, 3), None);
    assert_eq!(game.preview_upgrade(Upgrade::RampLength, 11), None);
    assert_eq!(game.flight_config().ramp.length, -550.0);
}

#[test]
fn equipment_is_bought_once_and_swapped_for_free() {
    let mut game = shop(GameMode::Story, 130, |_| {});
    // The Plank 25 $, Mark II 125 $
    assert_eq!(game.choose_item(Slot::Sleigh, 1), Ok(Purchase::Bought));
    assert_eq!(
        game.choose_item(Slot::Sleigh, 2),
        Err(Refusal::NotEnoughCash)
    );
    let page = game.catalog(Slot::Sleigh)[0];
    let states = page.left.map(|card| card.unwrap().state);
    assert_eq!(states, [CardState::Equipped, CardState::CannotAfford]);
    assert_eq!(page.left[1].unwrap().price, Some(125));
    let mut game = shop(GameMode::Story, 150, |_| {});
    game.choose_item(Slot::Sleigh, 1).unwrap();
    game.choose_item(Slot::Sleigh, 2).unwrap();
    assert_eq!(game.run().cash, 0);
    assert_eq!(game.choose_item(Slot::Sleigh, 1), Ok(Purchase::Equipped));
    assert_eq!(game.choose_item(Slot::Sleigh, 1), Ok(Purchase::Unchanged));
    assert_eq!(game.choose_item(Slot::Sleigh, 0), Err(Refusal::NotForSale));
    assert_eq!(game.equipped(Slot::Sleigh).name, "The Plank");
    assert_eq!(game.flight_config().sleigh.index, 1);
}

#[test]
fn the_brick() {
    let card = |game: &Game| game.catalog(Slot::Glider)[3].left[1];
    let game = shop(GameMode::Classic, 0, |_| {});
    assert_eq!(card(&game), None);

    let mut game = shop(GameMode::Story, 0, |_| {});
    assert_eq!(card(&game).unwrap().state, CardState::Hidden);
    assert_eq!(game.choose_item(Slot::Glider, BRICK), Ok(Purchase::Bought));
    assert_eq!(earned(&mut game), ["The Brick"]);
    assert_eq!(card(&game).unwrap().state, CardState::Equipped);
    next_flight(&mut game);
    let mut now = figures();
    now.destroyed[0] = true;
    now.destroyed_count = 1;
    game.observe_flight(&now, &[TAKEOFF]);
    assert_eq!(earned(&mut game)[0], "Revenge of The Brick");
}

#[test]
fn catalog_cards_are_where_they_belong() {
    let layout = |game: &Game, slot: Slot| -> Vec<[usize; 4]> {
        let index = |card: Option<game_core::meta::catalog::Card>| {
            card.map_or(0, |card| {
                assert_eq!(card.item.slot, slot);
                card.item.index
            })
        };
        game.catalog(slot)
            .iter()
            .map(|page| {
                let [a, b] = page.left.map(index);
                let [c, d] = page.right.map(index);
                [a, b, c, d]
            })
            .collect()
    };
    let game = shop(GameMode::Story, 0, |_| {});
    let short = [[1, 2, 3, 4], [5, 6, 7, 0]];
    assert_eq!(layout(&game, Slot::Sleigh), short);
    assert_eq!(layout(&game, Slot::Payload), short);
    assert_eq!(
        layout(&game, Slot::Glider),
        [[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12], [13, 14, 0, 0]]
    );
    assert_eq!(
        layout(&game, Slot::Boost),
        [[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 0]]
    );

    let omega = |save: &mut SaveFile| save.profile.bonus[BonusItem::OmegaCatalog.index()] = 1;
    let game = shop(GameMode::Story, 0, omega);
    assert_eq!(
        layout(&game, Slot::Sleigh),
        [[1, 2, 3, 4], [5, 6, 7, 0], [8, 9, 0, 0]]
    );
    assert_eq!(layout(&game, Slot::Glider)[3], [13, 14, 15, 16]);
    assert_eq!(
        layout(&game, Slot::Boost)[2..],
        [[9, 10, 11, 0], [12, 13, 14, 0]]
    );
    assert_eq!(layout(&game, Slot::Payload), [[1, 2, 3, 4], [5, 6, 7, 8]]);
    // No Brick outside of Story.
    let game = shop(GameMode::Classic, 0, omega);
    assert_eq!(layout(&game, Slot::Glider)[3], [13, 0, 15, 16]);
}

#[test]
fn omega_items_need_the_catalog() {
    let omega = |save: &mut SaveFile| save.profile.bonus[BonusItem::OmegaCatalog.index()] = 1;
    let count = |game: &Game| -> usize {
        let pages = Slot::ALL.map(|slot| game.catalog(slot));
        let cards = pages
            .iter()
            .flatten()
            .flat_map(|page| [page.left, page.right]);
        cards.flatten().flatten().count()
    };
    let mut game = shop(GameMode::Story, 1_000_000, |_| {});
    assert_eq!(game.choose_item(Slot::Payload, 8), Err(Refusal::NotForSale));
    // 7 sleighs, 14 gliders with The Brick, 11 boosts and 7 payloads
    assert_eq!(count(&game), 39);
    let mut game = shop(GameMode::Story, 1_000_000, omega);
    assert_eq!(count(&game), 39 + 8);
    game.choose_item(Slot::Payload, 8).unwrap();
}

#[test]
fn clicking_the_money() {
    let mut game = shop(GameMode::Story, 10, |_| {});
    assert_eq!(game.click_money(), Ok(1));
    assert_eq!(game.click_money(), Ok(-1));
    assert_eq!(game.click_money(), Ok(0));
    assert_eq!(game.run().cash, 10);
    assert_eq!(earned(&mut game), ["Give an inch", "He'll take a yard"]);

    let mut game = first_flight(GameMode::Arcade);
    game.pick_budget(Budget::Small).unwrap();
    assert_eq!((game.click_money(), game.click_money()), (Ok(-1), Ok(1)));
}

#[test]
fn shop_medals_come_in_order_and_feed_each_other() {
    // 900 points plus Milestone 1's 50 and Traveler 1's 50 make Bounty Hunter 1.
    let mut game = shop(GameMode::Story, 25_000, |save| {
        let stats = &mut save.profile.stats;
        stats.bonus_points = 900;
        stats.days = 10;
        stats.distance = 499.0;
    });
    assert_eq!(game.profile().stats.bonus_points, 900 + 50 + 100);
    let view = |game: &Game, index: usize| {
        let boxes = game.medal_box();
        boxes
            .into_iter()
            .find(|medal| medal.index == index)
            .unwrap()
    };
    assert!(view(&game, 0).earned && view(&game, 29).earned);
    assert!(!view(&game, 27).earned);
    assert_eq!(view(&game, 4).progress, "499/500");
    assert_eq!(view(&game, 27).progress, "1000/1000");
    assert_eq!(view(&game, 26).progress, "0/12500");
    assert_eq!(view(&game, 45).progress, "0/2500");
    assert_eq!(view(&game, 24).progress, "");

    next_flight(&mut game);
    let stats = FlightStats {
        distance: 1.0,
        ..FlightStats::default()
    };
    end_day(&mut game, stats);
    // Bounty Hunter 1 had to wait, because Rich Bird paid only after its turn.
    assert_eq!(earned(&mut game), ["Traveler 1", "Bounty Hunter 1"]);
    assert_eq!(game.medal_box().len(), 48);
    let total: i64 = MEDALS
        .iter()
        .filter(|medal| medal.is_real())
        .map(|medal| medal.reward)
        .sum();
    // The wiki counts the same: "completing all of the game's Medals only provides 7,750".
    assert_eq!(total, 7750);
}

#[test]
fn totals_after_a_day() {
    let mut game = first_flight(GameMode::Story);
    let mut now = figures();
    now.sea_bounces = 2;
    now.distance = -30.0;
    now.max_depth = -12.5;
    now.best_crash = 400.0;
    game.observe_flight(&now, &[TAKEOFF]);
    game.observe_flight(&now, &[]);
    end_day(&mut game, now);
    let stats = &game.profile().stats;
    assert_eq!(
        (stats.distance, stats.reverse, stats.dive),
        (0.0, 30.0, 12.5)
    );
    assert_eq!(
        (stats.sea_bounces, stats.days, stats.best_crash),
        (2, 1, 400.0)
    );
    assert_eq!(stats.best_altitude, 100.0);
    assert!(game.profile().medals[44]);
}

#[test]
fn pacifists() {
    let mut game = shop(GameMode::Story, 0, |save| {
        save.games[0].as_mut().unwrap().run.pacifist_days = 9;
        save.games[0].as_mut().unwrap().run.day = 10;
        save.profile.tutorials_done[Tutorial::Story.index()] = true;
    });
    next_flight(&mut game);
    assert_eq!(game.tutorial(), Some(Tutorial::StoryReminder));
    end_day(&mut game, FlightStats::default());
    assert!(earned(&mut game).contains(&"Pacifist 1"));
    assert_eq!(game.profile().stats.best_pacifist_days, 10);

    // Past The Wall: the movie, the medal, and the day still counts.
    next_flight(&mut game);
    let mut end = result(Ending::Cutscene(FlightCutscene::Pacifist), figures());
    end.mode_goal_reached = true;
    game.finish_flight(&end).unwrap();
    assert!(!game.skip_cutscene(35));
    assert!(game.skip_cutscene(36));
    assert_eq!(earned(&mut game), ["I.C.B.P."]);
    assert_eq!(
        (game.screen(), game.results().unwrap().day),
        (Screen::Results, 11)
    );
    let config = game.flight_config();
    assert!(config.mode_goal_reached && config.pacifist_medal);
}

/// The shop after `payload` was flown over The Wall, the movie skipped or not even started.
fn past_the_wall(payload: usize) -> Game {
    let mut game = shop(GameMode::Story, 1_000_000, |save| {
        save.profile.bonus[BonusItem::Vhs.index()] = 1;
    });
    if payload > 0 {
        game.choose_item(Slot::Payload, payload).unwrap();
    }
    next_flight(&mut game);
    let mut end = result(Ending::Cutscene(FlightCutscene::Pacifist), figures());
    end.mode_goal_reached = true;
    game.finish_flight(&end).unwrap();
    game
}

fn to_vhs(game: &mut Game) {
    game.open_bonus_shop().unwrap();
    game.choose_bonus(BonusItem::Vhs).unwrap();
}

#[test]
fn the_pacifist_movie_follows_the_last_flight() {
    let mut game = past_the_wall(NUCLEAR_WARHEAD);
    assert!(game.pacifist_has_nuke());
    game.end_cutscene().unwrap();
    while game.screen() == Screen::Results {
        game.next_results_page().unwrap();
    }
    // Another payload changes nothing before it has flown.
    game.choose_item(Slot::Payload, 1).unwrap();
    to_vhs(&mut game);
    game.replay(Cutscene::Pacifist).unwrap();
    assert!(game.pacifist_has_nuke());
    game.end_cutscene().unwrap();
    game.back().unwrap();
    game.back().unwrap();
    next_flight(&mut game);
    assert!(!game.pacifist_has_nuke());
    end_day(&mut game, figures());
    game.choose_item(Slot::Payload, NUCLEAR_WARHEAD).unwrap();
    assert!(!game.pacifist_has_nuke());

    // After a restart nothing has flown yet.
    game.save_game(1, false).unwrap();
    let mut game = menu(game.save_file());
    game.load_game(1).unwrap();
    assert_eq!(game.run().payload.equipped(), NUCLEAR_WARHEAD);
    assert!(!game.pacifist_has_nuke());
}

#[test]
fn a_replay_of_the_pacifist_movie_gives_its_medal() {
    // The movie can be replayed as soon as it has started, so quitting it leaves the medal open.
    // Frame 1559 is 69 before the end: tick 1384 with the nuke, 1338 without.
    for (payload, medal_tick) in [(NUCLEAR_WARHEAD, 1384), (0, 1338)] {
        let replaying = || {
            let mut game = past_the_wall(payload);
            game.quit_to_menu().unwrap();
            game.load_game(0).unwrap();
            assert!(!game.profile().medals[event::ICBP]);
            to_vhs(&mut game);
            game.replay(Cutscene::Pacifist).unwrap();
            assert_eq!(game.pacifist_has_nuke(), payload == NUCLEAR_WARHEAD);
            game.take_popups();
            game
        };
        let mut game = replaying();
        game.end_cutscene().unwrap();
        assert_eq!(earned(&mut game), ["I.C.B.P."]);
        assert_eq!(game.screen(), Screen::Vhs);
        game.replay(Cutscene::Pacifist).unwrap();
        game.end_cutscene().unwrap();
        assert!(earned(&mut game).is_empty());

        let mut game = replaying();
        assert!(game.skip_cutscene(medal_tick - 1));
        assert!(earned(&mut game).is_empty());
        game.replay(Cutscene::Pacifist).unwrap();
        assert!(game.skip_cutscene(medal_tick));
        assert_eq!(earned(&mut game), ["I.C.B.P."]);

        // No other movie gives it.
        let mut game = replaying();
        assert!(game.skip_cutscene(36));
        game.replay(Cutscene::Intro).unwrap();
        game.end_cutscene().unwrap();
        assert!(earned(&mut game).is_empty());
    }
}

#[test]
fn winning_story() {
    let mut game = shop(GameMode::Story, 0, |save| {
        let saved = save.games[0].as_mut().unwrap();
        saved.run.day = 20;
        saved.run.challenges[..20].fill(true);
        save.profile.modes_unlocked = false;
    });
    game.save_game(2, false).unwrap();
    next_flight(&mut game);
    let end = result(Ending::Cutscene(FlightCutscene::StoryOutro), figures());
    game.finish_flight(&end).unwrap();
    game.end_cutscene().unwrap();
    let ending = game.ending().unwrap();
    // 443.8 rounded up to 450, and 0.0405 x 400 = 16.2
    assert_eq!((ending.days_reward, ending.challenges_reward), (450, 17));
    assert_eq!((ending.grade, ending.unlocks_modes), (2, true));
    assert_eq!(earned(&mut game), ["Story Mode"]);
    game.finish_ending().unwrap();
    assert_eq!(game.screen(), Screen::MainMenu);
    assert_eq!(game.profile().points, 500 + 467);
    assert_eq!(game.profile().stats.best_story_days, Some(20));
    assert!(game.is_mode_unlocked(GameMode::Arcade));

    // Both files of this game are marked, and loading one can't win again.
    let slots = game.save_slots(SlotList::Load);
    assert!(slots[0].completed && slots[2].completed);
    game.load_game(2).unwrap();
    assert!(game.flight_config().story_completed);
    // The day of the win was never paid.
    assert_eq!((game.run().day, game.run().cash), (20, 0));
}

#[test]
fn winning_classic_pays_even_when_quitting() {
    let mut game = first_flight(GameMode::Classic);
    let mut end = result(Ending::Cutscene(FlightCutscene::ClassicOutro), figures());
    end.mode_goal_reached = true;
    game.finish_flight(&end).unwrap();
    game.end_cutscene().unwrap();
    assert_eq!(game.ending().unwrap().total_reward(), 500);
    game.quit_to_menu().unwrap();
    assert_eq!(game.profile().points, 500 + 500);
    assert_eq!(game.profile().stats.best_classic_days, Some(1));
}

#[test]
fn a_win_counts_from_the_start_of_the_outro() {
    let mut game = first_flight(GameMode::Classic);
    let mut end = result(Ending::Cutscene(FlightCutscene::ClassicOutro), figures());
    end.mode_goal_reached = true;
    game.take_save_request();
    game.finish_flight(&end).unwrap();
    assert!(game.take_save_request());

    // Closing the window during the outro or the first page of the ending keeps the win, and
    // saving early does not pay twice.
    let won = |save: SaveFile| {
        assert_eq!(save.profile.points, 500 + 500);
        assert_eq!(save.profile.stats.best_classic_days, Some(1));
        assert!(menu(save).save_slots(SlotList::Load)[0].completed);
    };
    won(reloaded(&game));
    let mut quitter = game.clone();
    quitter.quit_to_menu().unwrap();
    won(reloaded(&quitter));
    game.end_cutscene().unwrap();
    assert!(!game.ending().unwrap().claimed);
    won(reloaded(&game));
    game.finish_ending().unwrap();
    won(reloaded(&game));

    // Watching the outro again on the VHS is not a win.
    let mut game = shop(GameMode::Classic, 0, |save| {
        save.profile.bonus[BonusItem::Vhs.index()] = 1;
        save.profile.cutscenes_seen.fill(true);
    });
    to_vhs(&mut game);
    let before = game.profile().points;
    game.replay(Cutscene::ClassicOutro).unwrap();
    assert_eq!(game.save_file().profile.points, before);
}

#[test]
fn points_earned_or_spent_ask_for_a_save() {
    let mut game = shop(GameMode::Story, 0, |save| {
        save.profile.medals.fill(true);
        save.profile.medals[event::ACHIEVEMENT] = false;
        save.profile.points = 1000;
    });
    game.open_medals().unwrap();
    game.take_save_request();
    for _ in 0..2 {
        game.click_medal(event::ACHIEVEMENT).unwrap();
    }
    assert!(game.take_save_request());
    game.back().unwrap();
    game.open_bonus_shop().unwrap();
    game.take_save_request();
    game.choose_bonus(BonusItem::RampAngle).unwrap();
    assert!(game.take_save_request());
    game.set_ramp_slider(0.0).unwrap();
    assert!(game.take_save_request());
    game.choose_music(MusicPack::Old).unwrap();
    assert!(game.take_save_request());
    game.choose_music(MusicPack::Old).unwrap();
    game.take_save_request();
    assert_eq!(
        game.choose_bonus(BonusItem::HudInfo),
        Ok(BonusAction::Bought)
    );
    assert!(game.take_save_request());
}

#[test]
fn a_manual_classic_save_can_be_won_again() {
    let mut game = shop(GameMode::Classic, 0, |save| {
        let run = &mut save.games[0].as_mut().unwrap().run;
        // 18 challenges: 0.073 x 324 = 23.65
        run.challenges[..18].fill(true);
        save.profile.medals.fill(true);
    });
    game.save_game(1, false).unwrap();
    for win in 1..=2 {
        next_flight(&mut game);
        assert!(!game.flight_config().mode_goal_reached);
        let mut end = result(Ending::Cutscene(FlightCutscene::ClassicOutro), figures());
        end.mode_goal_reached = true;
        game.finish_flight(&end).unwrap();
        game.end_cutscene().unwrap();
        game.finish_ending().unwrap();
        assert_eq!(game.profile().points, win * 524);
        // The auto-save knows, the other file doesn't, though both say "completed".
        assert!(game.save_slots(SlotList::Load)[1].completed);
        game.load_game(0).unwrap();
        assert!(game.flight_config().mode_goal_reached);
        game.quit_to_menu().unwrap();
        game.load_game(1).unwrap();
    }
}

#[test]
fn saving_and_loading() {
    let mut game = shop(GameMode::Story, 77, |_| {});
    assert_eq!(game.save_game(0, true), Err(Refusal::ReservedSlot));
    game.save_game(1, false).unwrap();
    game.save_game(1, false).unwrap();
    assert!(game.take_save_request());
    assert!(!game.take_save_request());
    let [auto, first, second, _] = game.save_slots(SlotList::Save);
    assert_eq!(
        (first.mode, first.day.as_str(), first.cash.as_str()),
        ("story", "Day 2", "77 $")
    );
    assert!(!auto.empty);
    assert_eq!(
        (second.mode, second.date.as_str()),
        (" Empty", "Click to save on this file")
    );
    game.quit_to_menu().unwrap();
    assert_eq!(game.load_game(3), Err(Refusal::EmptySlot));
    assert_eq!(game.save_slots(SlotList::Load)[3].date, "File is empty");

    // Another game must ask before it replaces this one.
    game.new_game(GameMode::Classic).unwrap();
    let RunId::Active(id) = game.run().id else {
        panic!("a new game is not completed")
    };
    assert!((1..=100).contains(&id));
    end_day(&mut game, FlightStats::default());
    assert_eq!(game.save_game(1, false), Err(Refusal::NeedsConfirmation));
    game.save_game(1, true).unwrap();
    assert_eq!(game.save_slots(SlotList::Load)[1].mode, "classic");

    let json = serde_json::to_string(&game.save_file()).unwrap();
    let back: SaveFile = serde_json::from_str(&json).unwrap();
    assert_eq!(back, game.save_file());
    assert_eq!(back.clone().validated(), back);
}

#[test]
fn obstacles_keep_their_damage_but_loading_rounds_it() {
    let mut game = first_flight(GameMode::Story);
    let mut end = result(Ending::Results, FlightStats::default());
    end.obstacle_health = [0.9, 100.7, -3.0, 2000.0, 7000.0];
    game.finish_flight(&end).unwrap();
    game.next_results_page().unwrap();
    let health = |game: &Game| {
        game.flight_config()
            .obstacles
            .map(|obstacle| obstacle.health_left)
    };
    assert_eq!(health(&game), [0.9, 100.7, -3.0, 2000.0, 7000.0]);
    game.quit_to_menu().unwrap();
    game.load_game(0).unwrap();
    // An obstacle at 0 is built anew: the snowman recovers.
    assert_eq!(health(&game), [0.0, 100.0, -3.0, 2000.0, 7000.0]);
}

#[test]
fn a_broken_save_is_repaired() {
    let game = shop(GameMode::Story, 0, |_| {});
    let mut json = serde_json::to_value(game.save_file()).unwrap();
    json["profile"]["medals"] = serde_json::json!([true]);
    json["profile"]["bonus"][8] = 9.into();
    json["profile"]["music"] = "Rock".into();
    json["profile"]["ramp_angle"]["degrees"] = (-90).into();
    json["profile"]["options"]["sfx_volume"] = 255.into();
    let run = &mut json["games"][0]["run"];
    run["ramp_length"] = 200.into();
    run["glider"] = serde_json::json!({ "owned": [], "equipped": 99 });
    run["challenges"] = serde_json::json!([]);
    run["day"] = i32::MAX.into();
    json["games"][1] = json["games"][0].clone();
    json["games"][1]["run"]["mode"] = "Arcade".into();

    let mut game = menu(serde_json::from_value(json).unwrap());
    assert_eq!(game.load_game(1), Err(Refusal::EmptySlot));
    game.load_game(0).unwrap();
    assert_eq!(game.medal_box().len(), 48);
    assert_eq!(game.profile().music, MusicPack::Basic);
    assert_eq!(game.profile().bonus_level(BonusItem::RampAngle), 1);
    assert_eq!(game.options().sfx_volume, 100);
    let config = game.flight_config();
    assert_eq!((config.ramp.length_level, config.glider.index), (10, 0));
    assert_eq!(config.ramp.jump_angle, -40.0);
    next_flight(&mut game);
    end_day(&mut game, figures());
}

#[test]
fn loaded_numbers_are_bounded() {
    let game = shop(GameMode::Story, 0, |_| {});
    let mut save = game.save_file();
    let stats = &mut save.profile.stats;
    stats.days = u32::MAX;
    stats.sea_bounces = u32::MAX;
    stats.obstacles_destroyed = u32::MAX;
    stats.best_story_challenges = u32::MAX;
    stats.best_classic_challenges = u32::MAX;
    stats.best_pacifist_days = i32::MAX;
    stats.best_story_days = Some(i32::MIN);
    stats.best_cash = i64::MAX;
    stats.bonus_points = i64::MAX;
    stats.arcade_scores = [i64::MAX; 3];
    stats.distance = f64::MAX;
    save.profile.points = i64::MAX;
    let run = &mut save.games[0].as_mut().unwrap().run;
    run.day = i32::MAX;
    run.pacifist_days = i32::MAX;
    run.cash = i64::MAX;
    run.obstacles_destroyed = [u32::MAX; 5];
    // More than a new obstacle has, exactly that, and less.
    run.obstacle_health = [1e30, 250.0, 749.5, f64::INFINITY, 1e30];

    let mut game = menu(save.clone());
    game.load_game(0).unwrap();
    let health = game.flight_config().obstacles.map(|o| o.health_left);
    assert_eq!(health, [60.0, 250.0, 749.0, 0.0, 7000.0]);
    let before = game.save_file().profile.stats;
    next_flight(&mut game);
    let mut now = figures();
    now.sea_bounces = 3;
    now.destroyed = [true; 5];
    now.destroyed_count = 5;
    game.observe_flight(&now, &[TAKEOFF]);
    end_day(&mut game, now);
    let stats = &game.profile().stats;
    // Not stuck at a maximum: everything goes on counting.
    assert_eq!(stats.days, before.days + 1);
    assert_eq!(stats.sea_bounces, before.sea_bounces + 3);
    assert_eq!(stats.obstacles_destroyed, before.obstacles_destroyed + 5);
    assert_eq!(stats.best_story_challenges, 35);
    assert!(stats.arcade_total() > 0);
    assert_eq!(game.medal_box().len(), 48);
    assert_eq!(reloaded(&game), game.save_file());
}

#[test]
fn a_newer_save_is_refused() {
    let save = shop(GameMode::Story, 5, |_| {}).save_file();
    let json = serde_json::to_string(&save).unwrap();
    let old = format!("\"version\":{SAVE_VERSION}");
    let new = format!("\"version\":{}", SAVE_VERSION + 1);
    assert!(json.starts_with(&format!("{{{old}")));
    let newer = json.replacen(&old, &new, 1);
    let message = serde_json::from_str::<SaveFile>(&newer)
        .unwrap_err()
        .to_string();
    assert!(message.contains("newer version"), "{message}");
    // Even when the rest can't be understood any more.
    let foreign = format!("{{{new},\"profile\":\"moved\",\"extra\":[1]}}");
    let message = serde_json::from_str::<SaveFile>(&foreign)
        .unwrap_err()
        .to_string();
    assert!(message.contains("newer version"), "{message}");
    // In any other order it is refused as well.
    let value: serde_json::Value = serde_json::from_str(&newer).unwrap();
    assert!(serde_json::from_value::<SaveFile>(value).is_err());
    assert_eq!(serde_json::from_str::<SaveFile>(&json).unwrap(), save);
}

#[test]
fn a_medal_box_without_a_list_is_empty() {
    let profile = Profile {
        medals: Vec::new(),
        ..Profile::default()
    };
    let medals = medal_box(&profile);
    assert_eq!(medals.len(), 48);
    assert!(medals.iter().all(|medal| !medal.earned));
}

#[test]
fn every_music_pack_costs_150_once() {
    let mut game = shop(GameMode::Story, 0, |save| {
        save.profile.medals.fill(true);
        save.profile.points = 7 * 150;
        save.profile.stats.bonus_points = 7 * 150;
    });
    game.open_bonus_shop().unwrap();
    for (bought, pack) in (0..).zip(MusicPack::ALL) {
        // The first one, Basic, comes with the game.
        game.choose_music(pack).unwrap();
        assert_eq!(game.profile().points, (7 - bought) * MUSIC_COST);
        assert_eq!(game.profile().music, pack);
    }
    game.choose_music(MusicPack::Rock).unwrap();
    assert_eq!((MUSIC_COST, game.profile().points), (150, 0));
}

#[test]
fn bonus_shop() {
    let mut game = shop(GameMode::Story, 0, |save| {
        save.profile.points = 1000;
        save.profile.stats.bonus_points = 1000;
    });
    game.open_bonus_shop().unwrap();
    assert_eq!(game.tutorial(), Some(Tutorial::BonusShop));
    assert_eq!(game.set_ramp_slider(2.0), Err(Refusal::Locked));
    let cards = game.bonus_cards();
    assert_eq!((cards[0].cost, cards[0].max_level), (Some(100), 3));
    // The medal of 1000 points paid 100 on the way in.
    assert_eq!(game.profile().points, 1100);
    game.choose_bonus(BonusItem::Calendar).unwrap();
    game.choose_bonus(BonusItem::MoneyGuide).unwrap();
    assert_eq!(
        game.choose_bonus(BonusItem::RampAngle),
        Ok(BonusAction::OpenRampTool)
    );
    assert_eq!(
        game.choose_bonus(BonusItem::RampAngle),
        Ok(BonusAction::OpenRampTool)
    );
    game.set_ramp_slider(2.0).unwrap();
    game.choose_music(MusicPack::Surf).unwrap();
    game.choose_music(MusicPack::Basic).unwrap();
    game.choose_music(MusicPack::Surf).unwrap();
    // 1100 - 100 - 100 - 250 - 150
    assert_eq!(game.profile().points, 500);
    assert_eq!(
        game.choose_bonus(BonusItem::Vhs),
        Ok(BonusAction::OpenedVhs)
    );
    game.replay(Cutscene::Intro).unwrap();
    game.end_cutscene().unwrap();
    assert_eq!(game.screen(), Screen::Vhs);
    assert_eq!(game.replay(Cutscene::StoryOutro), Err(Refusal::Locked));
    game.back().unwrap();
    assert_eq!(
        game.choose_bonus(BonusItem::OmegaCatalog),
        Err(Refusal::NotEnoughPoints)
    );
    game.back().unwrap();
    assert_eq!(game.screen(), Screen::Shop);
    let config = game.flight_config();
    assert_eq!((config.ramp.jump_angle, config.ramp.lip_frame), (-58.0, 2));

    // One calendar: the next game starts on day 0.
    game.quit_to_menu().unwrap();
    game.new_game(GameMode::Story).unwrap();
    assert_eq!(game.run().day, 0);
    game.end_cutscene().unwrap();
    assert_eq!(game.music(), Music::Flight(["surf1", "surf2", "surf3"]));
    // 5% more: 234.5 + 82.005 + 13.3 + (63.5 - 21 = 42.5) + 52.5, each rounded up
    game.finish_flight(&result(Ending::Results, figures()))
        .unwrap();
    assert_eq!(game.results().unwrap().total, 235 + 83 + 14 + 43 + 53);
}

#[test]
fn bonus_shop_spending_cap() {
    let spent = |amount: i64| {
        let mut game = shop(GameMode::Story, 0, |save| {
            save.profile.medals.fill(true);
            save.profile.points = 1000;
            save.profile.stats.bonus_points = 1000 + amount;
        });
        game.open_bonus_shop().unwrap();
        game
    };
    let mut game = spent(SPENDING_CAP - 1);
    // One point below the cap, even the most expensive item is fine.
    game.choose_bonus(BonusItem::OmegaCatalog).unwrap();
    let mut game = spent(SPENDING_CAP);
    assert_eq!(
        game.choose_bonus(BonusItem::HudInfo),
        Err(Refusal::SpendingCap)
    );
    game.choose_music(MusicPack::Old).unwrap();
    game.choose_bonus(BonusItem::RampAngle).unwrap();
    game.choose_bonus(BonusItem::Vhs).unwrap();
}

#[test]
fn hidden_medals_in_menus() {
    let mut game = menu(SaveFile::default());
    game.click_beak().unwrap();
    assert_eq!(earned(&mut game), ["The easy way"]);
    assert!(game.is_mode_unlocked(GameMode::Classic));

    let mut game = shop(GameMode::Story, 0, |_| {});
    game.open_medals().unwrap();
    game.click_medal(0).unwrap();
    game.click_medal(event::ACHIEVEMENT).unwrap();
    game.click_medal(event::ACHIEVEMENT).unwrap();
    assert_eq!(earned(&mut game), ["Achievement!"]);
    game.back().unwrap();
    assert_eq!(game.screen(), Screen::Shop);
}

#[test]
fn secrets_become_likelier_until_seen() {
    let mut game = shop(GameMode::Story, 0, |save| save.profile.stats.days = 10);
    let odds = |game: &Game| {
        let config = game.flight_config();
        (config.secret_rise_odds, config.secret_rob_odds)
    };
    // 0.005 x 10 x 0.5 and 0.005 x 10 x 0.7
    assert_eq!(odds(&game), (0.025, 0.035));
    next_flight(&mut game);
    game.observe_flight(&figures(), &[Event::SecretRob]);
    assert_eq!(earned(&mut game), ["It's ROB!"]);
    assert_eq!(odds(&game), (0.025, 0.005));
    // At most 50 times.
    let game = shop(GameMode::Story, 0, |save| save.profile.stats.days = 1000);
    assert_eq!(odds(&game), (0.25, 0.25));
}

#[test]
fn planet_crusher_medal_follows_its_cutscene() {
    let mut game = first_flight(GameMode::Story);
    let mut now = FlightStats {
        best_crash: 3000.0,
        ..FlightStats::default()
    };
    game.observe_flight(&now, &[TAKEOFF, Event::PlanetCrusher]);
    assert_eq!(earned(&mut game), ["Skull Crusher"]);
    now.duration = 60.0;
    game.observe_flight(&now, &[Event::PlanetCrusherMedal]);
    assert_eq!(earned(&mut game), ["Planet Crusher"]);
    assert!(game.flight_config().planet_crusher_medal);
}

#[test]
fn a_planet_broken_by_a_collision_only_counts_the_figures_before_it() {
    let hit = Event::ObstacleHit {
        obstacle: 0,
        damage: 3000.0,
    };
    let kill = Event::ObstacleDestroyed {
        obstacle: 0,
        overkill: true,
        by_explosion: false,
    };
    let before = FlightStats {
        distance: 99.0,
        ..FlightStats::default()
    };
    let mut now = before;
    now.distance = 101.0;
    now.destroyed[0] = true;
    now.destroyed_count = 1;
    for (events, distance) in [
        (vec![hit, kill], true),
        (vec![hit, kill, Event::PlanetCrusher], false),
    ] {
        let mut game = first_flight(GameMode::Story);
        game.observe_flight(&before, &[TAKEOFF]);
        game.observe_flight(&now, &events);
        game.observe_flight(&now, &[]);
        // Distance 1 and Destruction 1
        assert!(game.run().challenges[20]);
        assert_eq!(game.run().challenges[0], distance);
    }
}

#[test]
fn the_day_note_varies_after_day_three() {
    let mut kinds = [0; 3];
    for seed in 0..300 {
        let mut save = SaveFile::default();
        let game = shop(GameMode::Story, 0, |_| {});
        save.games = game.save_file().games;
        save.games[0].as_mut().unwrap().run.day = 12;
        let mut game = Game::new(save, seed);
        game.start(false).unwrap();
        game.end_cutscene().unwrap();
        game.load_game(0).unwrap();
        game.ready().unwrap();
        let map = game.map().unwrap();
        assert!((-10.0..10.0).contains(&map.hint_rotation));
        match &map.day {
            DayNote::Plain(12) => kinds[0] += 1,
            DayNote::Crossed([12, 11, 10, 9]) => kinds[1] += 1,
            DayNote::Quote(text) if text.contains("12") => kinds[2] += 1,
            other => panic!("{other:?}"),
        }
    }
    // 60%, 20% and 20%
    assert!((140..220).contains(&kinds[0]), "{kinds:?}");
    assert!(kinds[1] > 30 && kinds[2] > 30, "{kinds:?}");
}

#[test]
fn options_survive_and_can_be_cleared() {
    let mut game = menu(SaveFile::default());
    game.options_mut().control = ControlMode::Mouse;
    assert!(game.take_save_request());
    let mut game = menu(game.save_file());
    assert_eq!(game.options().control, ControlMode::Mouse);
    game.options_mut().auto_update = false;
    game.clear_data();
    assert_eq!(game.screen(), Screen::Loading);
    // Nobody who updates by hand wants that undone along with the medals.
    let mut expected = SaveFile::default();
    expected.profile.options.auto_update = false;
    assert_eq!(game.save_file(), expected);
    assert_eq!(game.profile().ramp_angle, RampAngle::default());
}
