//! Which screen is shown, and the transition between them.
use bevy::prelude::*;
use game_core::meta::Screen;

use super::{
    Session,
    art::{ArtStore, Picture},
    sound::{SfxBoost, SoundCommands},
    stage::{STAGE, TICKS_PER_SECOND, at, layer},
};

/// The screen in front of the player. Follows [`Game::screen`](game_core::meta::Game::screen).
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Route {
    /// Before the first frame.
    #[default]
    Boot,
    Loading,
    MainMenu,
    ArcadeBudget,
    Shop,
    ArcadeShop,
    Map,
    Flight,
    /// The last frame of the flight stays visible below [`layer::RESULTS`].
    Results,
    Ending,
    BonusShop,
    Vhs,
    Medals,
    /// Which one is in `session.screen()`.
    Cutscene,
}

impl From<Screen> for Route {
    fn from(screen: Screen) -> Self {
        match screen {
            Screen::Loading => Self::Loading,
            Screen::MainMenu => Self::MainMenu,
            Screen::ArcadeBudget => Self::ArcadeBudget,
            Screen::Shop => Self::Shop,
            Screen::ArcadeShop => Self::ArcadeShop,
            Screen::Map => Self::Map,
            Screen::Flight => Self::Flight,
            Screen::Results => Self::Results,
            Screen::Ending => Self::Ending,
            Screen::BonusShop => Self::BonusShop,
            Screen::Vhs => Self::Vhs,
            Screen::Medals => Self::Medals,
            Screen::Cutscene { .. } => Self::Cutscene,
        }
    }
}

/// `trans.as` covers the stage on frame 18 of 36.
const COVERED: f32 = 18.0;
const LENGTH: f32 = 36.0;
/// Of its picture, in stage pixels.
const WIDTH: f32 = 960.0;

/// The transition: a wipe that crosses the stage from right to left.
///
/// It closes by itself when the session goes to another screen. While it covers the stage it waits
/// for the new screen's pictures.
#[derive(Resource, Debug, Default)]
pub struct Curtain {
    /// Ticks since it appeared.
    age: Option<f32>,
    /// It closed ahead of the session and must not open on the old screen again.
    early: bool,
    /// The new screen is chosen but only replaces the old one after the next `PreUpdate`.
    changing: bool,
}

impl Curtain {
    /// Starts closing before the session changes its screen, and stays closed until it does. The
    /// flight needs this for cutscenes: the core announces them 17 ticks before the flight ends.
    pub fn close_early(&mut self) {
        self.close();
        self.early = true;
    }

    fn close(&mut self) {
        if self.is_past_the_middle() {
            self.age = Some(0.0);
        }
    }

    fn is_past_the_middle(&self) -> bool {
        self.age.is_none_or(|age| age > COVERED)
    }

    /// The player can use the screen: nothing is about to replace it. Part of it may still be
    /// covered.
    pub fn is_open(&self) -> bool {
        !self.changing && self.is_past_the_middle()
    }

    /// Is the stage hidden at this x?
    pub(super) fn covers(&self, x: f32) -> bool {
        self.age.is_some_and(|age| {
            let left = left_edge(age);
            (left..left + WIDTH).contains(&x)
        })
    }

    fn covers_all(&self) -> bool {
        self.age == Some(COVERED)
    }

    #[cfg(test)]
    pub(super) fn at(age: f32) -> Self {
        Self {
            age: Some(age),
            ..default()
        }
    }
}

fn left_edge(age: f32) -> f32 {
    STAGE.x - (STAGE.x + WIDTH) * age / LENGTH
}

#[derive(Component)]
struct CurtainPicture;

pub(super) fn plugin(app: &mut App) {
    app.init_state::<Route>()
        .init_resource::<Curtain>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((
                CurtainPicture,
                Picture::new("ui/transition.png"),
                at(STAGE.x, 0.0, layer::CURTAIN),
                Visibility::Hidden,
            ));
        })
        .add_systems(Last, (follow, move_curtain).chain());
}

/// Screens the original enters with a plain `gotoAndStop`.
fn is_cut(from: Route, to: Route) -> bool {
    from == Route::Boot || (from == Route::Loading && to == Route::Cutscene) || to == Route::Results
}

fn follow(
    mut commands: Commands,
    session: Res<Session>,
    route: Res<State<Route>>,
    mut next: ResMut<NextState<Route>>,
    mut curtain: ResMut<Curtain>,
    mut store: ResMut<ArtStore>,
    mut boost: ResMut<SfxBoost>,
    mut shown: Local<Option<Screen>>,
) {
    curtain.changing = false;
    let screen = session.screen();
    if *shown == Some(screen) {
        return;
    }
    let from = *route.get();
    let to = Route::from(screen);
    if session.options().transitions && !is_cut(from, to) {
        if !curtain.covers_all() {
            if curtain.is_past_the_middle() {
                // `fadeTo`
                commands.stop_sfx();
                curtain.close();
            }
            return;
        }
    } else {
        curtain.age = None;
    }
    curtain.early = false;
    curtain.changing = true;
    *shown = Some(screen);
    store.next_visit();
    commands.stop_sfx();
    boost.0 = match screen {
        Screen::Cutscene { scene, .. } => scene.sfx_boost() as f32,
        _ => 1.0,
    };
    commands.stop_music();
    if to != Route::MainMenu {
        commands.play_screen_music();
    }
    next.set(to);
}

