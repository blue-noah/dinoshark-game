use std::path::Path;

use super::super::Phase;
use super::super::art::title_path;
use super::*;

const WIDE: Stage = Stage {
    half: 10.8,
    lift: 0.0,
};
const PLAIN: Stage = Stage {
    half: 8.0,
    lift: 0.0,
};
const NARROW: Stage = Stage {
    half: 6.67,
    lift: 0.0,
};

fn at(piece: Piece, seconds: f32) -> Look {
    look(piece, &TitleScreen::default(), seconds, PLAIN)
}

/// La larghezza e l'altezza scritte nel disegno `name`.
fn view_box(name: &str) -> Vec2 {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .join(title_path(name));
    let text = std::fs::read_to_string(file).unwrap();
    let numbers = text.split("viewBox=\"").nth(1).unwrap();
    let numbers: Vec<f32> = numbers
        .split('"')
        .next()
        .unwrap()
        .split(' ')
        .map(|number| number.parse().unwrap())
        .collect();
    Vec2::new(numbers[2], numbers[3])
}

#[test]
fn given_the_drawings_when_measuring_them_then_letters_and_words_are_as_big_as_the_scene_thinks() {
    for (index, width) in LETTER_WIDTHS.into_iter().enumerate() {
        for layer in Layer::ALL {
            assert_eq!(
                view_box(&format!("letter_{index}_{}", layer.name())),
                Vec2::new(width, LETTER_HEIGHT)
            );
        }
    }
    for difficulty in Difficulty::ALL {
        assert_eq!(view_box(difficulty.name()), WORD_SIZES[difficulty.index()]);
    }
}

#[test]
fn given_the_drawings_when_placing_them_then_none_is_squashed_but_the_rainbow_and_the_sky() {
    let same = [
        (Piece::Start, "start"),
        (Piece::BigCloud(Side::Left), "big_cloud"),
        (Piece::LogoCloud(Side::Left), "logo_cloud"),
        (Piece::Drifter(0), "small_cloud"),
        (Piece::Boat, "boat"),
        (Piece::Hills, "hills"),
        (Piece::Sea, "sea"),
        (Piece::Ground, "ground"),
        (Piece::Arrow(Side::Left), "arrow"),
        (Piece::Glint(3), "sparkle"),
        (Piece::Rays, "rays"),
    ];
    for (piece, name) in same {
        let (size, drawn) = (at(piece, 0.0).size, view_box(name));
        let ratio = (size.x / size.y) / (drawn.x / drawn.y);
        assert!((ratio - 1.0).abs() < 0.02, "{piece:?}: {ratio}");
    }
}

#[test]
fn given_every_piece_when_time_passes_then_it_always_looks_sensible() {
    for stage in [WIDE, PLAIN, NARROW] {
        for piece in Piece::all() {
            for tick in 0..400_u16 {
                let look = look(
                    piece,
                    &TitleScreen::default(),
                    f32::from(tick) * 0.31,
                    stage,
                );
                assert!(look.at.is_finite(), "{piece:?}");
                assert!(look.size.min_element() > 0.0, "{piece:?}: {look:?}");
                assert!((0.0..=1.0).contains(&look.alpha), "{piece:?}: {look:?}");
            }
        }
    }
}

#[test]
fn given_the_animated_pieces_when_time_passes_then_they_move() {
    let still = [Piece::Sky, Piece::Hills, Piece::Sea, Piece::Ground];
    for piece in Piece::all() {
        let moves = (1..40_u16).any(|tick| at(piece, f32::from(tick) * 0.37) != at(piece, 0.0));
        let fixed =
            still.contains(&piece) || matches!(piece, Piece::Rainbow | Piece::Word | Piece::Veil);
        assert_eq!(moves, !fixed, "{piece:?}");
    }
}

#[test]
fn given_the_letters_when_placing_them_then_they_go_left_to_right_centred_inside_every_screen() {
    let centers: Vec<f32> = (0..LETTERS).map(letter_x).collect();
    assert!(centers.is_sorted());

    for stage in [WIDE, PLAIN, NARROW] {
        let title = TitleScreen::default();
        let first = look(Piece::Letter(Layer::Body, 0), &title, 0.0, stage);
        let last = look(Piece::Letter(Layer::Body, LETTERS - 1), &title, 0.0, stage);
        let left = first.at.x - first.size.x / 2.0;
        let right = last.at.x + last.size.x / 2.0;
        assert!((left + right).abs() < 0.05, "{left} {right}");
        assert!(right < stage.half, "{right}");
    }
}

#[test]
fn given_a_screen_wider_than_the_backdrop_when_placing_it_then_it_still_reaches_the_sides() {
    let stage = Stage {
        half: 15.0,
        lift: 0.0,
    };

    for piece in [Piece::Sky, Piece::Hills, Piece::Sea, Piece::Ground] {
        let look = look(piece, &TitleScreen::default(), 0.0, stage);
        assert!(look.size.x >= 30.0 - 1e-3, "{piece:?}");
    }
}

