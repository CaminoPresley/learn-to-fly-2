//! Pictures from `assets/art`, described by `assets/art/index.json`.
//!
//! Files are decoded in the background the first time they are needed and dropped when no screen has
//! used them for a while: all of them together would take more than a gigabyte.
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageSamplerDescriptor, ImageType},
    platform::collections::HashMap,
    prelude::*,
    sprite::Anchor,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use serde::Deserialize;
use serde_json::Value;
use std::sync::LazyLock;

use super::text::TextBox;
use crate::embedded::ASSETS;

/// One file of the index.
#[derive(Debug, Default)]
pub struct ArtInfo {
    pub name: String,
    /// Size of one frame in stage pixels.
    pub size: Vec2,
    /// The picture's (0, 0) in stage pixels from the frame's top left corner.
    pub anchor: Vec2,
    pub frames: usize,
    columns: usize,
    /// Positions of the live parts, relative to the anchor. See `about.layout` in the index.
    pub layout: Value,
    /// Solid colour that continues below the picture.
    pub fill_below: Option<Color>,
    /// Size of the file in texels.
    texels: Vec2,
    bytes: &'static [u8],
}

impl ArtInfo {
    /// Part of the texture that holds `frame`.
    fn cell(&self, frame: usize) -> Rect {
        let columns = self.columns.max(1);
        let rows = self.frames.div_ceil(columns).max(1);
        let cell = self.texels / Vec2::new(columns as f32, rows as f32);
        let frame = frame.min(self.frames.saturating_sub(1));
        let corner = Vec2::new((frame % columns) as f32, (frame / columns) as f32) * cell;
        Rect::from_corners(corner, corner + cell)
    }

    /// A value of the layout by path, e.g. `value("/speed/pivot")`.
    pub fn value(&self, pointer: &str) -> Option<&Value> {
        self.layout.pointer(pointer)
    }

    /// A pair of numbers, e.g. `point("/stage")`.
    pub fn point(&self, pointer: &str) -> Option<Vec2> {
        <[f32; 2]>::deserialize(self.value(pointer)?)
            .ok()
            .map(Vec2::from)
    }

    /// A text field, e.g. `text_box("/fuel")`.
    pub fn text_box(&self, pointer: &str) -> Option<TextBox> {
        TextBox::deserialize(self.value(pointer)?).ok()
    }
}

static INDEX: LazyLock<HashMap<String, ArtInfo>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct File {
        images: HashMap<String, Entry>,
    }
    #[derive(Deserialize)]
    struct Entry {
        size: [f32; 2],
        anchor: [f32; 2],
        frames: Frames,
        #[serde(default)]
        layout: Value,
        fill_below: Option<String>,
    }
    #[derive(Deserialize)]
    struct Frames {
        count: usize,
        columns: usize,
    }
    let index: File =
        serde_json::from_slice(asset("art/index.json").expect("the art index is embedded"))
            .expect("the art index is valid");
    index
        .images
        .into_iter()
        .filter_map(|(name, entry)| {
            let bytes = asset(&format!("art/{name}"))?;
            let info = ArtInfo {
                size: entry.size.into(),
                anchor: entry.anchor.into(),
                frames: entry.frames.count,
                columns: entry.frames.columns,
                layout: entry.layout,
                fill_below: entry
                    .fill_below
                    .and_then(|hex| Srgba::hex(hex).ok())
                    .map(Color::from),
                texels: png_size(bytes)?,
                bytes,
                name: name.clone(),
            };
            Some((name, info))
        })
        .collect()
});

/// Everything the index says about a file, e.g. `info("hud/panel-1.png")`.
///
/// An unknown name is logged and gives an empty picture.
pub fn info(name: &str) -> &'static ArtInfo {
    static MISSING: LazyLock<ArtInfo> = LazyLock::new(ArtInfo::default);
    INDEX.get(name).unwrap_or_else(|| {
        error!("no picture {name:?} in the art index");
        &MISSING
    })
}

/// The full name of a picture from its start, e.g. `find("medals/05-")`.
pub fn find(prefix: &str) -> Option<&'static str> {
    let mut names = INDEX.keys().filter(|name| name.starts_with(prefix));
    names.next().map(String::as_str)
}

/// The bytes of any file under `assets/`.
pub fn asset(path: &str) -> Option<&'static [u8]> {
    let found = ASSETS.binary_search_by(|(name, _)| (*name).cmp(path));
    found.ok().map(|index| ASSETS[index].1)
}

