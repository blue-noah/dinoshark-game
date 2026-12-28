use super::*;

fn pam(width: usize, height: usize, depth: usize, data: &[u8]) -> Vec<u8> {
    let tuple = if depth == 4 { "RGB_ALPHA" } else { "RGB" };
    let mut bytes = format!(
        "P7\nWIDTH {width}\nHEIGHT {height}\nDEPTH {depth}\nMAXVAL 255\nTUPLTYPE {tuple}\nENDHDR\n"
    )
    .into_bytes();
    bytes.extend_from_slice(data);
    bytes
}

/// Un'immagine `width` × `height` fatta dai punti `pixels`, una riga dopo l'altra.
fn image(width: usize, height: usize, pixels: &[[u8; 4]]) -> Image {
    Image {
        width,
        height,
        pixels: pixels.to_vec(),
    }
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];

#[test]
fn given_a_pam_with_alpha_when_parsing_it_then_every_point_keeps_its_channels() {
    let bytes = pam(2, 1, 4, &[1, 2, 3, 4, 5, 6, 7, 8]);
    let parsed = parse_pam(&bytes).unwrap();
    assert_eq!((parsed.width, parsed.height), (2, 1));
    assert_eq!(parsed.pixels, [[1, 2, 3, 4], [5, 6, 7, 8]]);
}

#[test]
fn given_a_pam_without_alpha_when_parsing_it_then_every_point_is_opaque() {
    let parsed = parse_pam(&pam(1, 1, 3, &[9, 8, 7])).unwrap();
    assert_eq!(parsed.pixels, [[9, 8, 7, 255]]);
}

#[test]
fn given_broken_pams_when_parsing_them_then_they_are_refused() {
    assert!(parse_pam(b"P7\nWIDTH 1\n").is_err());
    assert!(parse_pam(b"P6\nENDHDR\n").is_err());
    assert!(parse_pam(&pam(2, 2, 4, &[0; 4])).is_err());
    let sixteen_bit = b"P7\nWIDTH 1\nHEIGHT 1\nDEPTH 4\nMAXVAL 65535\nENDHDR\n";
    assert!(parse_pam(sixteen_bit).is_err());
}

#[test]
fn given_an_svg_when_listing_its_colours_then_each_hex_colour_appears_once_in_order() {
    let svg = r##"<g fill="#ff0000" stroke="#00AA00"/><circle fill="#ff0000"/><path id="#abc" d="#1234567"/>"##;
    assert_eq!(declared_colours(svg), [0x00_AA00, 0xFF_0000]);
}

#[test]
fn given_a_colour_when_looking_for_the_nearest_then_the_closest_wins() {
    let palette = [0x00_0000, 0xFF_FFFF, 0xFF_0000];
    assert_eq!(nearest(&palette, 0x10_1010), 0);
    assert_eq!(nearest(&palette, 0xF0_1010), 2);
    assert_eq!(nearest(&palette, 0xEE_EEEE), 1);
    assert_eq!(distance(0x01_0203, 0), 1 + 4 + 9);
}

#[test]
fn given_a_big_image_when_reducing_it_then_each_point_takes_its_most_common_colour() {
    // Due punti larghi 2 × 2: il primo è quasi tutto rosso, il secondo è trasparente per tre quarti.
    let big = image(4, 2, &[RED, BLUE, CLEAR, CLEAR, RED, RED, CLEAR, BLUE]);
    let points = reduce(&big, 2, 1, &[0xFF_0000, 0x00_00FF]);
    assert_eq!(points, [Some(0), None]);
}

#[test]
fn given_half_clear_points_when_reducing_them_then_they_stay_painted_and_ties_go_to_the_first() {
    let big = image(2, 2, &[RED, BLUE, CLEAR, CLEAR]);
    assert_eq!(reduce(&big, 1, 1, &[0xFF_0000, 0x00_00FF]), [Some(0)]);
}

#[test]
fn given_many_colours_when_keeping_two_then_a_rare_dark_one_beats_a_common_near_twin() {
    let palette = [0x10_1010, 0xF0_F0F0, 0xE0_E0E0, 0x80_8080];
    let mut points = vec![Some(1); 5];
    points.extend([Some(2); 4]);
    points.extend([Some(3), Some(0), Some(0), None]);
    let (colours, remapped) = keep_closest(&points, &palette, 2);
    // Il chiaro e il suo quasi gemello insieme sbaglierebbero il nero: si tiene il nero.
    assert_eq!(colours, [0xE0_E0E0, 0x10_1010]);
    assert_eq!(remapped[0], Some(0));
    assert_eq!(remapped[9], Some(0));
    assert_eq!(remapped[10], Some(1));
    assert_eq!(remapped[12], None);
}

#[test]
fn given_fewer_colours_than_allowed_when_keeping_them_then_all_stay() {
    let (colours, remapped) = keep_closest(&[Some(1), Some(1), Some(0)], &[0x11, 0x22, 0x33], 3);
    assert_eq!(colours, [0x22, 0x11]);
    assert_eq!(remapped, [Some(0), Some(0), Some(1)]);
}

#[test]
fn given_points_when_writing_rows_then_dots_are_clear_and_digits_start_at_one() {
    let points = [None, Some(0), Some(9), Some(14)];
    assert_eq!(rows(&points, 2), [".1", "af"]);
    assert_eq!(rows(&[Some(15), Some(60), Some(62)], 3), ["gZ@"]);
}

#[test]
fn given_a_drawing_and_colours_when_writing_rust_then_the_constants_are_ready_to_compile() {
    let drawing = drawing_const("CRAB", "Il granchio.", &[".1".into(), "2.".into()]);
    assert_eq!(
        drawing,
        "/// Il granchio.\npub const CRAB: [&str; 2] = [\n    \".1\",\n    \"2.\",\n];\n"
    );
    let colours = colours_const("CRAB_COLORS", "I colori.", &[0x12_3456, 0xAB]);
    assert_eq!(
        colours,
        "/// I colori.\npub const CRAB_COLORS: [u32; 2] = [0x12_3456, 0x00_00AB];\n"
    );
}

#[test]
fn given_too_many_colours_when_merging_them_then_the_cheapest_to_lose_go_first() {
    let counts = [
        (0x00_0000, 10),
        (0x01_0101, 1),
        (0xFF_FFFF, 10),
        (0xFE_FEFE, 50),
        (0xFF_0000, 3),
        (0x00_0000, 5),
    ];
    // Il quasi nero e il bianco, poco usati e vicini a un altro colore, se ne vanno per primi.
    assert_eq!(merge_colours(&counts, 3), [0x00_0000, 0xFE_FEFE, 0xFF_0000]);
    // Il bianco ha preso i punti del quasi bianco: con un colore in meno se ne va il rosso.
    assert_eq!(merge_colours(&counts, 2), [0x00_0000, 0xFE_FEFE]);
    assert_eq!(
        merge_colours(&counts, 9),
        [0x00_0000, 0x01_0101, 0xFE_FEFE, 0xFF_0000, 0xFF_FFFF]
    );
}
