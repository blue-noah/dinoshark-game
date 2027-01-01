use super::*;

#[test]
fn given_ratios_when_converted_then_they_round_to_the_nearest_step() {
    assert_eq!(Fixed::ratio(1, 2), Fixed::HALF);
    assert_eq!(Fixed::ratio(3, 1), Fixed::from_int(3));
    assert_eq!(Fixed::ratio(-3, 4), Fixed::from_raw(-49_152));
    assert_eq!(Fixed::ratio(0, 7), Fixed::ZERO);
    // 1/3 = 21 845,33 passi: per difetto.
    assert_eq!(Fixed::ratio(1, 3), Fixed::from_raw(21_845));
    // 2/3 = 43 690,67 passi: per eccesso.
    assert_eq!(Fixed::ratio(2, 3), Fixed::from_raw(43_691));
    assert_eq!(Fixed::ratio(-2, 3), Fixed::from_raw(-43_691));
    // A metà esatta si va verso l'alto: 1/131 072 è mezzo passo.
    assert_eq!(Fixed::ratio(1, 131_072), Fixed::EPSILON);
    assert_eq!(Fixed::ratio(-1, 131_072), Fixed::ZERO);
    assert_eq!(Fixed::ratio(1, 131_073), Fixed::ZERO);
    assert_eq!(Fixed::ratio(-1, 131_071), -Fixed::EPSILON);
}

#[test]
fn given_f32_values_when_converted_both_ways_then_they_come_back_to_the_nearest_step() {
    assert_eq!(Fixed::from_f32(0.75), Fixed::ratio(3, 4));
    assert_eq!(Fixed::from_f32(-0.75), Fixed::ratio(-3, 4));
    assert_eq!(Fixed::from_f32(1.0 / 3.0), Fixed::ratio(1, 3));
    assert_eq!(Fixed::from_f32(-2.0 / 3.0), Fixed::ratio(-2, 3));
    assert!((Fixed::ratio(11, 5).to_f32() - 2.2).abs() < 1e-4);
    assert_eq!(Fixed::from_int(-7).to_f32(), -7.0);
}

#[test]
fn given_coordinates_when_finding_their_tile_then_it_rounds_down() {
    let cases = [
        (Fixed::ZERO, 0),
        (Fixed::ratio(3, 4), 0),
        (Fixed::ONE, 1),
        (Fixed::ratio(5, 2), 2),
        (Fixed::ratio(-1, 4), -1),
        (Fixed::from_int(-1), -1),
        (Fixed::ratio(-3, 2), -2),
        (-Fixed::EPSILON, -1),
    ];

    for (coordinate, tile) in cases {
        assert_eq!(coordinate.floor(), tile, "casella di {coordinate:?}");
    }
}

#[test]
fn given_numbers_when_doing_arithmetic_then_it_is_exact_on_the_steps() {
    let a = Fixed::ratio(3, 2);
    let b = Fixed::ratio(1, 4);

    assert_eq!(a + b, Fixed::ratio(7, 4));
    assert_eq!(a - b, Fixed::ratio(5, 4));
    assert_eq!(-a, Fixed::ratio(-3, 2));
    assert_eq!(a * b, Fixed::ratio(3, 8));
    assert_eq!(a * -3, Fixed::ratio(-9, 2));
    assert_eq!(a / b, Fixed::from_int(6));
    assert_eq!(-a / b, Fixed::from_int(-6));
    let mut c = a;
    c += b;
    c -= Fixed::ONE;
    assert_eq!(c, Fixed::ratio(3, 4));
}

#[test]
fn given_a_product_between_steps_when_multiplying_then_it_rounds_down() {
    // 1/65 536 × 1/2 = mezzo passo: verso il basso.
    assert_eq!(Fixed::EPSILON * Fixed::HALF, Fixed::ZERO);
    assert_eq!(-Fixed::EPSILON * Fixed::HALF, -Fixed::EPSILON);
}

#[test]
fn given_a_quotient_between_steps_when_dividing_then_it_truncates_toward_zero() {
    assert_eq!(Fixed::ONE / Fixed::from_int(3), Fixed::from_raw(21_845));
    assert_eq!(-Fixed::ONE / Fixed::from_int(3), Fixed::from_raw(-21_845));
}

#[test]
fn given_signs_when_asking_the_direction_then_zero_looks_ahead() {
    assert_eq!(Fixed::ratio(-1, 2).direction(), -1);
    assert_eq!(Fixed::ZERO.direction(), 1);
    assert_eq!(Fixed::EPSILON.direction(), 1);
    assert_eq!(Fixed::HALF.with_sign_of(-Fixed::ONE), -Fixed::HALF);
    assert_eq!((-Fixed::HALF).with_sign_of(Fixed::ZERO), Fixed::HALF);
    assert_eq!((-Fixed::HALF).with_sign_of(Fixed::ONE), Fixed::HALF);
}

