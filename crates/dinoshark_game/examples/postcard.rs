//! Una cartolina del livello prototipo a un'ora del giorno, senza finestra né GPU: compone cielo,
//! sole, sfondo, terreno, cibi e dinoshark con le stesse regole del gioco e la salva in PNG.
//!
//! `cargo run -p dinoshark_game --example postcard -- <giornata 0..1> <buio 0..1> <x telecamera> <file.png>`
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "conversioni tra pixel e caselle, sempre piccole e positive"
)]

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use dinoshark_core::Level;
use dinoshark_game::art::food_path;
use dinoshark_game::daylight::{HORIZON_Y, sky, sky_at, sun_color, sun_glitter, sun_position};
use dinoshark_game::parallax::{BEACH, copies, copy_x, layer_tint};
use dinoshark_game::view::{DINOSHARK_SIZE, FOOD_SIZE, TileArt, VIEW_HEIGHT, lit_tint, tiles};
use resvg::tiny_skia::{Pixmap, PixmapPaint, Rect, Transform};
use resvg::usvg::{Options, Tree};

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
const PIXELS_PER_TILE: f32 = HEIGHT as f32 / VIEW_HEIGHT;

struct Postcard {
    canvas: Pixmap,
    camera: Vec2,
    assets: PathBuf,
}

impl Postcard {
    /// Da mondo a pixel: l'angolo in alto a sinistra di un rettangolo.
    fn to_pixels(&self, world: Vec2) -> Vec2 {
        let view_width = WIDTH as f32 / PIXELS_PER_TILE;
        Vec2::new(
            (world.x - self.camera.x + view_width / 2.0) * PIXELS_PER_TILE,
            (self.camera.y + VIEW_HEIGHT / 2.0 - world.y) * PIXELS_PER_TILE,
        )
    }

