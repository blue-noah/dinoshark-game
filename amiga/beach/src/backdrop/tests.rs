use super::*;

#[test]
fn given_the_background_when_measuring_it_then_its_rows_hold_margin_picture_and_copy() {
    // 64 punti di margine, 768 di sfondo, 320 di copia e un blocco in più: 1216 punti, 152 byte.
    assert_eq!(ROW_BYTES, 152);
    assert_eq!(ROW_BYTES % 8, 0);
    assert_eq!(BACKGROUND.len(), BACKGROUND_WIDTH / 8 * 256 * PLANES);
    assert_eq!(BANDS[0].line, 0);
    assert!(
        BANDS
            .windows(2)
            .all(|pair| pair[0].line + 2 <= pair[1].line)
    );
}

#[test]
fn given_the_background_when_painting_it_then_each_row_repeats_after_its_margin() {
    let mut planes = vec![0; BYTES];
    paint(&mut planes);
    let source = BACKGROUND_WIDTH / 8;
    for plane in 0..PLANES {
        for line in [0, 100, 255] {
            let row = &planes[plane * PLANE_BYTES + line * ROW_BYTES..][..ROW_BYTES];
            let picture = &BACKGROUND[(plane * 256 + line) * source..][..source];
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
        speed: 64,
        drift: 0,
        haze: 0,
    };
    assert_eq!(scroll(slow, 400, 0), 100);
    let windy = Band {
        line: 0,
        speed: 0,
        drift: 512,
        haze: 0,
    };
    assert_eq!(scroll(windy, 0, 10), 20);
    // Si ripete ogni 768 punti, anche all'indietro.
    assert_eq!(scroll(windy, 0, 400), 800 - 768);
    let back = Band {
        line: 0,
        speed: 0,
        drift: -256,
        haze: 0,
    };
    assert_eq!(scroll(back, 0, 1), 767);
    assert_eq!(fetches(0, 0).len(), BANDS.len());
}
