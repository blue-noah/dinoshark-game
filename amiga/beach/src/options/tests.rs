use super::*;

/// Un A1200 di serie e uno con la scheda 68030 e 8 MB.
const STOCK: Machine = Machine::new(0b11, 0);
const FAST: Machine = Machine::new(0b111, 8 << 20);

const NONE: Stick = Stick {
    left: false,
    right: false,
    up: false,
    down: false,
    fire: false,
};
const DOWN: Stick = Stick { down: true, ..NONE };
const UP: Stick = Stick { up: true, ..NONE };
const FIRE: Stick = Stick { fire: true, ..NONE };
const RIGHT: Stick = Stick {
    right: true,
    ..NONE
};

fn facts(machine: Machine) -> Facts {
    Facts {
        machine,
        foods: Foods::Ready,
        cost: Some(Cost {
            busiest: 271,
            lost: 12,
            lines: 300,
            frames: 2,
        }),
    }
}

/// Una pagina già senza niente di premuto.
fn page(choices: &mut Choices) -> Page {
    let mut page = Page::default();
    assert_eq!(page.step(FIRE, choices, STOCK), Action::Nothing);
    page.step(NONE, choices, STOCK);
    page
}

/// Un tocco: premuto e lasciato.
fn tap(page: &mut Page, stick: Stick, choices: &mut Choices) -> Action {
    let action = page.step(stick, choices, STOCK);
    assert_eq!(page.step(stick, choices, STOCK), Action::Nothing);
    page.step(NONE, choices, STOCK);
    action
}

#[test]
fn given_no_choice_when_asking_then_the_machine_decides() {
    let choices = Choices::default();

    assert!(!choices.on(Feature::Foods, STOCK));
    assert!(choices.on(Feature::Foods, FAST));
    for feature in [Feature::Water, Feature::Sky, Feature::Clouds] {
        assert!(choices.on(feature, STOCK) && choices.automatic(feature));
    }
}

#[test]
fn given_choices_when_saving_and_reading_then_they_stay() {
    let mut choices = Choices::default();
    assert_eq!(choices.to_text(), "");
    choices.toggle(Feature::Foods, STOCK);
    choices.toggle(Feature::Sky, STOCK);

    assert_eq!(choices.to_text(), "amiga-foods on\namiga-sky off\n");
    assert_eq!(Choices::from_text(&choices.to_text()), choices);
    assert_eq!(
        Choices::from_text("sound off\namiga-foods boh\namiga-sky\n"),
        Choices::default()
    );
}

#[test]
fn given_the_page_when_moving_and_changing_then_the_entries_follow() {
    let mut choices = Choices::default();
    let mut page = page(&mut choices);

    assert_eq!(tap(&mut page, FIRE, &mut choices), Action::Changed);
    assert!(choices.on(Feature::Foods, STOCK));
    assert_eq!(tap(&mut page, DOWN, &mut choices), Action::Moved(0));
    assert_eq!(tap(&mut page, RIGHT, &mut choices), Action::Changed);
    assert!(!choices.on(Feature::Water, STOCK));
    assert_eq!(tap(&mut page, UP, &mut choices), Action::Moved(1));
    assert_eq!(tap(&mut page, UP, &mut choices), Action::Moved(0));
    // In fondo c'è «indietro», che si tocca solo con il fuoco, e sopra «come va meglio».
    assert_eq!(page.selected(), BACK);
    assert_eq!(tap(&mut page, RIGHT, &mut choices), Action::Nothing);
    assert_eq!(tap(&mut page, FIRE, &mut choices), Action::Close);
    tap(&mut page, UP, &mut choices);
    assert_eq!(tap(&mut page, FIRE, &mut choices), Action::Changed);
    assert_eq!(choices, Choices::default());
}

#[test]
fn given_frames_when_adding_their_cost_then_the_worst_and_the_average_are_there() {
    let mut cost = Cost::default();
    assert_eq!((cost.average(), cost.percent()), (0, 0));
    for line in [200, 271, 102] {
        cost.add(line);
    }

    assert_eq!((cost.average(), cost.percent()), (61, 86));
}

fn pen(planes: &[u8], x: usize, y: usize) -> u8 {
    (0..PLANES)
        .map(|plane| {
            let byte = planes[plane * PLANE_BYTES + y * ROW_BYTES + x / 8];
            (byte >> (7 - x % 8) & 1) << plane
        })
        .sum()
}

#[test]
fn given_a_changed_entry_when_redrawing_it_then_the_page_is_as_drawn_from_scratch() {
    let mut choices = Choices::default();
    let mut page = page(&mut choices);
    for foods in [Foods::Ready, Foods::NextStart, Foods::NoMemory] {
        let facts = Facts {
            foods,
            ..facts(STOCK)
        };
        let mut planes = vec![0; BYTES];
        page.paint(&mut planes, choices, facts);
        for stick in [FIRE, DOWN, FIRE, FIRE, UP] {
            match tap(&mut page, stick, &mut choices) {
                Action::Moved(before) => {
                    page.paint_entry(&mut planes, before, choices, facts);
                    page.paint_entry(&mut planes, page.selected(), choices, facts);
                }
                _ => page.paint_entries(&mut planes, choices, facts),
            }
            let mut fresh = vec![0; BYTES];
            page.paint(&mut fresh, choices, facts);
            assert!(planes == fresh);
        }
    }
}

