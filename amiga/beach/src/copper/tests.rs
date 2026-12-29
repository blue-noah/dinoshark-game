use super::*;
use crate::art::{BACKGROUND_COLORS, MOMENTS, SCENERY_COLORS, halves};
use crate::light::{hazy, tint};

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
        write(&mut colours, &mut control, register, value);
    }
    colours
}

/// Esegue `MOVE value, register` sui colori `colours`, con `BPLCON3` che vale `control`.
fn write(colours: &mut [u32; 256], control: &mut u16, register: u16, value: u16) {
    if register == register::BPLCON3 {
        *control = value;
    } else if (register::COLOR00..register::COLOR00 + 64).contains(&register) {
        let index = usize::from((*control >> 13) * 32 + (register - register::COLOR00) / 2);
        let nibbles = [8, 4, 0].map(|shift| u32::from(value >> shift & 0xF));
        colours[index] = if *control & LOCT == 0 {
            nibbles
                .iter()
                .fold(0, |colour, nibble| colour << 8 | nibble << 4 | nibble)
        } else {
            let high = colours[index] & 0xF0_F0F0;
            high | nibbles[0] << 16 | nibbles[1] << 8 | nibbles[2]
        };
    }
}

/// I colori `colours` illuminati da `light`.
fn lit<const N: usize>(colours: [u32; N], light: u32) -> [u32; N] {
    colours.map(|colour| tint(colour, light))
}

