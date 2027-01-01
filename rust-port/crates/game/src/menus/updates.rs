//! Keeps the game up to date, or leaves that to the player, as the options say. The original was a
//! web page and always new.
use updater::{App as Release, Updater};

use super::{labelled, options::INK};
use crate::kit::{prelude::*, save::Storage};

#[derive(Resource, Deref)]
struct Updates(Updater);

/// Tells how the update goes, on the button that starts it.
#[derive(Component)]
struct Progress;

/// One line at the top of the main menu.
#[derive(Component)]
struct Notice;

pub(super) fn plugin(app: &mut App) {
    // Only a game with the player's own save looks for updates.
    let updater = match app.world().resource::<Storage>().0 {
        Some(_) => Updater::new(Release {
            repository: "CaminoPresley/learn-to-fly-2",
            bin: "learn-to-fly-2",
            title: "Learn to Fly 2",
            version: env!("CARGO_PKG_VERSION"),
        }),
        None => Updater::off(),
    };
    app.insert_resource(Updates(updater))
        .add_systems(OnEnter(Route::MainMenu), spawn_notice)
        .add_systems(Update, (look_by_itself, show_progress, show_notice));
}

/// At the start, and when the player turns automatic updates on. Turning them off also ends what has
/// begun.
fn look_by_itself(session: Res<Session>, updates: Res<Updates>, mut was_on: Local<bool>) {
    let on = session.options().auto_update;
    if on && !*was_on {
        updates.start();
    } else if *was_on && !on {
        updates.stop();
    }
    *was_on = on;
}

/// What the page in the options has besides its checkbox.
pub(super) fn page(commands: &mut Commands, panel: Entity) {
    commands.spawn((
        Label::new(
            "New versions are installed while you play and start the next time you open the game. \
             Turn this off to get them only when you ask here.",
        )
        .size(15.0)
        .color(INK)
        .width(350.0)
        .valign(Valign::Top),
        rel(35.0, 128.0, 1.0),
        ChildOf(panel),
    ));
    commands
        .spawn((
            Progress,
            labelled("ui/blank-large-blue.png", ""),
            rel(100.0, 196.0, 1.0),
            ChildOf(panel),
        ))
        .observe(|_: On<Clicked>, updates: Res<Updates>| updates.start());
    commands.spawn((
        Label::new(concat!("This is version ", env!("CARGO_PKG_VERSION")))
            .size(15.0)
            .color(INK)
            .align(Align::Center),
        rel(210.0, 264.0, 1.0),
        ChildOf(panel),
    ));
}

fn show_progress(
    updates: Res<Updates>,
    buttons: Query<&Children, With<Progress>>,
    mut labels: Query<&mut Label>,
) {
    for children in &buttons {
        if let Ok(mut label) = labels.get_mut(children[0]) {
            let line = updates.status().line();
            if label.text != line {
                // The captions of buttons are in capitals, which this font is made for.
                label.size = 15.0;
                label.text = line;
            }
        }
    }
}

fn spawn_notice(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(Route::MainMenu),
        Notice,
        Sprite::from_color(Color::BLACK.with_alpha(0.75), Vec2::new(STAGE.x, 20.0)),
        at(STAGE.x / 2.0, 10.0, layer::POPUP),
        Visibility::Hidden,
        children![(
            Label::new("").size(13.0).align(Align::Center),
            rel(0.0, 0.0, 1.0)
        )],
    ));
}

fn show_notice(
    updates: Res<Updates>,
    mut notices: Query<(&Children, &mut Visibility), With<Notice>>,
    mut labels: Query<&mut Label>,
) {
    for (children, mut visibility) in &mut notices {
        let (Some(text), Ok(mut label)) = (updates.status().notice(), labels.get_mut(children[0]))
        else {
            continue;
        };
        if label.text != text {
            label.text = text;
            *visibility = Visibility::Inherited;
        }
    }
}
