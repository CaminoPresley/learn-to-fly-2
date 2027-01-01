//! Loading screen, main menu, shops, catalogs, map, medals, Bonus Shop, options and the system
//! buttons.
mod boards;
mod bonus_shop;
mod budget;
mod catalog;
mod loading;
mod main_menu;
mod map;
mod options;
mod shop;
mod slots;
mod system;
mod updates;

use crate::kit::{input::ReadInput, prelude::*};

pub struct MenusPlugin;

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            boards::plugin,
            bonus_shop::plugin,
            budget::plugin,
            catalog::plugin,
            loading::plugin,
            main_menu::plugin,
            map::plugin,
            options::plugin,
            shop::plugin,
            system::plugin,
            updates::plugin,
        ))
        .add_systems(Update, uncovered.pipe(slide))
        // One Escape closes one window. All of them have to look before any of them acts, so
        // nothing may apply their commands in between.
        .add_systems(
            PreUpdate,
            (
                system::open_with_escape.run_if(free_to_play),
                catalog::keyboard.run_if(window_is_on_top),
                boards::close_with_escape.run_if(window_is_on_top),
                bonus_shop::close_with_escape.run_if(window_is_on_top),
                shop::close_with_escape.run_if(window_is_on_top),
                options::close_with_escape,
            )
                .chain_ignore_deferred()
                .after(ReadInput),
        );
    }
}

/// Nothing lies over the windows of the shops: no options, tutorial or transition.
fn window_is_on_top(attention: Attention) -> bool {
    attention.is_on(layer::HUD)
}

/// The rules haven't gone on to another screen. After "clear data" the old one would otherwise show
/// empty shelves until the transition has covered it.
fn is_current(session: Res<Session>, route: Res<State<Route>>) -> bool {
    *route.get() == Route::from(session.screen())
}

/// Nothing is in motion behind the transition or without focus. Windows and tutorials don't stop
/// it: some of them explain what is on its way.
fn uncovered(attention: Attention) -> bool {
    attention.is_on(f32::INFINITY)
}

/// Moves an entity to its place, as the windows of the original do. Without animations it is there
/// at once.
#[derive(Component, Clone, Debug)]
pub(crate) struct Slide {
    from: Vec3,
    to: Vec3,
    ticks: f32,
    age: f32,
}

impl Slide {
    /// `from` and `to` are transforms made by [`at`] or [`rel`].
    pub fn new(from: Transform, to: Transform, ticks: f32) -> Self {
        Self {
            from: from.translation,
            to: to.translation,
            ticks,
            age: 0.0,
        }
    }
}

fn slide(
    In(uncovered): In<bool>,
    mut commands: Commands,
    time: Res<Time<Real>>,
    session: Res<Session>,
    mut sliding: Query<(Entity, &mut Slide, &mut Transform)>,
) {
    let step = if uncovered {
        time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32
    } else {
        0.0
    };
    for (entity, mut slide, mut transform) in &mut sliding {
        slide.age += step;
        let done = !session.options().animations || slide.age >= slide.ticks;
        let part = if done { 1.0 } else { slide.age / slide.ticks };
        // Fast at first, then settling.
        let eased = 1.0 - (1.0 - part).powi(3);
        transform.translation = slide.from.lerp(slide.to, eased);
        if done {
            commands.entity(entity).remove::<Slide>();
        }
    }
}

/// A blank button from `ui/` with a caption, e.g. `labelled("ui/blank-small-grey.png", "Credits")`.
pub(crate) fn labelled(name: &str, caption: &str) -> impl Bundle {
    let field = art::info(name)
        .text_box("/label")
        .expect("blank buttons have a label field");
    let (mut label, place) = Label::in_box(&field, caption);
    if label.color.luminance() > 0.5 {
        // Under the mouse the button turns almost white.
        label = label.outline(options::INK);
    }
    (button(name), children![(label, place)])
}
