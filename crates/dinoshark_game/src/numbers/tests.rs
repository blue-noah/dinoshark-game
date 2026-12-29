use super::*;

fn assert_close(a: f32, b: f32) {
    assert!((a - b).abs() < 1e-4, "{a} {b}");
}

#[test]
fn given_a_number_when_laying_out_its_digits_then_they_follow_each_other_from_the_left_edge() {
    let digits = digits(107);

    assert_eq!(
        digits.iter().map(|(digit, _)| *digit).collect::<Vec<_>>(),
        [1, 0, 7]
    );
    assert_close(digits[0].1, 0.28);
    assert_close(digits[1].1, 0.56 - OVERLAP + 0.36);
    assert_close(digits[2].1 + 0.34, width(107));
    assert_close(width(0), 0.72);
}

#[test]
fn given_the_largest_number_when_laying_it_out_then_it_has_ten_digits() {
    assert_eq!(digits(u32::MAX).len(), 10);
}

#[test]
fn given_a_room_when_placing_the_totals_then_the_line_fits_inside_and_nothing_overlaps() {
    let center = Vec2::new(400.0, 300.0);
    let small = Tally::default();
    let huge = Tally::from_text("foods kiwi:4294967295\ncritters crab:4294967295");

    for totals in [small, huge] {
        let line = TotalsLine::new(center, Vec2::new(500.0, 60.0), &totals);
        let half = ICON_RATIO * line.icon / 2.0;
        let foods_end = line.foods.x + width(totals.all_foods()) * line.number;
        let critters_end = line.critters.x + width(totals.all_critters()) * line.number;

        assert!(line.icon <= 60.0);
        assert!(line.width <= 500.0 + 1e-3);
        assert!(line.basket.x + half < line.foods.x);
        assert!(foods_end < line.heart.x - half);
        assert!(line.heart.x + half < line.critters.x);
        assert!((line.basket.x - half + critters_end - 2.0 * center.x).abs() < 0.01);
        assert!((critters_end - (line.basket.x - half) - line.width).abs() < 0.01);
    }
}

/// Dieci immagini diverse, una per cifra.
fn art_with_digits() -> Art {
    let mut images = Assets::<Image>::default();
    Art {
        digits: (0..10).map(|_| images.add(Image::default())).collect(),
        ..default()
    }
}

#[test]
fn given_a_number_when_it_changes_then_its_digits_are_drawn_again() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, NumbersPlugin))
        .insert_resource(art_with_digits());
    let number = app
        .world_mut()
        .spawn(Number {
            value: 42,
            height: 2.0,
        })
        .id();

    app.update();
    let first = drawn(&app, number);
    app.world_mut().get_mut::<Number>(number).unwrap().value = 7;
    app.update();
    let second = drawn(&app, number);

    let art = app.world().resource::<Art>();
    assert_eq!(first.len(), 2);
    assert_eq!(first[0].0, art.digits[4]);
    assert_eq!(first[1].0, art.digits[2]);
    assert!(first[0].1 < first[1].1);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].0, art.digits[7]);
    assert_eq!(second[0].2, Vec2::new(0.68, 1.0) * 2.0);
}

/// Le cifre disegnate: immagine, posizione e misura.
fn drawn(app: &App, number: Entity) -> Vec<(Handle<Image>, f32, Vec2)> {
    let world = app.world();
    let digits = world.get::<Children>(number).unwrap();
    digits
        .iter()
        .map(|digit| {
            let sprite = world.get::<Sprite>(digit).unwrap();
            let at = world.get::<Transform>(digit).unwrap().translation;
            (sprite.image.clone(), at.x, sprite.custom_size.unwrap())
        })
        .collect()
}
