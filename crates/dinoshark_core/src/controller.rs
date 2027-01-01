//! Il controller cinematico del dinoshark: un passo di movimento come funzione pura (ADR 0003, ADR 0004).

use alloc::vec::Vec;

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
    memory: Memory,
}

/// Ciò che il passo prima ha già guardato nel livello, che non cambia: finché il corpo sta nelle stesse
/// caselle la risposta è la stessa, e guardare di nuovo costa (ADR 0076).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Memory {
    /// Le colonne sotto i piedi in cui il dinoshark era fermo a terra.
    footing: Option<(i16, i16)>,
    /// La riga, e le colonne, in cui in volo non ha trovato né pavimento né soffitto.
    open: Option<(i16, i16, i16)>,
    /// La colonna davanti e le righe del corpo in cui non c'era un muro.
    clear: Option<(i16, i16, i16)>,
    /// L'ultima casella in cui era il centro del corpo, se non c'era un letto.
    awake: Option<(i16, i16)>,
    /// L'ultima velocità orizzontale e il suo spostamento in un passo.
    stride: (Fixed, Fixed),
}

/// Ciò che è successo al dinoshark in un passo, nell'ordine in cui è successo. Quasi sempre niente: la
/// lista degli eventi, che chiede memoria, si fa solo se c'è qualcosa da dire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "ogni evento può esserci o no, insieme agli altri"
)]
pub(crate) struct Moves {
    jumped: bool,
    bumped: Option<IVec2>,
    landed: bool,
    reached_bed: bool,
    fell_in_pit: bool,
}

impl Moves {
    pub(crate) fn events(self) -> Vec<Event> {
        let happened = [
            self.jumped.then_some(Event::Jumped),
            self.bumped.map(Event::Bumped),
            self.landed.then_some(Event::Landed),
            self.reached_bed.then_some(Event::ReachedBed),
            self.fell_in_pit.then_some(Event::FellInPit),
        ];
        happened.into_iter().flatten().collect()
    }
}

/// Ciò che i parametri danno a ogni passo: le divisioni si fanno una volta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Steps {
    ground_acceleration: Fixed,
    air_acceleration: Fixed,
    gravity: Fixed,
    apex_gravity: Fixed,
    /// Il quadrato di [`Tuning::bed_slow_distance`].
    bed_slow_squared: Fixed,
}

impl Steps {
    pub(crate) fn new(tuning: &Tuning) -> Self {
        Self {
            ground_acceleration: tuning.ground_acceleration.per_tick(),
            air_acceleration: tuning.air_acceleration.per_tick(),
            gravity: tuning.gravity.per_tick(),
            apex_gravity: (tuning.gravity * tuning.apex_gravity_multiplier).per_tick(),
            bed_slow_squared: tuning.bed_slow_distance.squared(),
        }
    }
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
            memory: Memory::default(),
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

