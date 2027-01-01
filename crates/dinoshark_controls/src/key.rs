//! Un tasto, con il nome che ha su ogni tastiera.

/// Un tasto che il gioco conosce, con il suo posto sulla tastiera internazionale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    A,
    D,
    M,
    N,
    Q,
    S,
    V,
    W,
    Y,
    Space,
    Enter,
    Escape,
    F11,
}

impl Key {
    pub const ALL: [Self; 17] = [
        Self::Left,
        Self::Right,
        Self::Up,
        Self::Down,
        Self::A,
        Self::D,
        Self::M,
        Self::N,
        Self::Q,
        Self::S,
        Self::V,
        Self::W,
        Self::Y,
        Self::Space,
        Self::Enter,
        Self::Escape,
        Self::F11,
    ];

    /// Che cosa c'è scritto sul tasto.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Left => "←",
            Self::Right => "→",
            Self::Up => "↑",
            Self::Down => "↓",
            Self::A => "A",
            Self::D => "D",
            Self::M => "M",
            Self::N => "N",
            Self::Q => "Q",
            Self::S => "S",
            Self::V => "V",
            Self::W => "W",
            Self::Y => "Y",
            Self::Space => "Space",
            Self::Enter => "Enter",
            Self::Escape => "Esc",
            Self::F11 => "F11",
        }
    }

    /// Il nome in `KeyboardEvent.code` del browser, lo stesso di `KeyCode` in Bevy.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Left => "ArrowLeft",
            Self::Right => "ArrowRight",
            Self::Up => "ArrowUp",
            Self::Down => "ArrowDown",
            Self::A => "KeyA",
            Self::D => "KeyD",
            Self::M => "KeyM",
            Self::N => "KeyN",
            Self::Q => "KeyQ",
            Self::S => "KeyS",
            Self::V => "KeyV",
            Self::W => "KeyW",
            Self::Y => "KeyY",
            Self::Space => "Space",
            Self::Enter => "Enter",
            Self::Escape => "Escape",
            Self::F11 => "F11",
        }
    }

    /// Il codice della tastiera dell'Amiga, senza il bit del rilascio. F11 lì non c'è.
    #[must_use]
    pub const fn amiga(self) -> Option<u8> {
        Some(match self {
            Self::Left => 0x4F,
            Self::Right => 0x4E,
            Self::Up => 0x4C,
            Self::Down => 0x4D,
            Self::A => 0x20,
            Self::D => 0x22,
            Self::M => 0x37,
            Self::N => 0x36,
            Self::Q => 0x10,
            Self::S => 0x21,
            Self::V => 0x34,
            Self::W => 0x11,
            Self::Y => 0x15,
            Self::Space => 0x40,
            Self::Enter => 0x44,
            Self::Escape => 0x45,
            Self::F11 => return None,
        })
    }

    /// La riga e il bit nella matrice della tastiera dell'MSX. F11 lì non c'è.
    #[must_use]
    pub const fn msx(self) -> Option<(u8, u8)> {
        Some(match self {
            Self::Left => (8, 4),
            Self::Right => (8, 7),
            Self::Up => (8, 5),
            Self::Down => (8, 6),
            Self::A => (2, 6),
            Self::D => (3, 1),
            Self::M => (4, 2),
            Self::N => (4, 3),
            Self::Q => (4, 6),
            Self::S => (5, 0),
            Self::V => (5, 3),
            Self::W => (5, 4),
            Self::Y => (5, 6),
            Self::Space => (8, 0),
            Self::Enter => (7, 7),
            Self::Escape => (7, 2),
            Self::F11 => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_every_key_when_reading_its_names_then_no_other_key_has_them() {
        for (index, key) in Key::ALL.into_iter().enumerate() {
            assert_eq!(key as usize, index, "ALL è nell'ordine dei tasti");
            for other in &Key::ALL[..index] {
                assert_ne!(key.label(), other.label());
                assert_ne!(key.code(), other.code());
                assert_ne!(key.amiga(), other.amiga(), "{key:?} {other:?}");
                assert_ne!(key.msx(), other.msx(), "{key:?} {other:?}");
            }
        }
    }

    #[test]
    fn given_the_letters_when_reading_their_places_then_they_follow_the_alphabet() {
        for key in Key::ALL {
            if let Some(letter) = key.code().strip_prefix("Key") {
                assert_eq!(key.label(), letter);
                // La matrice dell'MSX ha le lettere in ordine, otto per riga, dalla riga 2 e dal bit 6.
                let place = letter.as_bytes()[0] - b'A' + 2 * 8 + 6;
                assert_eq!(key.msx(), Some((place / 8, place % 8)), "{key:?}");
            }
        }
    }
}
