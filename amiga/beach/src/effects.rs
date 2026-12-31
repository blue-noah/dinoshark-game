//! Gli effetti della spiaggia (ADR 0065): le stelline di quando si mangia, gli spruzzi e la bolla di
//! quando si cade in acqua, il lampeggio dopo una spinta, e il dinoshark che va a letto.
//!
//! Qui si decide che cosa si vede e dove, in punti del livello; i disegni stanno con gli altri sprite
//! (vedi [`crate::bank`]). Un effetto prende una coppia di sprite solo se è libera: gli animaletti
//! vengono prima, se no uno sparirebbe per un attimo.

use alloc::vec::Vec;

use dinoshark_core::{Dinoshark, Fixed, Level, Pit, Rainbow, Simulation};

use crate::TILE;
use crate::art::Pose;
use crate::art::effects as art;
use crate::bed;
use crate::sprite;
use crate::view::{FINE, screen_point};

/// Le parole di tutti i quadri, solo quelle non vuote (vedi `art/effects/effects.py`).
static DATA: &[u8] = include_bytes!("art/effects.bin");

/// Un effetto disegnato con una coppia di sprite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Burst,
    Splash,
    Bubble,
    Asleep,
    Nightcap,
    Dream,
}

impl Effect {
    pub const ALL: [Self; 6] = [
        Self::Burst,
        Self::Splash,
        Self::Bubble,
        Self::Asleep,
        Self::Nightcap,
        Self::Dream,
    ];

    /// Le righe del disegno.
    #[must_use]
    pub const fn rows(self) -> usize {
        match self {
            Self::Burst => art::BURST_ROWS,
            Self::Splash => art::SPLASH_ROWS,
            Self::Bubble => art::BUBBLE_ROWS,
            Self::Asleep => art::ASLEEP_ROWS,
            Self::Nightcap => art::NIGHTCAP_ROWS,
            Self::Dream => art::DREAM_ROWS,
        }
    }

    /// Dove comincia ogni quadro in [`DATA`], e dove finisce l'ultimo.
    const fn starts(self) -> &'static [usize] {
        match self {
            Self::Burst => &art::BURST,
            Self::Splash => &art::SPLASH,
            Self::Bubble => &art::BUBBLE,
            Self::Asleep => &art::ASLEEP,
            Self::Nightcap => &art::NIGHTCAP,
            Self::Dream => &art::DREAM,
        }
    }

    #[must_use]
    pub const fn frames(self) -> usize {
        self.starts().len() - 1
    }

    /// Le parole di [`DATA`] del quadro `frame`.
    fn data(self, frame: usize) -> &'static [u8] {
        let starts = self.starts();
        &DATA[2 * starts[frame]..2 * starts[frame + 1]]
    }

    /// Scrive in `pair`, i due sprite di una coppia ancora vuoti, il quadro `frame`. Le stelline
    /// aspettano il loro colore: vedi [`dye`].
    pub fn write(self, pair: &mut [u16], frame: usize) {
        if self == Self::Burst {
            return;
        }
        let piece = sprite::ROW_WORDS * self.rows();
        for entry in self.data(frame).as_chunks::<4>().0 {
            let [at, word] = [0, 2].map(|byte| u16::from_be_bytes([entry[byte], entry[byte + 1]]));
            let at = usize::from(at);
            // Prima dei dati di ogni sprite ci sono le parole di controllo, e dopo quelle di chiusura.
            let controls = if at < piece { 1 } else { 3 };
            pair[at + controls * sprite::CONTROL_WORDS] = word;
        }
    }
}

/// Il colore degli sprite per un colore dell'arcobaleno. Il verde lì non c'è: il più vicino è il giallo
/// chiaro.
const fn dye_of(colour: Rainbow) -> u8 {
    match colour {
        Rainbow::Red => 7,
        Rainbow::Orange => 9,
        Rainbow::Yellow => 10,
        Rainbow::Green => 15,
        Rainbow::Blue => 4,
        Rainbow::Violet => 6,
    }
}

