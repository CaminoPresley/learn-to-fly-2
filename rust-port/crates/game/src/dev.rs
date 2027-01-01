//! Developer switches, read from the environment. With any of them but the last the game plays a demo
//! save, and the player's own is neither read nor written.
//!
//! - `LTF_SCENE=name` or `LTF_SCENE=name:key=value,...` starts at a screen with a demo game. An
//!   unknown name lists the known ones. The keys that every scene of a [`demo`] game understands are
//!   listed there. Modules add their scenes with [`DevScenes::add_dev_scene`].
//! - `LTF_KEYS="30 down Right; 90 up Right"` feeds input, see `kit::input::Script::parse`.
//! - `LTF_SHOT=out.png` renders without window, focus or sound, saves a picture after
//!   `LTF_SHOT_FRAMES` frames of 1/60 s (default 60) and quits. Several numbers, `60,120,300`, give
//!   several pictures: `out-60.png` and so on.
//! - `LTF_SHOT_WINDOW=1` with `LTF_SHOT` takes the picture from the ordinary window instead, in real
//!   time and with sound. The install tests use it to see that the game opens on each system.
//! - `LTF_DATA=folder` keeps the save there, also in a run with the other switches.
//!
//! What can't be understood ends the game with a message.
use bevy::{
    app::ScheduleRunnerPlugin,
    camera::{ImageRenderTarget, RenderTarget},
    platform::collections::HashMap,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    time::TimeUpdateStrategy,
};
use game_core::{
    flight::GameMode,
    meta::{
        Game, SaveFile, Screen,
        cash::Budget,
        equipment::{Slot, Upgrade},
        story::Cutscene,
    },
};
use std::{path::PathBuf, time::Duration};

use crate::kit::{
    Session,
    art::ArtStore,
    input::Script,
    save::Storage,
    sound::Silent,
    stage::{Offscreen, StageCamera},
};

const SHOT_SIZE: UVec2 = UVec2::new(1280, 960);

/// What the environment asks for.
#[derive(Debug, Default)]
pub struct Switches {
    pub shot: Option<Shot>,
    scene: Option<(String, SceneArgs)>,
    script: Option<Script>,
    folder: Option<PathBuf>,
    demo: bool,
}

/// Any of these keeps the game away from the player's save.
const DEMO: [&str; 5] = [
    "LTF_SCENE",
    "LTF_KEYS",
    "LTF_SHOT",
    "LTF_SHOT_FRAMES",
    "LTF_SHOT_WINDOW",
];

impl Switches {
    pub fn from_env() -> Result<Self, String> {
        Self::read(|name| {
            let value = std::env::var_os(name).filter(|value| !value.is_empty())?;
            Some(value.to_string_lossy().into_owned())
        })
    }

    fn read(var: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let scene = match var("LTF_SCENE") {
            Some(scene) => {
                let (name, args) = scene.split_once(':').unwrap_or((&scene, ""));
                Some((name.to_owned(), SceneArgs::parse(args)?))
            }
            None => None,
        };
        let shot = match var("LTF_SHOT") {
            Some(path) => Some(Shot {
                path,
                frames: read_frames(&var("LTF_SHOT_FRAMES").unwrap_or("60".into()))?,
                frame: 0,
                saved: 0,
                in_window: var("LTF_SHOT_WINDOW").is_some(),
            }),
            None => None,
        };
        Ok(Self {
            shot,
            scene,
            script: var("LTF_KEYS")
                .map(|keys| Script::parse(&keys))
                .transpose()?,
            folder: var("LTF_DATA").map(PathBuf::from),
            demo: DEMO.iter().any(|name| var(name).is_some()),
        })
    }

    /// Where this run keeps its save.
    pub fn storage(&self) -> Storage {
        match &self.folder {
            Some(folder) => Storage(Some(folder.clone())),
            None if self.demo => Storage(None),
            None => Storage::for_player(),
        }
    }

    pub fn scene_name(&self) -> Option<String> {
        self.scene.as_ref().map(|(name, _)| name.clone())
    }

    /// Without window, sound and messages.
    pub fn is_headless(&self) -> bool {
        self.shot.as_ref().is_some_and(|shot| !shot.in_window)
    }
}

