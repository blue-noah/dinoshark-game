//! I disegni SVG diventano immagini quando vengono caricati, con resvg: gli stessi file servono
//! al desktop e al browser, e nel repository c'è solo il disegno originale (ADR 0009).
//!
//! Diventano pixel art (ADR 0011): ogni disegno dichiara con `width` e `height` quanti pixel
//! misura sullo schermo a bassa risoluzione, i bordi restano netti, i colori si riducono a 16
//! livelli per canale e le trasparenze sfumate diventano una retinatura.

use std::{fmt, io};

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::image::{Image, ImageSampler};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, ShapeRendering, Tree};

/// Livelli per canale di colore: 16, come le console a 16 bit con poca memoria per i colori.
pub const COLOR_LEVELS: u8 = 16;

/// La matrice di Bayer 4×4: le soglie della retinatura ordinata, da 0 a 15.
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Perché un disegno non è diventato un'immagine.
#[derive(Debug)]
pub enum SvgError {
    Io(io::Error),
    Svg(resvg::usvg::Error),
}

impl fmt::Display for SvgError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "disegno non leggibile: {error}"),
            Self::Svg(error) => write!(formatter, "disegno SVG non valido: {error}"),
        }
    }
}

impl std::error::Error for SvgError {}

/// Carica i file `.svg` come immagini.
#[derive(Default, TypePath)]
pub struct SvgLoader;

impl AssetLoader for SvgLoader {
    type Asset = Image;
    type Settings = ();
    type Error = SvgError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Image, SvgError> {
        let mut bytes = Vec::new();
        let read = reader.read_to_end(&mut bytes).await.map_err(SvgError::Io);
        read.and_then(|_| rasterize(&bytes))
    }

    fn extensions(&self) -> &[&str] {
        &["svg"]
    }
}

/// Disegna un SVG in pixel art, grande quanto dichiarano `width` e `height`.
///
/// # Errors
///
/// [`SvgError::Svg`] se il testo non è un SVG valido.
pub fn rasterize(svg: &[u8]) -> Result<Image, SvgError> {
    let options = Options {
        shape_rendering: ShapeRendering::CrispEdges,
        ..Options::default()
    };
    let tree = Tree::from_data(svg, &options).map_err(SvgError::Svg);
    tree.map(|tree| draw(&tree))
}

/// Un pixel ridotto alla tavolozza: colore a [`COLOR_LEVELS`] livelli, trasparenza tutto o niente
/// secondo la soglia di Bayer del punto `(x, y)`.
#[must_use]
pub fn pixelate([red, green, blue, alpha]: [u8; 4], x: u32, y: u32) -> [u8; 4] {
    let threshold = BAYER[(y % 4) as usize][(x % 4) as usize];
    // L'opacità a 16 gradini, confrontata con la soglia: 0 è sempre vuoto, 255 sempre pieno.
    let visible = u32::from(alpha) * 16 > u32::from(threshold) * 255 + 127;
    if !visible {
        return [0, 0, 0, 0];
    }
    [level(red), level(green), level(blue), 255]
}

/// Il livello più vicino tra i [`COLOR_LEVELS`] di un canale.
#[must_use]
pub fn level(channel: u8) -> u8 {
    let step = 255 / u16::from(COLOR_LEVELS - 1);
    let rounded = (u16::from(channel) + step / 2) / step * step;
    u8::try_from(rounded).unwrap_or(u8::MAX)
}

fn draw(tree: &Tree) -> Image {
    let size = tree.size();
    // usvg garantisce dimensioni positive e finite: l'arrotondamento in su dà almeno un pixel.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (width, height) = (size.width().ceil() as u32, size.height().ceil() as u32);
    let mut pixmap = Pixmap::new(width, height).expect("dimensioni positive");
    resvg::render(tree, Transform::identity(), &mut pixmap.as_mut());
    let data = pixmap
        .pixels()
        .iter()
        .zip(0..)
        .flat_map(|(pixel, index)| {
            let color = pixel.demultiply();
            let rgba = [color.red(), color.green(), color.blue(), color.alpha()];
            pixelate(rgba, index % width, index / width)
        })
        .collect();
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

/// Registra il caricamento dei disegni.
pub struct SvgAssetPlugin;

impl Plugin for SvgAssetPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset_loader::<SvgLoader>();
    }
}

#[cfg(test)]
mod tests;
