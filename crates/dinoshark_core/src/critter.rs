//! Gli animaletti della spiaggia, del bosco e della neve, che un potere demoniaco rende dispettosi (ADR 0017).
//!
//! Un animaletto demoniaco va avanti e indietro sulla sua piattaforma e spinge via il dinoshark
//! che lo tocca di lato. Torna normale se il dinoshark gli salta sopra o dà una testata alla
//! piattaforma su cui cammina; da normale passeggia tranquillo e non spinge più nessuno.
//!
//! I demonietti sono diavoletti che volano avanti e indietro intorno a casa loro. Tornati normali
//! diventano angioletti e salgono in cielo, senza più toccare nessuno.

use glam::IVec2;

use crate::controller::tile_of;
use crate::fixed::{Fixed, FixedVec2};
use crate::level::{Level, Tile};

/// Larghezza e altezza del corpo di un animaletto, in caselle.
pub const CRITTER_SIZE: FixedVec2 = FixedVec2::new(Fixed::ratio(4, 5), Fixed::ratio(3, 5));

/// Le specie di animaletti.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Species {
    Crab,
    Snail,
    Imp,
    /// Il riccio del bosco.
    Hedgehog,
    /// Il pinguino della neve.
    Penguin,
}

impl Species {
    pub const ALL: [Self; 5] = [
        Self::Crab,
        Self::Snail,
        Self::Imp,
        Self::Hedgehog,
        Self::Penguin,
    ];

    /// La posizione in [`Species::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// Il simbolo nei livelli disegnati a caratteri: maiuscolo, perché le minuscole sono i cibi.
    #[must_use]
    pub fn symbol(self) -> char {
        match self {
            Self::Crab => 'G',
            Self::Snail => 'L',
            Self::Imp => 'D',
            Self::Hedgehog => 'R',
            Self::Penguin => 'P',
        }
    }

    #[must_use]
    pub fn from_symbol(symbol: char) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|species| species.symbol() == symbol)
    }

    /// Il nome usato per i file dei disegni e dall'interfaccia per agenti.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Crab => "crab",
            Self::Snail => "snail",
            Self::Imp => "imp",
            Self::Hedgehog => "hedgehog",
            Self::Penguin => "penguin",
        }
    }

    /// Velocità da demoniaco, in caselle al secondo: il granchio corre, la lumaca no, il pinguino
    /// zampetta.
    #[must_use]
    pub fn speed(self) -> Fixed {
        match self {
            Self::Crab => Fixed::ratio(8, 5),
            Self::Snail => Fixed::ratio(7, 10),
            Self::Imp => Fixed::ratio(6, 5),
            Self::Hedgehog => Fixed::ratio(11, 10),
            Self::Penguin => Fixed::ratio(9, 10),
        }
    }

    /// Vola invece di camminare: non ha bisogno di terra sotto.
    #[must_use]
    pub fn flies(self) -> bool {
        self == Self::Imp
    }
}

/// Quanto lontano da casa vola un demonietto, in caselle.
pub const PATROL: Fixed = Fixed::ratio(5, 2);
/// Un demonietto vola un po' sopra il fondo della casella in cui è disegnato.
pub const HOVER: Fixed = Fixed::ratio(1, 5);
/// Da angioletto sale in cielo a questa velocità, in caselle al secondo.
pub const RISE_SPEED: Fixed = Fixed::ratio(3, 2);

/// Da normale un animaletto passeggia più piano: a metà velocità.
pub const CALM_SPEED_FACTOR: Fixed = Fixed::HALF;

/// Un animaletto sulla spiaggia.
///
/// `position` è il centro della base del corpo, in caselle, sempre appoggiato su una riga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Critter {
    pub species: Species,
    pub position: FixedVec2,
    /// +1 verso destra, -1 verso sinistra.
    pub direction: i32,
    pub demonic: bool,
    /// Dove è nato: un demonietto non se ne allontana più di [`PATROL`].
    pub home: FixedVec2,
    /// Quanto corre da demoniaco rispetto alla velocità della sua specie: dipende dalla difficoltà.
    pub pace: Fixed,
}

