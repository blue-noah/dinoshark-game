use dinoshark_controls::Key;

use super::*;

/// La porta A del CIA-A a riposo: fuoco non premuto.
const IDLE: u8 = 0xFF;

#[test]
fn given_the_stick_at_rest_when_reading_it_then_nothing_is_pressed() {
    let stick = Stick::read(0, IDLE);
    assert_eq!(stick, Stick::default());
    assert!(!stick.touched());
    assert_eq!(stick.intent(), Intent::default());
}

#[test]
fn given_each_direction_when_reading_it_then_the_hardware_bits_decode() {
    // Destra: bit 1. Sinistra: bit 9. Giù: bit 1 xor bit 0. Su: bit 9 xor bit 8.
    let right = Stick::read(0x0003, IDLE);
    assert!(right.right && !right.down && !right.left && !right.up);
    let down = Stick::read(0x0001, IDLE);
    assert!(down.down && !down.right);
    let left = Stick::read(0x0300, IDLE);
    assert!(left.left && !left.up);
    let up = Stick::read(0x0100, IDLE);
    assert!(up.up && !up.left);
    let up_right = Stick::read(0x0102, IDLE);
    assert!(up_right.up && up_right.right && up_right.down);
    // Il contatore dei bit alti non conta.
    assert_eq!(Stick::read(0xFCFC, IDLE), Stick::default());
}

#[test]
fn given_the_fire_button_when_reading_it_then_a_low_bit_means_pressed() {
    assert!(Stick::read(0, 0x7F).fire);
    assert!(!Stick::read(0, 0x80).fire);
    assert!(Stick::read(0, 0x7F).touched());
}

#[test]
fn given_the_stick_when_asking_the_intent_then_it_runs_and_jumps_with_fire_or_up() {
    let right = Stick {
        right: true,
        ..Stick::default()
    };
    assert_eq!(right.intent(), Intent::new(Horizontal::Right, false));
    let left_fire = Stick {
        left: true,
        fire: true,
        ..Stick::default()
    };
    assert_eq!(left_fire.intent(), Intent::new(Horizontal::Left, true));
    let up = Stick {
        up: true,
        ..Stick::default()
    };
    assert_eq!(up.intent(), Intent::new(Horizontal::Still, true));
    let both = Stick {
        left: true,
        right: true,
        ..Stick::default()
    };
    assert_eq!(both.intent(), Intent::new(Horizontal::Still, false));
}

/// Il registro seriale del CIA-A con quel codice: negato e ruotato a sinistra di un bit.
fn serial(code: u8) -> u8 {
    (!code).rotate_left(1)
}

#[test]
fn given_the_serial_register_when_reading_the_key_then_it_is_undone() {
    for code in [0x00, 0x45, 0x4E, 0xC5, 0xFF] {
        assert_eq!(key_code(serial(code)), code);
    }
}

#[test]
fn given_the_arrows_when_pressed_and_released_then_the_keyboard_holds_them_like_a_stick() {
    let mut keyboard = Keyboard::new(serial(0xC4));
    assert_eq!(keyboard.stick(), Stick::default());
    keyboard.watch(serial(0x4E));
    keyboard.watch(serial(0x4E));
    assert!(keyboard.stick().right);
    keyboard.watch(serial(0x40));
    assert!(keyboard.stick().right && keyboard.stick().fire);
    assert_eq!(
        keyboard.stick().intent(),
        Intent::new(Horizontal::Right, true)
    );
    keyboard.watch(serial(0xCE));
    assert!(!keyboard.stick().right && keyboard.stick().fire);
    keyboard.watch(serial(0xC0));
    keyboard.watch(serial(0x4F));
    keyboard.watch(serial(0x4C));
    assert_eq!(
        keyboard.stick().intent(),
        Intent::new(Horizontal::Left, true)
    );
    keyboard.watch(serial(0x4D));
    assert!(keyboard.stick().down);
}

#[test]
fn given_escape_when_watching_the_keyboard_then_it_is_seen_only_while_held() {
    let mut keyboard = Keyboard::new(serial(0x45));
    assert!(!keyboard.escape(), "un Esc di prima non conta");
    keyboard.watch(serial(0xC5));
    keyboard.watch(serial(0x45));
    assert!(keyboard.escape());
    keyboard.watch(serial(0xC5));
    assert!(!keyboard.escape());
    keyboard.watch(serial(0x23));
    assert_eq!(keyboard.stick(), Stick::default(), "F non fa niente");
}

