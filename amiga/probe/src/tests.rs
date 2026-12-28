use super::*;

#[test]
fn given_the_reference_game_when_played_on_the_mac_then_it_leaves_the_expected_fingerprint() {
    let outcome = play(LEVEL, TICKS).unwrap();

    assert_eq!(
        outcome.fingerprint, EXPECTED,
        "impronta {:#010x}: se il core è cambiato apposta, va aggiornata EXPECTED",
        outcome.fingerprint
    );
}

#[test]
fn given_the_reference_game_when_played_then_things_happen_in_it() {
    let outcome = play(LEVEL, TICKS).unwrap();

    assert!(outcome.events > 20, "solo {} eventi", outcome.events);
}

#[test]
fn given_two_games_when_one_lasts_a_tick_longer_then_their_fingerprints_differ() {
    assert_ne!(play(LEVEL, 100).unwrap(), play(LEVEL, 101).unwrap());
}

#[test]
fn given_an_unreadable_level_when_playing_then_it_says_so() {
    assert!(play("", 10).is_err());
}

#[test]
fn given_fnv_1a_when_mixing_a_known_value_then_it_matches_the_reference() {
    // FNV-1a a 32 bit dei byte 00 00 00 00.
    let mut fingerprint = Fingerprint::default();
    fingerprint.mix(0);

    assert_eq!(fingerprint.value(), 0x4B95_F515);
}

#[test]
fn given_the_same_seed_when_drawing_then_the_player_presses_the_same_keys() {
    let mut first = Xorshift::new(SEED);
    let mut second = Xorshift::new(SEED);

    for _ in 0..100 {
        assert_eq!(first.intent(), second.intent());
    }
}
