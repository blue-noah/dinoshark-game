use super::*;
use crate::art::{BACKCLOTHS, FOREST, MOMENTS, SCENERY_COLORS, SPRITE_COLORS, halves};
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
    // La prima istruzione è l'attesa in cima alla lista.
    for [register, value] in instructions(words).into_iter().skip(1) {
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

/// I colori della fascia `band` di `cloth` nel momento `moment`: tre della prima e due della seconda sono del cielo.
fn band_colours(cloth: &Backcloth, band: usize, moment: Moment) -> [u32; 15] {
    let mut colours = lit(cloth.colors[band], hazy(moment, cloth.bands[band].haze));
    if band == 0 {
        colours[3] = moment.star;
    }
    if band < 2 {
        colours[7] = moment.rim;
        colours[11] = moment.disc;
    }
    colours
}

#[test]
fn given_the_list_when_reading_its_colours_then_every_palette_lands_in_its_bank() {
    let (mut words, layout) = build(Geometry::new(72, 8), [0; 8], &FOREST);
    let moment = MOMENTS[20];
    light(&mut words, &layout, &mut Shades::default(), moment);

    let colours = palette(&words);
    assert_eq!(colours[0], crate::light::sky(&FOREST, moment, 0));
    assert_eq!(colours[1..16], lit(SCENERY_COLORS, moment.light));
    // Le prime due fasce dello sfondo dal 17 e dal 33: il 16 e il 32 sono i trasparenti del secondo
    // playfield.
    assert_eq!(colours[17..32], band_colours(&FOREST, 0, moment));
    assert_eq!(colours[33..48], band_colours(&FOREST, 1, moment));
    assert_eq!(colours[16], 0);
    assert_eq!(colours[32], 0);
    assert!(colours[48..64].iter().all(|colour| *colour == 0));
    // Gli sprite, tutti agganciati a coppie, nel banco da 64: il 64 è il trasparente.
    assert_eq!(colours[65..80], lit(SPRITE_COLORS, moment.light));
    assert_eq!(colours[64], 0);
    assert!(colours[80..].iter().all(|colour| *colour == 0));
}

#[test]
fn given_a_level_when_building_the_list_then_it_sets_the_screen_and_ends() {
    let geometry = Geometry::new(72, 8);
    let sprites = [0x0001_2340, 0, 0, 0, 0, 0, 0, 0x0005_6780];

    let (words, _) = build(geometry, sprites, &BEACH);

    assert_eq!(words.len() % 2, 0);
    assert_eq!(words[words.len() - 2..], END);
    assert_eq!(moved(&words, register::DIWSTRT), Some(0x2C81));
    assert_eq!(moved(&words, register::DDFSTRT), Some(DDFSTRT));
    assert_eq!(moved(&words, register::BPLCON0), Some(BPLCON0));
    assert_eq!(moved(&words, register::BPLCON3), Some(BPLCON3));
    assert_eq!(moved(&words, register::FMODE), Some(FMODE));
    assert_eq!(moved(&words, register::BPLCON4), Some(BPLCON4));
    assert_eq!(moved(&words, register::BPL1MOD), Some(304 - 48));
    assert_eq!(moved(&words, register::BPL2MOD), Some(120 - 48));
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
    let (mut words, layout) = build(Geometry::new(10, 8), [0; 8], &BEACH);
    light(&mut words, &layout, &mut Shades::default(), MOMENTS[0]);
    let list = instructions(&words);
    // La lista aspetta che gli sprite siano pronti, ma finisce la testa prima che servano.
    assert_eq!(list[0], [START << 8 | 0x07, 0xFFFE]);
    let list = &list[1..];

    // Il cielo comincia con il colore 0 della prima riga: le quattro MOVE prima della prima attesa.
    let first_wait = list.iter().position(|[first, _]| first & 1 == 1).unwrap();
    let sky = &list[first_wait - 4..list.len() - 1];
    assert_eq!(
        sky[0],
        [
            register::COLOR00,
            halves(crate::light::sky(&BEACH, MOMENTS[0], 0)).0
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
        .map(|[first, _]| *first)
        .collect();
    assert!(waits.len() > 10, "{waits:?}");
    // Prima della riga 256 le attese vanno avanti; dopo ricominciano da 0 e vanno avanti ancora. Quelle dei
    // riflessi spenti sono due uguali.
    let wrap = waits.iter().position(|beam| beam >> 8 < 0x2C).unwrap();
    assert!(waits[..wrap].is_sorted() && waits[wrap..].is_sorted());
    assert!(waits[wrap..].iter().all(|beam| beam >> 8 < 0x2C));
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
    let (mut words, mut layout) = build(geometry, [0; 8], &BEACH);
    let front = Fetch::new(4 * 37);
    let back = backdrop::fetches(&BEACH, 300, 7);

    aim(
        &mut words,
        &mut layout,
        geometry,
        Aim {
            planes: 0x0002_0000,
            front,
            lift: 10,
            background: 0x0010_0000,
            back,
            ground: true,
            water: true,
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
        // La prima fascia, scesa di una riga, comincia una riga più su.
        let first =
            (BEACH.bands[0].row - backdrop::drop(BEACH.bands[0], 10)) * 120 + back[0].offset;
        let expected = 0x0010_0000
            + u32::from(index) * u32::try_from(backdrop::PLANE_BYTES).unwrap()
            + u32::try_from(first).unwrap();
        assert_eq!(pointer(&words, 2 * index + 1), expected, "sfondo {index}");
    }
}

#[test]
fn given_the_bands_when_aiming_and_lighting_the_list_then_each_one_has_its_scroll_and_colours() {
    for cloth in BACKCLOTHS {
        climb_and_check(cloth);
    }
}

fn climb_and_check(cloth: &'static Backcloth) {
    let geometry = Geometry::new(72, 9);
    let (mut words, mut layout) = build(geometry, [0; 8], cloth);
    let front = Fetch::new(4 * 500);
    let back = backdrop::fetches(cloth, 500, 1234);
    let moment = MOMENTS[30];
    light(&mut words, &layout, &mut Shades::default(), moment);
    // Lo schermo sale a poco a poco, scende, e salta da un capo all'altro: la stessa lista si
    // riscrive ogni volta.
    let lifts = (0..=MOST_LIFT)
        .chain((0..MOST_LIFT).rev())
        .chain([MOST_LIFT, 0, 17]);
    for lift in lifts {
        aim(
            &mut words,
            &mut layout,
            geometry,
            Aim {
                planes: 0,
                front,
                lift,
                background: 0,
                back,
                ground: true,
                water: true,
            },
        );
        check(&words, &layout, (front, back), lift, moment);
    }
}

/// Segue la lista come il copper e controlla ogni riga dello schermo salito di `lift`.
fn check(
    words: &[u16],
    layout: &Layout,
    (front, back): (Fetch, [Fetch; BANDS]),
    lift: i32,
    moment: Moment,
) {
    let cloth = layout.cloth;
    // A ogni attesa si annota com'è finita la riga prima: il suo scorrimento, il byte dello sfondo
    // da cui ha letto, `BPLCON3` e i colori. Il modulo di ogni riga sposta il puntatore dello
    // sfondo per la riga dopo.
    let mut line = 0;
    let mut wrapped = false;
    let mut modulo: u16 = 120 - 48;
    let mut scroll = front.front() | back[0].back();
    let mut offset = i32::try_from(pointer(words, 1)).unwrap();
    let mut colours = [0u32; 256];
    let mut control = 0;
    let mut seen = Vec::new();
    for [first, second] in instructions(words) {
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
            offset += 48 + i32::from(modulo.cast_signed());
            line += 1;
        }
    }
    assert_eq!(seen.len(), 255);
    let starts = cloth
        .bands
        .map(|band| band.line + backdrop::drop(band, lift));
    for (line, (scroll, offset, control, colours)) in seen.into_iter().enumerate() {
        let name = format!("riga {line}, schermo salito di {lift}");
        // La fascia della riga, l'ultima già cominciata; la prima comincia in cima allo schermo.
        let index = (1..BANDS)
            .rev()
            .find(|&band| starts[band] <= line)
            .unwrap_or(0);
        let (band, fetch) = (cloth.bands[index], back[index]);
        assert_eq!(scroll, front.front() | fetch.back(), "{name}");
        let row = band.row + line - starts[index];
        assert_eq!(
            offset,
            i32::try_from(row * 120 + fetch.offset).unwrap(),
            "{name}"
        );
        // La tavolozza a turno: `PF2OF` 4 per le pari, dal colore 16, 5 per le dispari, dal 32.
        let slot = index % 2;
        assert_eq!(
            control >> 10 & 7,
            4 + u16::try_from(slot).unwrap(),
            "{name}"
        );
        let first = 17 + 16 * slot;
        let wanted = band_colours(cloth, index, moment);
        assert_eq!(colours[first..first + 15], wanted, "{name}");
        // Lo scenario resta com'è in tutte le righe, tranne i colori dell'acqua, della terra e dei ponti, e il cielo è quello della riga.
        let water = |pen: usize| {
            line >= pool::FIRST
                && ([pool::WATER, pool::RAY, pool::EARTH, pool::BOW].contains(&pen)
                    || pool::GLINTS.contains(&pen))
        };
        let scenery = lit(SCENERY_COLORS, moment.light);
        for pen in (1..16).filter(|pen| !water(*pen)) {
            assert_eq!(colours[pen], scenery[pen - 1], "{name}, colore {pen}");
        }
        // Più giù il cielo lo coprono le dune.
        if line < pool::FIRST {
            let sky = crate::light::sky(cloth, moment, i32::try_from(line).unwrap());
            assert_eq!(colours[0], sky, "{name}");
        }
    }
}

#[test]
fn given_new_sprite_addresses_when_pointing_the_list_then_each_sprite_register_follows() {
    let (mut words, layout) = build(Geometry::new(72, 8), [0; 8], &BEACH);
    let addresses =
        core::array::from_fn(|index| 0x0001_0000 + 0x100 * u32::try_from(index).unwrap());
    point_sprites(&mut words, &layout, addresses);
    for (index, address) in (0u16..).zip(addresses) {
        let high = moved(&words, register::SPR0PTH + 4 * index).unwrap();
        let low = moved(&words, register::SPR0PTH + 4 * index + 2).unwrap();
        assert_eq!(u32::from(high) << 16 | u32::from(low), address, "{index}");
    }
}

#[test]
fn given_the_list_when_aiming_at_planes_of_another_width_then_the_modulo_follows() {
    let geometry = Geometry::new(72, 9);
    let other = Geometry::new(10, 8);
    let (mut words, mut layout) = build(geometry, [0; 8], &BEACH);
    let looking = Aim {
        planes: 0x1_0000,
        front: Fetch::new(0),
        lift: 0,
        background: 0x8_0000,
        back: [Fetch::new(0); BANDS],
        ground: false,
        water: false,
    };
    for shown in [other, geometry] {
        aim(&mut words, &mut layout, shown, looking);

        let expected = u16::try_from(shown.row_bytes - FETCH_BYTES).unwrap();
        assert_eq!(moved(&words, register::BPL1MOD), Some(expected));
        // Lo schermo mostra le ultime righe dei bitplane.
        let first = usize::try_from(shown.room()).unwrap() * shown.row_bytes;
        let low = u16::try_from(first).unwrap();
        assert_eq!(moved(&words, register::BPL1PTH + 2), Some(low));
    }
}

#[test]
fn given_the_sky_when_reading_the_list_then_every_line_has_time_to_finish_before_the_next() {
    for cloth in BACKCLOTHS {
        let (words, _) = build(Geometry::new(72, 9), [0; 8], cloth);
        // La lista di un posto sta nella memoria di quella di un altro.
        assert!(words.len() <= MOST_WORDS, "{}", words.len());
        // Una riga dura 227 tempi e una `MOVE` ne prende 4: se sfora, il cielo della riga dopo arriva tardi.
        let mut moves = 0;
        let mut line = 0;
        for [first, second] in instructions(&words).into_iter().skip(1) {
            if first & 1 == 0 {
                moves += 1;
                continue;
            }
            if second == 0xFFFE && (TOP + 1..TOP + 155).contains(&line) {
                assert!(4 * moves < 220, "riga {}: {moves} MOVE", line - TOP);
            }
            moves = 0;
            line = i32::from(first >> 8);
        }
    }
}

#[test]
fn given_a_new_light_when_it_comes_in_parts_then_the_sky_changes_all_at_once() {
    let (mut words, layout) = build(Geometry::new(72, 8), [0; 8], &BEACH);
    let (before, after) = (MOMENTS[4], MOMENTS[12]);
    let mut shades = Shades::default();
    light(&mut words, &layout, &mut shades, before);
    let sky = |words: &[u16]| -> Vec<(u16, u16)> {
        let at = layout.sky.iter().map(|at| usize::from(*at));
        at.map(|at| (words[at], words[at + 4])).collect()
    };
    let old = sky(&words);
    for part in 0..SKY_PARTS {
        light_part(&mut words, &layout, &mut shades, after, part);
        assert!(sky(&words) == old, "parte {part}");
    }
    light_part(&mut words, &layout, &mut shades, after, SKY_PARTS);
    for (line, colour) in (0..).zip(sky(&words)) {
        assert_eq!(
            colour,
            halves(crate::light::sky(&BEACH, after, line)),
            "riga {line}"
        );
    }
}

#[test]
fn given_the_backcloths_when_listing_the_reuse_lines_then_they_are_in_order_and_near_enough() {
    for cloth in BACKCLOTHS {
        let all = reuses(cloth);
        let lines = all.lines();
        assert!(lines.len() < REUSES);
        assert!(lines.is_sorted_by(|one, next| one < next));
    }
}

#[test]
fn given_a_pair_to_reuse_when_writing_it_then_only_its_line_moves_it_and_the_next_frame_takes_it_away()
 {
    for cloth in BACKCLOTHS {
        let (clean, mut layout) = build(Geometry::new(72, 9), [0; 8], cloth);
        let mut words = clean.clone();
        for place in 0..layout.reuses().lines().len() {
            let again = Again {
                place,
                first: 4,
                data: [0x1_2340, 0x1_5678],
                controls: [[1, 2], [3, 4]],
            };
            reuse(&mut words, &mut layout, [None, Some(again), None]);

            // La riga dello schermo in cui il copper fa ogni cosa, e quello che scrive agli sprite.
            let mut line = 0;
            let mut moves = Vec::new();
            for [first, second] in instructions(&words).into_iter().skip(1) {
                if first & 1 == 1 {
                    line = i32::from(first >> 8) - TOP;
                } else if line > 0 && (register::SPR0PTH..register::COLOR00).contains(&first) {
                    moves.push((line, first, second));
                }
            }
            let line = i32::from(layout.reuses().lines()[place]);
            let wanted = [
                (0x130, 1),
                (0x132, 0x2340),
                (0x160, 1),
                (0x162, 2),
                (0x134, 1),
                (0x136, 0x5678),
                (0x168, 3),
                (0x16A, 4),
            ];
            assert_eq!(
                moves,
                wanted.map(|(register, value)| (line, register, value))
            );
        }
        reuse(&mut words, &mut layout, [None; SLOTS]);
        let registers = |words: &[u16]| words.iter().step_by(2).copied().collect::<Vec<u16>>();
        assert_eq!(registers(&words), registers(&clean));
    }
}