    /// Il centro del corpo è sul letto.
    fn is_in_bed(&mut self, level: &Level, body: FixedVec2) -> bool {
        let center = self.center(body);
        let (column, row) = (center.x.tile(), center.y.tile());
        if self.memory.awake == Some((column, row)) {
            return false;
        }
        let in_bed = level.tile(column.into(), row.into()) == Tile::Bed;
        self.memory.awake = (!in_bed).then_some((column, row));
        in_bed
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
    let moves = next.advance(intent, level, tuning, &Steps::new(tuning));
    (next, moves.events())
}

impl Dinoshark {
    /// Come [`step`], sul posto.
    pub(crate) fn advance(
        &mut self,
        intent: Intent,
        level: &Level,
        tuning: &Tuning,
        steps: &Steps,
    ) -> Moves {
        let was_grounded = self.grounded;
        let mut moves = Moves::default();
        // Mentre vola via spinto, il dinoshark non ascolta i comandi: il salto resta com'era.
        let out_of_control = self.out_of_control(tuning);
        self.ticks_since_pushed = self.ticks_since_pushed.map(|ticks| ticks.saturating_add(1));
        let jump = if out_of_control {
            self.jump_held
        } else {
            intent.jump
        };
        if !out_of_control {
            // Vicino al letto il dinoshark rallenta: la giornata finisce con calma.
            let top_speed = if self.is_near_bed(level, tuning, steps) {
                tuning.bed_walk_speed
            } else {
                tuning.run_speed
            };
            let acceleration = if was_grounded {
                steps.ground_acceleration
            } else {
                steps.air_acceleration
            };
            self.velocity.x = approach(
                self.velocity.x,
                top_speed.toward(intent.horizontal.sign()),
                acceleration,
            );
        }

        let released = !jump && self.jump_held;
        self.remember_jump_button(jump);
        if self.can_jump(tuning) {
            self.jump(tuning);
            moves.jumped = true;
        }
        if released {
            // Lasciando il tasto mentre sale il salto si accorcia; in discesa non cambia nulla.
            self.velocity.y = self
                .velocity
                .y
                .min(self.velocity.y * tuning.jump_cut_multiplier);
        }

        // A terra la gravità la annulla il pavimento: se sotto i piedi non è cambiato niente non serve rifarla.
        // Chi è a terra non ha velocità verticale: un salto, un rimbalzo e una spinta lo staccano.
        let resting = was_grounded && self.grounded;
        move_horizontally(self, level, tuning.body_size);
        let footing = columns_under(self.position.x, tuning.body_size);
        if !(resting && self.memory.footing == Some(footing)) {
            self.fall(jump, tuning, steps);
            moves.bumped = move_vertically(self, level, footing, tuning.body_size);
            self.memory.footing = self.grounded.then_some(footing);
        }

        if self.grounded {
            moves.landed = !was_grounded;
            self.ticks_since_grounded = 0;
            self.last_safe_position = self.position;
        } else {
            self.ticks_since_grounded = self.ticks_since_grounded.saturating_add(1);
        }

        moves.reached_bed = self.is_in_bed(level, tuning.body_size);
        if i32::from(self.position.y.tile()) < -tuning.pit_depth {
            self.rescue_from_pit();
            moves.fell_in_pit = true;
        }

        moves
    }

    /// Il letto è a meno di [`Tuning::bed_slow_distance`]. La distanza costa delle moltiplicazioni: si calcola
    /// solo nelle colonne intorno al letto.
    fn is_near_bed(&self, level: &Level, tuning: &Tuning, steps: &Steps) -> bool {
        level.bed().is_some_and(|bed| {
            let columns = i32::from(bed.x.tile().abs_diff(self.position.x.tile()));
            columns <= tuning.bed_slow_distance.floor() + 1
                && bed.distance_squared(self.position) < steps.bed_slow_squared
        })
    }

    /// Lo spostamento orizzontale di un passo: la velocità cambia di rado, e la divisione non si rifà.
    fn stride(&mut self) -> Fixed {
        let (speed, stride) = self.memory.stride;
        if speed == self.velocity.x {
            return stride;
        }
        let stride = self.velocity.x.per_tick();
        self.memory.stride = (self.velocity.x, stride);
        stride
    }

