//! Il file dei conti, con dos.library (ADR 0057).
//!
//! Durante il gioco `Forbid` ferma gli altri processi, e il disco ha bisogno di loro: chi salva a
//! schermo acceso toglie `Forbid` per quel momento. Le finestre con cui il sistema chiede un disco
//! sono spente: se il disco manca o è protetto la chiamata fallisce e il gioco va avanti.

use alloc::vec;
use core::ptr::{read_volatile, write_volatile};

use dinoshark_core::{Settings, Tally};

use super::{CLOSE_LIBRARY, DOS_NAME, OPEN_LIBRARY, call};
use crate::options::Choices;
use crate::save;

unsafe extern "C" {
    /// Chiama la funzione allo scostamento `offset` di dos.library.
    pub fn dinoshark_dos(base: u32, offset: i32, d1: u32, d2: u32, d3: u32) -> u32;
}

const FIND_TASK: i32 = -294;
/// In `Process`: la finestra per le domande del sistema; con -1 non ne fa.
const PR_WINDOW_PTR: u32 = 184;
const NO_REQUESTERS: u32 = u32::MAX;

pub const OPEN: i32 = -30;
pub const CLOSE: i32 = -36;
const READ: i32 = -42;
const WRITE: i32 = -48;
const DELETE_FILE: i32 = -72;
const RENAME: i32 = -78;
pub const MODE_OLDFILE: u32 = 1005;
const MODE_NEWFILE: u32 = 1006;

/// dos.library aperta, con le domande del sistema spente finché vive.
pub struct Disk {
    exec: u32,
    dos: u32,
    window_place: *mut u32,
    window: u32,
}

impl Disk {
    pub fn open(exec: u32) -> Option<Self> {
        // SAFETY: OpenLibrary(a1 = nome, d0 = versione) di exec.library; `PROGDIR:` c'è dalla 36.
        let dos = unsafe { call(exec, OPEN_LIBRARY, 36, 0, 0, DOS_NAME.as_ptr() as u32) };
        if dos == 0 {
            return None;
        }
        // SAFETY: FindTask(a1 = 0) dà il nostro processo; chi ci ha lanciato è AmigaDOS, quindi è un
        // `Process` e ha `pr_WindowPtr`.
        let window_place = unsafe { call(exec, FIND_TASK, 0, 0, 0, 0) + PR_WINDOW_PTR } as *mut u32;
        // SAFETY: il campo è nostro, e lo rimette a posto `drop`.
        let window = unsafe { read_volatile(window_place) };
        unsafe { write_volatile(window_place, NO_REQUESTERS) };
        Some(Self {
            exec,
            dos,
            window_place,
            window,
        })
    }

    /// Chiama una funzione di dos.library con quegli argomenti.
    fn dos(&self, offset: i32, d1: u32, d2: u32, d3: u32) -> u32 {
        // SAFETY: la libreria è aperta; chi chiama passa argomenti validi per la funzione.
        unsafe { dinoshark_dos(self.dos, offset, d1, d2, d3) }
    }

    /// I conti e le scelte salvati: dal file o, se lì non ci sono, dalla copia nuova che non ha fatto in tempo a
    /// prenderne il posto.
    pub fn load(&self) -> Option<(Tally, Settings, Choices)> {
        [save::FILE, save::NEW_FILE]
            .into_iter()
            .find_map(|name| self.read(name))
    }

    fn read(&self, name: &'static [u8]) -> Option<(Tally, Settings, Choices)> {
        let file = self.dos(OPEN, name.as_ptr() as u32, MODE_OLDFILE, 0);
        if file == 0 {
            return None;
        }
        let mut bytes = vec![0; save::MOST_BYTES];
        let most = u32::try_from(bytes.len()).unwrap_or(0);
        let length = self.dos(READ, file, bytes.as_mut_ptr() as u32, most);
        self.dos(CLOSE, file, 0, 0);
        // -1 è un errore di lettura.
        save::read(bytes.get(..usize::try_from(length).ok()?)?)
    }

    /// Scrive i conti in un file nuovo, che prende il posto del vecchio solo quando è intero.
    pub fn save(&self, tally: &Tally, settings: Settings, choices: Choices) -> bool {
        let text = save::text(tally, settings, choices);
        let length = u32::try_from(text.len()).unwrap_or(0);
        let [old, new] = [save::FILE, save::NEW_FILE].map(|name| name.as_ptr() as u32);
        let file = self.dos(OPEN, new, MODE_NEWFILE, 0);
        if file == 0 {
            return false;
        }
        let written = self.dos(WRITE, file, text.as_ptr() as u32, length);
        let closed = self.dos(CLOSE, file, 0, 0);
        if written != length || closed == 0 {
            self.dos(DELETE_FILE, new, 0, 0);
            return false;
        }
        self.dos(DELETE_FILE, old, 0, 0);
        self.dos(RENAME, new, old, 0) != 0
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        // SAFETY: come in `open`; CloseLibrary(a1 = libreria) di una libreria aperta lì.
        unsafe {
            write_volatile(self.window_place, self.window);
            call(self.exec, CLOSE_LIBRARY, 0, 0, 0, self.dos);
        }
    }
}
