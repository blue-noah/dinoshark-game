//! Il controller cinematico del dinoshark: un passo di movimento come funzione pura (ADR 0003, ADR 0004).

use std::ops::RangeInclusive;

use glam::Vec2;

use crate::TICK_SECONDS;
use crate::food::Food;
use crate::intent::Intent;
use crate::level::{Level, Tile};
use crate::tuning::Tuning;

/// Margine che separa "toccare" una casella da "entrarci".
const EPSILON: f32 = 1e-4;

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
}

/// Lo stato fisico del dinoshark.
///
/// `position` è il centro della base del corpo, in caselle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dinoshark {
    pub position: Vec2,
    pub velocity: Vec2,
    pub grounded: bool,
    ticks_since_grounded: u32,
    ticks_since_jump_pressed: Option<u32>,
    jump_held: bool,
    last_safe_position: Vec2,
}

impl Dinoshark {
    /// Un dinoshark fermo in `position`, ancora da appoggiare: lo fa il primo passo.
    #[must_use]
    pub fn new(position: Vec2) -> Self {
        Self {
            position,
            velocity: Vec2::ZERO,
            grounded: false,
            ticks_since_grounded: u32::MAX,
            ticks_since_jump_pressed: None,
            jump_held: false,
            last_safe_position: position,
        }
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
    pub fn center(&self, body: Vec2) -> Vec2 {
        self.position + Vec2::new(0.0, body.y / 2.0)
    }

    /// Il centro del corpo è sopra una casella di questo tipo.
    fn is_over(&self, tile: Tile, level: &Level, body: Vec2) -> bool {
        let center = self.center(body);
        level.tile(tile_of(center.x), tile_of(center.y)) == tile
    }

    fn rescue_from_pit(&mut self) {
        self.position = self.last_safe_position;
        self.velocity = Vec2::ZERO;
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

    let acceleration = if current.grounded {
        tuning.ground_acceleration
    } else {
        tuning.air_acceleration
    };
    next.velocity.x = approach(
        next.velocity.x,
        intent.horizontal.sign() * tuning.run_speed,
        acceleration * TICK_SECONDS,
    );

    let released = !intent.jump && current.jump_held;
    next.remember_jump_button(intent.jump);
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

    let at_apex =
        !next.grounded && intent.jump && next.velocity.y.abs() < tuning.apex_speed_threshold;
    let gravity = if at_apex {
        tuning.gravity * tuning.apex_gravity_multiplier
    } else {
        tuning.gravity
    };
    next.velocity.y = (next.velocity.y - gravity * TICK_SECONDS).max(-tuning.max_fall_speed);

    move_horizontally(&mut next, level, tuning.body_size);
    move_vertically(&mut next, level, tuning.body_size);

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
fn approach(value: f32, target: f32, max_delta: f32) -> f32 {
    value + (target - value).clamp(-max_delta, max_delta)
}

/// Le caselle coperte dall'intervallo `[min, max]`, escluse quelle appena toccate sul bordo.
#[allow(clippy::cast_possible_truncation)]
fn tiles_between(min: f32, max: f32) -> RangeInclusive<i32> {
    ((min + EPSILON).floor() as i32)..=((max - EPSILON).floor() as i32)
}

/// La casella che contiene la coordinata.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn tile_of(coordinate: f32) -> i32 {
    coordinate.floor() as i32
}

#[allow(clippy::cast_precision_loss)]
fn edge_of(tile: i32) -> f32 {
    tile as f32
}

/// Sposta il dinoshark in orizzontale e lo ferma contro il primo blocco solido davanti a sé.
fn move_horizontally(dinoshark: &mut Dinoshark, level: &Level, body: Vec2) {
    let dx = dinoshark.velocity.x * TICK_SECONDS;
    dinoshark.position.x += dx;
    // +1 verso destra, -1 verso sinistra.
    let ahead = dx.signum();
    let half_width = body.x / 2.0;
    let column = tile_of(dinoshark.position.x + ahead * half_width);
    let rows = tiles_between(dinoshark.position.y, dinoshark.position.y + body.y);
    if rows.into_iter().any(|row| level.is_solid(column, row)) {
        // Il bordo della casella dal lato da cui arriva il dinoshark.
        let tile_edge = edge_of(column) + 0.5 - ahead * 0.5;
        dinoshark.position.x = tile_edge - ahead * half_width;
        dinoshark.velocity.x = 0.0;
    }
}

/// Sposta il dinoshark in verticale: sotto lo appoggia a terra, sopra lo ferma contro il soffitto.
/// Sui ponti si appoggia solo scendendo da sopra: da sotto ci salta attraverso.
fn move_vertically(dinoshark: &mut Dinoshark, level: &Level, body: Vec2) {
    let before = dinoshark.position.y;
    let dy = dinoshark.velocity.y * TICK_SECONDS;
    dinoshark.position.y += dy;
    // +1 verso l'alto, -1 verso il basso.
    let ahead = dy.signum();
    let reach = body.y * (0.5 + ahead * 0.5);
    let row = tile_of(dinoshark.position.y + reach);
    let half_width = body.x / 2.0;
    let columns = tiles_between(
        dinoshark.position.x - half_width,
        dinoshark.position.x + half_width,
    );
    let from_above = ahead.is_sign_negative() && before >= edge_of(row + 1) - EPSILON;
    let stops = |column| {
        level.is_solid(column, row) || from_above && level.tile(column, row) == Tile::Bridge
    };
    dinoshark.grounded = false;
    if columns.into_iter().any(stops) {
        // Il bordo della casella dal lato da cui arriva il dinoshark.
        let tile_edge = edge_of(row) + 0.5 - ahead * 0.5;
        dinoshark.position.y = tile_edge - reach;
        dinoshark.velocity.y = 0.0;
        dinoshark.grounded = ahead.is_sign_negative();
    }
}

#[cfg(test)]
mod tests;
