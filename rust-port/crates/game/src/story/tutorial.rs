//! The tutorials (`!System/!Tutorials/tut.as`): a penguin with a pointer explains the screen below,
//! page by page, while everything else stands still.

use game_core::meta::{options::KeyCode as FlashKey, text::Tutorial};

use super::{overshoot, progress};
use crate::kit::prelude::*;

/// Letters per tick.
const PACE: f32 = 2.5;
const IN: f32 = 12.0;
/// How far the window moves up in the flight, off the ramp.
const RAISED: f32 = -294.0;

#[derive(Resource)]
struct Lesson {
    tutorial: Tutorial,
    page: usize,
    /// Ticks since the window came up, and since the page was turned.
    age: f32,
    page_age: f32,
    root: Entity,
}

#[derive(Component)]
struct Shade;

/// The window with its place on the stage.
#[derive(Component)]
struct Window(Vec2);

#[derive(Component)]
struct Words;

#[derive(Component)]
struct Teacher;

#[derive(Component)]
struct Arrow;

#[derive(Component)]
struct Surface;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (open, turn_page.run_if(in_class), show).chain());
}

/// Nothing keeps the player from a tutorial. The options can lie on top of one, a catalog below.
fn in_class(attention: Attention) -> bool {
    attention.is_on(layer::TUTORIAL)
}

/// Where the arrow points: the tip and its direction in degrees, 0 is to the right.
fn target(tutorial: Tutorial, page: usize) -> Option<(Vec2, f32)> {
    Some(match (tutorial, page) {
        (Tutorial::Shop, 1) => (vec2(356.0, 152.0), 180.0),
        (Tutorial::Shop, 2) => (vec2(248.0, 236.0), 90.0),
        (Tutorial::Shop, 3) => (vec2(492.0, 190.0), 0.0),
        (Tutorial::Catalog, 1) => (vec2(304.0, 146.0), 180.0),
        (Tutorial::Catalog, 2) => (vec2(96.0, 100.0), 90.0),
        (Tutorial::Catalog, 4) => (vec2(596.0, 54.0), -45.0),
        (Tutorial::BonusShop, 1) => (vec2(534.0, 320.0), 90.0),
        (Tutorial::BonusShop, 2) => (vec2(430.0, 180.0), 180.0),
        _ => return None,
    })
}

fn is_in_flight(tutorial: Tutorial) -> bool {
    !matches!(
        tutorial,
        Tutorial::Shop | Tutorial::Catalog | Tutorial::BonusShop
    )
}

fn open(
    mut commands: Commands,
    session: Res<Session>,
    attention: Attention,
    lesson: Option<Res<Lesson>>,
) {
    let wanted = session.tutorial();
    if let Some(lesson) = &lesson {
        if wanted == Some(lesson.tutorial) {
            return;
        }
        // Closed, or the screen is gone.
        commands.entity(lesson.root).despawn();
        commands.remove_resource::<Lesson>();
    }
    let Some(tutorial) = wanted.filter(|_| attention.is_on(layer::TUTORIAL)) else {
        return;
    };
    let root = commands
        .spawn((Modal, at(0.0, 0.0, layer::TUTORIAL)))
        .with_children(|root| {
            root.spawn((
                Shade,
                Picture::new("ui/dim.png").size(STAGE).alpha(0.0),
                Transform::default(),
            ));
            root.spawn((
                Surface,
                Hotspot::new(0.0, 0.0, STAGE.x, STAGE.y),
                rel(0.0, 0.0, 1.0),
            ));
            root.spawn((
                Arrow,
                Picture::new("ui/tutorial-arrow.png"),
                Visibility::Hidden,
                rel(0.0, 0.0, 2.0),
            ));
        })
        .id();
    let bubble = art::info("ui/tutorial.png");
    let rise = if is_in_flight(tutorial) { RAISED } else { 0.0 };
    let place = bubble.point("/stage").unwrap_or(vec2(150.0, 360.0)) + Vec2::Y * rise;
    let window = commands
        .spawn((
            Window(place),
            Picture::new("ui/tutorial.png"),
            rel(place.x, place.y, 4.0),
            ChildOf(root),
        ))
        .id();
    if let Some(field) = bubble.text_box("/text") {
        // Lines must not move while they are being written, so the text hangs from the top.
        let (label, transform) = Label::in_box(&field, "");
        let top = field.rect[1] + 8.0;
        commands.spawn((
            Words,
            label.valign(Valign::Top),
            rel(transform.translation.x, top, 1.0),
            ChildOf(window),
        ));
    }
    let feet = bubble.point("/teacher").unwrap_or(vec2(70.0, 470.0)) + Vec2::Y * rise;
    if rise != 0.0 {
        // Up there he needs something to stand on.
        commands.spawn((
            Picture::new("clouds/cloud-1.png"),
            rel(feet.x, feet.y + 10.0, 2.5),
            ChildOf(root),
        ));
    }
    commands.spawn((
        Teacher,
        Picture::new("ui/tutorial-penguin.png"),
        rel(feet.x, feet.y, 3.0),
        ChildOf(root),
    ));
    commands.insert_resource(Lesson {
        tutorial,
        page: 0,
        age: 0.0,
        page_age: 0.0,
        root,
    });
}

