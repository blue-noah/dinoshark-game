//! Il file dei dati letto senza fermare lo schermo (ADR 0066).
//!
//! Le richieste sono pacchetti di `AmigaDOS`, `ACTION_SEEK` e `ACTION_READ`, spediti al gestore del
//! disco senza aspettare la risposta: a ogni quadro si guarda se è arrivata. Il gestore e il disco
//! lavorano nei loro processi, quindi finché c'è da leggere `Forbid` non va chiamato. Ogni sezione va
//! direttamente dove serve, senza copie.

use alloc::collections::VecDeque;
use core::ptr::{read_volatile, write_volatile};

use dinoshark_core::{Food, Species};

use super::disk::{CLOSE, MODE_OLDFILE, OPEN, dinoshark_dos};
use super::{CLOSE_LIBRARY, DOS_NAME, Memory, OPEN_LIBRARY, call};
use crate::data::{self, Section};

const PUT_MSG: i32 = -366;
const GET_MSG: i32 = -372;
const WAIT_PORT: i32 = -384;
const CREATE_MSG_PORT: i32 = -666;
const DELETE_MSG_PORT: i32 = -672;

const ACTION_READ: u32 = 82;
const ACTION_SEEK: u32 = 1008;
/// `OFFSET_BEGINNING`, -1: ci si sposta contando dall'inizio del file.
const FROM_START: u32 = u32::MAX;

/// Un `StandardPacket`: il messaggio di Exec e subito dopo il pacchetto di `AmigaDOS`.
const PACKET_BYTES: usize = 68;
const NAME: u32 = 10;
const REPLY_PORT: u32 = 14;
const LENGTH: u32 = 18;
const PACKET: u32 = 20;
const LINK: u32 = PACKET;
const PORT: u32 = PACKET + 4;
const TYPE: u32 = PACKET + 8;
const RESULT: u32 = PACKET + 12;
const ARGUMENTS: u32 = PACKET + 20;
/// In `FileHandle`: la porta del gestore e il nome che lui dà al file.
const HANDLER: u32 = 8;
const HANDLER_FILE: u32 = 36;

/// Più letture di quante se ne chiedano mai insieme: una per cibo e qualche altra.
const MOST_LOADS: usize = Food::ALL.len() + 16;

/// Che cosa si legge.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Signature,
    Picture,
    Letters,
    /// Il granchio della schermata iniziale.
    TitleCrab,
    Foods,
    Background,
    Critters(Species),
    Moving,
}

/// Una lettura: la sezione del file e l'indirizzo dove va.
#[derive(Clone, Copy)]
struct Load {
    part: Part,
    from: Section,
    to: u32,
}

/// Le letture in coda e quella in viaggio, una alla volta.
pub struct Loader {
    exec: u32,
    dos: u32,
    file: u32,
    port: u32,
    packet: Option<Memory>,
    /// La lettura in viaggio, e se ci si sta ancora spostando dove comincia.
    flight: Option<(Load, bool)>,
    queue: VecDeque<Load>,
    /// A che byte del file si è.
    at: usize,
    failed: bool,
}

impl Loader {
    /// Apre il file dei dati; `None` se non c'è o è di un'altra versione.
    pub fn open(exec: u32) -> Option<Self> {
        // SAFETY: OpenLibrary(a1 = nome, d0 = versione) di exec.library.
        let dos = unsafe { call(exec, OPEN_LIBRARY, 36, 0, 0, DOS_NAME.as_ptr() as u32) };
        if dos == 0 {
            return None;
        }
        // Da qui in poi `drop` restituisce quello che c'è.
        let mut loader = Self {
            exec,
            dos,
            // SAFETY: Open(d1 = nome, d2 = modo) di dos.library e CreateMsgPort() di exec.library.
            file: unsafe { dinoshark_dos(dos, OPEN, data::FILE.as_ptr() as u32, MODE_OLDFILE, 0) },
            port: unsafe { call(exec, CREATE_MSG_PORT, 0, 0, 0, 0) },
            packet: Memory::any(exec, PACKET_BYTES),
            flight: None,
            // Tutto il posto che serve, subito: la coda vive quanto la partita, e crescendo resterebbe in
            // cima all'arena.
            queue: VecDeque::with_capacity(MOST_LOADS),
            at: 0,
            failed: false,
        };
        if loader.file == 0 || loader.port == 0 || loader.packet.is_none() {
            return None;
        }
        let mut signature = Memory::any(exec, data::HEADER.bytes)?;
        loader.ask(Part::Signature, data::HEADER, signature.address);
        (loader.wait_for(Part::Signature) && signature.bytes() == data::signature())
            .then_some(loader)
    }

    /// Mette in coda la lettura di `from` all'indirizzo `to`. Quella memoria deve restare viva, e non
    /// la tocca nessuno, finché la lettura non è finita o [`Loader::stop`] non l'ha tolta.
    pub fn ask(&mut self, part: Part, from: Section, to: u32) {
        self.queue.push_back(Load { part, from, to });
        self.poll();
    }

