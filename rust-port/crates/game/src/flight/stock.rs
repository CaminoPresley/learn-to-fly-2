//! The pictures a flight has in memory. All of them together would take half a gigabyte, so what
//! stands somewhere on the way is fetched when the player comes near and given up behind him.
use game_core::flight::{Flight, GameMode, Stage, scenery::FOOT};

use super::{hud, rig, world};
use crate::kit::{art::info, prelude::*};

/// Places with pictures of their own: the ramp, the land, the sea, space, the end of the flight,
/// and then the obstacles.
const PLACES: usize = OBSTACLES + world::OBSTACLES.len();
const RAMP: usize = 0;
const LAND: usize = 1;
const SEA: usize = 2;
const SPACE: usize = 3;
const END: usize = 4;
const OBSTACLES: usize = 5;

/// The nearest a place gets before its pictures are fetched: so many pixels, and so many ticks at
/// the present speed.
const NEAR: f32 = 2000.0;
const SOON: f32 = 90.0;
/// Going back and forth at the edge must not fetch the same pictures over and over.
const SLACK: f32 = 2000.0;

/// The instruments without the twelve panels, which take two thirds of their memory.
const HUD: [&str; 13] = [
    "hud/attitude",
    "hud/bonus",
    "hud/combo",
    "hud/destr",
    "hud/fan",
    "hud/fill",
    "hud/indicator",
    "hud/map-marker",
    "hud/medal",
    "hud/needle",
    "hud/popup",
    "hud/red-zone",
    "hud/slide-",
];

#[derive(Default)]
pub struct Stock {
    at_hand: [bool; PLACES],
}

impl Stock {
    /// What the whole flight needs, and the places in reach of the start.
    pub fn open(&mut self, flight: &Flight, lip: &str, store: &mut ArtStore, images: &mut Images) {
        let mut names: Vec<String> = [
            ["sky/a", "sky/shade", "clouds/", "effects/"].as_slice(),
            &HUD,
        ]
        .concat()
        .into_iter()
        .map(str::to_owned)
        .collect();
        names.push(hud::panel_art(flight));
        names.extend(rig::art_prefixes(flight));
        self.fetch(&names, store, images);
        self.update(flight, lip, Vec2::ZERO, store, images);
    }

    /// Call it after each tick. `shift`: how far that moved the scenery.
    pub fn update(
        &mut self,
        flight: &Flight,
        lip: &str,
        shift: Vec2,
        store: &mut ArtStore,
        images: &mut Images,
    ) {
        for place in 0..PLACES {
            let Some((gap, way)) = gap(flight, place) else {
                continue;
            };
            let reach = NEAR + SOON * shift.dot(way).max(0.0);
            if !self.at_hand[place] && gap < reach {
                self.at_hand[place] = true;
                self.fetch(&names(flight, lip, place), store, images);
            } else if self.at_hand[place] && gap > reach + SLACK {
                self.at_hand[place] = false;
                let names = names(flight, lip, place);
                store.release(&names.iter().map(String::as_str).collect::<Vec<_>>());
            }
        }
    }

    fn fetch(&self, names: &[String], store: &mut ArtStore, images: &mut Images) {
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        store.prefetch(&names, images);
    }
}

type Images = Assets<Image>;

/// Pixels between the stage and a place, 0 when it can be seen, and the way it has to move to get
/// there. `None` if there is no such place.
fn gap(flight: &Flight, place: usize) -> Option<(f32, Vec2)> {
    let (left, right) = match place {
        RAMP => {
            let (ramp, profile) = (flight.ramp(), flight.ramp_profile());
            (
                (ramp.x + profile.left_x()) as f32,
                (ramp.x + profile.end_x()) as f32 + 20.0,
            )
        }
        // The hills behind it go by at a quarter of the speed and are seen for longer.
        LAND => {
            let scenery = flight.scenery();
            let end = scenery.ground_end.x.max(scenery.ground_behind_end.x);
            (f32::NEG_INFINITY, end as f32 + 240.0)
        }
        SEA => (flight.scenery().ground_end.x as f32, f32::INFINITY),
        SPACE => {
            let missing = world::SPACE_FROM - flight.stats().altitude as f32;
            return Some(((missing * FOOT as f32).max(0.0), Vec2::Y));
        }
        // No transition leads to the results.
        END => return (flight.stage() == Stage::Air).then_some((0.0, Vec2::ZERO)),
        _ => {
            let obstacle = flight.obstacles().get(place - OBSTACLES)?;
            let art = info(&format!(
                "obstacles/{}.png",
                world::OBSTACLES[place - OBSTACLES]
            ));
            let left = obstacle.x as f32 - art.anchor.x;
            (left, left + art.size.x)
        }
    };
    Some(if right < 0.0 {
        (-right, Vec2::X)
    } else {
        ((left - STAGE.x).max(0.0), Vec2::NEG_X)
    })
}

fn names(flight: &Flight, lip: &str, place: usize) -> Vec<String> {
    match place {
        RAMP => {
            let mut names = ["ramps/slab", "ramps/cliff", "ramps/ice"]
                .map(str::to_owned)
                .to_vec();
            names.extend([world::curve_art(flight), lip.to_owned()]);
            names
        }
        LAND => vec!["ground/".to_owned()],
        SEA => vec!["sea/".to_owned()],
        SPACE => vec!["sky/stars".to_owned()],
        END => {
            let board = match flight.config().mode {
                GameMode::Story => "story",
                GameMode::Classic => "classic",
                GameMode::Arcade => "arcade",
            };
            [board, "meter", "record", "challenges", "bonus-points"]
                .map(|name| format!("results/{name}.png"))
                .to_vec()
        }
        _ => {
            let name = world::OBSTACLES[place - OBSTACLES];
            vec![
                format!("obstacles/{name}"),
                format!("obstacles/damage/{name}"),
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::art;

    #[test]
    fn nothing_of_the_instruments_is_forgotten() {
        for name in
            art::names().filter(|name| name.starts_with("hud/") && !name.contains("/panel-"))
        {
            assert!(HUD.iter().any(|start| name.starts_with(start)), "{name}");
        }
    }
}
