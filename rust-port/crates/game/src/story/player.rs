//! Shows a [`Board`]: the cutscene screen, and the Planet Crusher over the flight.

use game_core::meta::{
    Screen,
    options::KeyCode as FlashKey,
    story::{Cutscene, pacifist_frame},
};

use super::{
    GoOn, Overlay,
    board::{Actor, Board, Caption, Enter, Look, Sound, Typed},
    scenes, stage_wide,
};
use crate::kit::prelude::*;

/// Ticks a shot takes to come out of black or white.
const FADE_IN: f32 = 12.0;
/// Ticks a shot fades out before one that starts in black.
const FADE_OUT: f32 = 9.0;
/// Seconds the "click to skip" sign stays after the mouse has moved.
const SKIP_SIGN: f32 = 2.0;

/// z within the movie. Actors take the space from 1 on.
const TEXT: f32 = 60.0;
const FADE: f32 = 70.0;
const CAPTION: f32 = 80.0;
const SIGN: f32 = 90.0;

#[derive(Component)]
pub(super) struct Movie {
    board: Board,
    steps: Vec<u32>,
    /// The playhead, counted from 1; 0 before the first tick.
    frame: u32,
    /// Ticks shown so far. The Pacifist movie leaves out frames, all others don't.
    elapsed: u32,
    /// How much of the next tick has passed. Stays as it is while the movie waits.
    part: f32,
    /// `None` for the Planet Crusher.
    scene: Option<Cutscene>,
    nuke: bool,
    /// Shot that is set up.
    shot: Option<usize>,
    camera: Entity,
    /// For everything that ignores the camera.
    front: Entity,
}

/// Actor of the current shot, by index.
#[derive(Component)]
struct Cast(usize);

/// Text of the current shot, by index.
#[derive(Component)]
struct Slot(usize);

/// Belongs to one shot and goes away with it.
#[derive(Component)]
struct Prop;

#[derive(Component)]
struct FadeCover;

#[derive(Component)]
struct CaptionBar;

/// One line of the caption, with the number of letters in the lines above.
#[derive(Component)]
struct CaptionLine {
    text: String,
    before: usize,
}

#[derive(Component)]
struct SkipSign(f32);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Route::Cutscene), start_cutscene)
        .add_observer(start_planet_crusher)
        .add_systems(
            FixedUpdate,
            advance
                .run_if(free_to_play)
                .run_if(any_with_component::<Movie>),
        )
        .add_systems(
            Update,
            (free_to_play.pipe(skip), show_skip_sign.run_if(free_to_play))
                .run_if(in_state(Route::Cutscene)),
        )
        .add_systems(
            Update,
            (
                set_up_shot,
                interpolate.run_if(free_to_play),
                show,
                show_text,
            )
                .chain(),
        );
}

fn start_cutscene(
    mut commands: Commands,
    session: Res<Session>,
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
) {
    let Screen::Cutscene { scene, .. } = session.screen() else {
        return;
    };
    let nuke = scene == Cutscene::Pacifist && session.pacifist_has_nuke();
    let mut movie = Movie::new(scenes::board(scene, nuke));
    movie.scene = Some(scene);
    movie.nuke = nuke;
    let movie = movie.spawn(&mut commands, 0.0, &mut store, &mut images);
    commands
        .entity(movie)
        .insert(DespawnOnExit(Route::Cutscene));
    commands.spawn((stage_wide(1.0), DespawnOnExit(Route::Cutscene)));
    let sign = art::info("scenes/skip.png");
    // The index puts it where the menu and mute buttons are; this is just left of them.
    let place = sign.point("/stage").unwrap_or(Vec2::new(528.0, 8.0)) - Vec2::X * 66.0;
    commands.spawn((
        SkipSign(0.0),
        Picture::new("scenes/skip.png").alpha(0.0),
        at(place.x, place.y, SIGN),
        DespawnOnExit(Route::Cutscene),
    ));
}

