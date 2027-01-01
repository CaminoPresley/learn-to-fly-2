//! Title, "new game" and "load game" (`scripts/Library/!MainMenu/mainmenu.as`).
use game_core::{flight::config::GameMode, meta::save::SlotList};

use super::{Slide, labelled, slots};
use crate::kit::prelude::*;

/// Tick at which the title hits the ground and the music starts (frame 79).
const SLAM: f32 = 79.0;
/// The feet of the character behind the drift: out of sight, and all the way up.
const HIDDEN: f32 = 700.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Panel {
    Main,
    NewGame,
    LoadGame,
}

#[derive(Component)]
struct Menu {
    age: f32,
    landed: bool,
    panel: Panel,
}

/// Belongs to the open panel.
#[derive(Component)]
struct Content;

#[derive(Component)]
struct Title;

/// Rises behind the snow while the mouse is on a button.
#[derive(Component)]
struct Lookout {
    /// 0 is resting, 1 is highest.
    height: f32,
}

/// How far the mouse makes the lookout rise, from the `high` of each button (1 to 400).
#[derive(Component, Clone, Copy)]
struct Raises(f32);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Route::MainMenu), spawn)
        .add_systems(
            Update,
            (
                (skip_intro, land_title).chain().run_if(free_to_play),
                build,
                look_out.run_if(free_to_play),
            )
                .chain()
                .run_if(in_state(Route::MainMenu)),
        );
}

fn spawn(mut commands: Commands, session: Res<Session>) {
    let scene = || DespawnOnExit(Route::MainMenu);
    let age = if session.options().animations {
        0.0
    } else {
        SLAM
    };
    commands.spawn((
        scene(),
        Menu {
            age,
            landed: false,
            panel: Panel::Main,
        },
        at(0.0, 0.0, 10.0),
        Visibility::default(),
    ));
    commands.spawn((
        scene(),
        Picture::new("menu/background.png"),
        at(0.0, 0.0, 0.0),
    ));
    commands.spawn((
        scene(),
        Title,
        Picture::new("ui/title.png"),
        at(94.0, -320.0, 1.0),
    ));

    let info = art::info("menu/penguin.png");
    let feet = info.point("/stage").unwrap_or(Vec2::new(150.0, 470.0));
    let lookout = commands
        .spawn((
            scene(),
            Lookout { height: 0.0 },
            Picture::new("menu/penguin.png"),
            at(feet.x, HIDDEN, 2.0),
        ))
        .id();
    if let Some([x, y, width, height]) = info
        .value("/beak")
        .and_then(|beak| serde_json::from_value::<[f32; 4]>(beak.clone()).ok())
    {
        commands
            .spawn((
                Hotspot::new(x, y, width, height),
                rel(0.0, 0.0, 0.1),
                ChildOf(lookout),
            ))
            .observe(
                |_: On<Clicked>, mut session: ResMut<Session>, mut menus: Query<&mut Menu>| {
                    if session.click_beak().is_ok() {
                        // Redraws the mode buttons, which may just have been unlocked.
                        for mut menu in &mut menus {
                            menu.set_changed();
                        }
                    }
                },
            );
    }
    let drift = art::info("menu/snow-front.png")
        .point("/stage")
        .unwrap_or_default();
    commands.spawn((
        scene(),
        Picture::new("menu/snow-front.png"),
        at(drift.x, drift.y, 3.0),
    ));
}

/// Any click finishes the title's entrance.
fn skip_intro(pointer: Res<Pointer>, mut menus: Query<&mut Menu>) {
    if pointer.pressed {
        for mut menu in &mut menus {
            if !menu.landed {
                menu.age = SLAM;
            }
        }
    }
}

fn land_title(
    mut commands: Commands,
    time: Res<Time>,
    mut menus: Query<&mut Menu>,
    mut titles: Query<&mut Transform, With<Title>>,
) {
    for mut menu in &mut menus {
        // Changing the menu rebuilds its panel, so count quietly.
        let menu = menu.bypass_change_detection();
        menu.age += time.delta_secs() * TICKS_PER_SECOND as f32;
        for mut title in &mut titles {
            let fall = ((menu.age - (SLAM - 10.0)) / 10.0).clamp(0.0, 1.0);
            // A short rattle after the impact.
            let after = (menu.age - SLAM).max(0.0);
            let shake = if menu.landed && after < 10.0 {
                (after * 2.4).sin() * (10.0 - after) * 0.5
            } else {
                0.0
            };
            *title = at(94.0, -320.0 + 326.0 * fall * fall + shake, 1.0);
        }
        if !menu.landed && menu.age >= SLAM {
            menu.landed = true;
            commands.play_sfx("title_crash");
            commands.play_screen_music();
        }
    }
}