    /// Disegna un SVG largo e alto `size` caselle, tinto di `tint`, con il centro della base in
    /// `bottom_center`.
    fn draw(&mut self, path: &str, bottom_center: Vec2, size: Vec2, tint: Color) {
        let data = std::fs::read(self.assets.join(path)).expect("disegno leggibile");
        let tree = Tree::from_data(&data, &Options::default()).expect("SVG valido");
        let pixels = size * PIXELS_PER_TILE;
        let mut layer =
            Pixmap::new(pixels.x.ceil() as u32, pixels.y.ceil() as u32).expect("misura");
        let scale = Transform::from_scale(
            pixels.x / tree.size().width(),
            pixels.y / tree.size().height(),
        );
        resvg::render(&tree, scale, &mut layer.as_mut());
        tint_pixels(&mut layer, tint);
        let top_left = self.to_pixels(bottom_center + Vec2::new(-size.x / 2.0, size.y));
        self.canvas.draw_pixmap(
            top_left.x.round() as i32,
            top_left.y.round() as i32,
            layer.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
}

/// Moltiplica i pixel per il colore, come fa Bevy con il colore di uno sprite.
fn tint_pixels(pixmap: &mut Pixmap, tint: Color) {
    let tint = tint.to_srgba();
    for pixel in pixmap.data_mut().chunks_exact_mut(4) {
        pixel[0] = (f32::from(pixel[0]) * tint.red * tint.alpha) as u8;
        pixel[1] = (f32::from(pixel[1]) * tint.green * tint.alpha) as u8;
        pixel[2] = (f32::from(pixel[2]) * tint.blue * tint.alpha) as u8;
        pixel[3] = (f32::from(pixel[3]) * tint.alpha) as u8;
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let number = |index: usize, default: f32| {
        arguments
            .get(index)
            .and_then(|text| text.parse().ok())
            .unwrap_or(default)
    };
    let (progress, darkness, camera_x) = (number(0, 0.0), number(1, 0.0), number(2, 9.0));
    let output = arguments.get(3).map_or("cartolina.png", String::as_str);

    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let text = std::fs::read_to_string(assets.join("levels/prototipo.txt")).expect("livello");
    let level = Level::from_ascii(&text).expect("livello valido");
    let camera = Vec2::new(camera_x, level.height() as f32 / 2.0);
    let mut postcard = Postcard {
        canvas: Pixmap::new(WIDTH, HEIGHT).expect("misura"),
        camera,
        assets,
    };

    // Il cielo, riga per riga.
    let colors = sky(progress, darkness);
    let horizon = (camera.y + VIEW_HEIGHT / 2.0 - HORIZON_Y) / VIEW_HEIGHT;
    for row in 0..HEIGHT {
        let color = sky_at(colors, (row as f32 + 0.5) / HEIGHT as f32, horizon).to_srgba();
        let mut paint = resvg::tiny_skia::Paint::default();
        paint.set_color_rgba8(
            (color.red * 255.0) as u8,
            (color.green * 255.0) as u8,
            (color.blue * 255.0) as u8,
            255,
        );
        let line = Rect::from_xywh(0.0, row as f32, WIDTH as f32, 1.0).expect("riga");
        postcard
            .canvas
            .fill_rect(line, &paint, Transform::identity(), None);
    }

    // Il sole, o la luna di notte.
    let sun = sun_position(progress);
    let sun_tint = sun_color(progress).with_alpha(1.0 - darkness);
    postcard.draw(
        "art/sun.svg",
        Vec2::new(camera.x + sun.x, sun.y - 1.6),
        Vec2::splat(3.2),
        sun_tint,
    );
    if darkness > 0.0 {
        let moon = Vec2::new(camera.x + 3.5, HORIZON_Y + 3.6 - 0.8);
        postcard.draw(
            "art/moon.svg",
            moon,
            Vec2::splat(1.6),
            Color::WHITE.with_alpha(darkness),
        );
    }

    // Lo sfondo dietro al gioco.
    let mut layers: Vec<_> = BEACH.iter().collect();
    layers.sort_by(|a, b| a.z.total_cmp(&b.z));
    let (behind, in_front): (Vec<_>, Vec<_>) = layers.into_iter().partition(|layer| layer.z < 0.0);
    let draw_layer = |postcard: &mut Postcard, layer: &dinoshark_game::parallax::Layer| {
        for copy in 0..copies(layer.size.x) {
            let x = copy_x(camera.x, layer.factor, layer.size.x, copy);
            let tint = layer_tint(layer, progress, darkness);
            postcard.draw(layer.path, Vec2::new(x, layer.bottom), layer.size, tint);
        }
    };
    for &layer in &behind {
        draw_layer(&mut postcard, layer);
        if layer.path.ends_with("sea.svg") {
            let glitter = sun_color(progress).with_alpha(sun_glitter(progress, darkness));
            let bottom = Vec2::new(camera.x + sun.x, HORIZON_Y - 3.2);
            postcard.draw("art/glitter.svg", bottom, Vec2::new(1.8, 3.2), glitter);
        }
    }

    // Il gioco, con la luce del momento.
    let lit = lit_tint(progress, darkness);
    for (center, tile) in tiles(&level) {
        let path = match tile {
            TileArt::Grass => "art/grass.svg",
            TileArt::Dirt => "art/dirt.svg",
            TileArt::Bed => "art/bed.svg",
        };
        postcard.draw(path, center - Vec2::new(0.0, 0.5), Vec2::ONE, lit);
    }
    for (tile, food) in level.foods() {
        let bottom = tile.as_vec2() + Vec2::new(0.5, 0.5 - FOOD_SIZE / 2.0);
        postcard.draw(&food_path(*food), bottom, Vec2::splat(FOOD_SIZE), lit);
    }
    postcard.draw(
        "art/dinoshark.svg",
        Vec2::new(camera.x, 2.0),
        DINOSHARK_SIZE,
        lit,
    );

    for layer in in_front {
        draw_layer(&mut postcard, layer);
    }

    postcard.canvas.save_png(output).expect("PNG salvato");
    println!("{output}");
}
