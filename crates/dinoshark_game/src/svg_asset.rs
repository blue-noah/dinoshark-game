//! I disegni SVG diventano immagini quando vengono caricati, con resvg: gli stessi file servono
//! al desktop e al browser, e nel repository c'è solo il disegno originale (ADR 0009).

use std::{fmt, io};

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext, RenderAssetUsages};
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Resolvers, Tree};
use serde::{Deserialize, Serialize};

/// Pixel per unità del `viewBox`: i disegni usano 128 unità per casella, quindi una casella
/// diventa 256 pixel, nitida anche a schermo intero.
pub const PIXELS_PER_UNIT: f32 = 2.0;
/// I disegni sfumati non hanno bisogno di dettagli: metà dei pixel, che si caricano prima.
pub const BLURRED_PIXELS_PER_UNIT: f32 = 1.0;

/// Come caricare un disegno: quanto sfumarlo, in unità del `viewBox`. Lo sfumato si ripete ai lati,
/// come i piani dello sfondo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct SvgSettings {
    pub blur: u8,
    /// Dà volume al disegno: i bordi verso la luce, in alto a sinistra, si schiariscono e quelli
    /// opposti si scuriscono, come un oggetto imbottito.
    pub volume: bool,
}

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
    type Settings = SvgSettings;
    type Error = SvgError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        settings: &SvgSettings,
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Image, SvgError> {
        let mut bytes = Vec::new();
        let read = reader.read_to_end(&mut bytes).await.map_err(SvgError::Io);
        read.and_then(|_| {
            if settings.volume {
                rasterize_with_volume(&bytes)
            } else if settings.blur == 0 {
                rasterize(&bytes, PIXELS_PER_UNIT)
            } else {
                rasterize_blurred(&bytes, settings.blur)
            }
        })
    }

    fn extensions(&self) -> &[&str] {
        &["svg"]
    }
}

/// Legge un SVG con le opzioni di base: niente immagini esterne né caratteri.
fn parse(svg: &[u8]) -> Result<Tree, SvgError> {
    Tree::from_data(svg, &Options::default(), &Resolvers::default()).map_err(SvgError::Svg)
}

/// Disegna un SVG in un'immagine, `scale` pixel per unità del `viewBox`.
///
/// # Errors
///
/// [`SvgError::Svg`] se il testo non è un SVG valido.
pub fn rasterize(svg: &[u8], scale: f32) -> Result<Image, SvgError> {
    let tree = parse(svg);
    tree.map(|tree| image(&draw(&tree, scale)))
}

/// Disegna un SVG sfumato di `blur` unità, a [`BLURRED_PIXELS_PER_UNIT`].
///
/// # Errors
///
/// [`SvgError::Svg`] se il testo non è un SVG valido.
pub fn rasterize_blurred(svg: &[u8], blur: u8) -> Result<Image, SvgError> {
    let tree = parse(svg);
    tree.map(|tree| {
        let mut pixmap = draw(&tree, BLURRED_PIXELS_PER_UNIT);
        let (width, height) = (pixmap.width() as usize, pixmap.height() as usize);
        box_blur::<4>(pixmap.data_mut(), (width, height), usize::from(blur), true);
        image(&pixmap)
    })
}

/// Quanto è largo il bordo in rilievo, in pixel, e quanto si schiarisce e si scurisce.
pub const VOLUME_RADIUS: usize = 12;
pub const VOLUME_STRENGTH: f32 = 0.55;

/// Disegna un SVG a [`PIXELS_PER_UNIT`] con il volume.
///
/// # Errors
///
/// [`SvgError::Svg`] se il testo non è un SVG valido.
pub fn rasterize_with_volume(svg: &[u8]) -> Result<Image, SvgError> {
    let tree = parse(svg);
    tree.map(|tree| {
        let mut pixmap = draw(&tree, PIXELS_PER_UNIT);
        let size = (pixmap.width() as usize, pixmap.height() as usize);
        add_volume(pixmap.data_mut(), size);
        image(&pixmap)
    })
}