impl Critter {
    /// Un animaletto demoniaco nella casella `tile`, girato verso sinistra: verso il dinoshark,
    /// che arriva da lì.
    #[must_use]
    pub fn new(species: Species, tile: IVec2) -> Self {
        let hover = if species.flies() { HOVER } else { Fixed::ZERO };
        let position = FixedVec2::from_tile(tile) + FixedVec2::new(Fixed::HALF, hover);
        Self {
            species,
            position,
            direction: -1,
            demonic: true,
            home: position,
            pace: Fixed::ONE,
        }
    }

    /// Velocità attuale, in caselle al secondo.
    #[must_use]
    pub fn speed(&self) -> Fixed {
        if self.demonic {
            self.species.speed() * self.pace
        } else {
            self.species.speed() * CALM_SPEED_FACTOR
        }
    }

    /// Avanza di un passo. Contro un muro o sul bordo della piattaforma si gira e torna indietro:
    /// non cade mai.
    #[must_use]
    pub fn step(&self, level: &Level) -> Self {
        let mut next = *self;
        if self.species.flies() && !self.demonic {
            next.position.y += RISE_SPEED.per_tick();
            return next;
        }
        let x = self.position.x + self.speed().per_tick() * self.direction;
        let free = if self.species.flies() {
            self.can_fly(x, self.direction, level)
        } else {
            self.can_stand(x, self.direction, level)
        };
        if free {
            next.position.x = x;
        } else {
            next.direction = -self.direction;
        }
        next
    }

    /// Spostato di `dx` da chi lo spinge, l'animaletto si allontana in quella direzione; se lì
    /// c'è un muro o il vuoto resta dov'è. Restituisce se si è spostato.
    pub(crate) fn shove(&mut self, dx: Fixed, level: &Level) -> bool {
        let x = self.position.x + dx;
        let direction = dx.direction();
        let moved = self.can_stand(x, direction, level);
        if moved {
            self.position.x = x;
            self.direction = direction;
        }
        moved
    }

    /// Con il centro in `x`, il lato verso `direction` non entra in un muro e ha terra sotto.
    fn can_stand(&self, x: Fixed, direction: i32, level: &Level) -> bool {
        let column = tile_of(x + CRITTER_SIZE.x.half() * direction);
        let row = self.row();
        let floor = level.tile(column, row - 1);
        !level.is_solid(column, row) && matches!(floor, Tile::Solid | Tile::Bridge)
    }

    /// Con il centro in `x`, il lato verso `direction` non entra in un muro e casa è vicina.
    fn can_fly(&self, x: Fixed, direction: i32, level: &Level) -> bool {
        let column = tile_of(x + CRITTER_SIZE.x.half() * direction);
        !level.is_solid(column, self.row()) && (x - self.home.x).abs() <= PATROL
    }

    /// La riga in cui sta il corpo.
    fn row(&self) -> i32 {
        tile_of(self.position.y + Fixed::HALF)
    }

    /// Il potere demoniaco se ne va: da ora l'animaletto è normale.
    pub fn purify(&mut self) {
        self.demonic = false;
    }

    /// La casella su cui l'animaletto è appoggiato.
    #[must_use]
    pub fn standing_on(&self) -> IVec2 {
        IVec2::new(tile_of(self.position.x), self.row() - 1)
    }

    /// Il rettangolo del corpo: angolo in basso a sinistra e in alto a destra.
    #[must_use]
    pub fn bounds(&self) -> (FixedVec2, FixedVec2) {
        let half = FixedVec2::new(CRITTER_SIZE.x.half(), Fixed::ZERO);
        (
            self.position - half,
            self.position + half + FixedVec2::new(Fixed::ZERO, CRITTER_SIZE.y),
        )
    }
}

#[cfg(test)]
mod tests;