/// A PNG starts with an 8 byte signature and the IHDR chunk, whose data is width and height.
fn png_size(bytes: &[u8]) -> Option<Vec2> {
    let number = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    Some(UVec2::new(number(16)?, number(20)?).as_vec2())
}

/// Shows one frame of a picture, with its anchor at the entity's position.
#[derive(Component, Clone, Debug)]
#[require(Sprite, Transform, SortedAt)]
pub struct Picture {
    pub info: &'static ArtInfo,
    pub frame: usize,
    /// Multiplied with the picture's colours; its alpha is the opacity.
    pub tint: Color,
    /// Draw only this part of the frame, in stage pixels from its top left corner.
    pub crop: Option<Rect>,
    /// Draw at this size instead of the picture's own. The anchor scales along.
    pub size: Option<Vec2>,
}

impl Picture {
    pub fn new(name: impl AsRef<str>) -> Self {
        Self {
            info: info(name.as_ref()),
            frame: 0,
            tint: Color::WHITE,
            crop: None,
            size: None,
        }
    }

    pub fn frame(mut self, frame: usize) -> Self {
        self.frame = frame;
        self
    }

    pub fn alpha(mut self, alpha: f32) -> Self {
        self.set_alpha(alpha);
        self
    }

    pub fn tint(mut self, tint: impl Into<Color>) -> Self {
        self.tint = tint.into();
        self
    }

    pub fn crop(mut self, crop: Rect) -> Self {
        self.crop = Some(crop);
        self
    }

    pub fn size(mut self, size: Vec2) -> Self {
        self.size = Some(size);
        self
    }

    pub fn set_alpha(&mut self, alpha: f32) {
        self.tint.set_alpha(alpha.clamp(0.0, 1.0));
    }

    /// Shows another file in place of this one, from its first frame.
    pub fn show(&mut self, name: impl AsRef<str>) {
        self.info = info(name.as_ref());
        self.frame = 0;
    }

    pub(crate) fn sprite(&self, handle: Handle<Image>) -> (Sprite, Anchor) {
        let info = self.info;
        let full = info.size.max(Vec2::splat(f32::EPSILON));
        let stretch = self.size.map_or(Vec2::ONE, |size| size / full);
        let crop = self
            .crop
            .unwrap_or(Rect::from_corners(Vec2::ZERO, full))
            .intersect(Rect::from_corners(Vec2::ZERO, full));
        let cell = info.cell(self.frame);
        let density = cell.size() / full;
        let mut texels =
            Rect::from_corners(cell.min + crop.min * density, cell.min + crop.max * density);
        // Keep the filter from reaching into the neighbouring frame.
        if info.frames > 1 && texels.size().min_element() > 2.0 {
            texels = texels.inflate(-0.5);
        }
        let shown = crop.size().max(Vec2::splat(1e-4));
        let anchor = (info.anchor - crop.min) / shown;
        (
            Sprite {
                image: handle,
                color: self.tint,
                custom_size: Some(crop.size() * stretch),
                rect: Some(texels),
                ..default()
            },
            Anchor(Vec2::new(anchor.x - 0.5, 0.5 - anchor.y)),
        )
    }
}

/// The z by which the renderer has sorted a [`Picture`], see [`sort_again`].
#[derive(Component, Default)]
struct SortedAt(Option<f32>);

/// What [`Animate`] does after the last frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Play {
    Loop,
    /// Stay on the last frame.
    Once,
    /// Despawn the entity.
    Vanish,
}

/// Plays frames `first..=last` of the entity's [`Picture`].
#[derive(Component, Clone, Debug)]
pub struct Animate {
    pub first: usize,
    pub last: usize,
    pub fps: f32,
    pub play: Play,
    pub elapsed: f32,
}

#[allow(dead_code)]
impl Animate {
    pub fn new(first: usize, last: usize, fps: f32, play: Play) -> Self {
        Self {
            first,
            last,
            fps,
            play,
            elapsed: 0.0,
        }
    }

    /// All frames of a picture, over and over.
    pub fn looped(name: &str, fps: f32) -> Self {
        Self::new(0, info(name).frames.saturating_sub(1), fps, Play::Loop)
    }

    pub fn is_finished(&self) -> bool {
        self.play != Play::Loop
            && self.elapsed * self.fps >= (self.last.saturating_sub(self.first) + 1) as f32
    }
}

struct Stored {
    handle: Handle<Image>,
    last_visit: u32,
}

/// The pictures in memory.
#[derive(Resource, Default)]
pub struct ArtStore {
    stored: HashMap<&'static str, Stored>,
    tasks: Vec<(Handle<Image>, Task<Option<Image>>)>,
    visit: u32,
    immediate: bool,
}

