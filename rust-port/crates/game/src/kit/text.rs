//! Text in stage pixels that stays sharp at any window size.
use bevy::{
    prelude::*,
    sprite::Anchor,
    text::{FontSource, LineHeight, TextBounds},
};
use serde::Deserialize;

use super::stage::{Canvas, rel};

/// The typefaces in `assets/fonts`. The names are those of the art index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Font {
    /// Anton: headings and buttons.
    Head,
    /// Barlow Condensed SemiBold: everything else.
    #[default]
    Ui,
    UiMedium,
    UiBold,
    /// Patrick Hand
    Hand,
    /// Gochi Hand
    Note,
    /// Courier Prime
    Type,
    /// Archivo Black
    Black,
    /// GFS Didot
    Omega,
    /// Seven segments: digits, `-` and `.`
    Lcd,
    Lcd14,
}

const FONT_FILES: [&str; 11] = [
    "Anton-Regular.ttf",
    "BarlowCondensed-SemiBold.ttf",
    "BarlowCondensed-Medium.ttf",
    "BarlowCondensed-Bold.ttf",
    "PatrickHand-Regular.ttf",
    "GochiHand-Regular.ttf",
    "CourierPrime-Bold.ttf",
    "ArchivoBlack-Regular.ttf",
    "GFSDidot-Regular.ttf",
    "DSEG7Classic-Bold.ttf",
    "DSEG14Classic-Bold.ttf",
];

/// Horizontal position of the text relative to the entity, or within a [`TextBox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Vertical position of the text relative to the entity, or within a [`TextBox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Valign {
    Top,
    #[default]
    Middle,
    Bottom,
}

/// A text field of the art index.
#[derive(Clone, Debug, Deserialize)]
pub struct TextBox {
    /// x, y, width and height, relative to the picture's anchor.
    pub rect: [f32; 4],
    #[serde(default)]
    pub font: Font,
    pub size: f32,
    pub color: String,
    #[serde(default)]
    pub align: Align,
    #[serde(default)]
    pub valign: Valign,
    #[serde(default)]
    pub outline: Option<String>,
}

/// A line or paragraph of text. Change it at any time.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Transform, Visibility)]
pub struct Label {
    pub text: String,
    pub font: Font,
    /// Font size in stage pixels.
    pub size: f32,
    pub color: Color,
    pub align: Align,
    pub valign: Valign,
    /// Wrap at this width.
    pub width: Option<f32>,
    /// One stage pixel of this colour around the letters.
    pub outline: Option<Color>,
    /// Multiple of the font size.
    pub line_height: f32,
}

#[allow(dead_code)]
impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            font: Font::Ui,
            size: 16.0,
            color: Color::WHITE,
            align: Align::Left,
            valign: Valign::Middle,
            width: None,
            outline: None,
            line_height: 1.15,
        }
    }

    /// Fills a field of the art index. Spawn the bundle as a child of the picture; z is 1.
    pub fn in_box(field: &TextBox, text: impl Into<String>) -> (Self, Transform) {
        let [x, y, width, height] = field.rect;
        let colour = |hex: &String| Srgba::hex(hex).map_or(Color::WHITE, Color::from);
        let label = Self {
            font: field.font,
            size: field.size,
            color: colour(&field.color),
            align: field.align,
            valign: field.valign,
            width: Some(width),
            outline: field.outline.as_ref().map(colour),
            ..Self::new(text)
        };
        let x = match field.align {
            Align::Left => x,
            Align::Center => x + width / 2.0,
            Align::Right => x + width,
        };
        let y = match field.valign {
            Valign::Top => y,
            Valign::Middle => y + height / 2.0,
            Valign::Bottom => y + height,
        };
        (label, rel(x, y, 1.0))
    }

    pub fn font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = color.into();
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn valign(mut self, valign: Valign) -> Self {
        self.valign = valign;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn outline(mut self, color: impl Into<Color>) -> Self {
        self.outline = Some(color.into());
        self
    }

    /// Changes the text without touching the component when it stays the same.
    pub fn set(this: &mut Mut<Self>, text: impl AsRef<str>) {
        if this.text != text.as_ref() {
            text.as_ref().clone_into(&mut this.text);
        }
    }

    pub fn set_alpha(&mut self, alpha: f32) {
        self.color.set_alpha(alpha);
        if let Some(outline) = &mut self.outline {
            outline.set_alpha(alpha);
        }
    }
}

#[derive(Resource)]
struct Fonts(Vec<Handle<bevy::prelude::Font>>);