    /// Se tutto quello che si è chiesto per `part` è arrivato.
    pub fn has(&self, part: Part) -> bool {
        let waiting = |load: &Load| load.part == part;
        !self.failed
            && !self.queue.iter().any(waiting)
            && !self.flight.as_ref().is_some_and(|(load, _)| waiting(load))
    }

    /// Se il disco sta leggendo per noi.
    pub fn reading(&self) -> bool {
        self.flight.is_some()
    }

    /// Una lettura non è riuscita: il disco è stato tolto o è rovinato.
    pub fn failed(&self) -> bool {
        self.failed
    }

    /// Guarda se la risposta è arrivata, e fa partire la richiesta seguente.
    pub fn poll(&mut self) {
        if let Some((load, seeking)) = self.flight {
            // SAFETY: GetMsg(a0 = porta): sulla nostra porta arriva solo il nostro pacchetto.
            if unsafe { call(self.exec, GET_MSG, 0, 0, self.port, 0) } == 0 {
                return;
            }
            self.flight = None;
            let result = self.field(RESULT);
            // -1 è un errore, in tutti e due i casi.
            if seeking && result != u32::MAX {
                self.at = load.from.at;
                self.read(load);
                return;
            }
            if seeking || usize::try_from(result) != Ok(load.from.bytes) {
                self.failed = true;
                self.queue.clear();
                return;
            }
            self.at += load.from.bytes;
        }
        if let Some(load) = self.queue.pop_front() {
            if self.at == load.from.at {
                self.read(load);
            } else {
                let to = u32::try_from(load.from.at).unwrap_or(0);
                self.send(ACTION_SEEK, to, FROM_START);
                self.flight = Some((load, true));
            }
        }
    }

    fn read(&mut self, load: Load) {
        let bytes = u32::try_from(load.from.bytes).unwrap_or(0);
        self.send(ACTION_READ, load.to, bytes);
        self.flight = Some((load, false));
    }

    /// Aspetta la prossima risposta, senza occupare il processore.
    pub fn wait(&mut self) {
        if self.flight.is_some() {
            // SAFETY: WaitPort(a0 = porta), con il nostro pacchetto in viaggio.
            unsafe { call(self.exec, WAIT_PORT, 0, 0, self.port, 0) };
        }
        self.poll();
    }

    /// Aspetta che arrivi `part`; `false` se non si può leggere.
    pub fn wait_for(&mut self, part: Part) -> bool {
        while !self.has(part) && !self.failed {
            self.wait();
        }
        !self.failed
    }

    /// Rinuncia a quello che è in coda e aspetta la lettura in viaggio: dopo, la memoria data ad
    /// [`Loader::ask`] si può restituire.
    pub fn stop(&mut self) {
        self.queue.clear();
        while self.flight.is_some() {
            self.wait();
        }
    }

    /// Il campo del pacchetto allo scostamento `offset`.
    fn field(&self, offset: u32) -> u32 {
        self.packet.as_ref().map_or(u32::MAX, |packet| {
            // SAFETY: dentro il pacchetto, tornato a noi.
            unsafe { read_volatile((packet.address + offset) as *const u32) }
        })
    }

    /// Spedisce al gestore del file il pacchetto `action`, con i due argomenti dopo il file.
    fn send(&mut self, action: u32, second: u32, third: u32) {
        let Some(packet) = self.packet.as_ref().map(|packet| packet.address) else {
            return;
        };
        let put = |offset: u32, value: u32| {
            // SAFETY: dentro il pacchetto, che è nostro e non è in viaggio.
            unsafe { write_volatile((packet + offset) as *mut u32, value) };
        };
        // Un file di AmigaDOS è l'indirizzo del suo `FileHandle` diviso per quattro.
        let handle = self.file << 2;
        // SAFETY: il file è aperto, quindi il `FileHandle` c'è.
        let (handler, file) = unsafe {
            (
                read_volatile((handle + HANDLER) as *const u32),
                read_volatile((handle + HANDLER_FILE) as *const u32),
            )
        };
        put(NAME, packet + PACKET);
        put(REPLY_PORT, self.port);
        // SAFETY: come `put`; la lunghezza del messaggio è una parola sola.
        unsafe { write_volatile((packet + LENGTH) as *mut u16, PACKET_BYTES as u16) };
        put(LINK, packet);
        put(PORT, self.port);
        put(TYPE, action);
        for (offset, argument) in (ARGUMENTS..).step_by(4).zip([file, second, third]) {
            put(offset, argument);
        }
        // SAFETY: PutMsg(a0 = porta, a1 = messaggio) di exec.library, con un pacchetto intero.
        unsafe { call(self.exec, PUT_MSG, 0, 0, handler, packet) };
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        self.stop();
        // SAFETY: Close(d1 = file), DeleteMsgPort(a0 = porta) e CloseLibrary(a1 = libreria), di cose
        // aperte in `open`, e nessun pacchetto è in viaggio.
        unsafe {
            if self.file != 0 {
                dinoshark_dos(self.dos, CLOSE, self.file, 0, 0);
            }
            if self.port != 0 {
                call(self.exec, DELETE_MSG_PORT, 0, 0, self.port, 0);
            }
            call(self.exec, CLOSE_LIBRARY, 0, 0, 0, self.dos);
        }
    }
}
