//! Pictures from `assets/art`, described by `assets/art/index.json`.
//!
//! Files are decoded in the background the first time they are needed. All of them together would take
//! more than a gigabyte, so those that were not used for the longest time are dropped.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageSampler, ImageSamplerDescriptor},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    sprite::Anchor,
    tasks::{AsyncComputeTaskPool, Task, block_on, poll_once},
};
use image::{ColorType, DynamicImage, ImageDecoder, ImageResult, codecs::png::PngDecoder};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::VecDeque, io::Cursor, sync::LazyLock};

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

    /// Texels per stage pixel.
    fn density(&self) -> f32 {
        self.cell(0).width() / self.size.x.max(f32::EPSILON)
    }

    /// Of the decoded picture with its smaller versions.
    fn bytes_in_memory(&self) -> usize {
        let bytes = (self.texels.x * self.texels.y) as usize * 4;
        if self.has_smaller_versions() {
            bytes + bytes / 3
        } else {
            bytes
        }
    }

    /// The largest obstacles have fewer texels than any window has pixels.
    fn has_smaller_versions(&self) -> bool {
        self.density() >= 1.0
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

#[cfg(test)]
pub fn names() -> impl Iterator<Item = &'static str> {
    INDEX.keys().map(String::as_str)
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

struct Stored {
    handle: Handle<Image>,
    bytes: usize,
    last_visit: u32,
}

/// What pictures may take. That is enough for a flight, so that little has to be decoded again for
/// the next one. What the present screen needs is kept in any case.
const MOST_BYTES: usize = 200 << 20;
/// Being decoded or waiting for the GPU at the same time. Each picture is in memory twice then.
const BYTES_AT_ONCE: usize = 16 << 20;
/// Handed to the GPU in one frame, so that loading during a flight does not make it stutter.
const BYTES_PER_FRAME: usize = 24 << 20;

/// The pictures in memory.
#[derive(Resource, Default)]
pub struct ArtStore {
    stored: HashMap<&'static str, Stored>,
    /// To be decoded, the most urgent first.
    waiting: VecDeque<(&'static ArtInfo, Handle<Image>)>,
    tasks: Vec<Loading>,
    visit: u32,
    immediate: bool,
}

struct Loading {
    info: &'static ArtInfo,
    handle: Handle<Image>,
    task: Task<Option<Image>>,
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

    /// The texture of a picture. Loads it if needed, before all that was only prefetched; nothing is
    /// drawn until it is there.
    pub fn texture(&mut self, info: &'static ArtInfo, images: &mut Assets<Image>) -> Handle<Image> {
        let handle = self.request(info, images);
        let place = self.waiting.iter().position(|(w, _)| w.name == info.name);
        if let Some(wanted) = place.and_then(|index| self.waiting.remove(index)) {
            self.waiting.push_front(wanted);
        }
        handle
    }

    fn request(&mut self, info: &'static ArtInfo, images: &mut Assets<Image>) -> Handle<Image> {
        let visit = self.visit;
        if let Some(stored) = self.stored.get_mut(info.name.as_str()) {
            stored.last_visit = visit;
            return stored.handle.clone();
        }
        let handle = if self.immediate {
            decode(info).map_or_else(Handle::default, |image| images.add(image))
        } else {
            let handle = images.reserve_handle();
            self.waiting.push_back((info, handle.clone()));
            handle
        };
        self.stored.insert(
            &info.name,
            Stored {
                handle: handle.clone(),
                bytes: info.bytes_in_memory(),
                last_visit: visit,
            },
        );
        handle
    }

    /// Loads everything whose name starts with one of `prefixes`, e.g. `"effects/"`.
    pub fn prefetch(&mut self, prefixes: &[&str], images: &mut Assets<Image>) {
        for (name, info) in INDEX.iter() {
            if prefixes.iter().any(|prefix| name.starts_with(prefix)) {
                self.request(info, images);
            }
        }
    }

    /// The present screen can do without these, if their place is needed.
    pub fn release(&mut self, prefixes: &[&str]) {
        for (name, stored) in &mut self.stored {
            if prefixes.iter().any(|prefix| name.starts_with(prefix)) {
                stored.last_visit = 0;
            }
        }
    }

    /// The first screen has no transition to hide behind, so what it shows can't wait its turn.
    fn hurry(&mut self, info: &ArtInfo, images: &mut Assets<Image>) {
        if self.visit > 1 {
            return;
        }
        let waiting = self.waiting.iter();
        if let Some(index) = waiting
            .map(|(info, _)| &info.name)
            .position(|n| *n == info.name)
            && let Some((info, handle)) = self.waiting.remove(index)
        {
            insert(images, &handle, decode(info));
        }
    }

    fn start_decoding(&mut self) {
        let mut bytes: usize = (self.tasks.iter())
            .map(|task| task.info.bytes_in_memory())
            .sum();
        while bytes < BYTES_AT_ONCE
            && let Some((info, handle)) = self.waiting.pop_front()
        {
            bytes += info.bytes_in_memory();
            let task = AsyncComputeTaskPool::get().spawn(async move { decode(info) });
            self.tasks.push(Loading { info, handle, task });
        }
    }

    /// Forgets the oldest pictures until the rest fits.
    fn make_room(&mut self) {
        let mut total: usize = self.stored.values().map(|stored| stored.bytes).sum();
        while total > MOST_BYTES {
            let spare = self.stored.iter().filter(|(name, stored)| {
                // Windows can open at any time. The title belongs to the main menu.
                !(name.starts_with("ui/") && **name != "ui/title.png")
                    && stored.last_visit < self.visit
                    && !is_shown(&stored.handle)
            });
            let Some((&name, _)) = spare.min_by_key(|(_, stored)| stored.last_visit) else {
                return;
            };
            if let Some(stored) = self.stored.remove(name) {
                total -= stored.bytes;
            }
            self.waiting.retain(|(info, _)| info.name != name);
            self.tasks.retain(|task| task.info.name != name);
        }
    }

    /// Nothing is being decoded.
    pub fn is_ready(&self) -> bool {
        self.pending() == 0
    }

    /// How many pictures are still being decoded.
    pub fn pending(&self) -> usize {
        self.waiting.len() + self.tasks.len()
    }

    /// Called for every new screen.
    pub(super) fn next_visit(&mut self) {
        self.visit += 1;
    }
}

/// Does anything besides the store hold the picture?
fn is_shown(handle: &Handle<Image>) -> bool {
    matches!(handle, Handle::Strong(strong) if std::sync::Arc::strong_count(strong) > 1)
}

fn insert(images: &mut Assets<Image>, handle: &Handle<Image>, image: Option<Image>) {
    if let Some(image) = image
        && let Err(error) = images.insert(handle.id(), image)
    {
        warn!("a picture was dropped before it was decoded: {error}");
    }
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ArtStore>()
        .add_systems(
            PostUpdate,
            (draw, make_room, decode_in_background)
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

fn decode_in_background(mut store: ResMut<ArtStore>, mut images: ResMut<Assets<Image>>) {
    let mut bytes = 0;
    store.tasks.retain_mut(|Loading { handle, task, .. }| {
        if bytes >= BYTES_PER_FRAME {
            return true;
        }
        let Some(image) = block_on(poll_once(task)) else {
            return true;
        };
        let data = image.as_ref().and_then(|image| image.data.as_ref());
        bytes += data.map_or(0, Vec::len);
        insert(&mut images, handle, image);
        false
    });
    store.start_decoding();
}

fn make_room(mut store: ResMut<ArtStore>) {
    store.make_room();
}

fn draw(
    mut store: ResMut<ArtStore>,
    mut images: ResMut<Assets<Image>>,
    mut pictures: Query<(&Picture, &mut Sprite, &mut Anchor), Changed<Picture>>,
) {
    for (picture, mut sprite, mut anchor) in &mut pictures {
        let handle = store.texture(picture.info, &mut images);
        store.hurry(picture.info, &mut images);
        (*sprite, *anchor) = picture.sprite(handle);
    }
}

fn decode(info: &'static ArtInfo) -> Option<Image> {
    let (data, [width, height]) = read_png(info.bytes)
        .inspect_err(|error| error!("{}: {error}", info.name))
        .ok()?;
    Some(prepare(data, width, height, info.has_smaller_versions()))
}

/// RGBA, with room for smaller versions: pictures can be so large that each copy counts.
fn read_png(bytes: &[u8]) -> ImageResult<(Vec<u8>, [u32; 2])> {
    let decoder = PngDecoder::new(Cursor::new(bytes))?;
    let size: [u32; 2] = decoder.dimensions().into();
    let length = size[0] as usize * size[1] as usize * 4;
    let mut data = Vec::with_capacity(length + length / 3 + 64);
    if decoder.color_type() == ColorType::Rgba8 {
        data.resize(length, 0);
        decoder.read_image(&mut data)?;
    } else {
        data.extend(DynamicImage::from_decoder(decoder)?.into_rgba8().into_raw());
    }
    Ok((data, size))
}

/// Adds smaller versions, because most pictures are drawn well below their size, and gives clear
/// texels a colour.
///
/// Colours are averaged by opacity, and clear texels take their neighbours' colour; otherwise the
/// black in them shows as a dark rim.
fn prepare(mut data: Vec<u8>, width: u32, height: u32, smaller_versions: bool) -> Image {
    let size = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let (mut width, mut height) = (width as usize, height as usize);
    fill_rim(&mut data, width, height);
    let mut start = 0;
    let mut levels = 1;
    while smaller_versions && (width > 1 || height > 1) {
        let end = data.len();
        let (next_width, next_height) = ((width / 2).max(1), (height / 2).max(1));
        for y in 0..next_height {
            for x in 0..next_width {
                let mut colour = [0_u32; 3];
                let mut alpha = 0_u32;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let sx = (x * 2 + dx).min(width - 1);
                    let sy = (y * 2 + dy).min(height - 1);
                    let texel = &data[start + (sy * width + sx) * 4..][..4];
                    let weight = u32::from(texel[3]);
                    alpha += weight;
                    for (sum, value) in colour.iter_mut().zip(texel) {
                        *sum += u32::from(*value) * weight;
                    }
                }
                let half = alpha / 2;
                let [red, green, blue] = colour.map(|sum| ((sum + half) / alpha.max(1)) as u8);
                data.extend([red, green, blue, ((alpha + 2) / 4) as u8]);
            }
        }
        fill_rim(&mut data[end..], next_width, next_height);
        (width, height, start) = (next_width, next_height, end);
        levels += 1;
    }
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(data);
    image.texture_descriptor.mip_level_count = levels;
    let mut sampler = ImageSamplerDescriptor::linear();
    // Slightly thinned-out strokes look better than a blur between two levels.
    sampler.lod_max_clamp = levels as f32;
    image.sampler = ImageSampler::Descriptor(sampler);
    image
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
        let texels = [[255, 0, 0, 255], [0; 4], [0; 4], [0; 4]].concat();
        let image = prepare(texels, 2, 2, true);
        assert_eq!(image.texture_descriptor.mip_level_count, 2);
        assert_eq!(&image.data.unwrap()[16..], &[255, 0, 0, 64]);
    }

    #[test]
    fn what_is_shown_is_decoded_before_what_was_prefetched() {
        let (mut store, mut images) = (ArtStore::default(), Assets::default());
        store.prefetch(&["clouds/", "sky/"], &mut images);
        let last = store.waiting.back().unwrap().0;
        let pending = store.pending();
        store.texture(last, &mut images);
        assert_eq!(store.waiting.front().unwrap().0.name, last.name);
        assert_eq!(store.pending(), pending);
    }
}
