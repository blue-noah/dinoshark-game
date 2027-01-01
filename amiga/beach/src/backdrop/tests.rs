use super::*;
use crate::art::{BACKCLOTHS, BEACH};

#[test]
fn given_the_background_when_measuring_it_then_its_rows_hold_margin_picture_and_copy() {
    // 64 punti di margine, 512 di sfondo, 320 di copia e un blocco in più: 960 punti, 120 byte.
    assert_eq!(ROW_BYTES, 120);
    assert_eq!(ROW_BYTES % 8, 0);
    for place in Place::ALL {
        assert_eq!(source(place).len(), SOURCE_BYTES);
        let bands = &place.backcloth().bands;
        assert_eq!(bands[0].line, 0);
        let mut pairs = bands.windows(2);
        assert!(pairs.all(|pair| pair[0].line + 2 <= pair[1].line));
    }
}

#[test]
fn given_the_background_when_painting_it_then_each_row_repeats_after_its_margin() {
    let mut planes = vec![0; BYTES];
    planes[SOURCE_AT..].copy_from_slice(source(Place::Forest));
    for part in 0..PARTS {
        paint_part(&mut planes, part);
    }
    let whole = source(Place::Forest);
    let source = BACKGROUND_WIDTH / 8;
    for plane in 0..PLANES {
        for line in 0..BACKGROUND_ROWS {
            let row = &planes[plane * PLANE_BYTES + line * ROW_BYTES..][..ROW_BYTES];
            let picture = &whole[(plane * BACKGROUND_ROWS + line) * source..][..source];
            // Dopo il margine di 8 byte c'è lo sfondo, poi di nuovo il suo inizio.
            assert_eq!(&row[8..8 + source], picture);
            assert_eq!(&row[8 + source..], &picture[..ROW_BYTES - 8 - source]);
            // Il margine è la fine dello sfondo, come se venisse prima.
            assert_eq!(&row[..8], &picture[source - 8..]);
        }
    }
}

#[test]
fn given_a_band_when_scrolling_then_it_moves_at_its_speed_with_its_wind_and_wraps() {
    let slow = Band {
        line: 0,
        row: 0,
        rise: 0,
        speed: 64,
        drift: 0,
        haze: 0,
    };
    assert_eq!(scroll(slow, 400, 0), 100);
    let windy = Band {
        line: 0,
        row: 0,
        rise: 0,
        speed: 0,
        drift: 512,
        haze: 0,
    };
    assert_eq!(scroll(windy, 0, 10), 20 * FINE);
    // Si ripete ogni 512 punti, anche all'indietro.
    assert_eq!(scroll(windy, 0, 400), (800 - 512) * FINE);
    let back = Band {
        line: 0,
        row: 0,
        rise: 0,
        speed: 0,
        drift: -256,
        haze: 0,
    };
    assert_eq!(scroll(back, 0, 1), 511 * FINE);
    assert_eq!(fetches(&BEACH, 0, 0).len(), BANDS);
}

#[test]
fn given_the_screen_going_up_when_dropping_the_bands_then_the_near_ones_drop_more() {
    for cloth in BACKCLOTHS {
        let drops = |lift| cloth.bands.map(|band| drop(band, lift));
        assert_eq!(drops(0), [0; BANDS]);
        assert_eq!(drops(-5), [0; BANDS]);
        assert_eq!(drops(MOST_LIFT + 9), drops(MOST_LIFT));
        for lift in 0..=MOST_LIFT {
            // Una fascia non scende mai meno di quella sopra: tra le due non resta un buco.
            assert!(drops(lift).is_sorted(), "{lift}");
        }
        assert!(drops(MOST_LIFT)[0] > 0);
        // Le colline e quello che hanno davanti, il mare o gli alberi, scendono insieme: l'orizzonte non si apre.
        assert_eq!(cloth.bands[1].rise, cloth.bands[2].rise);
    }
}

#[test]
fn given_the_deepest_drop_when_looking_at_the_rows_then_every_band_has_enough() {
    for cloth in BACKCLOTHS {
        let bands = &cloth.bands;
        let drops = bands.map(|band| drop(band, MOST_LIFT));
        assert!(bands[0].row >= drops[0]);
        for (index, pair) in bands.windows(2).enumerate() {
            let shown = pair[1].line + drops[index + 1] - pair[0].line - drops[index];
            assert!(pair[0].row + shown <= pair[1].row, "fascia {index}");
        }
        let last = bands[BANDS - 1];
        assert!(last.row + 256 - last.line <= BACKGROUND_ROWS);
    }
}