    /// La gravità di un passo, più debole in cima al salto con il tasto `jump` premuto.
    fn fall(&mut self, jump: bool, tuning: &Tuning, steps: &Steps) {
        let at_apex = !self.grounded && jump && self.velocity.y.abs() < tuning.apex_speed_threshold;
        let gravity = if at_apex {
            steps.apex_gravity
        } else {
            steps.gravity
        };
        self.velocity.y = (self.velocity.y - gravity).max(-tuning.max_fall_speed);
    }
}

/// Avvicina `value` a `target` di al più `max_delta`.
fn approach(value: Fixed, target: Fixed, max_delta: Fixed) -> Fixed {
    if value == target {
        return value;
    }
    value + (target - value).max(-max_delta).min(max_delta)
}

/// Le caselle coperte dall'intervallo `[min, max]`, escluse quelle appena toccate sul bordo.
fn tiles_between(min: Fixed, max: Fixed) -> (i16, i16) {
    ((min + EPSILON).tile(), (max - EPSILON).tile())
}

/// Le colonne, prima e ultima, sotto un corpo con il centro in `x`.
fn columns_under(x: Fixed, body: FixedVec2) -> (i16, i16) {
    let half_width = body.x.half();
    tiles_between(x - half_width, x + half_width)
}

/// La casella che contiene la coordinata.
pub(crate) const fn tile_of(coordinate: Fixed) -> i32 {
    coordinate.floor()
}

/// Il bordo di una casella dal lato da cui arriva chi va verso `ahead` (+1 o -1): quello sinistro
/// o in basso andando avanti, quello destro o in alto tornando indietro.
fn near_edge(tile: i16, ahead: i32) -> Fixed {
    Fixed::from_int(tile.into()) + Fixed::HALF - Fixed::HALF.toward(ahead)
}

/// Sposta il dinoshark in orizzontale e lo ferma contro il primo blocco solido davanti a sé.
fn move_horizontally(dinoshark: &mut Dinoshark, level: &Level, body: FixedVec2) {
    let dx = dinoshark.stride();
    dinoshark.position.x += dx;
    // +1 verso destra, -1 verso sinistra.
    let ahead = dx.direction();
    let half_width = body.x.half();
    let column = (dinoshark.position.x + half_width.toward(ahead)).tile();
    let (low, high) = tiles_between(dinoshark.position.y, dinoshark.position.y + body.y);
    if dinoshark.memory.clear == Some((column, low, high)) {
        return;
    }
    if (low..=high).any(|row| level.is_solid(column.into(), row.into())) {
        dinoshark.position.x = near_edge(column, ahead) - half_width.toward(ahead);
        dinoshark.velocity.x = Fixed::ZERO;
    } else {
        dinoshark.memory.clear = Some((column, low, high));
    }
}

/// Sposta il dinoshark in verticale: sotto lo appoggia a terra, sopra lo ferma contro il soffitto.
/// Sui ponti si appoggia solo scendendo da sopra: da sotto ci salta attraverso.
///
/// Restituisce la casella colpita con la testa, se salendo ha urtato un soffitto: la più vicina al
/// centro del dinoshark.
fn move_vertically(
    dinoshark: &mut Dinoshark,
    level: &Level,
    footing: (i16, i16),
    body: FixedVec2,
) -> Option<IVec2> {
    let before = dinoshark.position.y;
    let dy = dinoshark.velocity.y.per_tick();
    dinoshark.position.y += dy;
    // +1 verso l'alto, -1 verso il basso.
    let ahead = dy.direction();
    let rising = ahead == 1;
    // Salendo conta la testa, scendendo i piedi.
    let reach = if rising { body.y } else { Fixed::ZERO };
    let row = (dinoshark.position.y + reach).tile();
    dinoshark.grounded = false;
    let around = Some((row, footing.0, footing.1));
    if dinoshark.memory.open == around {
        return None;
    }
    let from_above = !rising && before >= Fixed::from_int(i32::from(row) + 1) - EPSILON;
    let stops = |column: i16| {
        let tile = level.tile(column.into(), row.into());
        tile == Tile::Solid || from_above && tile == Tile::Bridge
    };
    let x = dinoshark.position.x;
    let hit = (footing.0..=footing.1)
        .filter(|column| stops(*column))
        .min_by_key(|column| distance(*column, x));
    let Some(hit) = hit else {
        dinoshark.memory.open = around;
        return None;
    };
    dinoshark.position.y = near_edge(row, ahead) - reach;
    dinoshark.velocity.y = Fixed::ZERO;
    dinoshark.grounded = !rising;
    // Si colpisce da sotto solo salendo: chi sale non atterra.
    rising.then_some(IVec2::new(hit.into(), row.into()))
}

/// Distanza orizzontale tra il centro di una colonna e `x`.
fn distance(column: i16, x: Fixed) -> Fixed {
    (Fixed::from_int(column.into()) + Fixed::HALF - x).abs()
}

#[cfg(test)]
mod tests;