/// Scrive in `pair` il quadro `frame` delle stelline, del colore `colour`. Le parole sono sempre le
/// stesse, quindi non serve cancellare quelle di prima.
pub fn dye(pair: &mut [u16], frame: usize, colour: Rainbow) {
    let colour = dye_of(colour);
    let odd = sprite::words(art::BURST_ROWS);
    for entry in Effect::Burst.data(frame).as_chunks::<8>().0 {
        let [at, main, dark, white] =
            [0, 2, 4, 6].map(|byte| u16::from_be_bytes([entry[byte], entry[byte + 1]]));
        let at = sprite::CONTROL_WORDS + usize::from(at);
        let tinted = |bit: u8| if colour & bit == 0 { 0 } else { main };
        // I contorni sono del colore 1, il centro del 3: contano solo i due bit bassi.
        pair[at] = dark | tinted(1);
        pair[at + 4] = white | tinted(2);
        pair[odd + at] = tinted(4);
        pair[odd + at + 4] = tinted(8);
    }
}

/// Un effetto da mostrare: il quadro, e l'angolo in alto a sinistra nel livello, `x` in quarti di punto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scene {
    pub effect: Effect,
    pub frame: usize,
    pub place: (i32, i32),
}

/// Quanti quadri dello schermo dura un quadro di ogni effetto.
const BURST_PACE: u32 = 4;
const SPLASH_PACE: u32 = 4;
/// Per quanti quadri le stelline seguono la bocca.
const BURST_FOLLOWS: u32 = 6;
const BUBBLE_PACE: u32 = 8;
const DREAM_PACE: u32 = 14;
/// Quanto resta la bolla, come nel gioco: tre quarti di secondo. Poi scoppia.
const BUBBLE_FRAMES: u32 = 38;
const POP_FRAMES: u32 = 6;

/// Dov'è la bocca rispetto ai piedi del dinoshark, e il centro delle stelline nel loro disegno.
const MOUTH: (i32, i32) = (15, -14);
const BURST_CENTRE: (i32, i32) = (24, 22);
/// L'angolo della bolla rispetto ai piedi del dinoshark.
const BUBBLE_CORNER: (i32, i32) = (-24, -42);
/// La riga della schiuma nella casella in cima all'acqua (vedi [`crate::art::water_stamp`]).
const FOAM: i32 = 11;
/// Quanti passi dura ogni metà del lampeggio dopo una spinta, come nel gioco.
const FLICKER_TICKS: u64 = 4;

/// Che cosa succede adesso.
#[derive(Debug, Clone, Default)]
pub struct Effects {
    pits: Vec<Pit>,
    /// Le stelline: da quanti quadri, dov'è il centro e di che colore. All'inizio il centro si conta dai
    /// piedi del dinoshark, e le stelline vanno con lui; poi restano dove sono.
    burst: Option<(u32, (i32, i32), Rainbow)>,
    splash: Option<(u32, (i32, i32))>,
    /// Se le stelline sono già rimaste indietro.
    left_behind: bool,
    /// La bolla: da quanti quadri. Segue il dinoshark.
    bubble: Option<u32>,
    /// Il dinoshark è sotto la superficie dell'acqua.
    wet: bool,
}

impl Effects {
    #[must_use]
    pub fn new(level: &Level) -> Self {
        Self {
            pits: level.pits(),
            ..Self::default()
        }
    }

    /// Dimentica quello che stava succedendo: comincia un'altra giornata.
    pub fn reset(&mut self) {
        (self.burst, self.splash, self.bubble, self.wet) = (None, None, None, false);
    }

    /// Il dinoshark, girato a destra o a sinistra, ha mangiato un cibo di quel colore.
    pub fn eat(&mut self, facing_right: bool, colour: Rainbow) {
        let mouth = if facing_right { MOUTH.0 } else { -MOUTH.0 };
        self.burst = Some((0, (mouth, MOUTH.1), colour));
        self.left_behind = false;
    }

    /// La bolla lo ha riportato a riva.
    pub fn rescue(&mut self) {
        self.bubble = Some(0);
        self.wet = false;
    }

    /// Un quadro dopo.
    pub fn step(&mut self) {
        let next = |age: u32, end: u32| (age + 1 < end).then_some(age + 1);
        let last = |effect: Effect, pace: u32| pace * u32::try_from(effect.frames()).unwrap_or(0);
        self.burst = self.burst.and_then(|(age, place, colour)| {
            next(age, last(Effect::Burst, BURST_PACE)).map(|age| (age, place, colour))
        });
        self.splash = self.splash.and_then(|(age, place)| {
            next(age, last(Effect::Splash, SPLASH_PACE)).map(|age| (age, place))
        });
        self.bubble = self
            .bubble
            .and_then(|age| next(age, BUBBLE_FRAMES + POP_FRAMES));
    }