fn move_curtain(
    time: Res<Time<Real>>,
    session: Res<Session>,
    route: Res<State<Route>>,
    next: Res<NextState<Route>>,
    store: Res<ArtStore>,
    mut curtain: ResMut<Curtain>,
    mut pictures: Query<(&mut Transform, &mut Visibility), With<CurtainPicture>>,
) {
    let Some(age) = curtain.age else {
        for (_, mut visibility) in &mut pictures {
            visibility.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let arrived = !curtain.early
        && *route.get() == Route::from(session.screen())
        && matches!(*next, NextState::Unchanged)
        && store.is_ready();
    let step = (time.delta_secs() * TICKS_PER_SECOND as f32).min(2.0);
    let moved = if age < COVERED {
        (age + step).min(COVERED)
    } else if age > COVERED || arrived {
        age + step
    } else {
        age
    };
    curtain.age = (moved < LENGTH).then_some(moved);
    for (mut transform, mut visibility) in &mut pictures {
        *transform = at(left_edge(moved), 0.0, layer::CURTAIN);
        visibility.set_if_neq(Visibility::Inherited);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use game_core::meta::{Game, SaveFile};
    use std::time::Duration;

    /// Shows the intro, at 60 frames per second.
    fn intro() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_secs_f64(1.0 / 60.0),
            ))
            .insert_resource(Session(Game::new(SaveFile::default(), 1)))
            .insert_resource(SfxBoost(1.0))
            .init_resource::<ArtStore>()
            .init_state::<Route>()
            .init_resource::<Curtain>()
            .add_systems(Last, (follow, move_curtain).chain());
        app.world_mut()
            .resource_mut::<Session>()
            .start(false)
            .unwrap();
        app.update();
        app.update();
        app
    }

    /// The ages the curtain goes through when the intro ends after `ticks` ticks.
    fn ages(ticks: u32, early: bool) -> Vec<f32> {
        let mut app = intro();
        if early {
            app.world_mut().resource_mut::<Curtain>().close_early();
        }
        (0..120)
            .map(|frame| {
                if frame == ticks * 2 {
                    let mut session = app.world_mut().resource_mut::<Session>();
                    session.end_cutscene().unwrap();
                }
                app.update();
                app.world().resource::<Curtain>().age.unwrap_or(-1.0)
            })
            .collect()
    }

    fn closings(ages: &[f32]) -> usize {
        let starts = ages
            .windows(2)
            .filter(|pair| pair[1] < pair[0] && pair[1] >= 0.0);
        starts.count() + usize::from(ages[0] >= 0.0)
    }

    #[test]
    fn a_curtain_that_closed_early_closes_once() {
        // Sooner, exactly on time and later than the curtain needs.
        for ticks in [10, 17, 18, 19, 30] {
            let ages = ages(ticks, true);
            assert_eq!(closings(&ages), 1, "{ticks}: {ages:?}");
            assert_eq!(ages.last(), Some(&-1.0));
        }
    }

    #[test]
    fn a_change_of_screen_closes_the_curtain() {
        let ages = ages(5, false);
        assert!(ages[..9].iter().all(|&age| age < 0.0));
        assert!(ages.contains(&COVERED));
        assert_eq!(ages.last(), Some(&-1.0));
    }

    /// Nothing may react between the choice of a screen and the frame that shows it: a click there
    /// would act on the old screen or fade a second time.
    #[test]
    fn the_old_screen_is_out_of_reach_until_it_is_gone() {
        #[derive(Resource, Default)]
        struct Seen {
            ended: bool,
            frames: usize,
            reachable: usize,
        }

        fn look(
            curtain: Res<Curtain>,
            route: Res<State<Route>>,
            session: Res<Session>,
            mut seen: ResMut<Seen>,
        ) {
            if seen.ended && *route.get() != Route::from(session.screen()) {
                seen.frames += 1;
                seen.reachable += usize::from(curtain.is_open());
            }
        }

        for transitions in [true, false] {
            let mut app = intro();
            app.init_resource::<Seen>()
                .add_systems(PreUpdate, look)
                .add_systems(
                    Update,
                    (
                        look,
                        |mut session: ResMut<Session>, mut seen: ResMut<Seen>| {
                            if !seen.ended {
                                session.end_cutscene().unwrap();
                                seen.ended = true;
                            }
                        },
                    )
                        .chain(),
                );
            let mut session = app.world_mut().resource_mut::<Session>();
            session.options_mut().transitions = transitions;
            for _ in 0..120 {
                app.update();
            }
            let seen = app.world().resource::<Seen>();
            assert!(seen.frames > 0);
            assert_eq!(seen.reachable, 0, "transitions: {transitions}");
            assert_eq!(
                *app.world().resource::<State<Route>>().get(),
                Route::MainMenu
            );
            assert!(app.world().resource::<Curtain>().is_open());
        }
    }
}
