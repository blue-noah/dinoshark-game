use super::*;
use crate::art::halves;

/// Le istruzioni della lista, a coppie di parole.
fn instructions(words: &[u16]) -> Vec<[u16; 2]> {
    words.chunks(2).map(|pair| [pair[0], pair[1]]).collect()
}

/// Il valore scritto dalla prima `MOVE` nel registro `register`.
fn moved(words: &[u16], register: u16) -> Option<u16> {
    instructions(words)
        .into_iter()
        .find(|[first, _]| *first == register)
        .map(|[_, value]| value)
}

#[test]
fn given_a_level_when_building_the_list_then_it_sets_the_screen_and_ends() {
    let geometry = Geometry::new(72);
    let sprites = [0x0001_2340, 0, 0, 0, 0, 0, 0, 0x0005_6780];

    let (words, _) = build(geometry, sprites);

    assert_eq!(words.len() % 2, 0);
    assert_eq!(words[words.len() - 2..], END);
    assert_eq!(moved(&words, register::DIWSTRT), Some(0x2C81));
    assert_eq!(moved(&words, register::DDFSTRT), Some(0x0030));
    assert_eq!(moved(&words, register::BPLCON0), Some(BPLCON0));
    assert_eq!(moved(&words, register::BPLCON3), Some(BPLCON3));
    assert_eq!(moved(&words, register::FMODE), Some(0));
    assert_eq!(moved(&words, register::BPL1MOD), Some(146 - 42));
    assert_eq!(moved(&words, register::BPL2MOD), Some(146 - 42));
    assert_eq!(moved(&words, register::SPR0PTH), Some(0x0001));
    assert_eq!(moved(&words, register::SPR0PTH + 2), Some(0x2340));
    assert_eq!(moved(&words, register::SPR0PTH + 28), Some(0x0005));
    assert_eq!(moved(&words, register::SPR0PTH + 30), Some(0x6780));
    assert_eq!(
        moved(&words, register::COLOR00 + 2),
        Some(halves(PALETTE[1]).0)
    );
    // Ogni colore si scrive due volte: i 4 bit alti, poi con LOCT acceso i 4 bassi.
    let colour_one: Vec<[u16; 2]> = instructions(&words)
        .into_iter()
        .skip_while(|[register, _]| *register != register::COLOR00 + 2)
        .take(4)
        .collect();
    let (high, low) = halves(PALETTE[1]);
    assert_eq!(
        colour_one,
        [
            [register::COLOR00 + 2, high],
            [register::BPLCON3, BPLCON3 | LOCT],
            [register::COLOR00 + 2, low],
            [register::BPLCON3, BPLCON3],
        ]
    );
    assert_eq!(
        moved(&words, register::COLOR00 + 2 * 17),
        Some(halves(DINOSHARK_COLORS[0]).0)
    );
    assert_eq!(
        moved(&words, register::COLOR00 + 2 * 23),
        Some(halves(DINOSHARK_COLORS[6]).0)
    );
    assert_eq!(moved(&words, register::COLOR00 + 2 * 24), None);
}

#[test]
fn given_critter_colours_when_painting_them_then_both_halves_land_in_their_registers() {
    let (mut words, layout) = build(Geometry::new(10), [0; 8]);
    let colours = [
        [0x12_3456, 0x65_4321, 0xAB_CDEF],
        [0x11_1111, 0x22_2222, 0x33_3333],
    ];
    paint_critters(&mut words, layout, colours);

    let list = instructions(&words);
    for (index, colour) in [25, 26, 27, 29, 30, 31]
        .into_iter()
        .zip(colours.into_iter().flatten())
    {
        let register = register::COLOR00 + 2 * index;
        let writes: Vec<u16> = list
            .iter()
            .filter(|[target, _]| *target == register)
            .map(|[_, value]| *value)
            .collect();
        let (high, low) = halves(colour);
        assert_eq!(writes, [high, low], "colore {index}");
    }
}

#[test]
fn given_the_sky_when_building_the_list_then_it_waits_for_each_change_and_wraps_once() {
    let (words, _) = build(Geometry::new(10), [0; 8]);
    let list = instructions(&words);

    let first_sky = list
        .iter()
        .position(|[register, _]| *register == register::COLOR00);
    let sky = &list[first_sky.unwrap()..list.len() - 1];
    assert_eq!(sky[0], [register::COLOR00, halves(crate::art::sky(0)).0]);
    assert_eq!(
        sky.iter()
            .filter(|instruction| **instruction == WRAP)
            .count(),
        1
    );
    let waits: Vec<u16> = sky
        .iter()
        .filter(|[first, second]| first & 1 == 1 && *second == 0xFFFE && *first != 0xFFDF)
        .map(|[first, _]| first >> 8)
        .collect();
    assert!(waits.len() > 10, "{waits:?}");
    // Prima della riga 256 le attese salgono; dopo ricominciano da 0 e salgono ancora.
    let wrap = waits.iter().position(|row| *row < 0x2C).unwrap();
    assert!(waits[..wrap].windows(2).all(|pair| pair[0] < pair[1]));
    assert!(waits[wrap..].windows(2).all(|pair| pair[0] < pair[1]));
    assert!(waits[wrap..].iter().all(|row| *row < 0x2C));
}

#[test]
fn given_a_scroll_when_aiming_the_list_then_scroll_and_plane_pointers_follow() {
    let geometry = Geometry::new(72);
    let (mut words, layout) = build(geometry, [0; 8]);
    let fetch = Fetch::new(37);

    aim(&mut words, layout, geometry, 0x0002_0000, fetch);

    assert_eq!(moved(&words, register::BPLCON1), Some(fetch.delay));
    let plane = |index: u16| {
        let high = u32::from(moved(&words, register::BPL1PTH + 4 * index).unwrap());
        let low = u32::from(moved(&words, register::BPL1PTH + 4 * index + 2).unwrap());
        high << 16 | low
    };
    for index in 0..4 {
        let offset = u32::try_from(fetch.offset).unwrap();
        let expected = 0x0002_0000 + u32::from(index) * 146 * 256 + offset;
        assert_eq!(plane(index), expected, "piano {index}");
    }
}
