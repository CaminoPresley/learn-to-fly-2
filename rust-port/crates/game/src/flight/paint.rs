//! Draws a frame from scratch: the flight lists what is visible, and a pool of sprites shows it.
//!
//! The core moves everything on stage every tick and creates and drops particles all the time, so
//! this is simpler than keeping an entity in step with each thing.
use bevy::platform::collections::HashMap;

use crate::kit::{
    art::{ArtInfo, info},
    prelude::*,
};
use bevy::sprite::Anchor;

/// One picture, or a plain rectangle.
#[derive(Clone, Debug)]
pub struct Stroke {
    /// `None` for a plain rectangle of `size`.
    pub info: Option<&'static ArtInfo>,
    pub at: Vec2,
    pub z: f32,
    pub frame: usize,
    pub crop: Option<Rect>,
    pub size: Option<Vec2>,
    pub scale: Vec2,
    pub degrees: f32,
    pub tint: Color,
}

impl Stroke {
    /// Frames count from 0 and stop at the last one.
    pub fn frame(&mut self, frame: usize) -> &mut Self {
        self.frame = frame;
        self
    }

    pub fn crop(&mut self, crop: Rect) -> &mut Self {
        self.crop = Some(crop);
        self
    }

    pub fn size(&mut self, size: Vec2) -> &mut Self {
        self.size = Some(size);
        self
    }

    /// Scales around the anchor, 1 for 100 %.
    pub fn scale(&mut self, scale: impl Into<Vec2>) -> &mut Self {
        self.scale = scale.into();
        self
    }

    /// Clockwise.
    pub fn turn(&mut self, degrees: f32) -> &mut Self {
        self.degrees = degrees;
        self
    }

    pub fn alpha(&mut self, alpha: f32) -> &mut Self {
        self.tint.set_alpha(alpha.clamp(0.0, 1.0));
        self
    }

    pub fn tint(&mut self, tint: Color) -> &mut Self {
        self.tint = tint;
        self
    }

    fn transform(&self) -> Transform {
        Transform {
            rotation: turned(self.degrees),
            scale: self.scale.extend(1.0),
            ..at(self.at.x, self.at.y, self.z)
        }
    }

    fn sprite(&self, store: &mut ArtStore, images: &mut Assets<Image>) -> (Sprite, Anchor) {
        let Some(info) = self.info else {
            return (
                Sprite::from_color(self.tint, self.size.unwrap_or_default()),
                Anchor::TOP_LEFT,
            );
        };
        let picture = Picture {
            info,
            frame: self.frame,
            tint: self.tint,
            crop: self.crop,
            size: self.size,
        };
        picture.sprite(store.texture(info, images))
    }
}

/// What a frame consists of, from back to front.
#[derive(Default)]
pub struct Paint {
    strokes: Vec<Stroke>,
    texts: Vec<(&'static str, Label, Transform)>,
    z: f32,
}

impl Paint {
    /// What follows is drawn at `z`, later things in front of earlier ones.
    pub fn layer(&mut self, z: f32) {
        self.z = z;
    }

    fn next_z(&mut self) -> f32 {
        self.z += 0.0005;
        self.z
    }

    /// A picture with its anchor at `at`.
    pub fn picture(&mut self, name: impl AsRef<str>, at: Vec2) -> &mut Stroke {
        self.stroke(Some(info(name.as_ref())), at)
    }

    /// A plain rectangle.
    pub fn fill(&mut self, area: Rect, color: Color) -> &mut Stroke {
        let stroke = self.stroke(None, area.min);
        stroke.size = Some(area.size());
        stroke.tint = color;
        stroke
    }

    /// Text in a field of a picture that is drawn at `at`. `key` tells the texts of a frame apart.
    pub fn text(&mut self, key: &'static str, field: &TextBox, at: Vec2, text: impl Into<String>) {
        let z = self.next_z();
        let (label, mut transform) = Label::in_box(field, text);
        transform.translation += crate::kit::stage::at(at.x, at.y, z).translation;
        self.texts.push((key, label, transform));
    }

    /// The text that was added last.
    pub fn fade_text(&mut self, alpha: f32) {
        if let Some((_, label, _)) = self.texts.last_mut() {
            label.set_alpha(alpha);
        }
    }

