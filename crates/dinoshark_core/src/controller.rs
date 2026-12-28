//! Il controller cinematico del dinoshark: un passo di movimento come funzione pura (ADR 0003, ADR 0004).

use alloc::vec::Vec;
use core::ops::RangeInclusive;

use glam::IVec2;

use crate::fixed::{Fixed, FixedVec2};
use crate::food::Food;
use crate::intent::Intent;
use crate::level::{Level, Tile};
use crate::tuning::Tuning;

/// Margine che separa "toccare" una casella da "entrarci": circa un decimillesimo di casella.
const EPSILON: Fixed = Fixed::from_raw(7);

/// Ciò che è successo in un passo: lo shell lo trasforma in animazioni e suoni.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Jumped,
    Landed,
    /// Il dinoshark è caduto in una buca e la bolla lo ha riportato sull'ultimo punto sicuro.
    FellInPit,
    ReachedBed,
    /// Il dinoshark ha mangiato un cibo.
    Ate(Food),
    /// Saltando, il dinoshark ha dato una testata a questa casella solida da sotto.
    Bumped(IVec2),
    /// L'animaletto `index` di [`crate::Simulation::critters`] ha perso il potere demoniaco.
    Purified(usize),
    /// Il dinoshark è rimbalzato sulla testa di un animaletto.
    Bounced,
    /// Un animaletto demoniaco ha spinto via il dinoshark.
    Pushed,
}

/// Lo stato fisico del dinoshark.
///
/// `position` è il centro della base del corpo, in caselle; `velocity` è in caselle al secondo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dinoshark {
    pub position: FixedVec2,
    pub velocity: FixedVec2,
    pub grounded: bool,
    ticks_since_grounded: u32,
    ticks_since_jump_pressed: Option<u32>,
    jump_held: bool,
    last_safe_position: FixedVec2,
    ticks_since_pushed: Option<u32>,
}

impl Dinoshark {
    /// Un dinoshark fermo in `position`, ancora da appoggiare: lo fa il primo passo.
    #[must_use]
    pub fn new(position: FixedVec2) -> Self {
        Self {
            position,
            velocity: FixedVec2::ZERO,
            grounded: false,
            ticks_since_grounded: u32::MAX,
            ticks_since_jump_pressed: None,
            jump_held: false,
            last_safe_position: position,
            ticks_since_pushed: None,
        }
    }

    /// Spinto da poco, il dinoshark vola via senza poter cambiare direzione.
    fn out_of_control(&self, tuning: &Tuning) -> bool {
        self.ticks_since_pushed
            .is_some_and(|ticks| ticks < tuning.push_control_ticks)
    }

    /// Spinto da poco, il dinoshark non può essere spinto di nuovo: lo shell lo fa lampeggiare.
    #[must_use]
    pub fn shielded(&self, tuning: &Tuning) -> bool {
        self.ticks_since_pushed
            .is_some_and(|ticks| ticks < tuning.push_grace_ticks)
    }

    /// Rimbalza verso l'alto a `speed`, come un salto: tenendo premuto il salto il rimbalzo resta
    /// alto.
    pub(crate) fn bounce(&mut self, speed: Fixed) {
        self.velocity.y = speed;
        self.grounded = false;
        self.ticks_since_grounded = u32::MAX;
    }

    /// Spinto via verso `direction` (+1 destra, -1 sinistra) con un saltello.
    pub(crate) fn push(&mut self, direction: i32, tuning: &Tuning) {
        self.velocity = FixedVec2::new(tuning.push_speed * direction, tuning.push_hop_speed);
        self.grounded = false;
        self.ticks_since_grounded = u32::MAX;
        self.ticks_since_pushed = Some(0);
    }

    fn can_jump(&self, tuning: &Tuning) -> bool {
        let buffered = self
            .ticks_since_jump_pressed
            .is_some_and(|ticks| ticks <= tuning.jump_buffer_ticks);
        let supported = self.grounded || self.ticks_since_grounded <= tuning.coyote_ticks;
        buffered && supported
    }

