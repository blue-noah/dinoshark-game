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
        x,
        y: 100,
        facing_right: true,
    }
}

#[test]
fn given_no_critters_when_casting_then_every_sprite_is_free() {
    assert_eq!(cast([]), [None; SLOTS]);
}

#[test]
fn given_a_few_critters_when_casting_then_each_gets_the_next_sprite() {
    let slots = cast([shown(CRAB, 1), shown(IMP, 2), shown(CRAB, 3)]);
    assert_eq!(
        slots,
        [
            Some(shown(CRAB, 1)),
            Some(shown(IMP, 2)),
            Some(shown(CRAB, 3)),
            None,
            None
        ]
    );
}

#[test]
fn given_more_critters_than_sprites_when_casting_then_the_extra_ones_are_not_shown() {
    let slots = cast((0..8).map(|x| shown(IMP, x)));
    assert_eq!(
        slots.map(|slot| slot.map(|shown| shown.x)),
        [0, 1, 2, 3, 4].map(Some)
    );
}

#[test]
fn given_the_free_sprites_when_listing_them_then_the_dinoshark_pair_and_its_colours_are_left_alone()
{
    assert_eq!(SPRITES.len(), SLOTS);
    assert!(SPRITES.iter().all(|sprite| ![0, 1, 3].contains(sprite)));
}
