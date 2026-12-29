use super::*;

#[test]
fn given_two_colours_when_mixing_then_the_amount_goes_from_one_to_the_other() {
    assert_eq!(mix(0x00_0000, 0xFF_FFFF, 0), 0x00_0000);
    assert_eq!(mix(0x00_0000, 0xFF_FFFF, 256), 0xFF_FFFF);
    assert_eq!(mix(0x00_0000, 0xFF_0080, 128), 0x80_0040);
    assert_eq!(mix(0x12_3456, 0xFF_FFFF, 1000), 0xFF_FFFF);
}

#[test]
fn given_a_light_when_tinting_then_white_keeps_the_colour_and_black_darkens_it() {
    assert_eq!(tint(0x12_34FF, 0xFF_FFFF), 0x12_34FF);
    assert_eq!(tint(0x12_34FF, 0x00_0000), 0x00_0000);
    assert_eq!(tint(0xFF_FFFF, 0x80_4020), 0x80_4020);
    assert_eq!(tint(0x80_8080, 0x80_8080), 0x40_4040);
}

#[test]
fn given_a_moment_when_going_down_the_sky_then_it_passes_middle_and_stops_at_the_horizon() {
    let moment = MOMENTS[0];
    assert_eq!(sky(moment, 0), moment.zenith);
    assert_eq!(sky(moment, MIDDLE_LINE), moment.middle);
    assert_eq!(sky(moment, HORIZON_LINE), moment.horizon);
    assert_eq!(sky(moment, 255), moment.horizon);
    // A metà del primo tratto, a metà fra i due colori.
    let half = sky(moment, MIDDLE_LINE / 2);
    let wanted = mix(moment.zenith, moment.middle, 128);
    for shift in [16, 8, 0] {
        let (a, b) = (
            (half >> shift & 0xFF).cast_signed(),
            (wanted >> shift & 0xFF).cast_signed(),
        );
        assert!((a - b).abs() <= 1, "{half:06X} {wanted:06X}");
    }
}

#[test]
fn given_every_moment_when_drawing_the_sky_line_by_line_then_the_sums_give_the_same_colours() {
    for moment in MOMENTS {
        let lines: Vec<u32> = sky_lines(moment, 0..256).collect();
        assert_eq!(lines.len(), 256);
        for (line, colour) in (0..).zip(lines) {
            assert_eq!(colour, sky(moment, line), "riga {line}");
        }
        // Anche da metà strada.
        let part: Vec<u32> = sky_lines(moment, 64..128).collect();
        assert_eq!(part.len(), 64);
        for (line, colour) in (64..).zip(part) {
            assert_eq!(colour, sky(moment, line), "riga {line}");
        }
    }
}

#[test]
fn given_haze_when_lighting_a_band_then_it_moves_towards_the_horizon() {
    let moment = MOMENTS[DAY_STEPS];
    assert_eq!(hazy(moment, 0), moment.light);
    assert_eq!(hazy(moment, 256), moment.horizon);
}

#[test]
fn given_the_walk_and_the_night_when_choosing_the_moment_then_it_follows_both() {
    assert_eq!(moment(Fixed::ZERO, 0), 0);
    assert_eq!(moment(Fixed::ONE, 0), DAY_STEPS);
    assert_eq!(moment(Fixed::HALF, 0), DAY_STEPS / 2);
    assert_eq!(moment(Fixed::from_raw(1024), 0), 1);
    // La notte scende dopo la fine della giornata, fino al buio pieno.
    assert_eq!(moment(Fixed::ONE, 1), DAY_STEPS + 1);
    assert_eq!(moment(Fixed::ONE, NIGHT_FALL), MOMENTS.len() - 1);
    assert_eq!(moment(Fixed::ONE, 10 * NIGHT_FALL), MOMENTS.len() - 1);
}

#[test]
fn given_the_moments_when_the_day_goes_then_the_light_ends_darker_than_it_starts() {
    let brightness = |colour: u32| (colour >> 16 & 0xFF) + (colour >> 8 & 0xFF) + (colour & 0xFF);
    let first = MOMENTS[0];
    let last = MOMENTS[MOMENTS.len() - 1];
    assert!(brightness(last.light) < brightness(first.light));
    assert!(brightness(last.zenith) < brightness(first.zenith));
}

#[test]
fn given_the_dawn_when_it_passes_then_it_goes_from_the_night_to_the_morning_and_only_brightens() {
    assert_eq!(dawn(0), MOMENTS[MOMENTS.len() - 1]);
    assert_eq!(dawn(DAWN_STEPS), MOMENTS[0]);
    let green = |step| dawn(step).light >> 8 & 0xFF;
    for step in 0..DAWN_STEPS {
        assert!(green(step) <= green(step + 1), "{step}");
    }
}