fn start_planet_crusher(
    overlay: On<Overlay>,
    mut commands: Commands,
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
) {
    if *overlay == Overlay::PlanetCrusher {
        let movie = Movie::new(scenes::planet_crusher()).spawn(
            &mut commands,
            layer::RESULTS,
            &mut store,
            &mut images,
        );
        commands.entity(movie).insert(DespawnOnExit(Route::Flight));
    }
}

impl Movie {
    fn new(board: Board) -> Self {
        Self {
            steps: board.steps(),
            board,
            frame: 0,
            elapsed: 0,
            part: 0.0,
            scene: None,
            nuke: false,
            shot: None,
            camera: Entity::PLACEHOLDER,
            front: Entity::PLACEHOLDER,
        }
    }

    fn spawn(
        mut self,
        commands: &mut Commands,
        z: f32,
        store: &mut ArtStore,
        images: &mut Assets<Image>,
    ) -> Entity {
        for name in self.board.pictures() {
            store.texture(art::info(name), images);
        }
        let middle = STAGE / 2.0;
        let root = commands
            .spawn((at(middle.x, middle.y, z), Visibility::Inherited))
            .id();
        self.camera = commands
            .spawn((Transform::default(), Visibility::Inherited, ChildOf(root)))
            .id();
        self.front = commands
            .spawn((
                rel(-middle.x, -middle.y, 0.0),
                Visibility::Inherited,
                ChildOf(root),
            ))
            .id();
        commands.spawn((
            FadeCover,
            Sprite::from_color(Color::BLACK, STAGE),
            rel(middle.x, middle.y, FADE),
            ChildOf(self.front),
        ));
        commands.entity(root).insert(self);
        root
    }

    fn is_over(&self) -> bool {
        self.elapsed
            >= self
                .scene
                .map_or(self.board.end, |scene| scene.ticks(self.nuke))
    }

    /// The time to draw, between two ticks.
    fn time(&self) -> f32 {
        if self.frame == 0 || self.is_over() {
            self.frame as f32
        } else {
            self.frame as f32 + self.part
        }
    }
}

fn advance(
    mut commands: Commands,
    mut session: ResMut<Session>,
    route: Res<State<Route>>,
    store: Res<ArtStore>,
    mut boost: ResMut<SfxBoost>,
    mut movies: Query<(Entity, &mut Movie)>,
) {
    for (entity, mut movie) in &mut movies {
        // A cutscene rather starts late than with holes. The Planet Crusher can't wait, as the
        // flight behind it counts on its own when to go on.
        let loading = movie.scene.is_some() && !store.is_ready();
        if loading || movie.is_over() {
            continue;
        }
        movie.elapsed += 1;
        movie.frame = match movie.scene {
            Some(Cutscene::Pacifist) => pacifist_frame(movie.elapsed, movie.nuke),
            _ => movie.elapsed,
        };
        for sound in movie.board.sounds_on(movie.frame) {
            match sound {
                Sound::Play(cue) => commands.play_sfx(cue),
                Sound::Music {
                    name,
                    looped,
                    volume,
                } => {
                    commands.play_music(name, looped);
                    commands.fade_music(0, volume, 1.0);
                }
                Sound::StopMusic => commands.stop_music(),
                Sound::Boost(factor) => boost.0 = factor,
            }
        }
        if !movie.is_over() {
            continue;
        }
        if *route.get() == Route::Cutscene {
            if let Err(why) = session.end_cutscene() {
                debug!("the cutscene was over already: {why}");
            }
        } else {
            commands.entity(entity).despawn();
        }
    }
}

/// A click or the space bar as in the original, and Escape, which has no other use here.
fn skip(
    In(free): In<bool>,
    go_on: GoOn,
    mut session: ResMut<Session>,
    movies: Query<&Movie>,
    mut was_free: Local<bool>,
) {
    const ESCAPE: FlashKey = FlashKey(27);
    // The Escape that closes the options is not meant for the movie.
    let escape = std::mem::replace(&mut *was_free, free)
        && go_on.keys.just_pressed().any(|key| key == ESCAPE);
    if free
        && (escape || go_on.asked())
        && let Some(movie) = movies.iter().next()
    {
        session.skip_cutscene(movie.elapsed);
    }
}

