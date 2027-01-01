//! I tasti del gioco, l'unico posto dove sono scritti (ADR 0092): [`BASE`] dice che cosa fa ogni azione,
//! [`OVERRIDES`] dove una versione è diversa, [`ABSENT`] che cosa le manca e perché. Le versioni li
//! leggono con [`ways`], su Amiga e MSX mentre si compila, e il sito li stampa.
//!
//! Joystick, gamepad, mouse e tocchi non sono qui.
#![no_std]

mod key;

pub use key::Key;

use Key::{A, D, Down, Enter, Escape, F11, Left, M, N, Q, Right, S, Space, Up, V, W, Y};

/// I modi di fare un'azione. Ogni modo è un gruppo di tasti, uno per direzione: prima sinistra o su, poi
/// destra o giù. Un'azione senza direzioni ha gruppi di un tasto.
pub type Ways = &'static [&'static [Key]];

/// Dove gira il gioco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Desktop,
    Web,
    Amiga,
    Msx,
}

impl Platform {
    pub const ALL: [Self; 4] = [Self::Desktop, Self::Web, Self::Amiga, Self::Msx];

    /// Il nome per il sito.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Web => "web",
            Self::Amiga => "amiga",
            Self::Msx => "msx",
        }
    }
}

/// Quando un'azione ascolta i tasti: lo stesso tasto può fare una cosa diversa in ognuno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Mentre si gioca.
    Game,
    /// Nella schermata iniziale.
    Title,
    /// Sulla mappa dei mondi.
    Map,
    /// Nelle impostazioni.
    Settings,
    /// Mentre si chiede se uscire.
    Question,
    /// Nel gioco e nella schermata iniziale.
    Everywhere,
}

/// Che cosa fa un tasto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Cammina, a sinistra o a destra.
    Walk,
    /// Salta.
    Jump,
    /// Apre la mappa dei mondi.
    OpenMap,
    /// Torna alla schermata iniziale.
    ToTitle,
    /// Cambia la difficoltà, la voce prima o quella dopo.
    ChooseDifficulty,
    /// Comincia a giocare.
    Start,
    /// Spegne e riaccende il suono, dove nel gioco lo stesso tasto fa altro.
    TitleSound,
    /// Passa al mondo prima o a quello dopo.
    ChooseWorld,
    /// Va nel mondo scelto.
    GoToWorld,
    /// Torna al gioco.
    CloseMap,
    /// Passa alla voce sopra o a quella sotto.
    ChooseRow,
    /// Cambia la voce: qui le due direzioni fanno lo stesso.
    ChangeRow,
    /// Cambia la voce, o fa quello che dice.
    PressRow,
    /// Torna dov'era.
    CloseSettings,
    /// Sì, si esce.
    Yes,
    /// No, si resta.
    No,
    /// Chiede se uscire dal gioco.
    Quit,
    /// Spegne e riaccende il suono.
    Sound,
    /// Apre le impostazioni.
    OpenSettings,
    /// Passa dallo schermo intero alla finestra, e viceversa.
    Fullscreen,
}

impl Action {
    pub const ALL: [Self; 20] = [
        Self::Walk,
        Self::Jump,
        Self::OpenMap,
        Self::ToTitle,
        Self::ChooseDifficulty,
        Self::Start,
        Self::TitleSound,
        Self::ChooseWorld,
        Self::GoToWorld,
        Self::CloseMap,
        Self::ChooseRow,
        Self::ChangeRow,
        Self::PressRow,
        Self::CloseSettings,
        Self::Yes,
        Self::No,
        Self::Quit,
        Self::Sound,
        Self::OpenSettings,
        Self::Fullscreen,
    ];

    /// Il nome per il sito.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Walk => "walk",
            Self::Jump => "jump",
            Self::OpenMap => "open_map",
            Self::ToTitle => "to_title",
            Self::ChooseDifficulty => "choose_difficulty",
            Self::Start => "start",
            Self::TitleSound => "title_sound",
            Self::ChooseWorld => "choose_world",
            Self::GoToWorld => "go_to_world",
            Self::CloseMap => "close_map",
            Self::ChooseRow => "choose_row",
            Self::ChangeRow => "change_row",
            Self::PressRow => "press_row",
            Self::CloseSettings => "close_settings",
            Self::Yes => "yes",
            Self::No => "no",
            Self::Quit => "quit",
            Self::Sound => "sound",
            Self::OpenSettings => "open_settings",
            Self::Fullscreen => "fullscreen",
        }
    }

    /// Quando ascolta.
    #[must_use]
    pub const fn scope(self) -> Scope {
        match self {
            Self::Walk | Self::Jump | Self::OpenMap | Self::ToTitle => Scope::Game,
            Self::ChooseDifficulty | Self::Start | Self::TitleSound => Scope::Title,
            Self::ChooseWorld | Self::GoToWorld | Self::CloseMap => Scope::Map,
            Self::ChooseRow | Self::ChangeRow | Self::PressRow | Self::CloseSettings => {
                Scope::Settings
            }
            Self::Yes | Self::No => Scope::Question,
            Self::Quit | Self::Sound | Self::OpenSettings | Self::Fullscreen => Scope::Everywhere,
        }
    }
}