    fn remember_jump_button(&mut self, held: bool) {
        let pressed = held && !self.jump_held;
        self.jump_held = held;
        self.ticks_since_jump_pressed = if pressed {
            Some(0)
        } else {
            self.ticks_since_jump_pressed
                .map(|ticks| ticks.saturating_add(1))
        };
    }

    fn jump(&mut self, tuning: &Tuning) {
        self.velocity.y = tuning.jump_speed;
        self.grounded = false;
        self.ticks_since_grounded = u32::MAX;
        self.ticks_since_jump_pressed = None;
    }

    /// Il centro del corpo.
    #[must_use]
    pub fn center(&self, body: FixedVec2) -> FixedVec2 {
        self.position + FixedVec2::new(Fixed::ZERO, body.y.half())
    }

    /// Il centro del corpo è sopra una casella di questo tipo.
    fn is_over(&self, tile: Tile, level: &Level, body: FixedVec2) -> bool {
        let center = self.center(body);
        level.tile(tile_of(center.x), tile_of(center.y)) == tile
    }

    fn rescue_from_pit(&mut self) {
        self.position = self.last_safe_position;
        self.velocity = FixedVec2::ZERO;
        self.grounded = true;
        self.ticks_since_grounded = 0;
        self.ticks_since_jump_pressed = None;
    }
}

/// Avanza il dinoshark di un passo da 1/60 di secondo.
#[must_use]
pub fn step(
    current: &Dinoshark,
    intent: Intent,
    level: &Level,
    tuning: &Tuning,
) -> (Dinoshark, Vec<Event>) {
    let mut next = *current;
    let mut events = Vec::new();
    next.ticks_since_pushed = current
        .ticks_since_pushed
        .map(|ticks| ticks.saturating_add(1));

    // Mentre vola via spinto, il dinoshark non ascolta i comandi: il salto resta com'era.
    let out_of_control = current.out_of_control(tuning);
    let jump = if out_of_control {
        current.jump_held
    } else {
        intent.jump
    };
    if !out_of_control {
        // Vicino al letto il dinoshark rallenta: la giornata finisce con calma.
        let near_bed = level.bed().is_some_and(|bed| {
            bed.distance_squared(current.position) < tuning.bed_slow_distance.squared()
        });
        let top_speed = if near_bed {
            tuning.bed_walk_speed
        } else {
            tuning.run_speed
        };
        let acceleration = if current.grounded {
            tuning.ground_acceleration
        } else {
            tuning.air_acceleration
        };
        next.velocity.x = approach(
            next.velocity.x,
            top_speed * intent.horizontal.sign(),
            acceleration.per_tick(),
        );
    }

    let released = !jump && current.jump_held;
    next.remember_jump_button(jump);
    if next.can_jump(tuning) {
        next.jump(tuning);
        events.push(Event::Jumped);
    }
    if released {
        // Lasciando il tasto mentre sale il salto si accorcia; in discesa non cambia nulla.
        next.velocity.y = next
            .velocity
            .y
            .min(next.velocity.y * tuning.jump_cut_multiplier);
    }

    let at_apex = !next.grounded && jump && next.velocity.y.abs() < tuning.apex_speed_threshold;
    let gravity = if at_apex {
        tuning.gravity * tuning.apex_gravity_multiplier
    } else {
        tuning.gravity
    };
    next.velocity.y = (next.velocity.y - gravity.per_tick()).max(-tuning.max_fall_speed);

    move_horizontally(&mut next, level, tuning.body_size);
    if let Some(tile) = move_vertically(&mut next, level, tuning.body_size) {
        events.push(Event::Bumped(tile));
    }

    if next.grounded {
        if !current.grounded {
            events.push(Event::Landed);
        }
        next.ticks_since_grounded = 0;
        next.last_safe_position = next.position;
    } else {
        next.ticks_since_grounded = next.ticks_since_grounded.saturating_add(1);
    }

    if next.is_over(Tile::Bed, level, tuning.body_size) {
        events.push(Event::ReachedBed);
    }

    if tile_of(next.position.y) < -tuning.pit_depth {
        next.rescue_from_pit();
        events.push(Event::FellInPit);
    }

    (next, events)
}