fn read_frames(list: &str) -> Result<Vec<u32>, String> {
    let mut frames = list
        .split(',')
        .map(|n| n.trim().parse())
        .collect::<Result<Vec<u32>, _>>()
        .map_err(|_| format!("LTF_SHOT_FRAMES: can't read {list:?}"))?;
    frames.sort_unstable();
    frames.dedup();
    if frames[0] == 0 {
        return Err("LTF_SHOT_FRAMES: the first frame is 1".into());
    }
    Ok(frames)
}

/// A screenshot run.
#[derive(Resource, Clone, Debug)]
pub struct Shot {
    path: String,
    frames: Vec<u32>,
    frame: u32,
    saved: usize,
    /// Taken from the player's window instead of a texture.
    in_window: bool,
}

impl Shot {
    fn file(&self, frame: u32) -> String {
        match self.path.rsplit_once('.') {
            Some((name, extension)) if self.frames.len() > 1 => {
                format!("{name}-{frame}.{extension}")
            }
            _ => self.path.clone(),
        }
    }
}

/// The part of `LTF_SCENE` after the colon.
#[derive(Clone, Debug, Default)]
pub struct SceneArgs(HashMap<String, String>);

impl SceneArgs {
    fn parse(source: &str) -> Result<Self, String> {
        let parts = source.split(',').filter(|part| !part.trim().is_empty());
        let pairs = parts.map(|part| {
            let (key, value) = part
                .split_once('=')
                .ok_or_else(|| format!("LTF_SCENE: no value in {part:?}"))?;
            Ok((key.trim().to_owned(), value.trim().to_owned()))
        });
        pairs.collect::<Result<_, _>>().map(Self)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    pub fn number<T: std::str::FromStr>(&self, key: &str) -> Option<T> {
        let text = self.get(key)?;
        let number = text.parse().ok();
        if number.is_none() {
            warn!("LTF_SCENE: {key} can't be {text:?}");
        }
        number
    }
}

/// Prepares a scene, usually by replacing the [`Session`]. Runs once before the first frame.
pub type SceneStart = fn(&mut World, &SceneArgs);

#[derive(Resource, Default)]
struct Scenes(Vec<(&'static str, SceneStart)>);

pub trait DevScenes {
    /// Makes `LTF_SCENE=name` call `start`. Call it from a plugin's `build`.
    fn add_dev_scene(&mut self, name: &'static str, start: SceneStart) -> &mut Self;
}

impl DevScenes for App {
    fn add_dev_scene(&mut self, name: &'static str, start: SceneStart) -> &mut Self {
        self.world_mut()
            .get_resource_or_init::<Scenes>()
            .0
            .push((name, start));
        self
    }
}

pub struct DevPlugin(pub Switches);

impl Plugin for DevPlugin {
    fn build(&self, app: &mut App) {
        let switches = &self.0;
        // A screenshot must not depend on where the real mouse is.
        let blank = switches.shot.is_some().then(Script::default);
        if let Some(script) = switches.script.clone().or(blank) {
            app.insert_resource(script);
        }
        if let Some(shot) = &switches.shot {
            app.insert_resource(shot.clone()).add_systems(Last, shoot);
        }
        if switches.is_headless() {
            let target =
                app.world_mut()
                    .resource_mut::<Assets<Image>>()
                    .add(Image::new_target_texture(
                        SHOT_SIZE.x,
                        SHOT_SIZE.y,
                        TextureFormat::Rgba8UnormSrgb,
                        None,
                    ));
            app.add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                    1.0 / 60.0,
                )))
                .insert_resource(Silent)
                .insert_resource(ArtStore::immediate())
                .insert_resource(Offscreen {
                    target: RenderTarget::Image(ImageRenderTarget {
                        handle: target,
                        scale_factor: 1.0,
                    }),
                    size: SHOT_SIZE,
                });
        }
        add_scenes(app);
        if let Some((name, args)) = switches.scene.clone() {
            app.add_systems(PreStartup, move |world: &mut World| {
                let scenes = &world.resource::<Scenes>().0;
                if let Some(&(_, start)) = scenes.iter().find(|(known, _)| *known == name) {
                    start(world, &args);
                }
            });
        }
    }
}

fn shoot(
    mut commands: Commands,
    mut shot: ResMut<Shot>,
    camera: Single<&RenderTarget, With<StageCamera>>,
) {
    shot.frame += 1;
    if !shot.frames.contains(&shot.frame) {
        return;
    }
    commands
        .spawn(Screenshot(camera.clone()))
        .observe(save_to_disk(shot.file(shot.frame)))
        .observe(
            |_: On<ScreenshotCaptured>,
             mut shot: ResMut<Shot>,
             mut exit: MessageWriter<AppExit>| {
                shot.saved += 1;
                if shot.saved == shot.frames.len() {
                    exit.write(AppExit::Success);
                }
            },
        );
}

/// Is there a scene of this name? The plugins bring them, so call it with all of those in place.
pub fn check_scene(app: &App, name: &str) -> Result<(), String> {
    let mut known: Vec<_> = (app.world().resource::<Scenes>().0.iter())
        .map(|&(name, _)| name)
        .collect();
    if known.contains(&name) {
        return Ok(());
    }
    known.sort_unstable();
    let known = known.join(", ");
    Err(format!("LTF_SCENE: no scene {name:?}; there are {known}"))
}

/// A game in the shop, some days in.
///
/// Understands `mode` (story, classic, arcade), `day`, `cash`, `points`, `sleigh`, `glider`, `boost`,
/// `payload` (index), `length`, `height`, `fuel` (0 to 10), `control` (mouse), `hud` (0 to 3),
/// `angle` (slider of the ramp angle, 2 to 114) and `tutorials` (on). Tutorials count as seen by default.
pub fn demo(args: &SceneArgs) -> Game {
    let mode = match args.get("mode") {
        Some("classic") => GameMode::Classic,
        Some("arcade") => GameMode::Arcade,
        _ => GameMode::Story,
    };
    let mut game = Game::new(demo_save(args), 7);
    let result = (|| {
        game.start(false)?;
        game.end_cutscene()?;
        if mode == GameMode::Arcade {
            game.new_game(mode)?;
            game.pick_budget(Budget::Large)?;
        } else {
            game.load_game(if mode == GameMode::Classic { 2 } else { 1 })?;
        }
        for (slot, key, usual) in [
            (Slot::Sleigh, "sleigh", 4),
            (Slot::Glider, "glider", 3),
            (Slot::Boost, "boost", 3),
            (Slot::Payload, "payload", 2),
        ] {
            let index = args.number(key).unwrap_or(usual).min(slot.len() - 1);
            game.choose_item(slot, index).map(|_| ()).or_else(|why| {
                // Index 0 is nothing to wear and may not be offered.
                if index == 0 { Ok(()) } else { Err(why) }
            })?;
        }
        for (upgrade, key, usual) in [
            (Upgrade::RampLength, "length", 4),
            (Upgrade::RampHeight, "height", 4),
            (Upgrade::Fuel, "fuel", 3),
        ] {
            for level in 1..=args.number(key).unwrap_or(usual) {
                game.buy_upgrade(upgrade, level)?;
            }
        }
        Ok::<_, game_core::meta::Refusal>(())
    })();
    if let Err(why) = result {
        warn!("the demo game is not as asked for: {why}");
    }
    game.take_popups();
    game
}

/// The save behind [`demo`]: a story in file 1, a classic game in file 2, a rich profile.
pub fn demo_save(args: &SceneArgs) -> SaveFile {
    let mut save = SaveFile::default();
    let profile = &mut save.profile;
    profile.modes_unlocked = true;
    profile.points = args.number("points").unwrap_or(1250);
    profile.stats.bonus_points = 4200;
    profile.stats.days = 37;
    profile.stats.distance = 21_450.0;
    profile.stats.arcade_scores = [820, 0, 0];
    profile.cutscenes_seen = [true; 5];
    if args.get("tutorials") != Some("on") {
        profile.tutorials_done = [true; game_core::meta::text::TUTORIAL_COUNT];
    }
    for medal in [0, 1, 4, 5, 8, 10, 16, 20, 21, 24, 27, 33] {
        profile.medals[medal] = true;
    }
    if let Some(slider) = args.number("angle") {
        profile.ramp_angle = game_core::meta::bonus::RampAngle::from_slider(slider);
    }
    if args.get("control") == Some("mouse") {
        profile.options.control = game_core::flight::ControlMode::Mouse;
    }
    for (item, key, usual) in [
        (game_core::meta::bonus::BonusItem::HudInfo, "hud", 0),
        (game_core::meta::bonus::BonusItem::OmegaCatalog, "omega", 1),
    ] {
        profile.bonus[item.index()] = args.number(key).unwrap_or(usual);
    }
    for (file, mode) in [(1, GameMode::Story), (2, GameMode::Classic)] {
        // A finished new game is the only way to get a `Run`; its file 0 is then moved.
        let mut game = Game::new(
            SaveFile {
                profile: profile.clone(),
                ..default()
            },
            u64::try_from(file).unwrap_or(1),
        );
        let started = game
            .start(false)
            .and_then(|()| game.end_cutscene())
            .and_then(|()| game.new_game(mode));
        if let Err(why) = started {
            warn!("no demo game: {why}");
            continue;
        }
        let mut run = game.run().clone();
        run.day = args.number("day").unwrap_or(12);
        run.cash = 10_000_000;
        run.challenges[0] = true;
        run.obstacles_destroyed = [3, 1, 0, 0, 0];
        save.games[file] = Some(game_core::meta::save::SavedGame {
            saved_at: game_core::meta::Timestamp {
                year: 2011,
                month: 4,
                day: 12,
                hour: 19,
                minute: 5,
            },
            run,
        });
    }
    save
}

fn add_scenes(app: &mut App) {
    fn set(world: &mut World, game: Game) {
        world.insert_resource(Session(game));
    }
    fn from_shop(world: &mut World, args: &SceneArgs, step: fn(&mut Game)) {
        let mut game = demo(args);
        step(&mut game);
        set(world, game);
    }
    app.add_dev_scene("loading", |world, args| {
        set(world, Game::new(demo_save(args), 7));
    })
    .add_dev_scene("main-menu", |world, args| {
        let mut game = Game::new(demo_save(args), 7);
        let _ = game.start(false).and_then(|()| game.end_cutscene());
        set(world, game);
    })
    .add_dev_scene("arcade-budget", |world, args| {
        let mut game = Game::new(demo_save(args), 7);
        let _ = game
            .start(false)
            .and_then(|()| game.end_cutscene())
            .and_then(|()| game.new_game(GameMode::Arcade));
        set(world, game);
    })
    .add_dev_scene("notice", |world, _| {
        let notice = "Your save could not be read. It was kept as save-damaged-1767200000.json, \
                      and you start afresh.";
        world.insert_resource(crate::kit::save::Notice(notice.to_owned()));
    })
    .add_dev_scene("shop", |world, args| from_shop(world, args, |_| {}))
    .add_dev_scene("map", |world, args| {
        from_shop(world, args, |game| {
            let _ = game.ready();
        });
    })
    .add_dev_scene("medals", |world, args| {
        from_shop(world, args, |game| {
            let _ = game.open_medals();
        });
    })
    .add_dev_scene("bonus-shop", |world, args| {
        from_shop(world, args, |game| {
            let _ = game.open_bonus_shop();
        });
    })
    .add_dev_scene("cutscene", |world, _| {
        let mut game = Game::new(SaveFile::default(), 7);
        let _ = game.start(false);
        debug_assert!(matches!(
            game.screen(),
            Screen::Cutscene {
                scene: Cutscene::Intro,
                ..
            }
        ));
        set(world, game);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(vars: &[(&str, &str)]) -> Result<Switches, String> {
        Switches::read(|name| {
            let found = vars.iter().find(|(known, _)| *known == name);
            found.map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn every_switch_keeps_away_from_the_players_save() {
        for (name, value) in DEMO.into_iter().zip(["shop", "5 key A", "x.png", "3", "1"]) {
            let switches = read(&[(name, value)]).unwrap();
            assert_eq!(switches.storage().0, None, "{name}");
        }
        assert_eq!(read(&[]).unwrap().storage().0, Storage::for_player().0);
        let own = read(&[("LTF_KEYS", "5 key A"), ("LTF_DATA", "here")]).unwrap();
        assert_eq!(own.storage().0, Some(PathBuf::from("here")));
    }

    #[test]
    fn nonsense_gives_a_message() {
        for (name, value) in [
            ("LTF_KEYS", "soon click"),
            ("LTF_KEYS", "5 key Nothing"),
            ("LTF_SCENE", "shop:day"),
            ("LTF_SHOT_FRAMES", "60,x"),
            ("LTF_SHOT_FRAMES", "0"),
        ] {
            let problem = read(&[("LTF_SHOT", "x.png"), (name, value)]).unwrap_err();
            assert!(problem.starts_with(name), "{problem}");
        }
    }
}
