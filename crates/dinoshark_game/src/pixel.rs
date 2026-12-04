//! Lo schermo a bassa risoluzione, come una console a 16 bit (ADR 0011): la scena si disegna in
//! una tela di circa 240 righe, ogni casella è 24 pixel, e la tela si ingrandisce sullo schermo
//! di un numero intero di volte, a pixel netti. Tutto ciò che si disegna sta sulla griglia dei
//! pixel della tela.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use bevy::window::PrimaryWindow;

use crate::view::{GameCamera, spawn_camera};

/// Pixel della tela per casella.
pub const PIXELS_PER_TILE: f32 = 24.0;
/// Le righe della tela che cerchiamo: lo schermo di una console a 16 bit.
pub const TARGET_ROWS: f32 = 240.0;

/// Lo strato della tela ingrandita, separato dalla scena di gioco.
const SCREEN_LAYER: usize = 1;

/// La tela e di quanto si ingrandisce sullo schermo.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub canvas: UVec2,
    pub zoom: u32,
}

impl Screen {
    /// La tela per una finestra di `window` pixel: l'ingrandimento intero che la porta più vicino
    /// a [`TARGET_ROWS`] righe, e una tela che copre la finestra, con lati pari così che il centro
    /// cada tra due pixel.
    #[must_use]
    pub fn for_window(window: Vec2) -> Self {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let zoom = (window.y / TARGET_ROWS).round().max(1.0) as u32;
        #[allow(clippy::cast_precision_loss)]
        let pixels = window / zoom as f32;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let even = |side: f32| ((side / 2.0).ceil() as u32 * 2).max(2);
        Self {
            canvas: UVec2::new(even(pixels.x), even(pixels.y)),
            zoom,
        }
    }

    /// Quante caselle si vedono in altezza.
    #[must_use]
    pub fn view_height(self) -> f32 {
        #[allow(clippy::cast_precision_loss)]
        let rows = self.canvas.y as f32;
        rows / PIXELS_PER_TILE
    }

    /// Quanto è grande la tela ingrandita sullo schermo.
    #[must_use]
    pub fn on_screen(self) -> Vec2 {
        #[allow(clippy::cast_precision_loss)]
        let zoom = self.zoom as f32;
        self.canvas.as_vec2() * zoom
    }
}

/// Porta una coordinata del mondo sul pixel più vicino della tela.
#[must_use]
pub fn snap(value: f32) -> f32 {
    (value * PIXELS_PER_TILE).round() / PIXELS_PER_TILE
}

/// La tela su cui si disegna la scena.
#[derive(Resource, Debug, Clone)]
pub struct CanvasImage(pub Handle<Image>);

/// Lo sprite della tela ingrandita.
#[derive(Component)]
pub struct Canvas;

/// La telecamera che mostra la tela sullo schermo.
#[derive(Component)]
pub struct ScreenCamera;

/// Disegna la scena in pixel art.
pub struct PixelPlugin;

impl Plugin for PixelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_canvas.after(spawn_camera))
            .add_systems(PostUpdate, fit_screen.before(TransformSystems::Propagate))
            .add_systems(
                PostUpdate,
                snap_to_pixels.after(TransformSystems::Propagate),
            );
    }
}

/// Una tela vuota grande `size`, da usare come destinazione di una telecamera.
#[must_use]
pub fn canvas_image(size: UVec2) -> Image {
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    image
}

fn setup_canvas(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<(Entity, &mut Camera), With<GameCamera>>,
) {
    let screen = Screen::for_window(Vec2::new(1920.0, 1080.0));
    let image = images.add(canvas_image(screen.canvas));
    let (entity, mut game_camera) = camera.into_inner();
    game_camera.order = -1;
    commands
        .entity(entity)
        .insert((RenderTarget::Image(image.clone().into()), Msaa::Off));
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        Msaa::Off,
        ScreenCamera,
        RenderLayers::layer(SCREEN_LAYER),
    ));
    commands.spawn((
        Canvas,
        Sprite {
            image: image.clone(),
            custom_size: Some(screen.on_screen()),
            ..default()
        },
        RenderLayers::layer(SCREEN_LAYER),
    ));
    commands.insert_resource(screen);
    commands.insert_resource(CanvasImage(image));
}

/// Quando la finestra cambia misura, la tela si adatta: nuova misura, nuovo ingrandimento, e la
/// telecamera di gioco mostra tante caselle quante ne stanno.
fn fit_screen(
    window: Single<&Window, With<PrimaryWindow>>,
    mut screen: ResMut<Screen>,
    canvas_image: Res<CanvasImage>,
    mut images: ResMut<Assets<Image>>,
    mut canvas: Single<&mut Sprite, With<Canvas>>,
    mut projection: Single<&mut Projection, With<GameCamera>>,
) {
    let fitted = Screen::for_window(window.size());
    if *screen == fitted {
        return;
    }
    *screen = fitted;
    if let Some(mut image) = images.get_mut(&canvas_image.0) {
        image.resize(Extent3d {
            width: fitted.canvas.x,
            height: fitted.canvas.y,
            depth_or_array_layers: 1,
        });
    }
    canvas.custom_size = Some(fitted.on_screen());
    **projection = game_projection(fitted.view_height());
}

/// La proiezione della telecamera di gioco: `view_height` caselle in altezza.
#[must_use]
pub fn game_projection(view_height: f32) -> Projection {
    Projection::from(OrthographicProjection {
        scaling_mode: ScalingMode::FixedVertical {
            viewport_height: view_height,
        },
        ..OrthographicProjection::default_2d()
    })
}

/// Ogni sprite della scena e la telecamera stanno sulla griglia dei pixel della tela: niente
/// mezzi pixel, che sulla tela piccola diventerebbero righe doppie o mancanti.
/// Ciò che sta sulla tela: gli sprite della scena e la telecamera, non la tela stessa.
type OnCanvas = (Or<(With<Sprite>, With<GameCamera>)>, Without<Canvas>);

fn snap_to_pixels(mut placed: Query<&mut GlobalTransform, OnCanvas>) {
    for mut global in &mut placed {
        let mut affine = global.affine();
        affine.translation.x = snap(affine.translation.x);
        affine.translation.y = snap(affine.translation.y);
        *global = GlobalTransform::from(affine);
    }
}

#[cfg(test)]
mod tests;