fn build(
    mut commands: Commands,
    session: Res<Session>,
    menus: Query<(Entity, Ref<Menu>)>,
    content: Query<Entity, With<Content>>,
    mut built: Local<Option<Entity>>,
) {
    for (root, menu) in &menus {
        let first = *built != Some(root);
        if !menu.landed || !(first || menu.is_changed()) {
            continue;
        }
        *built = Some(root);
        for old in &content {
            commands.entity(old).despawn();
        }
        match menu.panel {
            Panel::Main => {
                let new = menu_button(&mut commands, root, "menu/new-game.png", 0, 400.0);
                go_to(&mut commands, new, Panel::NewGame);
                let load = menu_button(&mut commands, root, "menu/load-game.png", 1, 300.0);
                go_to(&mut commands, load, Panel::LoadGame);
                exit_button(&mut commands, root);
            }
            Panel::NewGame => {
                for (order, mode, name, locked, high) in [
                    (0, GameMode::Story, "menu/story.png", "", 400.0),
                    (
                        1,
                        GameMode::Classic,
                        "menu/classic.png",
                        "menu/classic-locked.png",
                        300.0,
                    ),
                    (
                        2,
                        GameMode::Arcade,
                        "menu/arcade.png",
                        "menu/arcade-locked.png",
                        200.0,
                    ),
                ] {
                    if !session.is_mode_unlocked(mode) {
                        let place = art::info(locked).point("/stage").unwrap_or_default();
                        commands.spawn((
                            Content,
                            Picture::new(locked),
                            rel(place.x, place.y, 1.0),
                            ChildOf(root),
                        ));
                        continue;
                    }
                    let entity = menu_button(&mut commands, root, name, order, high);
                    commands
                        .entity(entity)
                        .observe(|_: On<Entered>, mut commands: Commands| {
                            commands.play_sfx("beep1");
                        })
                        .observe(
                            move |_: On<Clicked>,
                                  mut commands: Commands,
                                  mut session: ResMut<Session>| {
                                if session.new_game(mode).is_ok() {
                                    commands.fade_music(0, 0.0, 18.0);
                                }
                            },
                        );
                }
                let back = commands
                    .spawn((
                        Content,
                        button("ui/button-back.png"),
                        rel(286.0, 402.0, 1.0),
                        ChildOf(root),
                    ))
                    .id();
                go_to(&mut commands, back, Panel::Main);
            }
            Panel::LoadGame => load_panel(&mut commands, root, &session),
        }
    }
}

fn menu_button(commands: &mut Commands, root: Entity, name: &str, order: u8, high: f32) -> Entity {
    let place = art::info(name).point("/stage").unwrap_or_default();
    let (picture, hotspot, frames) = button(name);
    let start = rel(660.0 + 60.0 * f32::from(order), place.y, 1.0);
    commands
        .spawn((
            Content,
            Raises(high / 400.0),
            (picture, hotspot.sound("beep2"), frames),
            start,
            Slide::new(
                start,
                rel(place.x, place.y, 1.0),
                12.0 + 3.0 * f32::from(order),
            ),
            ChildOf(root),
        ))
        .id()
}

/// The original ran in a web page and needed no way out.
fn exit_button(commands: &mut Commands, root: Entity) {
    const Y: f32 = 438.0;
    let start = rel(660.0 + 60.0 * 2.0, Y, 1.0);
    commands
        .spawn((
            Content,
            Raises(0.25),
            labelled("ui/blank-medium-grey.png", "EXIT GAME"),
            start,
            Slide::new(start, rel(438.0, Y, 1.0), 18.0),
            ChildOf(root),
        ))
        .observe(|_: On<Clicked>, mut exit: MessageWriter<AppExit>| {
            exit.write(AppExit::Success);
        });
}

fn go_to(commands: &mut Commands, entity: Entity, panel: Panel) {
    commands
        .entity(entity)
        .observe(move |_: On<Clicked>, mut menus: Query<&mut Menu>| {
            for mut menu in &mut menus {
                menu.panel = panel;
            }
        });
}

fn load_panel(commands: &mut Commands, root: Entity, session: &Session) {
    const NAME: &str = "menu/load-panel.png";
    let info = art::info(NAME);
    let place = info.point("/stage").unwrap_or_default();
    let start = rel(660.0, place.y, 1.0);
    let panel = commands
        .spawn((
            Content,
            Picture::new(NAME),
            start,
            Slide::new(start, rel(place.x, place.y, 1.0), 12.0),
            ChildOf(root),
        ))
        .id();
    for view in session.save_slots(SlotList::Load) {
        let slot = view.slot;
        let Some(entity) = slots::spawn(commands, panel, NAME, &view, !view.empty) else {
            continue;
        };
        commands.entity(entity).observe(
            move |_: On<Clicked>, mut commands: Commands, mut session: ResMut<Session>| {
                match session.load_game(slot) {
                    Ok(()) => commands.fade_music(0, 0.0, 18.0),
                    Err(refusal) => warn!("can't load file {slot}: {refusal}"),
                }
            },
        );
    }
    let back = info.point("/back").unwrap_or_default();
    let back = commands
        .spawn((
            button("ui/button-back.png"),
            rel(back.x, back.y, 1.0),
            ChildOf(panel),
        ))
        .id();
    go_to(commands, back, Panel::Main);
}

/// Goes 20 % of the way up per tick, and 15 % down, as `player.onEnterFrame` does.
fn look_out(
    time: Res<Time>,
    buttons: Query<(&Hotspot, &Raises)>,
    mut lookouts: Query<(&mut Lookout, &mut Transform, &mut Picture)>,
) {
    let target = buttons
        .iter()
        .filter(|(hotspot, _)| hotspot.over)
        .map(|(_, raises)| raises.0)
        .fold(0.0, f32::max);
    let ticks = time.delta_secs() * TICKS_PER_SECOND as f32;
    for (mut lookout, mut transform, mut picture) in &mut lookouts {
        let rate: f32 = if target > lookout.height { 0.8 } else { 0.85 };
        let height = target + (lookout.height - target) * rate.powf(ticks);
        lookout.height = height;
        // At rest only the top of the head shows; the feet are at y 470 when it is all the way up.
        let place = art::info("menu/penguin.png")
            .point("/stage")
            .unwrap_or_default();
        let y = place.y + 60.0 * (1.0 - height);
        transform.translation.y = STAGE.y / 2.0 - y;
        // Frames: 0 stares, 1 looks up, 2 to the side, 3 down, 6 blinks.
        let frame = if target >= 0.9 {
            1
        } else if target >= 0.6 {
            2
        } else if target > 0.0 {
            3
        } else if time.elapsed_secs() % 4.0 < 0.13 {
            6
        } else {
            0
        };
        if picture.frame != frame {
            picture.frame = frame;
        }
    }
}
