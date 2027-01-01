use super::*;

const MEGABYTE: u32 = 1 << 20;
/// `AttnFlags` del 68020 e del 68030: ognuno ha anche i bit di quelli prima.
const M68020: u16 = 0b11;
const M68030: u16 = 0b111;

#[test]
fn given_a_68030_or_better_with_4_megabytes_when_asking_then_it_is_the_reference() {
    // Una scheda da 4 MB ne mostra un po' meno.
    assert!(is_reference(M68030, 4 * MEGABYTE - 1024));
    assert!(is_reference(1 << 3, 16 * MEGABYTE));
    assert!(is_reference(1 << 7, 128 * MEGABYTE));
}

#[test]
fn given_a_slower_processor_or_little_fast_when_asking_then_it_is_not() {
    assert!(!is_reference(M68020, 0));
    assert!(!is_reference(M68020, 8 * MEGABYTE));
    assert!(!is_reference(M68030, 0));
    assert!(!is_reference(M68030, 2 * MEGABYTE));
    // L'FPU non conta.
    assert!(!is_reference(M68020 | 1 << 4, 8 * MEGABYTE));
}

#[test]
fn given_a_machine_when_describing_it_then_the_model_and_the_megabytes_are_round() {
    let models = [M68020, M68030, 0b1111, 0b1000_1111].map(|bits| Machine::new(bits, 0).model());
    assert_eq!(models, [68020, 68030, 68040, 68060]);
    for (bytes, megabytes) in [
        (0, 0),
        (4 * MEGABYTE - 1024, 4),
        (8 * MEGABYTE, 8),
        (128 * MEGABYTE, 128),
    ] {
        assert_eq!(Machine::new(M68030, bytes).fast_megabytes(), megabytes);
    }
    assert!(Machine::new(M68030, 4 * MEGABYTE).is_reference());
    assert!(!Machine::new(M68020, 0).is_reference());
}
