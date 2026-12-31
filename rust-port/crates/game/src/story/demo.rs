//! Developer scenes, see `crate::dev`: every cutscene, secret, result, ending and tutorial.
//!
//! The results take the flight's `distance`, `altitude`, `duration`, `speed` and `destruction`,
//! `records=on` for a game with older records and `popups=on`; the endings `unlocked=0` for a player
//! who wins for the first time. Everything else is as in `dev::demo`.

use game_core::{
    flight::{Cutscene as FlightCutscene, Ending, Event, FlightResult, FlightStats},
    meta::{
        Game, Popup, Refusal, SaveFile, Screen, save::Records, story::Cutscene, text::Tutorial,
    },
};

use super::{Overlay, popups::Waiting};
use crate::{
    dev::{DevScenes, SceneArgs, SceneStart, demo},
    kit::prelude::*,
};

/// Triggers an overlay once the flight is on screen.
#[derive(Resource)]
struct Upcoming(Overlay);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (|mut commands: Commands, upcoming: Res<Upcoming>| {
            commands.trigger(upcoming.0);
            commands.remove_resource::<Upcoming>();
        })
        .run_if(in_state(Route::Flight))
        .run_if(resource_exists::<Upcoming>),
    );
    let scenes: [(&str, SceneStart); 20] = [
        ("cutscene-intro", |world, args| {
            replay(world, args, Cutscene::Intro);
        }),
        ("cutscene-story-intro", |world, args| {
            replay(world, args, Cutscene::StoryIntro);
        }),
        ("cutscene-story-outro", |world, args| {
            replay(world, args, Cutscene::StoryOutro);
        }),
        ("cutscene-classic-outro", |world, args| {
            replay(world, args, Cutscene::ClassicOutro);
        }),
        // After a flight: with `payload=7`, the Nuclear Warhead, it takes the other branch.
        ("cutscene-pacifist", |world, args| {
            let ending = Ending::Cutscene(FlightCutscene::Pacifist);
            land(world, args, ending, FlightStats::default(), |_| Ok(()));
        }),
        ("planet-crusher", |world, args| {
            interrupt(world, args, Overlay::PlanetCrusher);
        }),
        ("rise", |world, args| interrupt(world, args, Overlay::Rise)),
        ("rob", |world, args| interrupt(world, args, Overlay::Rob)),
        ("results-flown", |world, args| {
            let stats = stats(args, [1240.0, 310.0, 24.0, 187.0, 0.0]);
            land(world, args, Ending::Results, stats, |_| Ok(()));
        }),
        ("results-challenges", |world, args| {
            // Classic has no obstacles.
            let hit = args.get("mode") != Some("classic");
            let stats = FlightStats {
                destroyed: [hit, hit, hit, false, false],
                destroyed_count: if hit { 3 } else { 0 },
                ..stats(args, [4300.0, 1650.0, 88.0, 410.0, 320.0])
            };
            land(world, args, Ending::Results, stats, |_| Ok(()));
        }),
        ("ending-story", |world, args| {
            let ending = Ending::Cutscene(FlightCutscene::StoryOutro);
            land(
                world,
                args,
                ending,
                FlightStats::default(),
                Game::end_cutscene,
            );
        }),
        ("ending-classic", |world, args| {
            let ending = Ending::Cutscene(FlightCutscene::ClassicOutro);
            land(
                world,
                args,
                ending,
                FlightStats::default(),
                Game::end_cutscene,
            );
        }),
        ("tutorial-shop", |world, args| {
            teach(world, args, Tutorial::Shop)
        }),
        ("tutorial-catalog", |world, args| {
            teach(world, args, Tutorial::Catalog);
        }),
        ("tutorial-bonus-shop", |world, args| {
            teach(world, args, Tutorial::BonusShop);
        }),
        // With `mode=classic` the one for Classic.
        ("tutorial-mode", |world, args| {
            let classic = args.get("mode") == Some("classic");
            teach(
                world,
                args,
                if classic {
                    Tutorial::Classic
                } else {
                    Tutorial::Story
                },
            );
        }),
        // Needs an active sleigh, such as `sleigh=6`.
        ("tutorial-sleigh", |world, args| {
            teach(world, args, Tutorial::Sleigh);
        }),
        ("tutorial-boost", |world, args| {
            teach(world, args, Tutorial::Boost);
        }),
        ("tutorial-reminder", |world, args| {
            teach(world, args, Tutorial::StoryReminder);
        }),
        ("popups", announce),
    ];
    for (name, start) in scenes {
        app.add_dev_scene(name, start);
    }
}

/// Puts a game on screen after some steps in core.
fn play(world: &mut World, mut game: Game, steps: impl FnOnce(&mut Game) -> Result<(), Refusal>) {
    if let Err(why) = steps(&mut game) {
        warn!("the scene stops at {:?}: {why}", game.screen());
    }
    world.insert_resource(Session(game));
}

/// From the shop into the air.
fn take_off(game: &mut Game) -> Result<(), Refusal> {
    game.ready()?;
    if game.screen() == Screen::Map {
        game.launch()?;
    }
    Ok(())
}