    /// Un passo del gioco dopo: guarda se il dinoshark è entrato in acqua.
    pub fn watch(&mut self, dinoshark: &Dinoshark) {
        let (x, feet) = screen_point(dinoshark.position);
        if let Some((BURST_FOLLOWS, centre, _)) = &mut self.burst
            && !self.left_behind
        {
            *centre = (centre.0 + x, centre.1 + feet);
            self.left_behind = true;
        }
        let surface = self.surface(dinoshark.position.x.floor());
        let wet = surface.is_some_and(|surface| feet > surface);
        if wet && !self.wet {
            let wide = i32::try_from(sprite::WIDTH).unwrap_or(0);
            let rows = i32::try_from(Effect::Splash.rows()).unwrap_or(0);
            let top = surface.unwrap_or(feet) - rows;
            self.splash = Some((0, (x - wide / 2, top)));
        }
        self.wet = wet;
    }

    /// La riga dell'acqua nella colonna `column`, se lì c'è una buca.
    fn surface(&self, column: i32) -> Option<i32> {
        let pit = self
            .pits
            .iter()
            .find(|pit| (pit.left..pit.right).contains(&column))?;
        Some(crate::SCREEN_HEIGHT - TILE * (pit.top + 1) + FOAM)
    }

    /// Il quadro delle stelline da colorare adesso, e di che colore: si fa mentre se ne vede un altro.
    #[must_use]
    pub fn dyeing(&self) -> Option<(usize, Rainbow)> {
        let (age, _, colour) = self.burst?;
        // Il primo quadro si prepara subito, gli altri quando comincia quello prima.
        let frame = match age {
            1 => 0,
            2 => 1,
            _ if age.is_multiple_of(BURST_PACE) => age / BURST_PACE + 1,
            _ => return None,
        };
        let frame = usize::try_from(frame).unwrap_or(0);
        (frame < Effect::Burst.frames()).then_some((frame, colour))
    }

    /// Gli effetti da mostrare di giorno, dal più importante, con i piedi del dinoshark in quel
    /// punto, `x` in quarti.
    #[must_use]
    pub fn day(&self, (x, feet): (i32, i32)) -> [Option<Scene>; 3] {
        let bubble = self.bubble.map(|age| Scene {
            effect: Effect::Bubble,
            frame: if age < BUBBLE_FRAMES {
                step(age, BUBBLE_PACE) % 2
            } else {
                2
            },
            place: (x + FINE * BUBBLE_CORNER.0, feet + BUBBLE_CORNER.1),
        });
        let splash = self.splash.map(|(age, place)| Scene {
            effect: Effect::Splash,
            frame: step(age, SPLASH_PACE),
            place: (FINE * place.0, place.1),
        });
        // Nel quadro in cui nascono le stelline il loro disegno non è ancora pronto.
        let burst = self.burst.filter(|(age, ..)| *age > 0);
        let burst = burst.map(|(age, centre, _)| {
            let (left, top) = if self.left_behind { (0, 0) } else { (x, feet) };
            Scene {
                effect: Effect::Burst,
                frame: step(age, BURST_PACE),
                place: (
                    left + FINE * (centre.0 - BURST_CENTRE.0),
                    top + centre.1 - BURST_CENTRE.1,
                ),
            }
        });
        [bubble, splash, burst]
    }

    /// Se il dinoshark si vede: non quando è tutto sott'acqua, a meno che sia
    /// nella bolla, e a tratti dopo una spinta.
    #[must_use]
    pub fn visible(&self, simulation: &Simulation) -> bool {
        let dinoshark = simulation.dinoshark();
        let (_, feet) = screen_point(dinoshark.position);
        let sunk = self
            .surface(dinoshark.position.x.floor())
            .is_some_and(|surface| self.wet && self.bubble.is_none() && feet - TILE > surface);
        let blink = dinoshark.shielded(simulation.tuning())
            && !(simulation.tick() / FLICKER_TICKS).is_multiple_of(2);
        !sunk && !blink
    }
}