/// Il rilievo nasce dalla sagoma: la trasparenza sfumata fa da altezza, e la luce arriva da in
/// alto a sinistra. Dove la sagoma sale verso la luce il colore va verso il bianco, dove scende
/// verso il buio si scurisce; dentro, lontano dai bordi, resta com'è. I pixel sono RGBA
/// premoltiplicati.
pub fn add_volume(data: &mut [u8], (width, height): (usize, usize)) {
    let mut relief: Vec<u8> = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| pixel[3])
        .collect();
    box_blur::<1>(&mut relief, (width, height), VOLUME_RADIUS, false);
    let at = |x: usize, y: usize| f32::from(relief[y * width + x]);
    // Luce da in alto a sinistra: diagonale, nella direzione delle x e delle y che crescono.
    let light = std::f32::consts::FRAC_1_SQRT_2;
    #[allow(clippy::cast_precision_loss)]
    let scale = VOLUME_RADIUS as f32 / 255.0 * VOLUME_STRENGTH;
    for y in 0..height {
        for x in 0..width {
            let dx = at((x + 1).min(width - 1), y) - at(x.saturating_sub(1), y);
            let dy = at(x, (y + 1).min(height - 1)) - at(x, y.saturating_sub(1));
            let lit = ((dx + dy) * light * scale).clamp(-1.0, 1.0);
            let pixel = &mut data[(y * width + x) * 4..][..4];
            let alpha = f32::from(pixel[3]);
            for channel in &mut pixel[..3] {
                let value = f32::from(*channel);
                let shaded = if lit > 0.0 {
                    value + (alpha - value) * lit
                } else {
                    value * (1.0 + lit)
                };
                // Premoltiplicato: il colore non supera mai la trasparenza.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let shaded = shaded.round().clamp(0.0, alpha) as u8;
                *channel = shaded;
            }
        }
    }
}

/// Tre passate di media mobile larga `2 * radius + 1` pixel, in orizzontale e in verticale: quasi
/// una sfocatura gaussiana. Con `wrap` in orizzontale l'immagine si ripete, come i piani dello
/// sfondo; altrimenti, e sempre in verticale, i bordi si allungano. `N` è il numero di canali per
/// pixel: i pixel RGBA sono premoltiplicati, quindi i bordi trasparenti non si scuriscono.
pub fn box_blur<const N: usize>(
    data: &mut [u8],
    (width, height): (usize, usize),
    radius: usize,
    wrap: bool,
) {
    let mut line = Vec::new();
    for _ in 0..3 {
        for row in 0..height {
            blur_line::<N>(data, (row * width * N, N, width), radius, wrap, &mut line);
        }
        for column in 0..width {
            blur_line::<N>(
                data,
                (column * N, width * N, height),
                radius,
                false,
                &mut line,
            );
        }
    }
}

/// Media mobile lungo una riga o una colonna: `(inizio, passo, lunghezza)` in byte e pixel.
/// La riga viene copiata con `radius` pixel in più per parte, ripetuti o allungati, così la media
/// scorre senza controlli sui bordi.
fn blur_line<const N: usize>(
    data: &mut [u8],
    (start, stride, length): (usize, usize, usize),
    radius: usize,
    wrap: bool,
    line: &mut Vec<[u32; N]>,
) {
    let pixel = |index: usize| {
        let at = start + index * stride;
        std::array::from_fn::<u32, N, _>(|channel| u32::from(data[at + channel]))
    };
    let (first, last) = (pixel(0), pixel(length - 1));
    line.clear();
    line.extend((0..radius).map(|index| {
        if wrap {
            pixel((length - radius % length + index) % length)
        } else {
            first
        }
    }));
    line.extend((0..length).map(pixel));
    line.extend((0..=radius).map(|index| if wrap { pixel(index % length) } else { last }));
    let window = u32::try_from(2 * radius + 1).unwrap_or(u32::MAX);
    let mut sum = [0u32; N];
    for pixel in &line[..=2 * radius] {
        for channel in 0..N {
            sum[channel] += pixel[channel];
        }
    }
    for index in 0..length {
        let (entering, leaving) = (line[index + 2 * radius + 1], line[index]);
        let at = start + index * stride;
        for channel in 0..N {
            // La media di valori da 0 a 255 sta in un byte.
            #[allow(clippy::cast_possible_truncation)]
            let mean = (sum[channel] / window) as u8;
            data[at + channel] = mean;
            sum[channel] = sum[channel] + entering[channel] - leaving[channel];
        }
    }
}

fn draw(tree: &Tree, scale: f32) -> Pixmap {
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
    pixmap
}

fn image(pixmap: &Pixmap) -> Image {
    let (width, height) = (pixmap.width(), pixmap.height());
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
        // Una volta sulla GPU i pixel non servono più: nessuno li rilegge, e tenerne una copia
        // costerebbe decine di MiB, troppi su un telefono.
        RenderAssetUsages::RENDER_WORLD,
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