impl Lesson {
    fn text(&self) -> &'static str {
        self.tutorial.pages().get(self.page).copied().unwrap_or("")
    }

    /// `tutorialIsReady`
    fn is_written(&self) -> bool {
        self.page_age * PACE >= self.text().chars().count() as f32
    }
}

/// A click writes out the page or turns it; a key only turns it.
fn turn_page(
    mut commands: Commands,
    time: Res<Time<Real>>,
    pointer: Res<Pointer>,
    keys: Res<Keys>,
    mut session: ResMut<Session>,
    lesson: Option<ResMut<Lesson>>,
    surfaces: Query<&Hotspot, With<Surface>>,
) {
    const ESCAPE: FlashKey = FlashKey(27);
    let Some(mut lesson) = lesson else {
        return;
    };
    let ticks = (time.delta_secs() * TICKS_PER_SECOND as f32).min(3.0);
    lesson.age += ticks;
    if lesson.age > IN {
        lesson.page_age += ticks;
    }
    let clicked = pointer.pressed && surfaces.iter().any(|surface| surface.over);
    let typed = keys.just_pressed().any(|key| key != ESCAPE);
    if !lesson.is_written() {
        if clicked {
            lesson.age = lesson.age.max(IN);
            lesson.page_age = 1e6;
        }
        return;
    }
    if !clicked && !typed {
        return;
    }
    commands.play_sfx_with("Click", 0.8);
    lesson.page += 1;
    lesson.page_age = 0.0;
    if lesson.page >= lesson.tutorial.pages().len() {
        session.close_tutorial();
        commands.entity(lesson.root).despawn();
        commands.remove_resource::<Lesson>();
    }
}

fn show(
    lesson: Option<Res<Lesson>>,
    mut words: Query<&mut Label, With<Words>>,
    mut parts: ParamSet<(
        Query<(&Window, &mut Transform)>,
        Query<(&mut Transform, &mut Visibility), With<Arrow>>,
        Query<&mut Picture, With<Shade>>,
        Query<&mut Picture, With<Teacher>>,
    )>,
) {
    let Some(lesson) = lesson else {
        return;
    };
    let letters = (lesson.page_age * PACE).min(1e4) as usize;
    for mut label in &mut words {
        let text: String = lesson.text().chars().take(letters).collect();
        Label::set(&mut label, text);
    }
    let there = overshoot(progress(lesson.age, 0.0, IN));
    for (window, mut transform) in &mut parts.p0() {
        *transform = rel(window.0.x, window.0.y, 4.0).with_scale(Vec3::new(
            0.2 + 0.8 * there,
            there.max(0.01),
            1.0,
        ));
    }
    for (mut transform, mut visibility) in &mut parts.p1() {
        let Some((tip, turn)) = target(lesson.tutorial, lesson.page).filter(|_| lesson.age > IN)
        else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let back = 8.0 + 7.0 * (lesson.page_age.min(1e5) * 0.35).sin();
        let place = tip - Vec2::from_angle(turn.to_radians()) * back;
        *transform = rel(place.x, place.y, 2.0).with_rotation(turned(turn));
    }
    for mut shade in &mut parts.p2() {
        let alpha = 0.6 * progress(lesson.age, 0.0, IN);
        if shade.tint.alpha() != alpha {
            shade.set_alpha(alpha);
        }
    }
    for mut teacher in &mut parts.p3() {
        let talks = !lesson.is_written() && lesson.page_age > 0.0;
        let frame = usize::from(talks && (lesson.page_age as u32 / 4).is_multiple_of(2));
        if teacher.frame != frame {
            teacher.frame = frame;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::tests::app, *};
    use crate::dev::{SceneArgs, demo_save};
    use game_core::meta::Game;

    /// The rules know the new screen a frame before the transition starts to close.
    #[test]
    fn a_tutorial_waits_for_its_screen() {
        let mut save = demo_save(&SceneArgs::default());
        save.profile.tutorials_done = Default::default();
        let mut game = Game::new(save, 7);
        game.start(false).unwrap();
        game.end_cutscene().unwrap();
        game.load_game(1).unwrap();
        game.close_tutorial();
        game.ready().unwrap();
        let mut app = app(game);
        app.add_systems(Update, open);
        app.update();
        app.world_mut().resource_mut::<Session>().launch().unwrap();
        assert!(app.world().resource::<Session>().tutorial().is_some());
        app.update();
        assert!(!app.world().contains_resource::<Lesson>());

        app.world_mut()
            .resource_mut::<NextState<Route>>()
            .set(Route::Flight);
        app.update();
        assert!(app.world().contains_resource::<Lesson>());
    }
}