fn step(age: u32, pace: u32) -> usize {
    usize::try_from(age / pace).unwrap_or(0)
}

/// Il salto nel letto: quanto dura, e quanto sale, in punti.
const HOP: u32 = 26;
const HOP_HEIGHT: i32 = 30;
/// La cuffia: quando comincia a cadere, da quanto in alto, quando arriva e quando ha finito di
/// rimbalzare.
const CAP_FROM: u32 = 36;
const CAP_DROP: u32 = 28;
const CAP_LANDS: u32 = 50;
const CAP_RESTS: u32 = 60;
/// Quando comincia a sognare.
const DREAM_FROM: u32 = 72;
/// Quanto dura ogni metà del respiro di chi dorme.
const BREATH: u32 = 40;
/// Dove stanno, rispetto all'angolo del letto, il dinoshark che ci è saltato dentro, quello che dorme, la
/// cuffia e le zeta.
const LANDING: (i32, i32) = (-6, 7);
const ASLEEP: (i32, i32) = (0, 1);
const CAP: (i32, i32) = (16, 8);
const DREAMS: (i32, i32) = (-10, -20);

/// La notte vista da vicino.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Night {
    /// Salta nel letto: la posa, e l'angolo in alto a sinistra nel livello, `x` in quarti di punto.
    Hop(Pose, (i32, i32)),
    /// Dorme: lui, la cuffia e le zeta, che stanno davanti.
    Asleep(Scene, [Option<Scene>; 2]),
}

/// La nanna `night` quadri dopo la fine della giornata, nel letto della casella `tile`. Il dinoshark è
/// arrivato con l'angolo del suo disegno in `from`, `x` in quarti.
#[must_use]
pub fn night(night: u32, tile: (i32, i32), from: (i32, i32)) -> Night {
    let left = TILE * tile.0 + bed::LEFT;
    let top = crate::SCREEN_HEIGHT - TILE * tile.1 - bed::WIDTH;
    let at = |(x, y): (i32, i32)| (FINE * (left + x), top + y);
    let since = night.cast_signed();
    if night < HOP {
        let (to, whole) = (at(LANDING), HOP.cast_signed());
        // Una parabola: zero all'inizio e alla fine, il punto più alto a metà.
        let rise = 4 * HOP_HEIGHT * since * (whole - since) / (whole * whole);
        let along = |from: i32, to: i32| from + (to - from) * since / whole;
        let pose = if 2 * night < HOP {
            Pose::Jump
        } else {
            Pose::Fall
        };
        return Night::Hop(pose, (along(from.0, to.0), along(from.1, to.1) - rise));
    }
    let breath = (night - HOP) / BREATH % 2;
    let asleep = Scene {
        effect: Effect::Asleep,
        frame: usize::try_from(breath).unwrap_or(0),
        place: at(ASLEEP),
    };
    let cap = (night >= CAP_FROM).then(|| {
        let up = cap_height(night).cast_signed();
        Scene {
            effect: Effect::Nightcap,
            frame: 0,
            place: at((CAP.0, CAP.1 + breath.cast_signed() - up)),
        }
    });
    let dream = (night >= DREAM_FROM).then(|| Scene {
        effect: Effect::Dream,
        frame: step(night - DREAM_FROM, DREAM_PACE) % Effect::Dream.frames(),
        place: at(DREAMS),
    });
    Night::Asleep(asleep, [cap, dream])
}

/// Quanto sopra la testa è la cuffia: cade accelerando, fa un saltello e si posa.
fn cap_height(night: u32) -> u32 {
    if night < CAP_LANDS {
        let (time, whole) = (night - CAP_FROM, CAP_LANDS - CAP_FROM);
        CAP_DROP - CAP_DROP * time * time / (whole * whole)
    } else if night < CAP_RESTS {
        let (time, whole) = (night - CAP_LANDS, CAP_RESTS - CAP_LANDS);
        4 * 4 * time * (whole - time) / (whole * whole)
    } else {
        0
    }
}

/// Se il dinoshark in `x` mangia da sinistra il cibo della casella `column`.
#[must_use]
pub fn from_left(x: Fixed, column: i32) -> bool {
    x < Fixed::from_int(column) + Fixed::HALF
}

#[cfg(test)]
mod tests;