    /// Fills `area` with copies of a picture, aligned to `origin`. Copies outside of the stage are
    /// left out, the others cut at the edges of `area`.
    pub fn tiles(&mut self, name: &str, origin: Vec2, area: Rect) {
        let art = info(name);
        let visible = area.intersect(Rect::from_corners(Vec2::ZERO, STAGE));
        if visible.is_empty() || art.size.min_element() <= 0.0 {
            return;
        }
        let first = ((visible.min - origin) / art.size).floor().as_ivec2();
        let last = ((visible.max - origin) / art.size).ceil().as_ivec2();
        for y in first.y..last.y {
            for x in first.x..last.x {
                let corner = origin + IVec2::new(x, y).as_vec2() * art.size;
                let whole = Rect::from_corners(corner, corner + art.size);
                let part = whole.intersect(area);
                if part.is_empty() {
                    continue;
                }
                self.stroke(Some(art), corner + art.anchor)
                    .crop(Rect::from_corners(part.min - corner, part.max - corner));
            }
        }
    }

    fn stroke(&mut self, info: Option<&'static ArtInfo>, at: Vec2) -> &mut Stroke {
        let z = self.next_z();
        self.strokes.push(Stroke {
            info,
            at,
            z,
            frame: 0,
            crop: None,
            size: None,
            scale: Vec2::ONE,
            degrees: 0.0,
            tint: Color::WHITE,
        });
        let last = self.strokes.len() - 1;
        &mut self.strokes[last]
    }
}

#[derive(Component)]
pub struct Drawn;

#[derive(Component)]
pub struct Written;

#[derive(Default)]
pub struct Pool {
    sprites: Vec<Entity>,
    texts: HashMap<&'static str, Entity>,
}

pub type Sprites<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Sprite,
        &'static mut Anchor,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (With<Drawn>, Without<Written>),
>;

pub type Texts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Label,
        &'static mut Transform,
        &'static mut Visibility,
    ),
    (With<Written>, Without<Drawn>),
>;

impl Pool {
    pub fn show(
        &mut self,
        paint: Paint,
        commands: &mut Commands,
        store: &mut ArtStore,
        images: &mut Assets<Image>,
        sprites: &mut Sprites,
        texts: &mut Texts,
    ) {
        let count = paint.strokes.len();
        for (index, stroke) in paint.strokes.into_iter().enumerate() {
            let (sprite, anchor) = stroke.sprite(store, images);
            let transform = stroke.transform();
            let entity = self.sprites.get(index).copied();
            if let Some(parts) = entity.and_then(|entity| sprites.get_mut(entity).ok()) {
                let (mut old_sprite, mut old_anchor, mut old_transform, mut visibility) = parts;
                *old_sprite = sprite;
                *old_anchor = anchor;
                *old_transform = transform;
                visibility.set_if_neq(Visibility::Inherited);
            } else {
                let new = commands.spawn((Drawn, sprite, anchor, transform)).id();
                self.sprites.push(new);
            }
        }
        for &entity in self.sprites.iter().skip(count) {
            if let Ok((mut sprite, .., mut visibility)) = sprites.get_mut(entity)
                && visibility.set_if_neq(Visibility::Hidden)
            {
                // It must not keep the picture in memory.
                sprite.image = Handle::default();
            }
        }

        let used: Vec<_> = paint.texts.iter().map(|(key, ..)| *key).collect();
        for (key, label, transform) in paint.texts {
            let entity = self.texts.get(key).copied();
            if let Some(parts) = entity.and_then(|entity| texts.get_mut(entity).ok()) {
                let (mut old_label, mut old_transform, mut visibility) = parts;
                old_label.set_if_neq(label);
                old_transform.set_if_neq(transform);
                visibility.set_if_neq(Visibility::Inherited);
            } else {
                let new = commands.spawn((Written, label, transform)).id();
                self.texts.insert(key, new);
            }
        }
        for (key, &entity) in &self.texts {
            if !used.contains(key)
                && let Ok((.., mut visibility)) = texts.get_mut(entity)
            {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_cover_the_area_without_overlap() {
        let mut paint = Paint::default();
        let area = Rect::new(-700.0, 100.0, 300.0, 2000.0);
        paint.tiles("ramps/ice-tile.png", Vec2::new(-900.0, 30.0), area);
        // Two columns from -388, one row down to 542; the column at -900 is off the stage.
        assert_eq!(paint.strokes.len(), 2);
        let covered: f32 = paint
            .strokes
            .iter()
            .map(|stroke| stroke.crop.unwrap().size())
            .map(|size| size.x * size.y)
            .sum();
        assert_eq!(covered, (300.0 + 388.0) * (542.0 - 100.0));
    }
}
