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
        ))
        .add_systems(Update, slide)
        // One Escape closes one window. All of them have to look before any of them acts, so
        // nothing may apply their commands in between.
        .add_systems(
            PreUpdate,
            (
                system::open_with_escape,
                catalog::keyboard,
                boards::close_with_escape,
                bonus_shop::close_with_escape,
                shop::close_with_escape,
                options::close_with_escape,
            )
                .chain_ignore_deferred()
                .after(ReadInput),
        );
    }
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
    mut commands: Commands,
    time: Res<Time<Real>>,
    session: Res<Session>,
    mut sliding: Query<(Entity, &mut Slide, &mut Transform)>,
) {
    let step = time.delta_secs().min(0.1) * TICKS_PER_SECOND as f32;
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
    (button(name), children![Label::in_box(&field, caption)])
}
