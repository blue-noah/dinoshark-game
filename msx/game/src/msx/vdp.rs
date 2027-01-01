//! Le porte e i registri del V9968.
//!
//! Lo schermo è lo SCREEN 8 con la tavolozza estesa, un byte per punto e 256 colori scelti tra 32 768, con gli
//! sprite di modo 3. La VRAM, 256 KB in quattro pagine da 256 × 256: 0 e 1 lo schermo, che scorre in cerchio
//! da una all'altra, 2 i fogli degli sprite e le loro due tabelle, 3 le caselle. Viene da HiraHira.

use super::call::{port_in, port_out};

/// La prima porta del VDP della macchina, e quella di un V9968 su cartuccia.
const BUILT_IN: u8 = 0x98;
const CARTRIDGE: u8 = 0x88;

/// La prima porta del V9968, anche per l'assembly.
#[unsafe(no_mangle)]
pub static mut VDP_PORT: u8 = 0;

const CONTROL: u8 = 1;
/// La porta del V9968: le interruzioni e il blocco dei registri estesi.
const INTERRUPTS: u8 = 4;
/// Il numero che il V9968 dà in S#1 quando è sbloccato e nel modo esteso.
const V9968: u8 = 3;

fn port(offset: u8) -> u8 {
    // SAFETY: lo scrive solo `find`, all'avvio.
    unsafe { VDP_PORT + offset }
}

fn output(offset: u8, value: u8) {
    // SAFETY: solo le porte del VDP.
    unsafe { port_out(port(offset), value) };
}

/// Le interruzioni sono spente.
fn register(number: u8, value: u8) {
    output(CONTROL, value);
    output(CONTROL, 0x80 | number);
}

fn status(number: u8) -> u8 {
    register(15, number);
    // SAFETY: come in `output`.
    let value = unsafe { port_in(port(CONTROL)) };
    register(15, 0);
    value
}

/// Cerca il V9968, prima nella macchina e poi su cartuccia, e lo sblocca. Le interruzioni sono spente.
pub fn find() -> bool {
    [BUILT_IN, CARTRIDGE].into_iter().any(|first| {
        // SAFETY: l'unico punto che lo scrive.
        unsafe { VDP_PORT = first };
        output(INTERRUPTS, 0);
        register(21, 0x3A);
        (status(1) >> 1) & 0x1F == V9968
    })
}

#[cfg(not(feature = "core-check"))]
pub use game::*;

#[cfg(not(feature = "core-check"))]
mod game {
    use core::ptr::{addr_of, addr_of_mut};

    use super::super::call::{
        command, command_ready, halt, irq_off, irq_on, rom_out, rom_read, rom_source, serve_frames,
        sprites_out,
    };
    use super::{BUILT_IN, CONTROL, output, port, register};

    const DATA: u8 = 0;
    const PALETTE: u8 = 2;
    /// Gli agganci del BIOS: H.KEYI, a ogni interruzione, e H.TIMI, a ogni quadro del VDP della macchina.
    const KEYI: u16 = 0xFD9A;
    const TIMI: u16 = 0xFD9F;

    /// I quadri contati dall'interruzione.
    #[unsafe(no_mangle)]
    static mut FRAMES: u8 = 0;
    /// Il byte alto, con il bit di scrittura, della tabella degli sprite che non si vede: 2FA00h o 2FE00h.
    #[unsafe(no_mangle)]
    static mut HIDDEN_TABLE: u8 = 0;
    /// Se la tabella nascosta e lo scorrimento sono pronti per il prossimo quadro.
    #[unsafe(no_mangle)]
    static mut READY: u8 = 0;
    /// R#23, R#26 e R#27 per il prossimo quadro.
    #[unsafe(no_mangle)]
    static mut SCROLL: [u8; 3] = [0; 3];

    /// Una parte dei dati della ROM: il banco, l'indirizzo in pagina 2, multiplo di 256, e i byte; 0 sono
    /// 65 536.
    #[derive(Clone, Copy)]
    pub struct Part {
        pub bank: u8,
        pub address: u16,
        pub length: u16,
    }

    impl Part {
        /// `length` byte dal blocco `block`, da 256 byte.
        pub const fn blocks(self, block: u8, length: u16) -> Self {
            let block = (self.address >> 8 & 0x3F) + block as u16;
            Self {
                bank: self.bank + (block >> 6) as u8,
                address: 0x8000 | (block & 0x3F) << 8,
                length,
            }
        }

        /// Nella pagina `page` della VRAM, dall'inizio.
        pub fn load(self, page: u8) {
            // SAFETY: una porta del VDP, e una parte della ROM.
            unsafe { rom_source(self.bank, port(DATA)) };
            register(14, page << 2);
            output(CONTROL, 0);
            output(CONTROL, 0x40);
            // SAFETY: come sopra.
            unsafe { rom_out(self.address, self.length) };
        }