fn show_skip_sign(
    time: Res<Time<Real>>,
    pointer: Res<Pointer>,
    session: Res<Session>,
    movies: Query<&Movie>,
    mut signs: Query<(&mut SkipSign, &mut Picture)>,
) {
    let Screen::Cutscene { scene, .. } = session.screen() else {
        return;
    };
    let ready = movies
        .iter()
        .any(|movie| movie.elapsed > scene.skippable_after());
    for (mut sign, mut picture) in &mut signs {
        sign.0 = if pointer.moved && ready {
            SKIP_SIGN
        } else {
            (sign.0 - time.delta_secs()).max(0.0)
        };
        let alpha = (sign.0 * 3.0).min(1.0);
        if picture.tint.alpha() != alpha {
            picture.set_alpha(alpha);
        }
    }
}

/// Clears the stage and brings on the cast of the shot that has begun.
fn set_up_shot(
    mut commands: Commands,
    mut movies: Query<&mut Movie>,
    props: Query<Entity, With<Prop>>,
) {
    for mut movie in &mut movies {
        let (index, _) = movie.board.shot_at(movie.frame as f32);
        if movie.shot == Some(index) {
            continue;
        }
        movie.shot = Some(index);
        for prop in &props {
            commands.entity(prop).despawn();
        }
        let shot = &movie.board.shots[index];
        let background = commands
            .spawn((
                Prop,
                Picture::new(shot.background),
                on_stage(Vec2::ZERO, 0.0),
                ChildOf(movie.camera),
            ))
            .id();
        for (slot, typed) in shot.typed.iter().enumerate() {
            let field = art::info(shot.background).text_box(&format!("/{}", typed.slot));
            let Some(field) = field else {
                error!("{} has no text field {:?}", shot.background, typed.slot);
                continue;
            };
            let (label, mut place) = Label::in_box(&field, "");
            place.translation.z = TEXT;
            commands.spawn((Slot(slot), label, place, ChildOf(background)));
        }
        for (number, actor) in shot.actors.iter().enumerate() {
            let parent = if actor.on_screen {
                movie.front
            } else {
                movie.camera
            };
            let mut prop = commands.spawn((
                Prop,
                Cast(number),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(parent),
            ));
            match actor.look {
                Look::Art(name) => prop.insert(Picture::new(name)),
                Look::Block { size, color } => prop.insert((
                    Sprite::from_color(
                        Color::srgba_u8(color[0], color[1], color[2], color[3]),
                        size,
                    ),
                    bevy::sprite::Anchor::TOP_LEFT,
                )),
            };
            if let Some(drift) = actor.drift {
                tile(&mut prop, actor, drift);
            }
        }
        if let Some(caption) = shot.caption {
            write_caption(&mut commands, &caption, movie.front);
        }
    }
}

/// Copies around a picture that repeats, on the sides it comes from.
fn tile(prop: &mut EntityCommands, actor: &Actor, drift: Vec2) {
    let Look::Art(name) = actor.look else {
        return;
    };
    let side = -drift.signum() * STAGE;
    for offset in [vec2(side.x, 0.0), vec2(0.0, side.y), side] {
        prop.with_child((Picture::new(name), rel(offset.x, offset.y, 0.0)));
    }
}

/// A position in stage pixels for the children of the camera, whose origin is the middle.
fn on_stage(position: Vec2, z: f32) -> Transform {
    let place = position - STAGE / 2.0;
    rel(place.x, place.y, z)
}

