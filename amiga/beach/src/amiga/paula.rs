//! I quattro canali audio di Paula: suonano sempre, in silenzio quando non c'è niente (ADR 0064).

use core::ptr::write_volatile;

use super::{CUSTOM, DMA_SET, DMACON, Memory, write_custom};
use crate::sound::{Band, CHANNELS, Tone, WAVE_BYTES, waves};

/// Il primo registro del canale 0; gli altri canali seguono ogni 16 byte.
const AUD0LC: u32 = 0x0A0;
const LENGTH: u32 = 4;
const PERIOD: u32 = 6;
const VOLUME: u32 = 8;
/// `ADKCON`: senza il bit 15 spegne, qui i canali che ne modulano un altro.
const ADKCON: u32 = 0x09E;
const MODULATION: u16 = 0x00FF;
const DMA_AUDIO: u16 = 0x000F;

pub struct Paula {
    waves: Memory,
    pub band: Band,
}

impl Paula {
    /// `None` se manca memoria: si gioca in silenzio.
    pub fn new(exec: u32, muted: bool) -> Option<Self> {
        let mut chip = Memory::chip(exec, WAVE_BYTES)?;
        chip.bytes()[..WAVE_BYTES].copy_from_slice(&waves());
        let mut paula = Self {
            waves: chip,
            band: Band::new(muted),
        };
        write_custom(DMACON, DMA_AUDIO);
        write_custom(ADKCON, MODULATION);
        // Ogni canale parte con un'onda: senza, leggerebbe per secondi un pezzo di memoria a caso.
        for (channel, tone) in (0..).zip(paula.band.step()) {
            paula.write(channel, tone);
        }
        write_custom(DMACON, DMA_SET | DMA_AUDIO);
        Some(paula)
    }

    /// Tace fino al prossimo quadro: chi si ferma più a lungo non lascia una nota tenuta.
    pub fn hush(&self) {
        for channel in 0..u32::try_from(CHANNELS).unwrap_or(0) {
            write_custom(AUD0LC + 16 * channel + VOLUME, 0);
        }
    }

    /// Un quadro di suono. Un'onda nuova comincia quando finisce il giro di quella di prima: il DMA non
    /// si ferma mai, e non fa clic.
    pub fn step(&mut self) {
        for (channel, tone) in (0..).zip(self.band.step()) {
            if tone.volume == 0 {
                write_custom(AUD0LC + 16 * channel + VOLUME, 0);
            } else {
                self.write(channel, tone);
            }
        }
    }

    fn write(&self, channel: u32, tone: Tone) {
        let base = AUD0LC + 16 * channel;
        let wave = self.waves.address + u32::try_from(tone.wave).unwrap_or(0);
        // SAFETY: AUDxLC prende un indirizzo di Chip a 32 bit, dentro le nostre onde.
        unsafe { write_volatile((CUSTOM + base) as *mut u32, wave) };
        write_custom(base + LENGTH, tone.words);
        write_custom(base + PERIOD, tone.period);
        write_custom(base + VOLUME, tone.volume);
    }
}

impl Drop for Paula {
    fn drop(&mut self) {
        self.hush();
        write_custom(DMACON, DMA_AUDIO);
    }
}
