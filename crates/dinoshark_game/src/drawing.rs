//! Da dove arriva ogni disegno. Il gioco nomina sempre il file SVG: sul desktop lo converte al
//! caricamento, sul web chiede il PNG che la build ha già preparato (ADR 0049).

use std::{fmt, io};

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use serde::{Deserialize, Serialize};

/// Pixel per unità del `viewBox`: i disegni usano 128 unità per casella, quindi una casella
/// diventa 256 pixel, nitida anche a schermo intero.
pub const PIXELS_PER_UNIT: f32 = 2.0;
/// I disegni sfumati non hanno bisogno di dettagli: metà dei pixel, che si caricano prima.
pub const BLURRED_PIXELS_PER_UNIT: f32 = 1.0;

/// Quanti pixel diventa un'unità di un disegno sfumato di `blur`.
#[must_use]
pub fn pixels_per_unit(blur: u8) -> f32 {
    if blur == 0 {
        PIXELS_PER_UNIT
    } else {
        BLURRED_PIXELS_PER_UNIT
    }
}

/// Come preparare un disegno: quanto sfumarlo, in unità del `viewBox`. Lo sfumato si ripete ai
/// lati, come i piani dello sfondo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SvgSettings {
    pub blur: u8,
    /// Dà volume al disegno: i bordi verso la luce, in alto a sinistra, si schiariscono e quelli
    /// opposti si scuriscono, come un oggetto imbottito.
    pub volume: bool,
}

/// Il PNG preparato dalla build web per il disegno `path`.
#[must_use]
pub fn baked_path(path: &str) -> String {
    format!("{}.png", path.trim_end_matches(".svg"))
}

/// Chiede il disegno `path`, un file SVG dentro `assets`.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn load(assets: &AssetServer, path: String, settings: SvgSettings) -> Handle<Image> {
    assets
        .load_builder()
        .with_settings(move |chosen: &mut SvgSettings| *chosen = settings)
        .load(path)
}

/// Chiede il disegno `path`: le impostazioni sono già nel PNG.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn load(assets: &AssetServer, path: String, _settings: SvgSettings) -> Handle<Image> {
    assets.load(baked_path(&path))
}

/// L'immagine per la GPU, da pixel RGBA non premoltiplicati.
#[must_use]
pub fn image((width, height): (u32, u32), pixels: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        // Una volta sulla GPU i pixel non servono più: nessuno li rilegge, e tenerne una copia
        // costerebbe decine di MiB, troppi su un telefono.
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Perché un PNG non è diventato un'immagine.
#[derive(Debug)]
pub enum PngError {
    Io(io::Error),
    Png(png::DecodingError),
    /// La build scrive solo RGBA a 8 bit.
    Format,
}

impl fmt::Display for PngError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "disegno non leggibile: {error}"),
            Self::Png(error) => write!(formatter, "PNG non valido: {error}"),
            Self::Format => write!(formatter, "il PNG non è RGBA a 8 bit"),
        }
    }
}

impl std::error::Error for PngError {}

/// Legge un PNG scritto da [`encode_png`].
///
/// # Errors
///
/// [`PngError`] se i byte non sono un PNG valido o non è RGBA a 8 bit.
pub fn decode_png(bytes: &[u8]) -> Result<Image, PngError> {
    let mut reader = png::Decoder::new(io::Cursor::new(bytes))
        .read_info()
        .map_err(PngError::Png)?;
    let info = reader.info();
    if (info.color_type, info.bit_depth) != (png::ColorType::Rgba, png::BitDepth::Eight) {
        return Err(PngError::Format);
    }
    let size = (info.width, info.height);
    let mut pixels = vec![0; 4 * info.width as usize * info.height as usize];
    reader.next_frame(&mut pixels).map_err(PngError::Png)?;
    Ok(image(size, pixels))
}

/// Scrive pixel RGBA in un PNG, il più piccolo possibile.
///
/// # Errors
///
/// [`png::EncodingError`] se la misura è vuota o i pixel non sono tanti quanti ne chiede.
pub fn encode_png(
    (width, height): (u32, u32),
    pixels: &[u8],
) -> Result<Vec<u8>, png::EncodingError> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    let written = encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(pixels));
    written.map(|()| bytes)
}

/// Carica i disegni già pronti della build web.
#[derive(Default, TypePath)]
pub struct PngLoader;

impl AssetLoader for PngLoader {
    type Asset = Image;
    type Settings = ();
    type Error = PngError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        (): &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Image, PngError> {
        let mut bytes = Vec::new();
        let read = reader.read_to_end(&mut bytes).await.map_err(PngError::Io);
        read.and_then(|_| decode_png(&bytes))
    }

    fn extensions(&self) -> &[&str] {
        &["png"]
    }
}

/// Registra il caricamento dei disegni: gli SVG sul desktop, i PNG pronti sul web.
pub struct DrawingPlugin;

impl Plugin for DrawingPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(not(target_arch = "wasm32"))]
        app.init_asset_loader::<crate::svg_asset::SvgLoader>();
        #[cfg(target_arch = "wasm32")]
        app.init_asset_loader::<PngLoader>();
    }
}

#[cfg(test)]
mod tests;
