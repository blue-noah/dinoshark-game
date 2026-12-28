use super::*;

const CRAB: Kind = Kind {
    species: Species::Crab,
    demonic: false,
};
const DEMON_CRAB: Kind = Kind {
    species: Species::Crab,
    demonic: true,
};
const IMP: Kind = Kind {
    species: Species::Imp,
    demonic: false,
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
fn given_no_critters_when_casting_then_both_pairs_are_free() {
    assert_eq!(cast([]), [Pair::default(); 2]);
}

#[test]
fn given_critters_of_one_kind_when_casting_then_they_share_a_pair_and_overflow_into_the_other() {
    let critters = [10, 20, 30, 40, 50].map(|x| shown(CRAB, x));
    let pairs = cast(critters);
    assert_eq!(pairs[0].kind, Some(CRAB));
    assert_eq!(pairs[0].shown, [Some(critters[0]), Some(critters[1])]);
    assert_eq!(pairs[1].kind, Some(CRAB));
    assert_eq!(pairs[1].shown, [Some(critters[2]), Some(critters[3])]);
}

#[test]
fn given_two_kinds_when_casting_then_each_has_its_pair_and_a_third_kind_is_left_out() {
    let critters = [
        shown(CRAB, 10),
        shown(DEMON_CRAB, 20),
        shown(IMP, 30),
        shown(CRAB, 40),
    ];
    let pairs = cast(critters);
    assert_eq!(pairs[0].kind, Some(CRAB));
    assert_eq!(pairs[0].shown, [Some(critters[0]), Some(critters[3])]);
    assert_eq!(pairs[1].kind, Some(DEMON_CRAB));
    assert_eq!(pairs[1].shown, [Some(critters[1]), None]);
}
