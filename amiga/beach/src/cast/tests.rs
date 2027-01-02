use super::*;

const CRAB: Kind = Kind {
    species: Species::Crab,
    demonic: false,
};
const IMP: Kind = Kind {
    species: Species::Imp,
    demonic: true,
};

fn shown(kind: Kind, x: i32) -> Shown {
    Shown {
        kind,
        frame: 0,
        x,
        y: 100,
        facing_right: true,
    }
}

fn lines(rows: &[u8]) -> Reuses {
    let mut out = Reuses::default();
    for row in rows {
        out.push(*row);
    }
    out
}

#[test]
fn given_no_critters_when_casting_then_every_sprite_is_free() {
    assert_eq!(cast([], 0, &lines(&[])), Cast::default());
}

#[test]
fn given_a_few_critters_when_casting_then_each_gets_the_next_sprite() {
    let slots = cast([shown(CRAB, 1), shown(IMP, 2)], 0, &lines(&[])).slots;
    assert_eq!(slots, [Some(shown(CRAB, 1)), Some(shown(IMP, 2)), None]);
}

#[test]
fn given_more_critters_than_sprites_when_casting_then_the_extra_ones_are_not_shown() {
    let slots = cast((0..8).map(|x| shown(IMP, x)), 0, &lines(&[])).slots;
    assert_eq!(
        slots.map(|slot| slot.map(|shown| shown.x)),
        [0, 1, 2].map(Some)
    );
}

#[test]
fn given_too_many_critters_when_casting_then_the_nearest_ones_are_shown_in_order() {
    let places = |near| {
        let all = [900, 100, 500, 420].map(|x| shown(IMP, x));
        cast(all, near, &lines(&[]))
            .slots
            .map(|slot| slot.map(|shown| shown.x))
    };
    assert_eq!(places(500), [500, 420, 900].map(Some));
    assert_eq!(places(200), [100, 420, 500].map(Some));
}

#[test]
fn given_twins_on_the_same_frame_when_casting_then_each_takes_its_own_frame() {
    let last = |x| Shown {
        frame: CRITTER_FRAMES - 1,
        ..shown(CRAB, x)
    };
    let slots = cast([last(1), last(2), last(3)], 0, &lines(&[])).slots;
    assert_eq!(
        slots.map(|slot| slot.map(|shown| (shown.frame, shown.x))),
        [Some((CRITTER_FRAMES - 1, 1)), Some((0, 2)), Some((1, 3))]
    );
}

#[test]
fn given_different_drawings_on_the_same_frame_when_casting_then_nothing_changes() {
    let demon = Kind {
        demonic: true,
        ..CRAB
    };
    let left = Shown {
        facing_right: false,
        ..shown(CRAB, 3)
    };
    let all = [shown(CRAB, 1), shown(demon, 2), left];
    assert_eq!(cast(all, 0, &lines(&[])).slots, all.map(Some));
}

#[test]
fn given_the_free_sprites_when_listing_them_then_they_are_the_even_halves_of_the_other_pairs() {
    assert_eq!(SPRITES.len(), SLOTS);
    assert!(SPRITES.iter().all(|sprite| sprite % 2 == 0 && *sprite > 1));
}

fn at(x: i32, y: i32) -> Shown {
    Shown { y, ..shown(IMP, x) }
}

fn places(cast: &Cast) -> Vec<(i32, Option<(i32, usize)>)> {
    let pairs = cast.slots.iter().flatten().zip(cast.again);
    pairs
        .map(|(slot, again)| (slot.x, again.map(|(shown, place)| (shown.x, place))))
        .collect()
}

#[test]
fn given_critters_at_two_heights_when_casting_then_they_share_sprites_from_the_top() {
    let all = [at(1, 150), at(2, 50), at(3, 50), at(4, 150)];
    let cast = cast(all, 0, &lines(&[40, 90, 100, 110, 149, 150]));

    assert_eq!(places(&cast), [(2, Some((1, 2))), (3, Some((4, 3)))]);
    assert_eq!(cast.free(), 1);
}

#[test]
fn given_no_line_between_two_critters_when_casting_then_each_has_its_sprites() {
    let three = [at(1, 50), at(2, 100), at(3, 100)];
    // Il primo occupa le righe da 50 a 89, e la 90 legge la sua chiusura; gli altri cominciano alla 100.
    for rows in [&[89, 90, 100][..], &[]] {
        let alone = [(1, None), (2, None), (3, None)];
        assert_eq!(places(&cast(three, 0, &lines(rows))), alone);
    }
    for line in [91, 99] {
        let shared = [(1, Some((2, 0))), (3, None)];
        assert_eq!(places(&cast(three, 0, &lines(&[line]))), shared);
    }
}

#[test]
fn given_two_critters_when_casting_then_they_do_not_share_because_a_pair_is_left_anyway() {
    let cast = cast([at(1, 50), at(2, 150)], 0, &lines(&[100]));
    assert_eq!(places(&cast), [(1, None), (2, None)]);
    assert_eq!(cast.free(), 1);
}

#[test]
fn given_one_free_line_when_two_pairs_want_it_then_only_one_shares() {
    let all = [at(1, 0), at(2, 100), at(3, 0), at(4, 100)];
    let cast = cast(all, 0, &lines(&[60]));

    assert_eq!(places(&cast), [(1, Some((2, 0))), (3, None), (4, None)]);
}

#[test]
fn given_six_twins_when_casting_then_every_frame_is_different() {
    let all = [0, 0, 0, 100, 100, 100].map(|y| at(0, y));
    let cast = cast(all, 0, &lines(&[50, 60, 70]));

    let again = cast.again.iter().flatten().map(|(shown, _)| shown);
    let mut frames: Vec<usize> = cast
        .slots
        .iter()
        .flatten()
        .chain(again)
        .map(|it| it.frame)
        .collect();
    frames.sort_unstable();
    assert_eq!(frames, [0, 1, 2, 3, 4, 5]);
}

#[test]
fn given_more_reuse_lines_than_places_when_adding_them_then_the_extra_ones_are_left_out() {
    let rows: Vec<u8> = (0..=255).collect();
    assert_eq!(lines(&rows).lines(), &rows[..REUSES]);
}
