//! Choice of the arcade budget (`scripts/Main timeline.as` L8088-L8132,
//! `Library/!Shop/shop_arcade_budget_note.as`).
use game_core::meta::cash::Budget;

use super::Slide;
use crate::kit::prelude::*;

const PANEL: &str = "shop/budget.png";

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Route::ArcadeBudget), spawn);
}

fn spawn(mut commands: Commands, session: Res<Session>) {
    commands.spawn((
        DespawnOnExit(Route::ArcadeBudget),
        Picture::new("shop/background.png"),
        at(0.0, 0.0, 0.0),
    ));
    let info = art::info(PANEL);
    let place = info.point("/stage").unwrap_or_default();
    let above = at(place.x, -380.0, 1.0);
    let panel = commands
        .spawn((
            DespawnOnExit(Route::ArcadeBudget),
            Picture::new(PANEL),
            above,
            Slide::new(above, at(place.x, place.y, 1.0), 18.0),
        ))
        .id();
    for budget in Budget::ALL {
        let index = budget.index();
        let place = info.point(&format!("/buttons/{index}")).unwrap_or_default();
        let (picture, hotspot, frames) = button(&format!("shop/budget-{}.png", index + 1));
        commands
            .spawn((
                (picture, hotspot.sound("beep2"), frames),
                rel(place.x, place.y, 1.0),
                ChildOf(panel),
            ))
            .observe(move |_: On<Clicked>, mut session: ResMut<Session>| {
                if let Err(refusal) = session.pick_budget(budget) {
                    warn!("can't start with this budget: {refusal}");
                }
            });
        if let Some(field) = info.text_box(&format!("/scores/{index}")) {
            let score = session.profile().stats.arcade_score_text(budget);
            commands.spawn((Label::in_box(&field, score), ChildOf(panel)));
        }
    }
    let back = info.point("/back").unwrap_or_default();
    commands
        .spawn((
            button("ui/button-back.png"),
            rel(back.x, back.y, 1.0),
            ChildOf(panel),
        ))
        .observe(|_: On<Clicked>, mut session: ResMut<Session>| {
            if let Err(refusal) = session.quit_to_menu() {
                warn!("can't go back to the menu: {refusal}");
            }
        });
}