#[test]
fn given_the_list_when_reading_its_colours_then_every_palette_lands_in_its_bank() {
    let (mut words, layout) = build(Geometry::new(72, 8), [0; 8]);
    let moment = MOMENTS[20];
    light(&mut words, &layout, moment);
    let critters = [
        [0x12_3456, 0x65_4321, 0xAB_CDEF],
        [0x11_1111, 0x22_2222, 0x33_3333],
        [0x44_4444, 0x55_5555, 0x66_6666],
        [0x77_7777, 0x88_8888, 0x99_9999],
        [0xAA_AAAA, 0xBB_BBBB, 0xCC_CCCC],
    ];
    paint_critters(&mut words, &layout, critters, moment.light);
    let critters = critters.map(|colours| lit(colours, moment.light));

    let colours = palette(&words);
    assert_eq!(colours[0], crate::light::sky(moment, 0));
    assert_eq!(colours[1..16], lit(SCENERY_COLORS, moment.light));
    // Le prime due fasce dello sfondo dal 17 e dal 33: il 16 e il 32 sono i trasparenti del secondo
    // playfield.
    assert_eq!(
        colours[17..32],
        lit(BACKGROUND_COLORS[0], hazy(moment, BANDS[0].haze))
    );
    assert_eq!(
        colours[33..48],
        lit(BACKGROUND_COLORS[1], hazy(moment, BANDS[1].haze))
    );
    assert_eq!(colours[16], 0);
    assert_eq!(colours[32], 0);
    assert!(colours[48..64].iter().all(|colour| *colour == 0));
    // Il dinoshark nel banco dei dispari, da 64; gli animaletti negli sprite 2, 4, 5, 6 e 7: i pari
    // nel banco da 80, i dispari in quello da 64, quattro colori a coppia.
    assert_eq!(
        colours[65..65 + DINOSHARK_COLORS.len()],
        lit(DINOSHARK_COLORS, moment.light)
    );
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
    let geometry = Geometry::new(72, 8);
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
    assert_eq!(moved(&words, register::BPL1MOD), Some(304 - 48));
    assert_eq!(moved(&words, register::BPL2MOD), Some(152 - 48));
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
    let (high, low) = halves(0);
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
    let (mut words, layout) = build(Geometry::new(10, 8), [0; 8]);
    light(&mut words, &layout, MOMENTS[0]);
    let list = instructions(&words);

    // Il cielo comincia con il colore 0 della prima riga: le quattro MOVE prima della prima attesa.
    let first_wait = list.iter().position(|[first, _]| first & 1 == 1).unwrap();
    let sky = &list[first_wait - 4..list.len() - 1];
    assert_eq!(
        sky[0],
        [
            register::COLOR00,
            halves(crate::light::sky(MOMENTS[0], 0)).0
        ]
    );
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

/// L'indirizzo a 32 bit del puntatore `index` dei bitplane, da `BPL1PT`.
fn pointer(words: &[u16], index: u16) -> u32 {
    let high = u32::from(moved(words, register::BPL1PTH + 4 * index).unwrap());
    let low = u32::from(moved(words, register::BPL1PTH + 4 * index + 2).unwrap());
    high << 16 | low
}

#[test]
fn given_a_scroll_when_aiming_the_list_then_both_playfields_follow() {
    // Il livello è alto 9 caselle, una più dello schermo, che sale di 10 righe delle 32 possibili.
    let geometry = Geometry::new(72, 9);
    let (mut words, layout) = build(geometry, [0; 8]);
    let front = Fetch::new(37);
    let back = backdrop::fetches(300, 7);

    aim(
        &mut words,
        &layout,
        geometry,
        Aim {
            planes: 0x0002_0000,
            front,
            lift: 10,
            background: 0x0010_0000,
            back,
        },
    );

    assert_eq!(
        moved(&words, register::BPLCON1),
        Some(front.front() | back[0].back())
    );
    for index in 0..4 {
        // I dispari sono il livello, i pari lo sfondo nella sua prima fascia.
        let offset = u32::try_from(front.offset).unwrap() + 22 * 304;
        let expected = 0x0002_0000 + u32::from(index) * 304 * 288 + offset;
        assert_eq!(pointer(&words, 2 * index), expected, "piano {index}");
        let offset = u32::try_from(back[0].offset).unwrap();
        let expected = 0x0010_0000 + u32::from(index) * 152 * 256 + offset;
        assert_eq!(pointer(&words, 2 * index + 1), expected, "sfondo {index}");
    }
}

#[test]
fn given_the_bands_when_aiming_and_lighting_the_list_then_each_one_has_its_scroll_and_colours() {
    let geometry = Geometry::new(72, 8);
    let (mut words, layout) = build(geometry, [0; 8]);
    let front = Fetch::new(500);
    let back = backdrop::fetches(500, 1234);
    let moment = MOMENTS[30];
    aim(
        &mut words,
        &layout,
        geometry,
        Aim {
            planes: 0,
            front,
            lift: 0,
            background: 0,
            back,
        },
    );
    light(&mut words, &layout, moment);

    // Si seguono le istruzioni. A ogni attesa si annota com'è finita la riga prima: il suo
    // scorrimento, il byte dello sfondo da cui ha letto, `BPLCON3` e i colori. Il modulo di ogni
    // riga sposta il puntatore dello sfondo per la riga dopo.
    let mut line = 0;
    let mut wrapped = false;
    let mut modulo: u16 = 152 - 48;
    let mut scroll = front.front() | back[0].back();
    let mut offset = i32::try_from(back[0].offset).unwrap();
    let mut colours = [0u32; 256];
    let mut control = 0;
    let mut seen = Vec::new();
    for [first, second] in instructions(&words) {
        if first & 1 == 0 {
            match first {
                register::BPL2MOD => modulo = second,
                register::BPLCON1 => scroll = second,
                _ => write(&mut colours, &mut control, first, second),
            }
            continue;
        }
        if [first, second] == WRAP {
            wrapped = true;
            continue;
        }
        if [first, second] == END {
            break;
        }
        let beam = i32::from(first >> 8) + if wrapped { 256 } else { 0 };
        while line < beam - TOP {
            seen.push((scroll, offset, control, colours));
            offset += 48 + i32::from(modulo.cast_signed()) - 152;
            line += 1;
        }
    }
    for (index, (band, fetch)) in BANDS.iter().zip(back).enumerate() {
        let (scroll, offset, control, colours) = seen[band.line];
        let name = format!("fascia {index} dalla riga {}", band.line);
        assert_eq!(scroll, front.front() | fetch.back(), "{name}");
        assert_eq!(offset, i32::try_from(fetch.offset).unwrap(), "{name}");
        // La tavolozza a turno: `PF2OF` 4 per le pari, dal colore 16, 5 per le dispari, dal 32.
        let slot = index % 2;
        assert_eq!(
            control >> 10 & 7,
            4 + u16::try_from(slot).unwrap(),
            "{name}"
        );
        let first = 17 + 16 * slot;
        let wanted = lit(BACKGROUND_COLORS[index], hazy(moment, band.haze));
        assert_eq!(colours[first..first + 15], wanted, "{name}");
        // Lo scenario resta com'è in tutte le righe.
        assert_eq!(colours[1..16], lit(SCENERY_COLORS, moment.light), "{name}");
    }
    // Il cielo di ogni riga.
    for (line, (_, _, _, colours)) in seen.iter().enumerate() {
        let wanted = crate::light::sky(moment, i32::try_from(line).unwrap());
        assert_eq!(colours[0], wanted, "riga {line}");
    }
}
