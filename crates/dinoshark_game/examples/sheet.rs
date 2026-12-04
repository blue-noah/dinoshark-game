//! Un foglio con i disegni in pixel art, ingranditi a pixel netti: serve a guardarli da vicino.
//!
//! `cargo run -p dinoshark_game --example sheet -- <ingrandimento> <file.png> <disegno.svg>...`

use resvg::tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let zoom: u32 = arguments.first().and_then(|s| s.parse().ok()).unwrap_or(8);
    let output = arguments.get(1).map_or("foglio.png", String::as_str);
    let drawings: Vec<Pixmap> = arguments
        .iter()
        .skip(2)
        .map(|path| {
            let svg = std::fs::read(path).expect("disegno leggibile");
            let image = dinoshark_game::svg_asset::rasterize(&svg).expect("SVG valido");
            let mut pixmap = Pixmap::new(image.width(), image.height()).expect("misura");
            let data = image.data.expect("pixel");
            for (pixel, rgba) in pixmap.pixels_mut().iter_mut().zip(data.chunks_exact(4)) {
                let color =
                    resvg::tiny_skia::ColorU8::from_rgba(rgba[0], rgba[1], rgba[2], rgba[3]);
                *pixel = color.premultiply();
            }
            pixmap
        })
        .collect();
    let gap = 4;
    let width = drawings.iter().map(|d| d.width() + gap).sum::<u32>() + gap;
    let height = drawings.iter().map(Pixmap::height).max().unwrap_or(1) + 2 * gap;
    let mut sheet = Pixmap::new(width * zoom, height * zoom).expect("misura");
    sheet.fill(resvg::tiny_skia::Color::from_rgba8(120, 170, 220, 255));
    let paint = PixmapPaint {
        quality: FilterQuality::Nearest,
        ..PixmapPaint::default()
    };
    let mut x = gap;
    for drawing in &drawings {
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_wrap)]
        let transform = Transform::from_scale(zoom as f32, zoom as f32);
        #[allow(clippy::cast_possible_wrap)]
        sheet.draw_pixmap(
            x as i32,
            gap as i32,
            drawing.as_ref(),
            &paint,
            transform,
            None,
        );
        x += drawing.width() + gap;
    }
    sheet.save_png(output).expect("PNG salvato");
    println!("{output}");
}