#[test]
fn given_a_stick_and_the_keyboard_when_joined_then_either_one_counts() {
    let right = Stick {
        right: true,
        ..Stick::default()
    };
    let fire = Stick {
        fire: true,
        ..Stick::default()
    };
    assert_eq!(
        right.or(fire).intent(),
        Intent::new(Horizontal::Right, true)
    );
    assert_eq!(Stick::default().or(Stick::default()), Stick::default());
}

#[test]
fn given_the_command_line_when_empty_or_unknown_then_the_title_comes_first() {
    for arguments in [&b""[..], b"\n", b"giocattolo", b"facile\n"] {
        assert_eq!(Launch::read(arguments), Launch::Title);
    }
}

#[test]
fn given_the_command_line_when_it_says_how_then_the_game_starts_that_way() {
    let cases = [
        (&b"gioca\n"[..], Launch::Play(Difficulty::Normal)),
        (b"  GIOCA", Launch::Play(Difficulty::Normal)),
        (b"gioca facile\n", Launch::Play(Difficulty::Easy)),
        (b"gioca difficile\n", Launch::Play(Difficulty::Hard)),
        (b"prova\n", Launch::Pilot(Difficulty::Normal, 1)),
        (b"prova 4\n", Launch::Pilot(Difficulty::Normal, 4)),
        (b"prova facile\n", Launch::Pilot(Difficulty::Easy, 1)),
        (b"schermata\n", Launch::Watch),
    ];
    for (arguments, launch) in cases {
        assert_eq!(Launch::read(arguments), launch);
    }
    assert_eq!(Launch::Title.difficulty(), Difficulty::Easy);
    assert_eq!(Launch::Watch.difficulty(), Difficulty::Easy);
    assert_eq!(Launch::read(b"gioca").difficulty(), Difficulty::Normal);
    assert_eq!(
        Launch::read(b"prova difficile").difficulty(),
        Difficulty::Hard
    );
}

/// Il codice del tasto sull'Amiga.
fn amiga(key: Key) -> u8 {
    key.amiga().unwrap()
}

/// Una tastiera su cui si è premuto e lasciato `key`.
fn tapped(key: Key) -> Keyboard {
    let mut keyboard = Keyboard::new(serial(0xFF));
    keyboard.watch(serial(amiga(key)));
    keyboard.watch(serial(amiga(key) | RELEASED));
    keyboard
}

#[test]
fn given_the_orders_when_pressed_then_each_is_heard_once() {
    for key in [Key::M, Key::V] {
        let mut keyboard = tapped(key);
        assert!(keyboard.sound());
        assert!(!keyboard.sound() && !keyboard.settings() && !keyboard.quit());
    }
    let mut keyboard = tapped(Key::S);
    assert!(keyboard.settings());
    assert!(!keyboard.settings() && !keyboard.sound() && !keyboard.quit());
    let mut keyboard = tapped(Key::Q);
    assert!(keyboard.quit());
    assert!(!keyboard.quit() && !keyboard.sound() && !keyboard.settings());
}

#[test]
fn given_the_question_when_a_key_is_pressed_then_only_y_says_yes_and_the_space_bar_says_nothing() {
    assert_eq!(tapped(Key::Y).answer(), Some(true));
    assert_eq!(tapped(Key::N).answer(), Some(false));
    assert_eq!(tapped(Key::Escape).answer(), Some(false));
    for key in [Key::Space, Key::Enter, Key::Q, Key::Left] {
        assert_eq!(tapped(key).answer(), None, "{key:?}");
    }
    let mut both = tapped(Key::Y);
    both.watch(serial(amiga(Key::N)));
    assert_eq!(both.answer(), Some(false), "nel dubbio si resta");
}

#[test]
fn given_two_keys_for_the_same_side_when_one_is_released_then_the_other_still_counts() {
    let mut keyboard = Keyboard::new(serial(0xFF));
    keyboard.watch(serial(amiga(Key::D)));
    keyboard.watch(serial(amiga(Key::Right)));
    keyboard.watch(serial(amiga(Key::D) | RELEASED));

    assert!(keyboard.stick().right && !keyboard.stick().left);
}

#[test]
fn given_every_key_that_jumps_when_held_then_the_dinoshark_jumps() {
    for key in ways(Platform::Amiga, Action::Jump).concat() {
        let mut keyboard = Keyboard::new(serial(0xFF));
        keyboard.watch(serial(amiga(key)));
        assert!(keyboard.stick().intent().jump, "{key:?}");
    }
}