#[test]
fn given_numbers_when_using_the_helpers_then_they_behave_as_named() {
    assert_eq!(Fixed::ratio(-3, 4).abs(), Fixed::ratio(3, 4));
    assert_eq!(Fixed::ratio(3, 2).half(), Fixed::ratio(3, 4));
    assert_eq!(Fixed::from_raw(-3).half(), Fixed::from_raw(-2));
    // 6/60 = 6 553,6 passi: troncato verso lo zero, da entrambi i lati.
    assert_eq!(Fixed::from_int(6).per_tick(), Fixed::from_raw(6_553));
    assert_eq!(Fixed::from_int(-6).per_tick(), Fixed::from_raw(-6_553));
    assert_eq!(Fixed::ratio(3, 2).squared(), Fixed::ratio(9, 4));
    assert_eq!(Fixed::ONE.midpoint(Fixed::from_int(2)), Fixed::ratio(3, 2));
    assert_eq!(Fixed::from_int(5).raw(), 5 << 16);
}

#[test]
fn given_vectors_when_doing_arithmetic_then_each_axis_follows() {
    let a = FixedVec2::new(Fixed::ONE, Fixed::from_int(2));
    let b = FixedVec2::from_tile(IVec2::new(3, -1));

    assert_eq!(a + b, FixedVec2::new(Fixed::from_int(4), Fixed::ONE));
    assert_eq!(
        a - b,
        FixedVec2::new(Fixed::from_int(-2), Fixed::from_int(3))
    );
    assert_eq!(a.distance_squared(b), Fixed::from_int(13));
    assert_eq!(FixedVec2::ZERO, FixedVec2::default());
    assert_eq!(a.to_vec2(), Vec2::new(1.0, 2.0));
}

#[test]
fn given_rectangles_when_checking_overlap_then_touching_edges_do_not_count() {
    let tile = |x, y| FixedVec2::from_tile(IVec2::new(x, y));
    let unit = (tile(0, 0), tile(1, 1));

    assert!(overlap(unit, (tile(0, 0), tile(1, 1))));
    assert!(!overlap(unit, (tile(1, 0), tile(2, 1))));
    assert!(!overlap(unit, (tile(0, 1), tile(1, 2))));
    assert!(!overlap(unit, (tile(-1, 0), tile(0, 1))));
    assert!(!overlap(unit, (tile(0, -1), tile(1, 0))));
    let inside = FixedVec2::new(Fixed::HALF, Fixed::HALF);
    assert!(overlap(unit, (inside, inside + tile(1, 1))));
}

#[test]
fn given_numbers_when_displayed_then_they_read_as_decimals() {
    assert_eq!(Fixed::ratio(-3, 4).to_string(), "-0.75");
    assert_eq!(format!("{:.1}", Fixed::ratio(5, 2)), "2.5");
    assert_eq!(
        FixedVec2::new(Fixed::HALF, Fixed::from_int(2)).to_string(),
        "[0.5, 2]"
    );
}

#[test]
fn given_close_numbers_when_asserting_closeness_then_a_few_steps_are_tolerated() {
    testing::assert_close(Fixed::ONE, Fixed::ONE + Fixed::from_raw(8));
    testing::assert_close(testing::fx(0.5), Fixed::HALF);
    assert_eq!(
        testing::at(0.5, -1.0),
        FixedVec2::new(Fixed::HALF, -Fixed::ONE)
    );
}

#[test]
#[should_panic(expected = "atteso 1, ottenuto 1.0001")]
fn given_distant_numbers_when_asserting_closeness_then_it_fails() {
    testing::assert_close(Fixed::ONE + Fixed::from_raw(9), Fixed::ONE);
}

#[test]
fn given_any_value_under_sixty_units_when_taking_a_sixtieth_by_hand_then_it_is_the_division() {
    // Tutti i resti possibili dei due byte bassi, in ogni unità.
    for units in 0..60_u32 {
        for low in (0..=u32::from(u16::MAX))
            .step_by(7)
            .chain([u32::from(u16::MAX)])
        {
            let value = (units << 16) | low;
            assert_eq!(sixtieth(value), i32::try_from(value / 60).ok(), "{value}");
        }
    }
}

#[test]
fn given_sixty_units_or_more_when_taking_a_sixtieth_by_hand_then_it_declines() {
    assert_eq!(sixtieth(60 << 16), None);
    assert_eq!(sixtieth(u32::MAX), None);
}

#[test]
fn given_any_number_when_squaring_it_then_it_is_the_product_by_itself() {
    for raw in (-12_000_000..12_000_000)
        .step_by(997)
        .chain([i32::MAX, -i32::MAX, 65_535, 65_536])
    {
        let value = Fixed::from_raw(raw);
        assert_eq!(value.squared(), value * value, "{raw}");
    }
}

#[test]
fn given_a_direction_when_turning_a_number_toward_it_then_it_is_their_product() {
    for raw in [-70_000, 0, 5] {
        let value = Fixed::from_raw(raw);
        for direction in [-1, 0, 1] {
            assert_eq!(value.toward(direction), value * direction);
        }
    }
}
