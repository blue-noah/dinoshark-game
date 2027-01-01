//! Dove guarda lo schermo, in punti: 32 per casella, `y` dalla cima del livello in giù.

use dinoshark_core::{Fixed, FixedVec2};

/// I punti di una casella.
pub const TILE: i16 = 32;
/// Il livello è alto otto caselle, quanto una pagina della VRAM.
pub const HEIGHT: i16 = 8 * TILE;
/// Lo schermo: le prime 8 colonne le copre il bordo, che nasconde lo scorrimento fine.
pub const WIDE: i16 = 256;
pub const HIGH: i16 = 212;
/// Di quanto lo schermo può salire sopra il fondo del livello.
pub const ROOM: i16 = HEIGHT - HIGH;
/// La riga dello schermo sopra la quale la testa del dinoshark comincia a tirarlo su, e quella che non
/// supera mai.
const FOLLOW: i16 = 96;
const HEADROOM: i16 = 12;
/// L'altezza del dinoshark.
pub const HEAD: i16 = 32;

/// Una coordinata in caselle, in punti per difetto.
#[must_use]
pub fn points(coordinate: Fixed) -> i16 {
    // 65 536 passi a casella, 32 punti: 2048 passi a punto. Prima un byte intero, che allo Z80 non costa
    // niente, poi tre posizioni a 16 bit: i livelli sono più corti di 128 caselle.
    #[allow(clippy::cast_possible_truncation)]
    let eighths = (coordinate.raw() >> 8) as i16;
    eighths >> 3
}

/// Un punto del livello: `x` da sinistra, e la riga sotto i piedi di chi ci sta sopra.
#[must_use]
pub fn place(point: FixedVec2) -> (i16, i16) {
    (points(point.x), HEIGHT - points(point.y))
}

/// Lo scorrimento per cui il dinoshark, in `(x, feet)`, sta in mezzo allo schermo, in un livello largo
/// `width` punti: la prima colonna e la prima riga che si vedono. In verticale lo schermo è fermo in fondo,
/// e sale con dolcezza quando la testa è in alto.
#[must_use]
pub fn scroll((x, feet): (i16, i16), width: i16) -> (i16, i16) {
    let across = (x - WIDE / 2).min(width - WIDE).max(0);
    let head = feet - HEAD - ROOM;
    let lift = ((FOLLOW - head) / 2).max(HEADROOM - head).clamp(0, ROOM);
    (across, ROOM - lift)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_a_point_of_the_level_when_placing_it_then_y_grows_downwards() {
        let point = FixedVec2::new(Fixed::ratio(5, 2), Fixed::from_int(2));

        assert_eq!(place(point), (80, 192));
    }

    #[test]
    fn given_the_dinoshark_near_the_ends_when_scrolling_then_the_level_fills_the_screen() {
        assert_eq!(scroll((10, 192), 2304).0, 0);
        assert_eq!(scroll((1000, 192), 2304).0, 872);
        assert_eq!(scroll((2290, 192), 2304).0, 2048);
    }

    #[test]
    fn given_the_dinoshark_on_the_ground_when_scrolling_then_the_screen_rests_on_the_bottom() {
        assert_eq!(scroll((500, 192), 2304).1, ROOM);
    }

    #[test]
    fn given_any_height_when_scrolling_then_the_head_stays_inside_the_screen() {
        for feet in HEAD..=HEIGHT {
            let (_, top) = scroll((500, feet), 2304);
            assert!((0..=ROOM).contains(&top));
            assert!(feet - HEAD >= top, "{feet}: {top}");
        }
    }
}