#[test]
fn given_a_rectangle_when_drawing_it_then_only_its_points_change() {
    let mut planes = vec![0xFF; BYTES];
    Canvas(&mut planes).rect((13, 4), (22, 3), GREEN);

    for y in 0..10 {
        for x in 0..48 {
            let inside = (13..35).contains(&x) && (4..7).contains(&y);
            assert_eq!(pen(&planes, x, y), if inside { GREEN } else { 7 });
        }
    }
}

#[test]
fn given_every_text_when_measuring_it_then_it_fits_and_does_not_overlap() {
    for feature in Feature::ALL {
        let end = LEFT + length(feature.label());
        assert!(end + 8 <= PILL_LEFT - 8 - length("NEXT START") || feature != Feature::Foods);
        assert!(end + 8 <= PILL_LEFT - 8 - length("AUTO"));
    }
    assert!(length("WHILE PLAYING, S SHOWS THE SPEED HERE") <= PANEL_SIZE.0 - 16);
    assert!(length("ARROWS CHOOSE   SPACE CHANGES   S CLOSES") <= 304);
    assert!(LEFT + length("WORK 100%") + 8 <= BUSIEST_LEFT);
    assert!(BUSIEST_LEFT + length("BUSIEST 100%") + 8 <= LOST_LEFT);
    assert!(LOST_LEFT + length("LOST 99999") <= PANEL_AT.0 + PANEL_SIZE.0);
    const { assert!(ENTRIES_TOP + ENTRIES * PITCH <= COST_TOP - 8) };
}

#[test]
fn given_the_list_when_reading_it_then_the_waits_go_down_the_screen() {
    let list = copper(0x1_0000);
    let (pairs, rest) = list.as_chunks::<2>();
    assert!(rest.is_empty() && list.len() <= MOST_WORDS);
    let mut wrapped = 0;
    let mut lowest = 0;
    for &[first, second] in &pairs[..pairs.len() - 1] {
        if first & 1 == 0 {
            continue;
        }
        assert_eq!(second, 0xFFFE);
        if first == 0xFFDF {
            wrapped = 256;
            continue;
        }
        let line = wrapped + usize::from(first >> 8);
        assert!(line > lowest && line < TOP + LINES);
        lowest = line;
    }
    assert_eq!(lowest, TOP + LINES - SKY_STEP);
    assert_eq!(pairs[pairs.len() - 1], END);
}

/// Da guardare a occhio: `SETTINGS_PPM=cartella cargo test settings_picture -- --ignored`.
#[test]
#[ignore = "scrive un'immagine"]
fn settings_picture() {
    let folder = std::env::var("SETTINGS_PPM").unwrap();
    let mut choices = Choices::default();
    for (name, machine) in [("stock", STOCK), ("fast", FAST)] {
        let mut page = page(&mut choices);
        tap(&mut page, DOWN, &mut choices);
        tap(&mut page, FIRE, &mut choices);
        let mut planes = vec![0; BYTES];
        page.paint(&mut planes, choices, facts(machine));
        let mut picture = b"P6 320 256 255\n".to_vec();
        for y in 0..LINES {
            for x in 0..320 {
                let colour = match pen(&planes, x, y) {
                    0 => mix(TOP_COLOUR, LOW_COLOUR, u32::try_from(y).unwrap()),
                    pen => COLOURS[usize::from(pen) - 1],
                };
                picture.extend(&colour.to_be_bytes()[1..]);
            }
        }
        std::fs::write(format!("{folder}/{name}.ppm"), picture).unwrap();
    }
}

#[test]
fn given_the_question_when_drawing_it_then_everything_stays_inside_its_panel() {
    let mut planes = vec![0; BYTES];

    paint_question(&mut planes);

    let (left, top) = QUESTION_AT;
    let (wide, high) = QUESTION_SIZE;
    let mut pens = [0_usize; 8];
    for y in 0..LINES {
        for x in 0..SCREEN_WIDTH as usize {
            let pen: usize = (0..PLANES)
                .map(|plane| {
                    let byte = planes[plane * PLANE_BYTES + y * ROW_BYTES + x / 8];
                    usize::from(byte >> (7 - x % 8) & 1) << plane
                })
                .sum();
            let inside = (left..left + wide).contains(&x) && (top..top + high).contains(&y);
            assert!(pen == 0 || inside, "{x}, {y}");
            pens[pen] += 1;
        }
    }
    for pen in [PANEL, PAPER, DIM, GREEN, GOLD, INK] {
        assert!(pens[usize::from(pen)] > 0, "manca il colore {pen}");
    }
    for (_, word, x, _) in ANSWERS {
        assert!(x + 30 + 2 * length(word) < left + wide - 3);
    }
}
