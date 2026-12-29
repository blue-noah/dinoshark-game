use super::*;
use crate::Image;

fn plane(top: i32, width: usize, rows: &[&[[u8; 4]]], haze: f32) -> Plane {
    Plane {
        top,
        image: Image {
            width,
            height: rows.len(),
            pixels: rows.iter().flat_map(|row| row.iter().copied()).collect(),
        },
        haze,
    }
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];
const FAINT_BLUE: [u8; 4] = [0, 0, 255, 64];

#[test]
fn given_two_colours_when_blending_then_the_amount_moves_from_one_to_the_other() {
    assert_eq!(blend(0x00_0000, 0xFF_FFFF, 0.0), 0x00_0000);
    assert_eq!(blend(0x00_0000, 0xFF_FFFF, 1.0), 0xFF_FFFF);
    assert_eq!(blend(0x00_0000, 0xFF_0080, 0.5), 0x80_0040);
}

#[test]
fn given_planes_when_composing_then_the_nearest_covering_one_owns_each_point() {
    let far = plane(0, 2, &[&[RED, RED], &[RED, CLEAR]], 0.0);
    let near = plane(1, 2, &[&[BLUE, FAINT_BLUE], &[BLUE, BLUE]], 0.0);
    let sky = |_| 0x00_FF00;

    let composite = compose(&[far, near], 2, 3, 0xFF_FFFF, sky);

    assert_eq!(composite.points[0], Some((0xFF_0000, 0)));
    assert_eq!(composite.points[2], Some((0x00_00FF, 1)));
    // Un velo sottile tinge il punto sotto ma lo lascia al suo piano; sul cielo non conta.
    assert_eq!(composite.points[3], None);
    assert_eq!(composite.points[4], Some((0x00_00FF, 1)));
    assert_eq!(composite.points[1], Some((0xFF_0000, 0)));
}

#[test]
fn given_a_faint_veil_over_a_plane_when_composing_then_it_tints_without_taking_the_point() {
    let far = plane(0, 1, &[&[RED]], 0.0);
    let near = plane(0, 1, &[&[FAINT_BLUE]], 0.0);
    let composite = compose(&[far, near], 1, 1, 0, |_| 0);
    let (colour, owner) = composite.points[0].unwrap();
    assert_eq!(owner, 0);
    assert_eq!(colour, blend(0xFF_0000, 0x00_00FF, 64.0 / 255.0));
}

#[test]
fn given_haze_when_composing_then_far_planes_take_the_horizon_colour() {
    let far = plane(0, 1, &[&[RED]], 0.5);
    let composite = compose(&[far], 1, 1, 0x00_00FF, |_| 0);
    assert_eq!(composite.points[0], Some((0x80_0080, 0)));
}

#[test]
fn given_a_composite_when_cutting_bands_then_each_line_goes_with_the_plane_seen_most() {
    // Cinque righe larghe 4: piano 0, piano 0, solo cielo, piano 1 per tre punti su quattro, piano 1.
    let line = |owner: Option<usize>, count: usize| {
        (0..4).map(move |x| {
            if x < count {
                owner.map(|o| (0, o))
            } else {
                None
            }
        })
    };
    let points = line(Some(0), 4)
        .chain(line(Some(0), 2))
        .chain(line(None, 0))
        .chain(line(Some(1), 3))
        .chain(line(Some(1), 4))
        .collect();
    let composite = Composite {
        width: 4,
        height: 5,
        points,
    };
    assert_eq!(bands(&composite, 2, 1), [(0, 0), (3, 1)]);
    // Una fascia di due righe sotto il minimo di tre va con quella sopra.
    assert_eq!(bands(&composite, 2, 3), [(0, 0)]);
}

#[test]
fn given_many_colours_when_quantizing_then_the_groups_get_their_mean() {
    let counts = [
        (0x10_1010, 10),
        (0x12_1212, 10),
        (0xF0_F0F0, 5),
        (0xF2_F2F2, 5),
        (0x00_00FF, 1),
    ];
    let colours = quantize(&counts, 3);
    assert_eq!(colours, [0x00_00FF, 0x11_1111, 0xF1_F1F1]);
    // Con pochi colori restano quelli.
    assert_eq!(quantize(&counts[..2], 3), [0x10_1010, 0x12_1212]);
}

#[test]
fn given_indices_when_making_bitplanes_then_each_plane_holds_one_bit_of_the_colour() {
    // Otto punti: il colore 1 (indice 0) al primo, il 3 (indice 2) all'ultimo.
    let mut points = vec![None; 8];
    points[0] = Some(0);
    points[7] = Some(2);
    assert_eq!(planar_bytes(&points, 8, 1, 2), [0x81, 0x01]);
}

#[test]
fn given_a_soft_gradient_when_posterizing_then_it_has_few_flat_tones_and_hard_edges() {
    // Una sfumatura di 64 grigi, con un bordo sfumato a sinistra.
    let pixels: Vec<[u8; 4]> = (0..64u8)
        .map(|x| [x * 4, x * 4, x * 4, if x < 4 { x * 60 } else { 255 }])
        .collect();
    let mut image = crate::Image {
        width: 64,
        height: 1,
        pixels,
    };

    posterize(&mut image, 3);

    let opaque: Vec<[u8; 4]> = image.pixels.iter().copied().filter(|p| p[3] != 0).collect();
    assert!(image.pixels.iter().all(|p| p[3] == 0 || p[3] == 255));
    // I punti coperti per meno di metà spariscono.
    assert_eq!(image.pixels[..3].iter().filter(|p| p[3] == 0).count(), 3);
    let mut tones = opaque.clone();
    tones.dedup();
    assert_eq!(tones.len(), 3, "{tones:?}");
    // I toni vanno dal più scuro al più chiaro, a fasce di seguito: niente punti sparsi.
    assert!(tones.windows(2).all(|pair| pair[0][0] < pair[1][0]));
}
