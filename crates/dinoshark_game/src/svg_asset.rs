//! I disegni SVG diventano immagini quando vengono caricati, con resvg: gli stessi file servono
//! al desktop e al browser, e nel repository c'è solo il disegno originale (ADR 0009).

use std::{fmt, io};

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};

/// Pixel per unità del `viewBox`: i disegni usano 128 unità per casella, quindi una casella
/// diventa 256 pixel, nitida anche a schermo intero.
pub const PIXELS_PER_UNIT: f32 = 2.0;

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
        read.and_then(|_| rasterize(&bytes, PIXELS_PER_UNIT))
    }

    fn extensions(&self) -> &[&str] {
        &["svg"]
    }
}

/// Disegna un SVG in un'immagine, `scale` pixel per unità del `viewBox`.
///
/// # Errors
///
/// [`SvgError::Svg`] se il testo non è un SVG valido.
pub fn rasterize(svg: &[u8], scale: f32) -> Result<Image, SvgError> {
    let tree = Tree::from_data(svg, &Options::default()).map_err(SvgError::Svg);
    tree.map(|tree| draw(&tree, scale))
}

fn draw(tree: &Tree, scale: f32) -> Image {
    let size = tree.size();
    // usvg garantisce dimensioni positive e finite: l'arrotondamento in su dà almeno un pixel.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (width, height) = (
        (size.width() * scale).ceil() as u32,
        (size.height() * scale).ceil() as u32,
    );
    let mut pixmap = Pixmap::new(width, height).expect("dimensioni positive");
    resvg::render(
        tree,
        Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let data = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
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