const WAYS_ACROSS: Ways = &[&[Left, Right], &[A, D]];
const WAYS_JUMP: Ways = &[&[Space], &[Up], &[W], &[Enter]];

/// I tasti, dove una versione non dice altro. Ogni azione c'è una volta.
pub const BASE: [(Action, Ways); Action::ALL.len()] = [
    (Action::Walk, WAYS_ACROSS),
    (Action::Jump, WAYS_JUMP),
    (Action::OpenMap, &[&[M]]),
    (Action::ToTitle, &[&[Escape]]),
    (Action::ChooseDifficulty, WAYS_ACROSS),
    (Action::Start, WAYS_JUMP),
    (Action::TitleSound, &[&[M]]),
    (Action::ChooseWorld, WAYS_ACROSS),
    (Action::GoToWorld, WAYS_JUMP),
    (Action::CloseMap, &[&[M], &[Escape]]),
    (Action::ChooseRow, &[&[Up, Down]]),
    (Action::ChangeRow, WAYS_ACROSS),
    (Action::PressRow, &[&[Space], &[Enter], &[W]]),
    (Action::CloseSettings, &[&[S], &[Escape]]),
    (Action::Yes, &[&[Y]]),
    (Action::No, &[&[N], &[Escape]]),
    (Action::Quit, &[&[Q]]),
    (Action::Sound, &[&[V]]),
    (Action::OpenSettings, &[&[S]]),
    (Action::Fullscreen, &[&[F11]]),
];

/// Che cosa una versione fa in un altro modo: prende il posto di [`BASE`].
pub const OVERRIDES: &[(Platform, Action, Ways)] = &[
    // Dove la mappa non c'è, M è il suono anche mentre si gioca.
    (Platform::Amiga, Action::Sound, &[&[M], &[V]]),
    (Platform::Msx, Action::Sound, &[&[M], &[V]]),
];

/// Le azioni che una versione non ha, ognuna con il motivo.
pub const ABSENT: &[(Platform, &[Action], &str)] = &[
    (
        Platform::Desktop,
        &[
            Action::ChooseRow,
            Action::ChangeRow,
            Action::PressRow,
            Action::CloseSettings,
            Action::OpenSettings,
        ],
        "gli abbellimenti ci stanno sempre tutti",
    ),
    (
        Platform::Web,
        &[
            Action::ChooseRow,
            Action::ChangeRow,
            Action::PressRow,
            Action::CloseSettings,
            Action::OpenSettings,
        ],
        "gli abbellimenti ci stanno sempre tutti",
    ),
    (
        Platform::Web,
        &[Action::Quit, Action::Yes, Action::No],
        "una pagina non può chiudere la sua scheda",
    ),
    (
        Platform::Amiga,
        &[
            Action::OpenMap,
            Action::ChooseWorld,
            Action::GoToWorld,
            Action::CloseMap,
        ],
        "c'è un mondo solo",
    ),
    (
        Platform::Amiga,
        &[Action::TitleSound],
        "M è il suono dappertutto",
    ),
    (
        Platform::Amiga,
        &[Action::Fullscreen],
        "è sempre a schermo intero",
    ),
    (
        Platform::Msx,
        &[
            Action::OpenMap,
            Action::ChooseWorld,
            Action::GoToWorld,
            Action::CloseMap,
        ],
        "c'è un mondo solo",
    ),
    (
        Platform::Msx,
        &[Action::TitleSound],
        "M è il suono dappertutto",
    ),
    (
        Platform::Msx,
        &[Action::Fullscreen],
        "è sempre a schermo intero",
    ),
    (
        Platform::Msx,
        &[
            Action::ChooseRow,
            Action::ChangeRow,
            Action::PressRow,
            Action::CloseSettings,
            Action::OpenSettings,
        ],
        "c'è una macchina sola, e gli abbellimenti ci stanno tutti",
    ),
    (
        Platform::Msx,
        &[Action::Quit, Action::Yes, Action::No],
        "il gioco è in ROM: non c'è un sistema a cui tornare",
    ),
];

/// Perché `platform` non ha `action`, se non ce l'ha.
#[must_use]
pub const fn absent(platform: Platform, action: Action) -> Option<&'static str> {
    let mut index = 0;
    while index < ABSENT.len() {
        let (on, actions, why) = ABSENT[index];
        let mut at = 0;
        while on as u8 == platform as u8 && at < actions.len() {
            if actions[at] as u8 == action as u8 {
                return Some(why);
            }
            at += 1;
        }
        index += 1;
    }
    None
}

/// I modi di fare `action` su `platform`; nessuno se non ce l'ha.
#[must_use]
pub const fn ways(platform: Platform, action: Action) -> Ways {
    if absent(platform, action).is_some() {
        return &[];
    }
    let mut index = 0;
    while index < OVERRIDES.len() {
        let (on, what, ways) = OVERRIDES[index];
        if on as u8 == platform as u8 && what as u8 == action as u8 {
            return ways;
        }
        index += 1;
    }
    BASE[action as usize].1
}

#[cfg(test)]
extern crate std;
#[cfg(test)]
mod tests;
