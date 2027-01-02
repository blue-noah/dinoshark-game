//! Quali animaletti vanno in quali sprite.
//!
//! Ogni animaletto è una coppia di sprite agganciati, con i 15 colori che tutti gli sprite
//! condividono (ADR 0041). Il dinoshark ha la prima coppia; le altre tre sono degli
//! animaletti, di qualunque tipo. Una coppia ne mostra due, se uno è più in basso dell'altro (ADR 0097).

use core::ops::Range;

use dinoshark_core::Species;

use crate::art::{CRITTER_FRAMES, CRITTER_ROWS};

/// Un tipo di animaletto: la specie e se è demoniaco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    pub species: Species,
    pub demonic: bool,
}

/// Un animaletto da mostrare: il suo tipo, il quadro della sua animazione, l'angolo in alto a
/// sinistra sullo schermo, `x` in quarti di punto, e il verso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub kind: Kind,
    pub frame: usize,
    pub x: i32,
    pub y: i32,
    pub facing_right: bool,
}

impl Shown {
    /// Se mostra lo stesso disegno di `other`: stesso tipo, stesso quadro e stesso verso.
    fn same_drawing(&self, other: &Self) -> bool {
        (self.kind, self.frame, self.facing_right) == (other.kind, other.frame, other.facing_right)
    }
}

/// Le coppie libere per gli animaletti, con il loro sprite pari, e quante sono: il dinoshark ha la
/// coppia 0 e 1.
pub const SPRITES: [usize; SLOTS] = [2, 4, 6];
pub const SLOTS: usize = 3;
/// Gli animaletti che si guardano al più in un quadro: più di quanti ne stiano in uno schermo.
const MOST: usize = 12;

/// I posti al più in cui una coppia può ripartire.
pub const REUSES: usize = 56;

/// Le righe dello schermo in cui il copper ha il tempo di far ripartire una coppia di sprite, in ordine (ADR 0097).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reuses {
    lines: [u8; REUSES],
    count: u8,
    /// Per ogni riga dello schermo il primo posto da lì in giù: cercarlo ogni volta costa troppo.
    from: [u8; 256],
}

impl Default for Reuses {
    fn default() -> Self {
        Self {
            lines: [0; REUSES],
            count: 0,
            from: [0; 256],
        }
    }
}

impl Reuses {
    /// Aggiunge la riga `line`, più in basso di tutte le altre, se c'è ancora posto.
    pub fn push(&mut self, line: u8) {
        let Some(place) = self.lines.get_mut(usize::from(self.count)) else {
            return;
        };
        *place = line;
        self.count += 1;
        self.from[usize::from(line) + 1..].fill(self.count);
    }

    #[must_use]
    pub fn lines(&self) -> &[u8] {
        &self.lines[..usize::from(self.count)]
    }

    /// I posti nelle righe da `first` a prima di `end`.
    fn between(&self, first: i32, end: i32) -> Range<usize> {
        let place = |line: i32| {
            let line = usize::try_from(line).unwrap_or(0);
            usize::from(self.from[line.min(self.from.len() - 1)])
        };
        place(first)..place(end)
    }
}

/// Chi va nelle coppie di sprite. Le prime sono tutte occupate, poi vengono quelle libere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cast {
    /// Chi sta in ogni coppia, dalla cima dello schermo.
    pub slots: [Option<Shown>; SLOTS],
    /// Chi prende la stessa coppia più in basso, quando il primo è finito, e in quale dei posti in cui il
    /// copper può cambiarla (ADR 0097).
    pub again: [Option<(Shown, usize)>; SLOTS],
}