#[test]
fn given_a_home_bar_when_placing_start_and_the_difficulty_then_they_sit_above_it() {
    let screen = Screen {
        size: Vec2::new(844.0, 390.0),
        safe: SafeArea {
            left: 47.0,
            right: 47.0,
            top: 0.0,
            bottom: 21.0,
        },
    };
    let stage = Stage::new(&screen);
    let bar = -VIEW_HEIGHT / 2.0 + 21.0 * screen.tiles_per_point();

    let word = look(Piece::Word, &TitleScreen::default(), 0.0, stage);

    assert!(word.at.y - word.size.y / 2.0 >= bar, "{word:?}");
    assert!((stage.half - 422.0 * screen.tiles_per_point()).abs() < 1e-4);
}

#[test]
fn given_a_point_when_looking_for_an_arrow_then_only_near_one_there_is_its_direction() {
    let screen = Screen {
        size: Vec2::new(1600.0, 1000.0),
        safe: SafeArea::default(),
    };
    let point = |x: f32, y: f32| Vec2::new(800.0 + x * 100.0, 500.0 - y * 100.0);

    assert_eq!(
        arrow_at(&screen, point(-ARROW_X, WORD_Y)),
        Some(Horizontal::Left)
    );
    assert_eq!(
        arrow_at(&screen, point(ARROW_X + 0.4, WORD_Y)),
        Some(Horizontal::Right)
    );
    assert_eq!(arrow_at(&screen, point(0.0, WORD_Y)), None);
    assert_eq!(arrow_at(&screen, point(0.0, 0.0)), None);
}

#[test]
fn given_the_dinoshark_when_time_passes_then_it_walks_both_ways_hops_and_never_jumps_ahead() {
    for stage in [WIDE, PLAIN, NARROW] {
        let steps: Vec<Walk> = (0..3000_u16)
            .map(|tick| walk(f32::from(tick) * 0.02, stage))
            .collect();

        for pair in steps.windows(2) {
            assert!(
                (pair[0].at.x - pair[1].at.x).abs() < WALK_SPEED * 0.021,
                "{pair:?}"
            );
            assert!(pair[1].at.y >= FLOOR);
            assert!(pair[1].at.x.abs() < stage.half - 0.9);
        }
        let hop = steps.iter().find(|step| step.at.y > FLOOR + 0.1).unwrap();
        assert_eq!(hop.frame, Frame::Jump);
        assert!(steps.iter().any(|step| step.frame == Frame::Fall));
        assert!(steps.iter().any(|step| step.frame == Frame::Stand));
        assert!(steps.iter().any(|step| step.frame == Frame::Walk5));
        assert!(steps.iter().any(|step| step.right));
        assert!(steps.iter().any(|step| !step.right));
    }
}

#[test]
fn given_the_dinoshark_in_the_air_when_drawing_its_shadow_then_it_is_smaller_and_fainter() {
    let hop = (0..900_u16)
        .map(|tick| f32::from(tick) * 0.02)
        .find(|seconds| walk(*seconds, PLAIN).at.y > FLOOR + 0.5)
        .unwrap();

    let (ground, air) = (at(Piece::Shadow, 0.0), at(Piece::Shadow, hop));

    assert!(air.size.x < ground.size.x && air.alpha < ground.alpha);
    assert!((air.at.y - ground.at.y).abs() < 1e-6);
}

#[test]
fn given_the_game_starting_when_drawing_start_then_it_grows() {
    let leaving = |since: f32| {
        let title = TitleScreen {
            phase: Phase::Leaving(since),
            ..TitleScreen::default()
        };
        look(Piece::Start, &title, 0.0, PLAIN).size.x
    };

    let waiting = |since: f32| {
        let title = TitleScreen {
            phase: Phase::Waiting(since),
            ..TitleScreen::default()
        };
        look(Piece::Start, &title, 0.0, PLAIN).size.x
    };

    assert!(waiting(0.3) > waiting(0.0), "mentre si aspetta saltella");
    assert!((waiting(0.0) - leaving(0.0)).abs() < 1e-5);
    assert!(leaving(0.3) > leaving(0.0));
    assert!(leaving(0.0) >= at(Piece::Start, 0.0).size.x);
}

#[test]
fn given_the_letters_when_stacking_them_then_no_outline_covers_a_letter_and_their_layers_move_together()
 {
    let all = Piece::all();
    let place = |piece: Piece| all.iter().position(|other| *other == piece).unwrap();
    for one in 0..LETTERS {
        for other in 0..LETTERS {
            let [halo, ink, body] = Layer::ALL;
            assert!(place(Piece::Letter(halo, one)) < place(Piece::Letter(ink, other)));
            assert!(place(Piece::Letter(ink, one)) < place(Piece::Letter(body, other)));
        }
        let looks = Layer::ALL.map(|layer| at(Piece::Letter(layer, one), 1.3));
        assert!(looks.iter().all(|look| *look == looks[0]));
    }
}
