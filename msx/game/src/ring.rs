//! Quali colonne del livello stanno nella VRAM.
//!
//! Lo schermo scorre su due pagine affiancate, 16 colonne di caselle in cerchio: la colonna `c` del livello
//! sta nella colonna `c % 16`. Se ne vedono nove; le altre si disegnano prima che servano, una casella
//! per volta, mentre il gioco pensa ad altro.

/// Le colonne delle due pagine.
pub const COLUMNS: u8 = 16;
/// Le caselle di una colonna.
pub const ROWS: u8 = 8;
/// Quante colonne avere pronte prima della prima che si vede, e da lei in poi.
const BEHIND: u8 = 2;
const AHEAD: u8 = 13;

/// Le colonne pronte, da `low` a `high` esclusa, e quella in corso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ring {
    low: u8,
    high: u8,
    /// La colonna in corso e la prossima riga.
    column: u8,
    row: u8,
    /// Le colonne del livello.
    width: u8,
}

impl Ring {
    /// Niente di pronto, in un livello di `width` colonne.
    #[must_use]
    pub const fn new(width: u8) -> Self {
        Self {
            low: 0,
            high: 0,
            column: 0,
            row: ROWS,
            width,
        }
    }

    /// La prossima casella da disegnare, colonna e riga dall'alto, quando la prima colonna che si vede è
    /// `first`; `None` se è tutto pronto.
    pub fn next(&mut self, first: u8) -> Option<(u8, u8)> {
        if self.row == ROWS {
            self.column = self.choose(first)?;
            self.row = 0;
        }
        let cell = (self.column, self.row);
        self.row += 1;
        if self.row == ROWS {
            if self.column == self.high {
                self.high += 1;
            } else {
                self.low = self.column;
            }
        }
        Some(cell)
    }

    /// La colonna da cominciare. Quella che le fa posto, dall'altra parte del cerchio, da subito non è più
    /// pronta.
    fn choose(&mut self, first: u8) -> Option<u8> {
        let from = first.saturating_sub(BEHIND);
        let to = first.saturating_add(AHEAD).min(self.width);
        if from > self.high || to < self.low {
            // Un salto: si ricomincia da capo.
            (self.low, self.high) = (from, from);
        }
        if self.high < to {
            self.low = self.low.max((self.high + 1).saturating_sub(COLUMNS));
            Some(self.high)
        } else if self.low > from {
            self.high = self.high.min(self.low - 1 + COLUMNS);
            Some(self.low - 1)
        } else {
            None
        }
    }

    /// Se le colonne che si vedono da `first` sono pronte.
    #[must_use]
    pub fn covers(&self, first: u8) -> bool {
        self.low <= first && self.high >= first.saturating_add(9).min(self.width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Il cerchio come lo vede il VDP: quale colonna del livello c'è in ogni posto.
    struct Screen([Option<u8>; 16]);

    impl Screen {
        fn paint(&mut self, ring: &mut Ring, first: u8) -> bool {
            let Some((column, row)) = ring.next(first) else {
                return false;
            };
            let place = &mut self.0[usize::from(column % COLUMNS)];
            *place = (row == ROWS - 1).then_some(column);
            true
        }

        fn shows(&self, first: u8, width: u8) -> bool {
            (first..(first + 9).min(width)).all(|c| self.0[usize::from(c % COLUMNS)] == Some(c))
        }
    }

    #[test]
    fn given_an_empty_ring_when_painting_until_done_then_the_screen_is_covered() {
        for first in [0, 1, 30, 63, 64] {
            let (mut ring, mut screen) = (Ring::new(72), Screen([None; 16]));
            while screen.paint(&mut ring, first) {}

            assert!(ring.covers(first) && screen.shows(first, 72), "{first}");
        }
    }

    #[test]
    fn given_a_walk_there_and_back_when_painting_then_whatever_is_covered_is_on_the_screen() {
        let (mut ring, mut screen) = (Ring::new(72), Screen([None; 16]));
        while screen.paint(&mut ring, 0) {}
        let road = (0..64)
            .chain((20..64).rev())
            .chain(20..50)
            .chain((0..50).rev());
        for first in road {
            for _ in 0..8 {
                screen.paint(&mut ring, first);
                assert!(!ring.covers(first) || screen.shows(first, 72), "{first}");
            }
            assert!(ring.covers(first), "in ritardo alla colonna {first}");
        }
    }

    #[test]
    fn given_a_jump_far_away_when_painting_then_the_ring_starts_again_from_there() {
        let (mut ring, mut screen) = (Ring::new(72), Screen([None; 16]));
        while screen.paint(&mut ring, 50) {}
        while screen.paint(&mut ring, 0) {}

        assert!(ring.covers(0) && screen.shows(0, 72));
    }
}
