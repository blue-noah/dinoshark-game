use super::*;

const WHITE: Colour = 0xFF_FFFF;

/// Un'immagine `width` × `height` con il colore che dà `paint`.
fn image(width: usize, height: usize, paint: impl Fn(usize, usize) -> Option<Colour>) -> Image {
    let pixels = (0..width * height)
        .map(|at| {
            paint(at % width, at / width).map_or([0; 4], |one| {
                let [_, red, green, blue] = one.to_be_bytes();
                [red, green, blue, 255]
            })
        })
        .collect();
    Image {
        width,
        height,
        pixels,
    }
}

#[test]
fn given_two_colours_when_shading_a_square_then_the_points_follow_the_proportion() {
    let second = |at| {
        (0..16)
            .filter(|point| shade(&[0, WHITE], at, (point % 4, point / 4)) == WHITE)
            .count()
    };

    assert_eq!([0.0, 0.25, 0.5, 1.0, 9.0].map(second), [0, 4, 8, 16, 16]);
    assert_eq!(shade(&[], 0.5, (0, 0)), 0);
}

#[test]
fn given_a_cloud_when_shading_it_then_its_top_is_lit_and_its_edges_stay() {
    let edge = 0xCD_BDC7;
    let mut cloud = image(64, 64, |_, y| match y {
        0..4 => None,
        60.. => Some(edge),
        _ => Some(CLOUD),
    });

    clouds(&mut cloud);

    assert_eq!(colour(&cloud, 0, 3), None);
    assert_eq!(colour(&cloud, 0, 4), Some(CLOUD_LIT));
    assert_eq!(colour(&cloud, 0, 59), Some(CLOUD_MIDDLE));
    assert_eq!(colour(&cloud, 0, 60), Some(edge));
}

#[test]
fn given_the_sea_when_mixing_it_then_the_waves_stay_and_each_colour_is_pure_on_its_line() {
    let wave = 0xEC_F6E1;
    let mut water = image(8, 200, |x, y| {
        let after = SEA.iter().position(|(line, _)| *line > y)?;
        let (_, base) = SEA[after.checked_sub(1)?];
        Some(if x == 7 { wave } else { base })
    });
    let base = base_colours(&water);

    sea(&mut water, &base);

    for (line, pure) in SEA.into_iter().filter(|(line, _)| *line < 200) {
        assert!(
            (0..7).all(|x| colour(&water, x, line) == Some(pure)),
            "{line}"
        );
        assert_eq!(colour(&water, 7, line), Some(wave));
    }
    assert!((0..7).any(|x| colour(&water, x, 173) != colour(&water, 0, 173)));
}

#[test]
fn given_hills_and_sand_when_going_down_then_the_far_colour_takes_over() {
    let (near, far) = HILLS[0];
    let mut slope = image(4, 200, |_, y| (y > 100).then_some(near));
    hills(&mut slope);
    assert_eq!(colour(&slope, 1, 110), Some(near));
    assert_eq!(colour(&slope, 1, 199), Some(far));

    let mut dune = image(64, 60, |_, y| Some(if y < 20 { WHITE } else { SAND }));
    sand(&mut dune, &[WHITE]);
    assert_eq!(colour(&dune, 0, 20), Some(SAND));
    assert_eq!(colour(&dune, 0, 59), Some(LOW_SAND));
}

#[test]
fn given_rare_colours_when_counting_then_they_take_no_place() {
    assert_eq!(
        common(vec![(1, 30), (2, 3), (3, 20)], 20),
        [(1, 30), (3, 20)]
    );
}
