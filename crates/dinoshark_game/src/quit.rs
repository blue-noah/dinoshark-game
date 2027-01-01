//! La domanda prima di uscire (ADR 0092): sul desktop Q chiede, Y esce, N o Esc tornano al gioco.

use bevy::prelude::*;
use dinoshark_controls::Action;

use crate::drawing::{self, SvgSettings};
use crate::keys::pressed;
use crate::map::{MapInput, hold_world, use_map};
use crate::palette::VEIL;
use crate::title::art::title_path;
use crate::title::use_title;
use crate::touch::Screen;
use crate::view::{VIEW_HEIGHT, spawn_camera};

/// Sopra a tutto, anche alla mappa e all'icona del suono.
const QUESTION_Z: f32 = 650.0;
/// Un'unità dei disegni, in caselle.
const UNIT: f32 = 0.011;

/// Si sta chiedendo se uscire: il gioco aspetta.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Question(pub bool);

/// Si sta chiedendo se uscire.
pub(crate) fn asking(question: Res<Question>) -> bool {
    question.0
}

/// Il contenitore della domanda, figlio della telecamera.
#[derive(Component, Debug)]
pub struct QuestionRoot;

/// Le parole della domanda.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Words {
    Quit,
    Yes,
    No,
}

impl Words {
    pub const ALL: [Self; 3] = [Self::Quit, Self::Yes, Self::No];

    /// Il disegno, e quanto è grande.
    #[must_use]
    pub fn drawing(self) -> (&'static str, Vec2) {
        match self {
            Self::Quit => ("quit", Vec2::new(349.0, 122.0)),
            Self::Yes => ("yes", Vec2::new(344.0, 122.0)),
            Self::No => ("no", Vec2::new(278.0, 122.0)),
        }
    }

    /// Il centro, in caselle dal centro dello schermo, e quanto è ingrandito.
    fn place(self) -> (Vec2, f32) {
        match self {
            Self::Quit => (Vec2::new(0.0, 1.3), 1.5),
            Self::Yes => (Vec2::new(-2.6, -1.3), 1.0),
            Self::No => (Vec2::new(2.6, -1.3), 1.0),
        }
    }

    /// Il rettangolo che occupa.
    #[must_use]
    pub fn area(self) -> Rect {
        let (center, scale) = self.place();
        Rect::from_center_size(center, self.drawing().1 * UNIT * scale)
    }
}

/// Che cosa si è risposto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Leave,
    Stay,
}

/// La risposta con i tasti `keys` e i tocchi `taps`: si esce solo dicendo di sì.
#[must_use]
pub fn answer(keys: &ButtonInput<KeyCode>, taps: &[Vec2], screen: &Screen) -> Option<Answer> {
    let yes = Words::Yes.area();
    let on_yes = |tap: &Vec2| yes.contains(screen.to_view(*tap));
    if pressed(keys, Action::Yes) || taps.iter().any(on_yes) {
        Some(Answer::Leave)
    } else if pressed(keys, Action::No) || !taps.is_empty() {
        Some(Answer::Stay)
    } else {
        None
    }
}

/// Chiede se uscire, e chiude il gioco. I progressi sono già salvati a ogni cambiamento.
pub struct QuitPlugin;

impl Plugin for QuitPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Question>()
            .add_systems(Startup, spawn_question.after(spawn_camera))
            .add_systems(
                PreUpdate,
                ask.run_if(resource_exists::<Touches>)
                    // Il tasto che risponde non deve arrivare né alla mappa né al titolo.
                    .after(use_map)
                    .after(use_title)
                    .before(hold_world),
            )
            .add_systems(Update, show.run_if(resource_changed::<Question>));
    }
}

fn spawn_question(
    mut commands: Commands,
    assets: Res<AssetServer>,
    camera: Single<Entity, With<Camera2d>>,
) {
    let root = commands
        .spawn((
            QuestionRoot,
            Transform::from_xyz(0.0, 0.0, QUESTION_Z),
            Visibility::Hidden,
            ChildOf(*camera),
        ))
        .id();
    // Più largo di ogni schermo.
    let veil = Vec2::new(VIEW_HEIGHT * 10.0, VIEW_HEIGHT * 1.2);
    commands.spawn((Sprite::from_color(VEIL, veil), ChildOf(root)));
    for words in Words::ALL {
        let area = words.area();
        let image = drawing::load(
            &assets,
            title_path(words.drawing().0),
            SvgSettings::default(),
        );
        commands.spawn((
            words,
            Sprite {
                image,
                custom_size: Some(area.size()),
                ..default()
            },
            Transform::from_translation(area.center().extend(1.0)),
            ChildOf(root),
        ));
    }
}

fn ask(
    input: MapInput,
    keys: Res<ButtonInput<KeyCode>>,
    mut question: ResMut<Question>,
    mut exit: MessageWriter<AppExit>,
) {
    if !question.0 {
        if pressed(&keys, Action::Quit) {
            question.0 = true;
        }
        return;
    }
    match answer(&keys, &input.presses().taps, &input.screen()) {
        Some(Answer::Leave) => {
            exit.write(AppExit::Success);
        }
        Some(Answer::Stay) => question.0 = false,
        None => {}
    }
}

fn show(question: Res<Question>, mut root: Single<&mut Visibility, With<QuestionRoot>>) {
    **root = if question.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
}

#[cfg(test)]
mod tests;
