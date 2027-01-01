use super::*;

#[test]
fn given_a_position_when_encoding_it_then_the_control_words_follow_the_hardware() {
    // In alto a sinistra: riga $2C, punto 128.
    assert_eq!(control(0, 0, 16), [0x2C40, 0x3C00]);
    // Un punto dispari va nel bit basso della seconda parola.
    assert_eq!(control(4, 0, 16), [0x2C40, 0x3C01]);
    // I quarti di punto vanno nei bit 3 e 4.
    assert_eq!(control(7, 0, 16), [0x2C40, 0x3C19]);
    // Sotto la riga 255 dello schermo servono i noni bit di inizio e fine.
    assert_eq!(control(400, 230, 16), [0x1272, 0x2206]);
    assert_eq!(control(400, 200, 16), [0xF472, 0x0402]);
}

#[test]
fn given_a_drawing_when_drawing_the_sprite_then_its_rows_hold_64_low_and_64_high_colour_bits() {
    // Il colore 1 nella prima colonna, il 2 nella diciassettesima, il 3 nell'ultima, la 64ª.
    let art = [
        "1...............2..............................................3",
        "3",
    ];
    let mut buffer = [0xFFFF; words(2)];

    draw(&mut buffer, &art, true, 0, 0);

    assert_eq!(
        buffer,
        [
            0x2C40, 0, 0, 0, 0x2E00, 0, 0, 0, // controllo, ognuna con tre parole vuote
            0x8000, 0x0000, 0x0000, 0x0001, // bit bassi
            0x0000, 0x8000, 0x0000, 0x0001, // bit alti
            0x8000, 0, 0, 0, 0x8000, 0, 0, 0, // la seconda riga: solo il 3 in cima
            0, 0, 0, 0, 0, 0, 0, 0,
        ]
    );
}

#[test]
fn given_a_narrow_sprite_facing_left_when_drawing_it_then_it_is_mirrored_over_its_own_width() {
    // Largo 24 punti: girato, l'ultimo punto va nella prima colonna e il primo nella 24ª.
    let art = ["1......................2"];
    assert_eq!(data(&art, false, 0), [[0, 0x0100, 0, 0, 0x8000, 0, 0, 0]]);
    assert_eq!(data(&art, true, 0), [[0x8000, 0, 0, 0, 0, 0x0100, 0, 0]]);
}

#[test]
fn given_an_attached_pair_when_taking_its_halves_then_each_holds_two_colour_bits() {
    // Il 5 (0101) e il 10 (1010).
    let art = ["5a"];
    // Il pari, bit 0 e 1: il 5 dà il bit basso, il 10 quello alto.
    assert_eq!(data(&art, true, 0), [[0x8000, 0, 0, 0, 0x4000, 0, 0, 0]]);
    // Il dispari, bit 2 e 3: lo stesso.
    assert_eq!(data(&art, true, 2), [[0x8000, 0, 0, 0, 0x4000, 0, 0, 0]]);
}

#[test]
fn given_a_sprite_off_the_screen_when_drawing_it_then_it_is_switched_off() {
    let art = ["1"; 4];
    let mut buffer = [0; words(4)];

    for (x, y) in [(-64, 10), (320, 10), (10, -17), (10, 256)] {
        draw(&mut buffer, &art, true, x, y);
        assert_eq!(buffer[..8], [0; 8], "({x}, {y})");
    }
    // Può cominciare un po' sopra lo schermo, e finire proprio in fondo.
    draw(&mut buffer, &art, true, 10, -16);
    assert_ne!(buffer[..8], [0; 8]);
    draw(&mut buffer, &art, true, -63, 252);
    assert_ne!(buffer[..8], [0; 8]);

    hide(&mut buffer);
    assert_eq!(buffer[..8], [0; 8]);
}

#[test]
fn given_an_attached_sprite_when_placing_it_then_its_control_word_has_the_attach_bit() {
    let mut buffer = [0xFFFF; words(1)];
    let row = [0x1234, 0x5678, 0x9ABC, 0xDEF0, 1, 2, 3, 4];
    place(&mut buffer, &row, 0, 0, true);
    assert_eq!(
        buffer,
        [
            0x2C40, 0, 0, 0, 0x2D80, 0, 0, 0, // controllo
            0x1234, 0x5678, 0x9ABC, 0xDEF0, 1, 2, 3, 4, // la riga
            0, 0, 0, 0, 0, 0, 0, 0, // la chiusura
        ]
    );
    place(&mut buffer, &row, 400, 0, true);
    assert_eq!(buffer[..8], [0; 8]);
}

#[test]
fn given_a_placed_sprite_when_moving_it_then_only_the_control_words_change() {
    let mut buffer = [0; words(1)];
    let row = [0x1234, 0x5678, 0x9ABC, 0xDEF0, 1, 2, 3, 4];
    place(&mut buffer, &row, 0, 0, false);

    move_to(&mut buffer, 1, FINE, 0, true);

    assert_eq!(
        buffer,
        [
            0x2C40, 0, 0, 0, 0x2D81, 0, 0, 0, // controllo
            0x1234, 0x5678, 0x9ABC, 0xDEF0, 1, 2, 3, 4, // la riga
            0, 0, 0, 0, 0, 0, 0, 0, // la chiusura
        ]
    );
}
