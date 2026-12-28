//! Interfaccia per far giocare un agente (ADR 0008).
//!
//! Protocollo JSON Lines: una richiesta per riga su stdin, una risposta per riga su stdout.
//!
//! ```text
//! {"cmd":"reset"}                                            nuova giornata sul primo livello della spiaggia
//! {"cmd":"reset","level":"S..B\n####"}                       nuova giornata su un livello a caratteri
//! {"cmd":"step","horizontal":"right","jump":true,"ticks":30} tiene l'intent per 30 passi
//! {"cmd":"observe"}                                          stato attuale, senza avanzare
//! ```
//!
//! Ogni risposta riporta `protocol`; in caso di errore contiene solo `protocol` ed `error`.

use std::io::{self, BufRead, Write};

use dinoshark_core::{Event, Horizontal, Intent, Level, Simulation, Tuning};
use serde::{Deserialize, Serialize};

/// Versione del protocollo: cambia quando una risposta o una richiesta cambia forma.
pub const PROTOCOL_VERSION: u32 = 1;

/// Al più un minuto di gioco per richiesta: l'agente deve guardare il risultato e decidere.
pub const MAX_TICKS_PER_STEP: u32 = 3600;

/// Colonne di livello mostrate nella vista, centrate sul dinoshark.
pub const VIEW_COLUMNS: i32 = 40;

const FIRST_LEVEL: &str = include_str!("../../../assets/levels/spiaggia-1.txt");

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Request {
    Reset {
        level: Option<String>,
    },
    Step {
        #[serde(default)]
        horizontal: Direction,
        #[serde(default)]
        jump: bool,
        #[serde(default = "one_tick")]
        ticks: u32,
    },
    Observe,
}

fn one_tick() -> u32 {
    1
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum Direction {
    Left,
    #[default]
    Still,
    Right,
}

impl From<Direction> for Horizontal {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::Left => Self::Left,
            Direction::Still => Self::Still,
            Direction::Right => Self::Right,
        }
    }
}

#[derive(Serialize)]
struct Observation {
    protocol: u32,
    tick: u64,
    day_over: bool,
    dinoshark: DinosharkState,
    events: Vec<TimedEvent>,
    /// I cibi mangiati oggi, nell'ordine.
    meal: Vec<&'static str>,
    view: String,
}

#[derive(Serialize)]
struct DinosharkState {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    grounded: bool,
}

#[derive(Serialize)]
struct TimedEvent {
    tick: u64,
    event: &'static str,
    /// Solo per `ate`: il cibo mangiato.
    #[serde(skip_serializing_if = "Option::is_none")]
    food: Option<&'static str>,
    /// Solo per `purified`: la specie dell'animaletto tornato normale.
    #[serde(skip_serializing_if = "Option::is_none")]
    critter: Option<&'static str>,
    /// Solo per `bumped`: la casella colpita con la testa, `[x, y]` con y verso l'alto.
    #[serde(skip_serializing_if = "Option::is_none")]
    tile: Option<[i32; 2]>,
}

impl TimedEvent {
    fn new(simulation: &Simulation, event: Event) -> Self {
        let named = |event| Self {
            tick: simulation.tick(),
            event,
            food: None,
            critter: None,
            tile: None,
        };
        match event {
            Event::Jumped => named("jumped"),
            Event::Landed => named("landed"),
            Event::FellInPit => named("fell_in_pit"),
            Event::ReachedBed => named("reached_bed"),
            Event::Bounced => named("bounced"),
            Event::Pushed => named("pushed"),
            Event::Ate(food) => Self {
                food: Some(food.name()),
                ..named("ate")
            },
            Event::Bumped(tile) => Self {
                tile: Some(tile.to_array()),
                ..named("bumped")
            },
            Event::Purified(index) => Self {
                critter: simulation
                    .critters()
                    .get(index)
                    .map(|critter| critter.species.name()),
                ..named("purified")
            },
        }
    }
}

#[derive(Serialize)]
struct Failure {
    protocol: u32,
    error: String,
}

/// Una partita guidata da un agente.
pub struct Session {
    simulation: Simulation,
}

impl Default for Session {
    /// Una giornata sul primo livello della spiaggia.
    fn default() -> Self {
        let level =
            Level::from_ascii(FIRST_LEVEL).expect("il primo livello della spiaggia è valido");
        Self {
            simulation: Simulation::new(level, Tuning::default()),
        }
    }
}

impl Session {
    /// Esegue una richiesta e restituisce la risposta, entrambe come una riga JSON.
    pub fn handle(&mut self, line: &str) -> String {
        match serde_json::from_str::<Request>(line) {
            Err(error) => failure(format!("richiesta non valida: {error}")),
            Ok(Request::Reset { level }) => self.reset(level.as_deref()),
            Ok(Request::Step {
                horizontal,
                jump,
                ticks,
            }) => self.step(Intent::new(horizontal.into(), jump), ticks),
            Ok(Request::Observe) => self.observe(Vec::new()),
        }
    }

    fn reset(&mut self, level: Option<&str>) -> String {
        match Level::from_ascii(level.unwrap_or(FIRST_LEVEL)) {
            Err(error) => failure(format!("livello non valido: {error}")),
            Ok(level) => {
                self.simulation = Simulation::new(level, Tuning::default());
                self.observe(Vec::new())
            }
        }
    }

    fn step(&mut self, intent: Intent, ticks: u32) -> String {
        if ticks == 0 || ticks > MAX_TICKS_PER_STEP {
            return failure(format!(
                "ticks deve essere tra 1 e {MAX_TICKS_PER_STEP}, ricevuto {ticks}"
            ));
        }
        let mut events = Vec::new();
        for _ in 0..ticks {
            for event in self.simulation.step(intent) {
                events.push(TimedEvent::new(&self.simulation, event));
            }
            if self.simulation.day_over() {
                break;
            }
        }
        self.observe(events)
    }

    fn observe(&self, events: Vec<TimedEvent>) -> String {
        let dinoshark = self.simulation.dinoshark();
        to_line(&Observation {
            protocol: PROTOCOL_VERSION,
            tick: self.simulation.tick(),
            day_over: self.simulation.day_over(),
            dinoshark: DinosharkState {
                x: dinoshark.position.x.to_f32(),
                y: dinoshark.position.y.to_f32(),
                vx: dinoshark.velocity.x.to_f32(),
                vy: dinoshark.velocity.y.to_f32(),
                grounded: dinoshark.grounded,
            },
            events,
            meal: self
                .simulation
                .meal()
                .iter()
                .map(|food| food.name())
                .collect(),
            view: self.simulation.render_view(VIEW_COLUMNS),
        })
    }
}

fn failure(error: String) -> String {
    to_line(&Failure {
        protocol: PROTOCOL_VERSION,
        error,
    })
}

fn to_line(response: &impl Serialize) -> String {
    serde_json::to_string(response).expect("le risposte hanno solo campi serializzabili")
}

/// Legge richieste da `input` e scrive le risposte su `output`, una per riga, fino alla fine
/// dell'input. Le righe vuote sono ignorate.
///
/// # Errors
///
/// Un errore di lettura o di scrittura.
pub fn run(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    serve(&mut input, &mut output)
}

/// Il ciclo di `run`, non generico: una sola istanza da coprire con i test.
fn serve(input: &mut dyn BufRead, output: &mut dyn Write) -> io::Result<()> {
    let mut session = Session::default();
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        writeln!(output, "{}", session.handle(&line))?;
        output.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