        /// Nella tavolozza, dal colore `entry`: tre byte ognuno.
        pub fn load_palette(self, entry: u8) {
            // SAFETY: una porta del VDP, e una parte della ROM.
            unsafe { rom_source(self.bank, port(PALETTE)) };
            register(16, entry);
            // SAFETY: come sopra.
            unsafe { rom_out(self.address, self.length) };
        }

        /// 32 byte da `offset`.
        pub fn read(self, offset: u16, to: &mut [u8; 32]) {
            // SAFETY: una parte della ROM, e 32 byte della RAM.
            unsafe {
                rom_source(self.bank, 0);
                rom_read(self.address + offset, to.as_mut_ptr());
            }
        }
    }

    /// Lo schermo spento, con la prima pagina e senza scorrimento, e l'interruzione di ogni quadro. Una volta,
    /// all'inizio.
    pub fn start(fifty: bool) {
        // SAFETY: le interruzioni sono spente e nessuno usa ancora queste variabili.
        unsafe {
            HIDDEN_TABLE = 0x7E;
            serve_frames(if port(0) == BUILT_IN { TIMI } else { KEYI });
        }
        for (number, value) in [
            // SVNS, gli sprite non seguono R#23; SP3, EPAL e HS. Per primo: SP3 cambia come sta la VRAM.
            (20, 0x1B),
            (0, 0x0E), // SCREEN 8
            (1, 0x22), // spento, ma con l'interruzione di ogni quadro
            (2, 0x1F),
            (5, 0xF7), // gli attributi a 2FA00h
            (11, 0x05),
            (6, 0x40), // i fogli a 20000h
            (7, 0),
            (9, if fifty { 0x82 } else { 0x80 }), // 212 righe
            (8, 0x28),                            // il colore 0 è un colore, gli sprite accesi
            (23, 0),
            (25, 0),
            (26, 0),
            (27, 0),
        ] {
            register(number, value);
        }
    }

    fn quietly(action: impl FnOnce()) {
        // SAFETY: le interruzioni si riaccendono subito dopo.
        unsafe { irq_off() };
        action();
        // SAFETY: come sopra.
        unsafe { irq_on() };
    }

    pub fn screen_off() {
        quietly(|| register(1, 0x22));
    }

    /// Accende lo schermo: una pagina ferma, o due affiancate che scorrono, con le prime 8 colonne coperte.
    pub fn screen_on(scrolling: bool) {
        quietly(|| {
            register(2, if scrolling { 0x3F } else { 0x1F });
            register(25, if scrolling { 0x03 } else { 0 });
            register(1, 0x62);
        });
    }

    /// I quadri passati, modulo 256.
    pub fn frames() -> u8 {
        // SAFETY: un byte che cambia un'interruzione.
        unsafe { addr_of!(FRAMES).read_volatile() }
    }

    /// Aspetta il quadro dopo `seen`.
    pub fn wait_after(seen: u8) {
        while frames() == seen {
            // SAFETY: l'interruzione arriva.
            unsafe { halt() };
        }
    }

    /// Mostra dal prossimo quadro gli sprite `attributes`, 8 byte ognuno e chiusi da [`END`], e il livello da
    /// `(x, y)`. Aspetta che si siano visti quelli di prima.
    pub fn show(attributes: &[u8], (x, y): (u16, u8)) {
        let ready = addr_of_mut!(READY);
        // SAFETY: finché `READY` è zero l'interruzione non tocca né la tabella né lo scorrimento.
        unsafe {
            while ready.read_volatile() != 0 {
                halt();
            }
            sprites_out(attributes.as_ptr(), attributes.len() as u16);
            // Lo scorrimento è in gruppi di 8 punti, per eccesso, meno i punti di troppo.
            SCROLL = [y, ((x + 7) >> 3) as u8 & 63, (x as u8).wrapping_neg() & 7];
            ready.write_volatile(1);
        }
    }

    /// Il segno che chiude la lista degli sprite.
    pub const END: [u8; 2] = [216, 0];

    /// Se il motore dei comandi può fare una copia.
    pub fn idle() -> bool {
        // SAFETY: una lettura.
        unsafe { command_ready() != 0 }
    }

    /// Che cosa fa una copia con ogni punto.
    #[derive(Clone, Copy)]
    #[repr(u8)]
    pub enum Copy {
        /// `HMMM`: li copia tutti.
        Whole = 0xD0,
        /// `LMMM` con `TIMP`: non quelli di colore 0.
        Stamp = 0x98,
    }

    /// Copia un rettangolo da `from` a `to`, `x` e poi pagina e riga, e ritorna appena comincia. Il motore
    /// dev'essere fermo ([`idle`]).
    pub fn copy(from: (u8, u8, u8), to: (u8, u8, u8), (width, height): (u8, u8), how: Copy) {
        let registers = [
            from.0, 0, from.2, from.1, to.0, 0, to.2, to.1, width, 0, height, 0, 0, 0, how as u8,
        ];
        // SAFETY: 15 byte, e il rettangolo sta nella VRAM.
        unsafe { command(registers.as_ptr()) };
    }
}
