//! I disegni della schermata iniziale: si caricano solo se c'è, prima di tutti gli altri, e si
//! lasciano andare quando si comincia a giocare.

use bevy::asset::LoadState;
use bevy::prelude::*;
use dinoshark_core::Difficulty;

use crate::drawing::{self, SvgSettings};

/// Le lettere di DINOSHARK.
pub const LETTERS: usize = 9;

/// Gli strati di una lettera, dal più lontano: prima tutti gli aloni, poi tutto l'inchiostro e poi i
/// corpi, così il contorno del titolo è uno solo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Halo,
    Ink,
    Body,
}

impl Layer {
    pub const ALL: [Self; 3] = [Self::Halo, Self::Ink, Self::Body];

    /// Il suo nome nei file.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Halo => "halo",
            Self::Ink => "ink",
            Self::Body => "body",
        }
    }
}

/// I disegni della schermata iniziale.
#[derive(Resource, Default, Debug, Clone)]
pub struct TitleArt {
    /// Per ogni lettera i suoi strati, nell'ordine di [`Layer::ALL`].
    pub letters: Vec<[Handle<Image>; 3]>,
    /// Le parole delle difficoltà, nell'ordine di [`Difficulty::ALL`].
    pub words: Vec<Handle<Image>>,
    pub start: Handle<Image>,
    pub arrow: Handle<Image>,
    pub rainbow: Handle<Image>,
    pub sky: Handle<Image>,
    pub rays: Handle<Image>,
    pub big_cloud: Handle<Image>,
    pub small_cloud: Handle<Image>,
    pub logo_cloud: Handle<Image>,
    pub hills: Handle<Image>,
    pub sea: Handle<Image>,
    pub waves: Handle<Image>,
    pub boat: Handle<Image>,
    pub ground: Handle<Image>,
    pub palm: Handle<Image>,
    pub fern: Handle<Image>,
    pub sparkle: Handle<Image>,
}

impl TitleArt {
    /// Tutti i disegni, chiesti uno per uno a `load`: il gioco li carica, la build web li converte.
    pub fn all(load: impl Fn(String, SvgSettings) -> Handle<Image>) -> Self {
        let plain = |name: &str| load(title_path(name), SvgSettings::default());
        Self {
            letters: (0..LETTERS)
                .map(|index| {
                    Layer::ALL.map(|layer| plain(&format!("letter_{index}_{}", layer.name())))
                })
                .collect(),
            words: Difficulty::ALL
                .map(|difficulty| plain(difficulty.name()))
                .into(),
            start: plain("start"),
            arrow: plain("arrow"),
            rainbow: plain("rainbow"),
            sky: plain("sky"),
            rays: plain("rays"),
            big_cloud: plain("big_cloud"),
            small_cloud: plain("small_cloud"),
            logo_cloud: plain("logo_cloud"),
            hills: plain("hills"),
            sea: plain("sea"),
            waves: plain("waves"),
            boat: plain("boat"),
            ground: plain("ground"),
            // A pezzi, come le piante del gioco.
            palm: load("art/living/title_palm.svg".into(), SvgSettings::default()),
            fern: load("art/living/title_fern.svg".into(), SvgSettings::default()),
            sparkle: plain("sparkle"),
        }
    }

    /// I disegni sono arrivati, o non arriveranno: la schermata si può scoprire.
    #[must_use]
    pub fn settled(&self, assets: &AssetServer) -> bool {
        let one_by_one = [
            &self.start,
            &self.arrow,
            &self.rainbow,
            &self.sky,
            &self.rays,
            &self.big_cloud,
            &self.small_cloud,
            &self.logo_cloud,
            &self.hills,
            &self.sea,
            &self.waves,
            &self.boat,
            &self.ground,
            &self.palm,
            &self.fern,
            &self.sparkle,
        ];
        self.letters
            .iter()
            .flatten()
            .chain(&self.words)
            .chain(one_by_one)
            .all(|image| {
                !matches!(
                    assets.get_load_state(image),
                    Some(LoadState::NotLoaded | LoadState::Loading)
                )
            })
    }
}

/// Il percorso di un disegno della schermata iniziale, dentro `assets`.
#[must_use]
pub fn title_path(name: &str) -> String {
    format!("art/title/{name}.svg")
}

pub(super) fn load_title_art(mut art: ResMut<TitleArt>, assets: Res<AssetServer>) {
    *art = TitleArt::all(|path, settings| drawing::load(&assets, path, settings));
}
