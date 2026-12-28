use super::*;

#[test]
fn given_a_position_when_encoding_it_then_the_control_words_follow_the_hardware() {
    // In alto a sinistra: riga $2C, punto 128.
    assert_eq!(control(0, 0, 16), [0x2C40, 0x3C00]);
    // Un punto dispari va nel bit basso della seconda parola.
    assert_eq!(control(1, 0, 16), [0x2C40, 0x3C01]);
    // Sotto la riga 255 dello schermo servono i noni bit di inizio e fine.
    assert_eq!(control(100, 230, 16), [0x1272, 0x2206]);
    assert_eq!(control(100, 200, 16), [0xF472, 0x0402]);
}

#[test]
fn given_a_drawing_when_drawing_the_sprite_then_its_rows_hold_the_two_bits_of_each_colour() {
    let art = ["1..............2", "3..............."];
    let mut buffer = [0xFFFF; words(2)];

    draw(&mut buffer, &art, true, 0, 0);

    assert_eq!(
        buffer,
        [0x2C40, 0x2E00, 0x8000, 0x0001, 0x8000, 0x8000, 0, 0]
    );
}

#[test]
fn given_a_sprite_facing_left_when_drawing_it_then_its_rows_are_mirrored() {
    let art = ["1..............2"];
    let mut buffer = [0; words(1)];

    draw(&mut buffer, &art, false, 0, 0);

    assert_eq!(buffer[2..4], [0x0001, 0x8000]);
}

#[test]
fn given_a_sprite_off_the_screen_when_drawing_it_then_it_is_switched_off() {
    let art = ["1..............."; 4];
    let mut buffer = [0; words(4)];

    for (x, y) in [(-16, 10), (320, 10), (10, -1), (10, 253)] {
        draw(&mut buffer, &art, true, x, y);
        assert_eq!(buffer[..2], [0, 0], "({x}, {y})");
    }
    draw(&mut buffer, &art, true, -15, 252);
    assert_ne!(buffer[..2], [0, 0]);

    hide(&mut buffer);
    assert_eq!(buffer[..2], [0, 0]);
}

#[test]
fn given_a_wide_drawing_when_taking_its_pieces_then_each_holds_sixteen_columns_and_two_colour_bits()
{
    // Ventun punti: colore 5 (0101) nella prima colonna, 10 (1010) nell'ultima.
    let art = ["5...................a"];
    // Il pari della prima coppia, bit 0 e 1: il 5 dà il bit basso, il 10 è nel secondo pezzo.
    assert_eq!(data(&art, true, 0, 0), [[0x8000, 0x0000]]);
    // Il dispari della prima coppia, bit 2 e 3: il 5 dà ancora il bit basso.
    assert_eq!(data(&art, true, 0, 2), [[0x8000, 0x0000]]);
    // Il secondo pezzo comincia alla colonna 16: il 10 è nella sua quinta colonna.
    assert_eq!(data(&art, true, 16, 0), [[0x0000, 0x0800]]);
    assert_eq!(data(&art, true, 16, 2), [[0x0000, 0x0800]]);
}

#[test]
fn given_a_wide_drawing_facing_left_when_taking_its_pieces_then_it_mirrors_over_its_whole_width() {
    let art = ["1...................2"];
    // Girato a sinistra, il 2 dell'ultima colonna va nella prima, l'1 nella colonna 20.
    assert_eq!(data(&art, false, 0, 0), [[0x0000, 0x8000]]);
    assert_eq!(data(&art, false, 16, 0), [[0x0800, 0x0000]]);
}

#[test]
fn given_an_attached_sprite_when_placing_it_then_its_control_word_has_the_attach_bit() {
    let mut buffer = [0xFFFF; words(1)];
    place(&mut buffer, &[0x1234, 0x5678], 0, 0, true);
    assert_eq!(buffer, [0x2C40, 0x2D80, 0x1234, 0x5678, 0, 0]);
    place(&mut buffer, &[0x1234, 0x5678], 400, 0, true);
    assert_eq!(buffer[..2], [0, 0]);
}