impl ArtStore {
    /// A store that decodes at once instead of in the background, so that every screenshot is
    /// complete.
    pub fn immediate() -> Self {
        Self {
            immediate: true,
            ..default()
        }
    }

    /// The texture of a picture. Loads it if needed; nothing is drawn until it is there.
    pub fn texture(&mut self, info: &'static ArtInfo, images: &mut Assets<Image>) -> Handle<Image> {
        let visit = self.visit;
        if let Some(stored) = self.stored.get_mut(info.name.as_str()) {
            stored.last_visit = visit;
            return stored.handle.clone();
        }
        let handle = if self.immediate {
            decode(info).map_or_else(Handle::default, |image| images.add(image))
        } else {
            let handle = images.reserve_handle();
            let task = AsyncComputeTaskPool::get().spawn(async move { decode(info) });
            self.tasks.push((handle.clone(), task));
            handle
        };
        self.stored.insert(
            &info.name,
            Stored {
                handle: handle.clone(),
                last_visit: visit,
            },
        );
        handle
    }

    /// Loads everything whose name starts with one of `prefixes`, e.g. `"effects/"`.
    pub fn prefetch(&mut self, prefixes: &[&str], images: &mut Assets<Image>) {
        for (name, info) in INDEX.iter() {
            if prefixes.iter().any(|prefix| name.starts_with(prefix)) {
                self.texture(info, images);
            }
        }
    }

    /// Nothing is being decoded.
    pub fn is_ready(&self) -> bool {
        self.tasks.is_empty()
    }

    /// How many pictures are still being decoded.
    #[allow(dead_code)]
    pub fn pending(&self) -> usize {
        self.tasks.len()
    }

    /// Called for every new screen: forgets what the last few didn't need.
    pub(super) fn next_visit(&mut self) {
        const KEEP: u32 = 2;
        self.visit += 1;
        let visit = self.visit;
        self.stored
            .retain(|name, stored| name.starts_with("ui/") || stored.last_visit + KEEP >= visit);
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ArtStore>()
        .add_systems(Update, animate)
        .add_systems(
            PostUpdate,
            (finish_decoding, draw)
                .chain()
                .before(TransformSystems::Propagate)
                .before(bevy::camera::visibility::VisibilitySystems::CalculateBounds),
        )
        .add_systems(PostUpdate, sort_again.after(TransformSystems::Propagate));
}

/// Bevy 0.20 keeps sprites in their old order when only their z changes; touching the sprite puts
/// it in its new place with the next frame.
fn sort_again(
    mut pictures: Query<(&GlobalTransform, &mut SortedAt, &mut Sprite), Changed<GlobalTransform>>,
) {
    for (transform, mut sorted, mut sprite) in &mut pictures {
        let z = transform.translation().z;
        if sorted.0.is_some_and(|before| before != z) {
            sprite.set_changed();
        }
        sorted.0 = Some(z);
    }
}

fn animate(
    mut commands: Commands,
    time: Res<Time>,
    mut players: Query<(Entity, &mut Animate, &mut Picture)>,
) {
    for (entity, mut animate, mut picture) in &mut players {
        let length = animate.last.saturating_sub(animate.first) + 1;
        let step = (animate.elapsed * animate.fps) as usize;
        let frame = match animate.play {
            Play::Loop => step % length,
            Play::Once => step.min(length - 1),
            Play::Vanish if step >= length => {
                commands.entity(entity).despawn();
                continue;
            }
            Play::Vanish => step,
        };
        let frame = animate.first + frame;
        if picture.frame != frame {
            picture.frame = frame;
        }
        animate.elapsed += time.delta_secs();
    }
}

fn finish_decoding(mut store: ResMut<ArtStore>, mut images: ResMut<Assets<Image>>) {
    if store.tasks.is_empty() {
        return;
    }
    store.tasks.retain_mut(|(handle, task)| {
        let Some(image) = block_on(poll_once(task)) else {
            return true;
        };
        if let Some(image) = image
            && let Err(error) = images.insert(handle.id(), image)
        {
            warn!("a picture was dropped before it was decoded: {error}");
        }
        false
    });
}

fn draw(
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
    mut pictures: Query<(&Picture, &mut Sprite, &mut Anchor), Changed<Picture>>,
) {
    for (picture, mut sprite, mut anchor) in &mut pictures {
        let handle = store.texture(picture.info, &mut images);
        (*sprite, *anchor) = picture.sprite(handle);
    }
}

fn decode(info: &'static ArtInfo) -> Option<Image> {
    let image = Image::from_buffer(
        info.bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Descriptor(ImageSamplerDescriptor::linear()),
        RenderAssetUsages::RENDER_WORLD,
    );
    match image {
        Ok(mut image) => {
            add_mipmaps(&mut image);
            Some(image)
        }
        Err(error) => {
            error!("{}: {error}", info.name);
            None
        }
    }
}

/// Adds smaller versions, because most pictures are drawn well below their size.
///
/// Colours are averaged by opacity, and clear texels take their neighbours' colour; otherwise the
/// black in them shows as a dark rim.
fn add_mipmaps(image: &mut Image) {
    use bevy::render::render_resource::TextureFormat;
    let format = image.texture_descriptor.format;
    let Some(mut data) = image.data.take() else {
        return;
    };
    if format != TextureFormat::Rgba8UnormSrgb {
        image.data = Some(data);
        return;
    }
    let (mut width, mut height) = (image.width() as usize, image.height() as usize);
    fill_rim(&mut data, width, height);
    let mut start = 0;
    let mut levels = 1;
    while width > 1 || height > 1 {
        let (next_width, next_height) = ((width / 2).max(1), (height / 2).max(1));
        let mut level = Vec::with_capacity(next_width * next_height * 4);
        let source = &data[start..];
        for y in 0..next_height {
            for x in 0..next_width {
                let mut colour = [0_u32; 3];
                let mut alpha = 0_u32;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let sx = (x * 2 + dx).min(width - 1);
                    let sy = (y * 2 + dy).min(height - 1);
                    let texel = &source[(sy * width + sx) * 4..][..4];
                    let weight = u32::from(texel[3]);
                    alpha += weight;
                    for (sum, value) in colour.iter_mut().zip(texel) {
                        *sum += u32::from(*value) * weight;
                    }
                }
                let half = alpha / 2;
                level.extend(colour.map(|sum| ((sum + half) / alpha.max(1)) as u8));
                level.push(((alpha + 2) / 4) as u8);
            }
        }
        fill_rim(&mut level, next_width, next_height);
        start = data.len();
        data.extend_from_slice(&level);
        (width, height) = (next_width, next_height);
        levels += 1;
    }
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    let mut sampler = ImageSamplerDescriptor::linear();
    // Slightly thinned-out strokes look better than a blur between two levels.
    sampler.lod_max_clamp = levels as f32;
    image.sampler = ImageSampler::Descriptor(sampler);
}

