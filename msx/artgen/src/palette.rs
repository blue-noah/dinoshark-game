//! La tavolozza estesa del V9968, un momento della giornata dopo l'altro.
//!
//! Lo schermo e gli sprite hanno gli stessi 256 posti, a 5 bit per canale. Il cielo è una scala di
//! [`SKY`] colori; lo sfondo e la terra hanno i colori dei disegni, tinti dalla luce come sull'Amiga (ADR
//! 0034). Cambiare ora del giorno è mandare al VDP un'altra tavolozza: i punti non si toccano.

use dinoshark_amiga_beach::art::{Backcloth, MOMENTS, Moment, SCENERY_COLORS};
use dinoshark_amiga_beach::light::{DAY_STEPS, hazy, mix, sky, tint};

use crate::shade::tone;

/// Il posto 0 è trasparente per gli sprite e per le copie del motore dei comandi.
pub const SKY_FIRST: u8 = 1;
pub const SKY: u8 = 20;
/// Le stelle: di giorno hanno il colore del cielo che hanno intorno.
pub const STARS_FIRST: u8 = SKY_FIRST + SKY;
pub const STARS: u8 = 8;
/// I colori dello sfondo, nell'ordine in cui si incontrano.
pub const PICTURE_FIRST: u8 = STARS_FIRST + STARS;
/// I gruppi da 16 degli sprite, gli ultimi: il dinoshark, i cibi in due gruppi, le scritte, che la luce non
/// tinge, il sole e la luna con gli animaletti demoniaci, lo scenario, che è anche l'erba e i ponti dello
/// schermo, e gli animaletti buoni.
pub const DINOSHARK: u8 = 9;
pub const FOODS: [u8; 2] = [10, 11];
pub const SIGNS: u8 = 12;
pub const HEAVEN: u8 = 13;
pub const SCENERY: u8 = 14;
pub const CREATURES: u8 = 15;
/// Il primo posto libero nel gruppo del sole e della luna.
pub const DEMONS_FIRST: u8 = 3;

/// Il gradino del cielo di `cloth` nel punto `(x, line)` del livello: tra un gradino e l'altro i punti si
/// mescolano.
#[must_use]
pub fn sky_step(cloth: &Backcloth, x: usize, line: usize) -> u8 {
    let horizon = cloth.horizon.unsigned_abs() as usize;
    u8::try_from(tone(line, horizon, usize::from(SKY), (x, line))).unwrap_or(SKY - 1)
}

/// Il colore di un gradino del cielo.
fn sky_colour(cloth: &Backcloth, moment: Moment, step: u8) -> u32 {
    let line = i32::from(step) * cloth.horizon / i32::from(SKY - 1);
    sky(cloth, moment, line)
}

/// Le tavolozze di un posto in costruzione.
pub struct Picture {
    pub cloth: &'static Backcloth,
    /// I colori dello sfondo con la loro foschia.
    colours: Vec<(u32, u32)>,
    /// Quelli dei gruppi degli sprite che la luce tinge.
    sets: Vec<(u8, u8, Vec<u32>)>,
}

impl Picture {
    #[must_use]
    pub const fn new(cloth: &'static Backcloth) -> Self {
        Self {
            cloth,
            colours: Vec::new(),
            sets: Vec::new(),
        }
    }

    /// Il posto del colore `colour` di un piano velato di `haze`.
    ///
    /// # Errors
    ///
    /// Se i colori sono troppi.
    pub fn place(&mut self, colour: u32, haze: u32) -> Result<u8, String> {
        let index = self
            .colours
            .iter()
            .position(|one| *one == (colour, haze))
            .unwrap_or_else(|| {
                self.colours.push((colour, haze));
                self.colours.len() - 1
            });
        u8::try_from(index + usize::from(PICTURE_FIRST))
            .ok()
            .filter(|place| *place < DINOSHARK << 4)
            .ok_or_else(|| "lo sfondo ha troppi colori".into())
    }

    /// Dà al gruppo di sprite `set` i colori `colours`, dal posto `first`.
    pub fn sprites(&mut self, set: u8, first: u8, colours: Vec<u32>) {
        self.sets.push((set, first, colours));
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.colours.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.colours.is_empty()
    }

    /// La tavolozza del momento `index` di [`MOMENTS`].
    #[must_use]
    pub fn at(&self, index: usize) -> [u32; 256] {
        let moment = MOMENTS[index];
        let mut out = [0; 256];
        for step in 0..SKY {
            out[usize::from(SKY_FIRST + step)] = sky_colour(self.cloth, moment, step);
        }
        for star in 0..STARS {
            let around = sky_colour(self.cloth, moment, star * 2);
            let night = u32::try_from(index.saturating_sub(DAY_STEPS)).unwrap_or(0);
            out[usize::from(STARS_FIRST + star)] = mix(around, moment.star, night * 32);
        }
        for (place, (colour, haze)) in self.colours.iter().enumerate() {
            out[place + usize::from(PICTURE_FIRST)] = tint(*colour, hazy(moment, *haze));
        }
        let set = |out: &mut [u32; 256], set: u8, first: u8, colours: &[u32]| {
            let first = usize::from(set * 16 + first);
            out[first..first + colours.len()].copy_from_slice(colours);
        };
        let lit = |colours: &[u32]| -> Vec<u32> {
            let colours = colours.iter();
            colours.map(|colour| tint(*colour, moment.light)).collect()
        };
        set(&mut out, SIGNS, 1, &SCENERY_COLORS);
        set(&mut out, HEAVEN, 1, &[moment.rim, moment.disc]);
        set(&mut out, SCENERY, 1, &lit(&SCENERY_COLORS));
        for (group, first, colours) in &self.sets {
            set(&mut out, *group, *first, &lit(colours));
        }
        out
    }
}

/// Tre byte per colore, rosso, verde e blu, da 0 a 31.
#[must_use]
pub fn bytes(palette: &[u32; 256]) -> Vec<u8> {
    let five = |value: u32| u8::try_from(((value & 0xFF) * 31 + 127) / 255).unwrap_or(31);
    palette
        .iter()
        .flat_map(|colour| [colour >> 16, colour >> 8, *colour].map(five))
        .collect()
}
