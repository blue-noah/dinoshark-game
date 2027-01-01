//! Le sfumature che l'Amiga non ha posto per tenere (ADR 0077).
//!
//! Lo schermo ha 256 colori a 5 bit per canale: due toni vicini differiscono di poco, e mescolandone i punti
//! in un quadrato di 4 × 4 il passaggio non si vede. Il motivo si ripete ogni 4 punti, quindi le caselle
//! restano uguali tra loro e non ne servono di più.

use dinoshark_amiga_beach::light::mix;

/// L'ordine dei punti nel quadrato, in sedicesimi.
const ORDER: [[usize; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
/// Le parti in cui è divisa la distanza tra un tono e il prossimo.
pub const PARTS: usize = 16;

/// Il tono del punto `(x, y)` quando la sfumatura è arrivata a `at` su `length`, tra `tones` toni.
#[must_use]
pub fn tone(at: usize, length: usize, tones: usize, (x, y): (usize, usize)) -> usize {
    let last = tones.saturating_sub(1);
    let parts = at.min(length) * last * PARTS / length.max(1);
    ((parts + ORDER[y % 4][x % 4]) / PARTS).min(last)
}

/// Il colore del tono `tone` di `tones`, da `from` a `to`.
#[must_use]
pub fn blend(from: u32, to: u32, tone: usize, tones: usize) -> u32 {
    mix(from, to, part(tone * 256, tones.saturating_sub(1)))
}

/// Il colore in `at` di una sfumatura fatta di tappe: dove stanno, in ordine, e il loro colore.
#[must_use]
pub fn along(stops: &[(usize, u32)], at: usize) -> u32 {
    let after = stops.partition_point(|(place, _)| *place <= at);
    match (
        after.checked_sub(1).map(|index| stops[index]),
        stops.get(after),
    ) {
        (Some((from, start)), Some((to, end))) => {
            mix(start, *end, part((at - from) * 256, to - from))
        }
        (Some((_, colour)), None) | (None, Some(&(_, colour))) => colour,
        (None, None) => 0,
    }
}

fn part(value: usize, whole: usize) -> u32 {
    u32::try_from(value / whole.max(1)).unwrap_or(256)
}