/// Mette gli animaletti `critters` negli sprite liberi, nell'ordine in cui arrivano. Due a altezze diverse
/// dividono una coppia, se in mezzo c'è una riga di `lines`, in ordine, in cui il copper può cambiarla. Se sono
/// troppi si vedono i più vicini al punto `near`, dov'è il dinoshark: chi sta uscendo di lato non toglie il posto
/// a chi gli sta accanto.
///
/// Di ogni quadro c'è una copia sola in Chip, con la sua posizione dentro (vedi [`crate::bank`]): se
/// due animaletti uguali ne vogliono lo stesso, il secondo prende il primo libero dopo.
#[must_use]
pub fn cast(critters: impl IntoIterator<Item = Shown>, near: i32, lines: &Reuses) -> Cast {
    let mut all = [None; MOST];
    let mut count = 0;
    for (place, critter) in all.iter_mut().zip(critters) {
        *place = Some(critter);
        count += 1;
    }
    let all = &mut all[..count];
    // Se avanza una coppia non serve dividere le altre: resta a un effetto.
    let pairs = if count < SLOTS {
        let mut pairs = Pairs::default();
        (0..count).for_each(|index| pairs.slots[index] = Some(index));
        pairs
    } else {
        let order: [usize; MOST] = core::array::from_fn(|index| index);
        Pairs::settle(all, &order[..count], lines).unwrap_or_else(|| {
            let mut order = order;
            let far = |index: &usize| all[*index].map(|it| (it.x - near).abs());
            order[..count].sort_unstable_by_key(|index| (far(index), *index));
            // Chi non trova posto resta fuori: si prova senza di lui.
            let mut kept = 0;
            for index in 0..count {
                order[kept] = order[index];
                if Pairs::settle(all, &order[..=kept], lines).is_some() {
                    kept += 1;
                }
            }
            Pairs::settle(all, &order[..kept], lines).unwrap_or_default()
        })
    };
    // Tutti i quadri diversi, prima quelli in alto e poi quelli che vengono sotto.
    let again = pairs.again.iter().flatten().map(|(index, _)| index);
    let mut taken = [0; 2 * SLOTS];
    for (count, index) in pairs.slots.iter().flatten().chain(again).enumerate() {
        let Some(mut critter) = all[*index] else {
            continue;
        };
        let same = |other: &usize, critter: &Shown| {
            all[*other].is_some_and(|other| critter.same_drawing(&other))
        };
        while taken[..count].iter().any(|other| same(other, &critter)) {
            critter.frame = (critter.frame + 1) % CRITTER_FRAMES;
        }
        all[*index] = Some(critter);
        taken[count] = *index;
    }
    Cast {
        slots: pairs.slots.map(|slot| all[slot?]),
        again: pairs.again.map(|again| {
            let (index, place) = again?;
            Some((all[index]?, place))
        }),
    }
}

/// Chi va in ogni coppia, come in [`Cast`], ma con il suo numero: copiare gli animaletti costa.
#[derive(Clone, Copy, Default)]
struct Pairs {
    slots: [Option<usize>; SLOTS],
    again: [Option<(usize, usize)>; SLOTS],
}

impl Pairs {
    /// Dà un posto a tutti gli animaletti `order` di `all`; `None` se uno resta fuori.
    fn settle(all: &[Option<Shown>], order: &[usize], lines: &Reuses) -> Option<Self> {
        let mut pairs = Self::default();
        for index in order {
            let y = all[*index]?.y;
            if !pairs.share(all, (*index, y), lines) {
                *pairs.slots.iter_mut().find(|slot| slot.is_none())? = Some(*index);
            }
        }
        Some(pairs)
    }

    /// Mette l'animaletto `index`, all'altezza `y`, nella coppia di un altro, sopra o sotto di lui, se c'è una
    /// riga libera in mezzo.
    fn share(&mut self, all: &[Option<Shown>], (index, y): (usize, i32), lines: &Reuses) -> bool {
        for pair in 0..SLOTS {
            let (Some(other), None) = (self.slots[pair], self.again[pair]) else {
                continue;
            };
            let Some(other_y) = all[other].as_ref().map(|other| other.y) else {
                continue;
            };
            let (above, below) = if y < other_y {
                ((index, y), (other, other_y))
            } else {
                ((other, other_y), (index, y))
            };
            // Nella riga dopo l'ultima l'hardware legge ancora la chiusura del primo.
            let first = above.1 + HEIGHT + 1;
            if first >= below.1 {
                continue;
            }
            let taken = |place: &usize| self.again.iter().flatten().any(|(_, used)| used == place);
            if let Some(place) = lines.between(first, below.1).find(|place| !taken(place)) {
                self.slots[pair] = Some(above.0);
                self.again[pair] = Some((below.0, place));
                return true;
            }
        }
        false
    }
}

impl Cast {
    /// Le coppie senza nessuno.
    #[must_use]
    pub fn free(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_none()).count()
    }
}

/// Le righe di un animaletto.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const HEIGHT: i32 = CRITTER_ROWS as i32;

#[cfg(test)]
mod tests;