fn replay(world: &mut World, args: &SceneArgs, scene: Cutscene) {
    play(world, demo(args), |game| {
        game.open_bonus_shop()?;
        game.choose_bonus(game_core::meta::bonus::BonusItem::Vhs)?;
        game.replay(scene)
    });
}

fn stats(args: &SceneArgs, usual: [f64; 5]) -> FlightStats {
    let names = ["distance", "altitude", "duration", "speed", "destruction"];
    let mut values = usual;
    for (value, name) in values.iter_mut().zip(names) {
        *value = args.number(name).unwrap_or(*value);
    }
    let [distance, altitude, duration, speed, destruction] = values;
    FlightStats {
        altitude,
        speed,
        distance,
        duration,
        destruction,
        max_distance: distance,
        max_altitude: altitude,
        max_speed: speed,
        ..default()
    }
}

/// Flies, ends the flight with these figures and goes on from there.
fn land(
    world: &mut World,
    args: &SceneArgs,
    ending: Ending,
    stats: FlightStats,
    then: impl FnOnce(&mut Game) -> Result<(), Refusal>,
) {
    let mut game = demo(args);
    if args.get("records") == Some("on") {
        game = change(&mut game, args, |save| {
            for game in save.games.iter_mut().flatten() {
                game.run.records = Records {
                    distance: stats.max_distance * 1.6,
                    altitude: stats.max_altitude * 0.5,
                    duration: stats.duration * 1.1,
                    speed: stats.max_speed * 3.0,
                    destruction: 100.0,
                };
            }
        });
    }
    // The end of some flight behind the paper.
    if ending == Ending::Results {
        crate::flight::fly_day(world, &mut demo(args));
    }
    if args.get("unlocked") == Some("0") {
        game = change(&mut game, args, |save| {
            save.profile.modes_unlocked = false;
            // The one for finishing the story would unlock them again.
            save.profile.medals = Default::default();
        });
    }
    play(world, game, |game| {
        take_off(game)?;
        game.observe_flight(
            &stats,
            &[Event::Takeoff {
                speed: stats.max_speed,
            }],
        );
        game.finish_flight(&FlightResult {
            ending,
            stats,
            obstacle_health: [60.0, 250.0, 750.0, 2000.0, 7000.0],
            obstacle_ever_destroyed: [false; 5],
            touched_obstacle: false,
            mode_goal_reached: ending != Ending::Results,
        })?;
        if args.get("popups") != Some("on") {
            game.take_popups();
        }
        then(game)
    });
}

fn interrupt(world: &mut World, args: &SceneArgs, overlay: Overlay) {
    play(world, demo(args), take_off);
    world.insert_resource(Upcoming(overlay));
}

/// The same game after a change to its save.
fn change(game: &mut Game, args: &SceneArgs, edit: impl FnOnce(&mut SaveFile)) -> Game {
    let slot = if args.get("mode") == Some("classic") {
        2
    } else {
        1
    };
    if let Err(why) = game.save_game(slot, true) {
        warn!("the demo game can't be changed: {why}");
    }
    let mut save = game.save_file();
    edit(&mut save);
    let mut game = Game::new(save, 7);
    let loaded = game
        .start(false)
        .and_then(|()| game.end_cutscene())
        .and_then(|()| game.load_game(slot));
    if let Err(why) = loaded {
        warn!("the demo game doesn't load: {why}");
    }
    game
}

fn teach(world: &mut World, args: &SceneArgs, tutorial: Tutorial) {
    let game = change(&mut demo(args), args, |save| {
        save.profile.tutorials_done[tutorial.index()] = false;
        if tutorial == Tutorial::StoryReminder {
            // What it asks for: only peaceful days so far.
            for game in save.games.iter_mut().flatten() {
                game.run.pacifist_days = game.run.day - 1;
            }
        }
    });
    play(world, game, |game| match tutorial {
        // The second one comes up with a click on an item.
        Tutorial::Shop | Tutorial::Catalog => Ok(()),
        Tutorial::BonusShop => game.open_bonus_shop(),
        _ => take_off(game),
    });
}

fn announce(world: &mut World, args: &SceneArgs) {
    use game_core::meta::{challenges::CHALLENGES, medals::MEDALS};
    let game = demo(args);
    let (mut before, mode) = (game.profile().points, game.run().mode);
    let mut popups = Vec::new();
    for index in [args.number("medal").unwrap_or(13), 40] {
        let medal = &MEDALS[index];
        popups.push(Popup::Medal {
            index,
            name: medal.name,
            description: medal.description,
            reward: medal.reward,
        });
        popups.push(Popup::BonusPoints {
            before,
            gained: medal.reward,
        });
        before += medal.reward;
    }
    let challenge = &CHALLENGES[args.number("challenge").unwrap_or(5)];
    popups.push(Popup::Challenge {
        index: challenge.index,
        name: challenge.name,
        description: challenge.description,
        reward: challenge.reward(mode),
    });
    world.insert_resource(Session(game));
    world.resource_mut::<Waiting>().queue.extend(popups);
}