fn write_caption(commands: &mut Commands, caption: &Caption, front: Entity) {
    let bar = art::info("scenes/caption.png");
    let place = bar.point("/stage").unwrap_or(vec2(0.0, 418.0));
    let bar_entity = commands
        .spawn((
            Prop,
            CaptionBar,
            Picture::new("scenes/caption.png").alpha(0.0),
            rel(place.x, place.y, CAPTION),
            ChildOf(front),
        ))
        .id();
    let Some(field) = bar.text_box("/text") else {
        return;
    };
    // Every letter of Courier Prime is this wide, so a line can be centred before it is typed.
    let advance = field.size * 0.6;
    let [x, y, width, height] = field.rect;
    let lines = wrap(caption.text, (width / advance) as usize);
    let spacing = field.size * 1.25;
    let top = y + height / 2.0 - spacing * (lines.len() - 1) as f32 / 2.0;
    let mut before = 0;
    for (row, line) in lines.into_iter().enumerate() {
        let length = line.chars().count();
        let left = x + (width - length as f32 * advance) / 2.0;
        let (label, _) = Label::in_box(&field, "");
        commands.spawn((
            CaptionLine { text: line, before },
            Label {
                align: Align::Left,
                width: None,
                ..label
            },
            rel(left, top + spacing * row as f32, 1.0),
            ChildOf(bar_entity),
        ));
        before += length + 1;
    }
}

