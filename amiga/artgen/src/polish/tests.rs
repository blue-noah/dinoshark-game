use super::*;

#[test]
fn given_a_square_when_finishing_then_it_gets_an_outline_without_corners_and_a_shaded_bottom() {
    // Un quadrato rosso 3 × 4.
    let red = Some(9);
    let points = vec![red; 12];
    let out = finish(&points, 3, 4);
    let at = |x: usize, y: usize| out[y * 5 + x];
    // Il contorno sui lati, non negli angoli.
    assert_eq!(at(0, 0), None);
    assert_eq!(at(1, 0), Some(OUTLINE));
    assert_eq!(at(0, 1), Some(OUTLINE));
    assert_eq!(at(4, 5), None);
    assert_eq!(at(2, 5), Some(OUTLINE));
    // Le prime righe restano rosse, le ultime due prendono l'ombra.
    assert_eq!(at(2, 1), red);
    assert_eq!(at(2, 2), red);
    assert_eq!(at(2, 3), Some(SHADE[9]));
    assert_eq!(at(2, 4), Some(SHADE[9]));
}

#[test]
fn given_a_thin_stem_when_finishing_then_it_keeps_its_colour_inside_the_outline() {
    // Un gambo verde alto 5 e largo 1.
    let points = vec![Some(6); 5];
    let out = finish(&points, 1, 5);
    assert_eq!(out[3 + 1], Some(6));
    assert_eq!(out[3], Some(OUTLINE));
    assert_eq!(out[3 + 2], Some(OUTLINE));
}

#[test]
fn given_the_shades_when_following_them_then_each_is_darker_and_ends_at_the_outline() {
    let luminance = |colour: u32| {
        let channel = |shift: u32| f64::from(colour >> shift & 0xFF);
        0.299 * channel(16) + 0.587 * channel(8) + 0.114 * channel(0)
    };
    for (index, &shade) in SHADE.iter().enumerate() {
        let palette = crate::ground::PALETTE;
        assert!(
            index == OUTLINE || luminance(palette[shade]) < luminance(palette[index]),
            "{index}"
        );
        // Scendendo di ombra in ombra si arriva al contorno.
        let mut colour = index;
        for _ in 0..8 {
            colour = SHADE[colour];
        }
        assert_eq!(colour, OUTLINE);
    }
}
