use super::*;
use crate::art::{SCENERY_COLORS, halves, sky};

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

/// I 256 colori dell'AGA come li lascia la lista prima della prima attesa: una scrittura senza
/// `LOCT` mette i 4 bit alti di ogni canale (e li copia nei bassi), una con `LOCT` i 4 bassi.
fn palette(words: &[u16]) -> [u32; 256] {
    let mut colours = [0u32; 256];
    let mut control = 0;
    for [register, value] in instructions(words) {
        if register & 1 == 1 {
            break;
        }
        if register == register::BPLCON3 {
            control = value;
        } else if (register::COLOR00..register::COLOR00 + 64).contains(&register) {
            let index = usize::from((control >> 13) * 32 + (register - register::COLOR00) / 2);
            let nibbles = [8, 4, 0].map(|shift| u32::from(value >> shift & 0xF));
            colours[index] = if control & LOCT == 0 {
                nibbles
                    .iter()
                    .fold(0, |colour, nibble| colour << 8 | nibble << 4 | nibble)
            } else {
                let high = colours[index] & 0xF0_F0F0;
                high | nibbles[0] << 16 | nibbles[1] << 8 | nibbles[2]
            };
        }
    }
    colours
}

#[test]
fn given_the_list_when_reading_its_colours_then_every_palette_lands_in_its_bank() {
    let (mut words, layout) = build(Geometry::new(72), [0; 8]);
    let critters = [
        [0x12_3456, 0x65_4321, 0xAB_CDEF],
        [0x11_1111, 0x22_2222, 0x33_3333],
        [0x44_4444, 0x55_5555, 0x66_6666],
        [0x77_7777, 0x88_8888, 0x99_9999],
        [0xAA_AAAA, 0xBB_BBBB, 0xCC_CCCC],
    ];
    paint_critters(&mut words, layout, critters);

    let colours = palette(&words);
    assert_eq!(colours[0], sky(0));
    assert_eq!(colours[1..64], SCENERY_COLORS);
    // Il dinoshark nel banco dei dispari, da 64; gli animaletti negli sprite 2, 4, 5, 6 e 7: i pari
    // nel banco da 80, i dispari in quello da 64, quattro colori a coppia.
    assert_eq!(colours[65..65 + DINOSHARK_COLORS.len()], DINOSHARK_COLORS);
    assert_eq!(colours[85..88], critters[0]);
    assert_eq!(colours[89..92], critters[1]);
    assert_eq!(colours[73..76], critters[2]);
    assert_eq!(colours[93..96], critters[3]);
    assert_eq!(colours[77..80], critters[4]);
    for unused in [64, 72, 76, 80, 81, 82, 83, 84, 88, 92] {
        assert_eq!(colours[unused], 0, "{unused}");
    }
    assert!(colours[96..].iter().all(|colour| *colour == 0));
}

#[test]
fn given_a_level_when_building_the_list_then_it_sets_the_screen_and_ends() {
    let geometry = Geometry::new(72);
    let sprites = [0x0001_2340, 0, 0, 0, 0, 0, 0, 0x0005_6780];

    let (words, _) = build(geometry, sprites);

    assert_eq!(words.len() % 2, 0);
    assert_eq!(words[words.len() - 2..], END);
    assert_eq!(moved(&words, register::DIWSTRT), Some(0x2C81));
    assert_eq!(moved(&words, register::DDFSTRT), Some(DDFSTRT));
    assert_eq!(moved(&words, register::BPLCON0), Some(BPLCON0));
    assert_eq!(moved(&words, register::BPLCON3), Some(BPLCON3));
    assert_eq!(moved(&words, register::FMODE), Some(FMODE));
    assert_eq!(moved(&words, register::BPLCON4), Some(BPLCON4));
    assert_eq!(moved(&words, register::BPL1MOD), Some(232 - 48));
    assert_eq!(moved(&words, register::BPL2MOD), Some(232 - 48));
    assert_eq!(moved(&words, register::SPR0PTH), Some(0x0001));
    assert_eq!(moved(&words, register::SPR0PTH + 2), Some(0x2340));
    assert_eq!(moved(&words, register::SPR0PTH + 28), Some(0x0005));
    assert_eq!(moved(&words, register::SPR0PTH + 30), Some(0x6780));
    assert_eq!(moved(&words, register::BPLCON2), Some(0x0224));
    // Un colore del banco 0 si scrive in quattro MOVE: i 4 bit alti, poi con LOCT i 4 bassi.
    let colour_one: Vec<[u16; 2]> = instructions(&words)
        .into_iter()
        .skip_while(|[register, _]| *register != register::COLOR00 + 2)
        .take(4)
        .collect();
    let (high, low) = halves(SCENERY_COLORS[0]);
    assert_eq!(
        colour_one,
        [
            [register::COLOR00 + 2, high],
            [register::BPLCON3, BPLCON3 | LOCT],
            [register::COLOR00 + 2, low],
            [register::BPLCON3, BPLCON3],
        ]
    );
}

#[test]
fn given_the_sky_when_building_the_list_then_it_waits_for_each_change_and_wraps_once() {
    let (words, _) = build(Geometry::new(10), [0; 8]);
    let list = instructions(&words);

    // Il cielo comincia con il colore 0 della prima riga: le quattro MOVE prima della prima attesa.
    let first_wait = list.iter().position(|[first, _]| first & 1 == 1).unwrap();
    let sky = &list[first_wait - 4..list.len() - 1];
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
        let expected = 0x0002_0000 + u32::from(index) * 232 * 256 + offset;
        assert_eq!(plane(index), expected, "piano {index}");
    }
}