/// Gives clear texels next to visible ones the colour of those.
fn fill_rim(data: &mut [u8], width: usize, height: usize) {
    for y in 0..height {
        for x in 0..width {
            let at = (y * width + x) * 4;
            if data[at + 3] != 0 {
                continue;
            }
            let neighbours = [
                (x > 0).then(|| at - 4),
                (x + 1 < width).then(|| at + 4),
                (y > 0).then(|| at - width * 4),
                (y + 1 < height).then(|| at + width * 4),
            ];
            if let Some(from) = neighbours
                .into_iter()
                .flatten()
                .find(|&from| data[from + 3] != 0)
            {
                data.copy_within(from..from + 3, at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_indexed_picture_is_embedded() {
        let index: Value = serde_json::from_slice(asset("art/index.json").unwrap()).unwrap();
        assert_eq!(index["images"].as_object().unwrap().len(), INDEX.len());
        for info in INDEX.values() {
            assert!(info.frames >= 1, "{}", info.name);
            assert!(info.size.min_element() > 0.0, "{}", info.name);
        }
    }

    #[test]
    fn frames_run_left_to_right_then_down() {
        let info = ArtInfo {
            frames: 5,
            columns: 2,
            texels: Vec2::new(20.0, 30.0),
            ..default()
        };
        assert_eq!(info.cell(0), Rect::new(0.0, 0.0, 10.0, 10.0));
        assert_eq!(info.cell(3), Rect::new(10.0, 10.0, 20.0, 20.0));
        assert_eq!(info.cell(99), Rect::new(0.0, 20.0, 10.0, 30.0));
    }

    #[test]
    fn mipmaps_keep_colour_next_to_clear_texels() {
        // One red texel, three clear black ones.
        let mut image = Image::new(
            bevy::render::render_resource::Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            [[255, 0, 0, 255], [0; 4], [0; 4], [0; 4]].concat(),
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::all(),
        );
        add_mipmaps(&mut image);
        assert_eq!(image.texture_descriptor.mip_level_count, 2);
        assert_eq!(&image.data.unwrap()[16..], &[255, 0, 0, 64]);
    }
}
