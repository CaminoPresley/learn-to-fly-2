//! One save file in the "load game" panel or the shop's save window.
use game_core::meta::save::{AUTO_SAVE_SLOT, SlotView};

use crate::kit::prelude::*;

const NAME: &str = "menu/save-slot.png";
/// The frame with a lock in place of the number.
const RESERVED: usize = 3;

/// Puts a file at its place in `panel`, whose picture is `panel_name`. With `enabled` it reacts to
/// the mouse. Returns `None` if the panel has no place for it.
pub(super) fn spawn(
    commands: &mut Commands,
    panel: Entity,
    panel_name: &str,
    view: &SlotView,
    enabled: bool,
) -> Option<Entity> {
    let place = art::info(panel_name).point(&format!("/slots/{}", view.slot))?;
    let reserved = view.slot == AUTO_SAVE_SLOT && !enabled;
    let (picture, hotspot, frames) = button(NAME);
    let mut entity = commands.spawn((rel(place.x, place.y, 1.0), ChildOf(panel)));
    if reserved {
        entity.insert(picture.frame(RESERVED));
    } else if enabled {
        entity.insert((picture, hotspot.sound("beep2"), frames));
    } else {
        entity.insert(picture);
    }
    let info = art::info(NAME);
    let number = if reserved {
        String::new()
    } else {
        (view.slot + 1).to_string()
    };
    entity.with_children(|slot| {
        for (path, text) in [
            ("/number", number),
            ("/mode", heading(view.mode)),
            ("/date", view.date.clone()),
            ("/day", view.day.clone()),
            ("/cash", view.cash.clone()),
        ] {
            if let Some(field) = info.text_box(path)
                && !text.is_empty()
            {
                slot.spawn(Label::in_box(&field, text));
            }
        }
        if view.completed {
            slot.spawn((Picture::new("menu/completed.png"), rel(152.0, 14.0, 2.0)));
        }
    });
    Some(entity.id())
}

/// "story" as "Story".
fn heading(mode: &str) -> String {
    let mode = mode.trim();
    let mut letters = mode.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::heading;

    #[test]
    fn modes_are_written_as_headings() {
        assert_eq!(heading("story"), "Story");
        assert_eq!(heading(" Empty"), "Empty");
        assert_eq!(heading(""), "");
    }
}