/// Avvicina `value` a `target` di al più `max_delta`.
fn approach(value: Fixed, target: Fixed, max_delta: Fixed) -> Fixed {
    value + (target - value).clamp(-max_delta, max_delta)
}

/// Le caselle coperte dall'intervallo `[min, max]`, escluse quelle appena toccate sul bordo.
fn tiles_between(min: Fixed, max: Fixed) -> RangeInclusive<i32> {
    tile_of(min + EPSILON)..=tile_of(max - EPSILON)
}

/// La casella che contiene la coordinata.
pub(crate) const fn tile_of(coordinate: Fixed) -> i32 {
    coordinate.floor()
}

/// Il bordo di una casella dal lato da cui arriva chi va verso `ahead` (+1 o -1): quello sinistro
/// o in basso andando avanti, quello destro o in alto tornando indietro.
fn near_edge(tile: i32, ahead: i32) -> Fixed {
    Fixed::from_int(tile) + Fixed::HALF * (1 - ahead)
}

/// Sposta il dinoshark in orizzontale e lo ferma contro il primo blocco solido davanti a sé.
fn move_horizontally(dinoshark: &mut Dinoshark, level: &Level, body: FixedVec2) {
    let dx = dinoshark.velocity.x.per_tick();
    dinoshark.position.x += dx;
    // +1 verso destra, -1 verso sinistra.
    let ahead = dx.direction();
    let half_width = body.x.half();
    let column = tile_of(dinoshark.position.x + half_width * ahead);
    let rows = tiles_between(dinoshark.position.y, dinoshark.position.y + body.y);
    if rows.into_iter().any(|row| level.is_solid(column, row)) {
        dinoshark.position.x = near_edge(column, ahead) - half_width * ahead;
        dinoshark.velocity.x = Fixed::ZERO;
    }
}

/// Sposta il dinoshark in verticale: sotto lo appoggia a terra, sopra lo ferma contro il soffitto.
/// Sui ponti si appoggia solo scendendo da sopra: da sotto ci salta attraverso.
///
/// Restituisce la casella colpita con la testa, se salendo ha urtato un soffitto: la più vicina al
/// centro del dinoshark.
fn move_vertically(dinoshark: &mut Dinoshark, level: &Level, body: FixedVec2) -> Option<IVec2> {
    let before = dinoshark.position.y;
    let dy = dinoshark.velocity.y.per_tick();
    dinoshark.position.y += dy;
    // +1 verso l'alto, -1 verso il basso.
    let ahead = dy.direction();
    let rising = ahead == 1;
    // Salendo conta la testa, scendendo i piedi.
    let reach = if rising { body.y } else { Fixed::ZERO };
    let row = tile_of(dinoshark.position.y + reach);
    let half_width = body.x.half();
    let columns = tiles_between(
        dinoshark.position.x - half_width,
        dinoshark.position.x + half_width,
    );
    let from_above = !rising && before >= Fixed::from_int(row + 1) - EPSILON;
    let stops = |column| {
        level.is_solid(column, row) || from_above && level.tile(column, row) == Tile::Bridge
    };
    dinoshark.grounded = false;
    let x = dinoshark.position.x;
    let hit = columns
        .filter(|column| stops(*column))
        .min_by_key(|column| distance(*column, x))?;
    dinoshark.position.y = near_edge(row, ahead) - reach;
    dinoshark.velocity.y = Fixed::ZERO;
    dinoshark.grounded = !rising;
    // Si colpisce da sotto solo salendo: chi sale non atterra.
    (!dinoshark.grounded).then_some(IVec2::new(hit, row))
}

/// Distanza orizzontale tra il centro di una colonna e `x`.
fn distance(column: i32, x: Fixed) -> Fixed {
    (Fixed::from_int(column) + Fixed::HALF - x).abs()
}

#[cfg(test)]
mod tests;
