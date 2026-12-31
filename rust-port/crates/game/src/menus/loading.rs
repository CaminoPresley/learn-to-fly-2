//! The first screen: a progress bar, a comment, and two start buttons
//! (`scripts/Library/!System/!Preloader/preloader.as`).
//!
//! Everything is inside the binary, so the bar shows the menu's pictures being decoded. It takes a
//! moment at least, or the comment could not be read.
use game_core::{
    flight::rng::Rng,
    meta::text::{LOADING_COMMENTS, LOADING_DONE, next_loading_comment},
};

use crate::kit::prelude::*;

const PICTURE: &str = "menu/loading.png";
/// Corner of the bar, `layout.bar` in the art index.
const BAR: Vec2 = Vec2::new(170.0, 428.0);
/// The bar and the comment are this much higher than drawn: some comments have three lines.
const RAISED: f32 = 16.0;
/// Shortest time for the bar, in seconds.
const AT_LEAST: f32 = 2.5;

#[derive(Component)]
struct Bar {
    age: f32,
    /// The bar never moves back, even when more pictures are requested.
    shown: f32,
}

#[derive(Component)]
struct Comment;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Route::Loading), spawn)
        .add_systems(Update, fill.run_if(in_state(Route::Loading)));
}

fn spawn(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
) {
    store.prefetch(&["menu/", "ui/"], &mut images);
    let info = art::info(PICTURE);
    let root = commands
        .spawn((
            DespawnOnExit(Route::Loading),
            Picture::new(PICTURE),
            at(0.0, 0.0, 0.0),
        ))
        .id();
    spawn_bar(&mut commands, root, BAR - Vec2::Y * RAISED);
    if let Some(field) = info.text_box("/comment") {
        let seed = time.startup().elapsed().as_nanos() as u64;
        let first = next_loading_comment(None, &mut Rng::new(seed));
        let (label, mut place) = Label::in_box(&field, LOADING_COMMENTS[first]);
        place.translation.y += RAISED;
        commands.spawn((Comment, label.outline(Color::BLACK), place, ChildOf(root)));
    }
}

fn spawn_bar(commands: &mut Commands, root: Entity, Vec2 { x, y }: Vec2) {
    commands.spawn((
        Bar {
            age: 0.0,
            shown: 0.0,
        },
        Transform::default(),
        Visibility::default(),
        ChildOf(root),
        children![
            (Picture::new("menu/loading-bar.png"), rel(x, y, 1.0)),
            (
                Fill,
                Picture::new("menu/loading-fill.png").crop(Rect::new(0.0, 0.0, 0.01, 10.0)),
                rel(x + 2.0, y + 2.0, 2.0),
            ),
        ],
    ));
}

#[derive(Component)]
struct Fill;

fn fill(
    mut commands: Commands,
    time: Res<Time<Real>>,
    store: Res<ArtStore>,
    mut bars: Query<(Entity, &mut Bar, &ChildOf)>,
    mut fills: Query<&mut Picture, With<Fill>>,
    mut comments: Query<(&mut Label, &mut Transform), With<Comment>>,
    mut total: Local<usize>,
) {
    for (entity, mut bar, parent) in &mut bars {
        *total = (*total).max(store.pending());
        bar.age += time.delta_secs().min(0.1);
        let decoded = 1.0 - store.pending() as f32 / (*total).max(1) as f32;
        bar.shown = bar.shown.max(decoded.min(bar.age / AT_LEAST)).min(1.0);
        for mut picture in &mut fills {
            let size = picture.info.size;
            picture.crop = Some(Rect::new(0.0, 0.0, (size.x * bar.shown).max(0.01), size.y));
        }
        if bar.shown < 1.0 {
            continue;
        }
        commands.entity(entity).despawn();
        for (mut comment, mut place) in &mut comments {
            Label::set(&mut comment, LOADING_DONE);
            // The buttons take the place of the bar and the comment.
            comment.valign = Valign::Bottom;
            place.translation.y = -424.0;
        }
        start_button(
            &mut commands,
            parent.parent(),
            "/start",
            "ui/button-start.png",
            false,
        );
        start_button(
            &mut commands,
            parent.parent(),
            "/start_muted",
            "ui/button-start-muted.png",
            true,
        );
    }
}

fn start_button(commands: &mut Commands, root: Entity, path: &str, name: &str, muted: bool) {
    let place = art::info(PICTURE).point(path).unwrap_or_default();
    commands
        .spawn((button(name), rel(place.x, place.y, 3.0), ChildOf(root)))
        .observe(
            move |_: On<Clicked>, mut commands: Commands, mut session: ResMut<Session>| {
                if session.start(muted).is_ok() {
                    commands.play_sfx("beep2");
                }
            },
        );
}
