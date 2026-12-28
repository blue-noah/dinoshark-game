use super::*;
use crate::Colour;

#[test]
fn given_oklch_colours_when_converting_then_they_give_the_srgb_ones() {
    assert_eq!(srgb(oklch(1.0, 0.0, 0.0)), 0xFF_FFFF);
    assert_eq!(srgb(oklch(0.0, 0.0, 0.0)), 0x00_0000);
    // Il rosso, il verde e il blu puri in Oklab, dai valori di riferimento di Björn Ottosson.
    assert_eq!(srgb(oklch(0.627_955, 0.257_683, 29.233_9)), 0xFF_0000);
    assert_eq!(srgb(oklch(0.866_44, 0.294_827, 142.495_3)), 0x00_FF00);
    assert_eq!(srgb(oklch(0.452_014, 0.313_214, 264.052)), 0x00_00FF);
}

/// I quattro colori in sRGB: così i confronti non dipendono dagli arrotondamenti.
fn rgb(daylight: Daylight) -> [Colour; 4] {
    [
        daylight.zenith,
        daylight.middle,
        daylight.horizon,
        daylight.light,
    ]
    .map(srgb)
}

#[test]
fn given_the_day_when_walking_it_then_the_keys_and_the_night_come_back() {
    assert_eq!(rgb(daylight(0.3, 0.0)), rgb(keys()[1].1));
    assert_eq!(rgb(daylight(1.0, 0.0)), rgb(keys()[4].1));
    assert_eq!(rgb(daylight(1.0, 1.0)), rgb(night()));
    let half = daylight(0.15, 0.0);
    assert!((half.zenith.l - 0.63).abs() < 1e-6);
    let moments = moments();
    assert_eq!(moments.len(), DAY_STEPS + 1 + NIGHT_STEPS);
    assert_eq!(rgb(moments[0]), rgb(keys()[0].1));
    assert_eq!(rgb(moments[DAY_STEPS]), rgb(keys()[4].1));
    assert_eq!(rgb(moments[DAY_STEPS + NIGHT_STEPS]), rgb(night()));
}