/// The entities that hold the glyphs of a [`Label`]: the text, then its outline.
#[derive(Component, Default)]
struct Glyphs(Vec<Entity>);

/// Physical pixels per stage pixel for which text is rasterized. Follows [`Canvas::scale`] once the
/// window has kept its size for a moment, as each size of each font needs its own glyph atlas.
#[derive(Resource, Clone, Copy, PartialEq)]
struct Raster {
    scale: f32,
    scale_factor: f32,
}

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(Raster {
        scale: 0.0,
        scale_factor: 1.0,
    })
    .add_systems(PreStartup, load_fonts)
    .add_systems(
        PostUpdate,
        (settle, typeset)
            .chain()
            .before(bevy::text::Text2dUpdateSystems)
            .before(TransformSystems::Propagate),
    );
}

fn load_fonts(mut commands: Commands, mut fonts: ResMut<Assets<bevy::prelude::Font>>) {
    let load = |file: &&str| {
        let bytes = super::art::asset(&format!("fonts/{file}")).expect("the font is embedded");
        fonts.add(bevy::prelude::Font::from_bytes(bytes.to_vec()))
    };
    commands.insert_resource(Fonts(FONT_FILES.iter().map(load).collect()));
}

fn settle(
    canvas: Res<Canvas>,
    time: Res<Time<Real>>,
    mut raster: ResMut<Raster>,
    mut stable: Local<f32>,
) {
    let wanted = Raster {
        scale: canvas.scale,
        scale_factor: canvas.scale_factor,
    };
    if canvas.is_changed() {
        *stable = 0.0;
    }
    *stable += time.delta_secs();
    if raster.scale == 0.0 || (*stable > 0.15 && *raster != wanted) {
        *raster = wanted;
    }
}

fn typeset(
    mut commands: Commands,
    fonts: Res<Fonts>,
    raster: Res<Raster>,
    mut labels: Query<(Entity, Ref<Label>, Option<&mut Glyphs>)>,
) {
    const AROUND: [(f32, f32); 8] = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (0.7, 0.7),
        (-0.7, 0.7),
        (0.7, -0.7),
        (-0.7, -0.7),
    ];
    // Logical pixels per stage pixel: `Text2d` applies the scale factor itself.
    let zoom = raster.scale / raster.scale_factor;
    for (entity, label, glyphs) in &mut labels {
        if !label.is_changed() && !raster.is_changed() {
            continue;
        }
        let mut made = Glyphs::default();
        let glyphs = match glyphs {
            Some(glyphs) => glyphs.into_inner(),
            None => &mut made,
        };
        let wanted = if label.outline.is_some() { 9 } else { 1 };
        while glyphs.0.len() > wanted {
            if let Some(extra) = glyphs.0.pop() {
                commands.entity(extra).despawn();
            }
        }
        while glyphs.0.len() < wanted {
            glyphs.0.push(commands.spawn(ChildOf(entity)).id());
        }
        let anchor = Anchor(Vec2::new(
            match label.align {
                Align::Left => -0.5,
                Align::Center => 0.0,
                Align::Right => 0.5,
            },
            match label.valign {
                Valign::Top => 0.5,
                Valign::Middle => 0.0,
                Valign::Bottom => -0.5,
            },
        ));
        let layout = TextLayout {
            justify: match label.align {
                Align::Left => Justify::Left,
                Align::Center => Justify::Center,
                Align::Right => Justify::Right,
            },
            linebreak: if label.width.is_some() {
                LineBreak::WordBoundary
            } else {
                LineBreak::NoWrap
            },
        };
        let bounds = TextBounds {
            width: label.width.map(|width| width * zoom),
            height: None,
        };
        for (index, &part) in glyphs.0.iter().enumerate() {
            let (x, y, z, color) = if index == 0 {
                (0.0, 0.0, 0.0, label.color)
            } else {
                let (x, y) = AROUND[index - 1];
                (x, y, -0.01, label.outline.unwrap_or(Color::BLACK))
            };
            commands.entity(part).insert((
                Text2d::new(label.text.clone()),
                TextFont {
                    font: FontSource::Handle(fonts.0[label.font as usize].clone()),
                    font_size: FontSize::Px(label.size * zoom),
                    ..default()
                },
                TextColor(color),
                layout,
                bounds,
                LineHeight::RelativeToFont(label.line_height),
                anchor,
                rel(x, y, z).with_scale(Vec3::splat(1.0 / zoom)),
            ));
        }
        if !made.0.is_empty() {
            commands.entity(entity).insert(made);
        }
    }
}