/// Breaks a caption into as few lines as possible, about equally long.
fn wrap(text: &str, limit: usize) -> Vec<String> {
    let rows = text.chars().count().div_ceil(limit).max(1);
    let goal = (text.chars().count() / rows + 4).min(limit);
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().expect("there is always a line");
        if line.is_empty() {
            line.push_str(word);
        } else if line.chars().count() + 1 + word.chars().count() <= goal {
            line.push(' ');
            line.push_str(word);
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

type Set<'w, 's, T, F> = Query<'w, 's, T, F>;

fn interpolate(clock: Res<Time<Fixed>>, mut movies: Query<&mut Movie>) {
    for mut movie in &mut movies {
        movie.part = clock.overstep_fraction().min(0.999);
    }
}

fn show(
    movies: Query<&Movie>,
    mut cameras: Set<&mut Transform, (Without<Cast>, Without<FadeCover>)>,
    mut cast: Set<
        (
            &Cast,
            &mut Transform,
            &mut Visibility,
            Option<&mut Picture>,
            Option<&mut Sprite>,
            Option<&Children>,
        ),
        Without<FadeCover>,
    >,
    mut copies: Set<&mut Picture, Without<Cast>>,
    mut covers: Set<&mut Sprite, (With<FadeCover>, Without<Cast>)>,
) {
    for movie in &movies {
        let Some(index) = movie.shot else {
            continue;
        };
        let time = movie.time();
        let shot = &movie.board.shots[index];
        let (_, next) = movie.board.shot_at(movie.frame as f32);

        let view = shot.view(time, next);
        let size = art::info(shot.background).size;
        // Never look past the edge of the picture.
        let half = STAGE / 2.0 / view.zoom;
        let centre = view
            .centre
            .clamp(half.min(size - half), half.max(size - half));
        if let Ok(mut camera) = cameras.get_mut(movie.camera) {
            let offset = (STAGE / 2.0 - centre) * view.zoom;
            *camera = rel(offset.x, offset.y, 0.0).with_scale(Vec3::new(view.zoom, view.zoom, 1.0));
        }

        for (cast, mut transform, mut visibility, picture, sprite, children) in &mut cast {
            let Some(actor) = shot.actors.get(cast.0) else {
                continue;
            };
            let Some(pose) = actor.pose(time, (shot.frame, next), &movie.steps) else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            visibility.set_if_neq(Visibility::Inherited);
            let z = 1.0 + cast.0 as f32 * 0.5;
            let mut place = pose.at;
            if actor.drift.is_some() {
                place = vec2(place.x % STAGE.x, place.y % STAGE.y);
            }
            let flip = if actor.mirror { -1.0 } else { 1.0 };
            *transform = if actor.on_screen {
                rel(place.x, place.y, z)
            } else {
                on_stage(place, z)
            }
            .with_rotation(turned(pose.turn))
            .with_scale(Vec3::new(pose.scale * flip, pose.scale, 1.0));
            if let Some(mut picture) = picture {
                let info = picture.info;
                let frame = pose.frame % info.frames.max(1);
                let crop = (pose.shown < 1.0)
                    .then(|| Rect::new(0.0, 0.0, info.size.x * pose.shown, info.size.y));
                if picture.frame != frame
                    || picture.crop != crop
                    || picture.tint.alpha() != pose.alpha
                {
                    picture.frame = frame;
                    picture.crop = crop;
                    picture.set_alpha(pose.alpha);
                }
            } else if let (Some(mut sprite), Look::Block { color, .. }) = (sprite, actor.look) {
                let alpha = f32::from(color[3]) / 255.0 * pose.alpha;
                if sprite.color.alpha() != alpha {
                    sprite.color.set_alpha(alpha);
                }
            }
            for &child in children.into_iter().flatten() {
                if let Ok(mut copy) = copies.get_mut(child)
                    && copy.tint.alpha() != pose.alpha
                {
                    copy.set_alpha(pose.alpha);
                }
            }
        }

        let color = cover(&movie.board, index, next, time);
        for mut sprite in &mut covers {
            if sprite.color != color {
                sprite.color = color;
            }
        }
    }
}

/// The colour over the picture: out of black or white, and into black before the next shot.
fn cover(board: &Board, index: usize, next: u32, time: f32) -> Color {
    let shot = &board.shots[index];
    let age = time - shot.frame as f32;
    let fresh = 1.0 - (age / FADE_IN).clamp(0.0, 1.0);
    let follower = board.shots.get(index + 1);
    if follower.is_some_and(|shot| shot.enter == Enter::Black) {
        let left = next as f32 - time;
        if left < FADE_OUT {
            return Color::BLACK.with_alpha(1.0 - left / FADE_OUT);
        }
    }
    match shot.enter {
        Enter::Cut => Color::NONE,
        Enter::Black => Color::BLACK.with_alpha(fresh),
        Enter::White => Color::WHITE.with_alpha(fresh * fresh),
    }
}

fn show_text(
    movies: Query<&Movie>,
    mut bars: Query<&mut Picture, With<CaptionBar>>,
    mut lines: Query<(&CaptionLine, &mut Label), Without<Slot>>,
    mut slots: Query<(&Slot, &mut Label), Without<CaptionLine>>,
) {
    for movie in &movies {
        let Some(index) = movie.shot else {
            continue;
        };
        let time = movie.time();
        let shot = &movie.board.shots[index];
        if let Some(caption) = shot.caption {
            let letters = caption.letters(time);
            for (line, mut label) in &mut lines {
                let shown = letters.saturating_sub(line.before);
                Label::set(
                    &mut label,
                    line.text.chars().take(shown).collect::<String>(),
                );
            }
            // Stays up from one caption to the next.
            let before = index
                .checked_sub(1)
                .and_then(|i| movie.board.shots[i].caption);
            let alpha = if before.is_some() && shot.enter == Enter::Cut {
                1.0
            } else {
                ((time - caption.from as f32) / 6.0).clamp(0.0, 1.0)
            };
            for mut bar in &mut bars {
                if bar.tint.alpha() != alpha {
                    bar.set_alpha(alpha);
                }
            }
        }
        for (slot, mut label) in &mut slots {
            if let Some(typed) = shot.typed.get(slot.0) {
                Label::set(&mut label, typed_text(typed, time));
            }
        }
    }
}

/// The letters typed so far, with a blinking cursor while the text is being written.
fn typed_text(typed: &Typed, time: f32) -> String {
    let letters = typed.letters(time);
    let mut text: String = typed.text.chars().take(letters).collect();
    let writes = typed.until > typed.from + 1;
    let resting = time > typed.until as f32;
    let lit = !resting || (time as u32 / 12).is_multiple_of(2);
    if writes && lit && typed.is_typing(time) {
        text.push('|');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_break_into_even_lines() {
        assert_eq!(wrap("Day 1.", 54), ["Day 1."]);
        let long = "But one of them flew all this way without hurting anyone.";
        let lines = wrap(long, 54);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines.join(" "), long);
        assert!(lines.iter().all(|line| line.len() <= 54));
    }
}
