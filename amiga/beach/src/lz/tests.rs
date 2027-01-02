use super::*;

/// Comprime `data`, lo mette in fondo al suo spazio e lo scompatta a pezzi da `some` byte.
fn round(data: &[u8], some: usize) -> usize {
    let packed = pack(data);
    assert!(packed.len() <= data.len());
    let mut space = vec![0xAA; data.len()];
    let start = data.len() - packed.len();
    space[start..].copy_from_slice(&packed);
    let mut unpack = Unpack::new(data.len(), packed.len());
    let mut steps = 0;
    while !unpack.done() {
        unpack.step(&mut space, some).unwrap();
        steps += 1;
        assert!(steps <= data.len() / some + 1);
    }
    assert!(space == data, "{} byte", data.len());
    packed.len()
}

/// Byte a caso, sempre gli stessi, da 0 a `most`.
fn noise(count: usize, most: u32) -> Vec<u8> {
    let mut seed = 7_u32;
    (0..count)
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            u8::try_from((seed >> 16) % (most + 1)).unwrap()
        })
        .collect()
}

#[test]
fn given_any_data_when_packing_and_unpacking_in_place_then_it_comes_back() {
    let mut mixed = noise(3000, 255);
    mixed.extend([0; 5000]);
    mixed.extend(noise(700, 3));
    mixed.extend_from_within(100..2500);
    mixed.extend(noise(40, 255));
    let text: Vec<u8> = b"tre tigri contro tre tigri ".repeat(40);
    for data in [&[][..], &[1], &[0; 15], &[0; 4000], &text, &mixed] {
        for some in [1, 100, 100_000] {
            round(data, some);
        }
    }
    for length in 0..300 {
        round(&noise(length, 1), 64);
        round(&vec![9; length], 64);
    }
}

#[test]
fn given_data_that_repeats_when_packing_then_it_gets_much_smaller_and_noise_stays_as_it_is() {
    assert!(round(&[0; 4000], 512) < 30);
    assert!(round(&b"tre tigri contro tre tigri ".repeat(40), 512) < 40);
    let noise = noise(2000, 255);
    assert_eq!(pack(&noise), noise);
}

#[test]
fn given_a_repeat_too_far_away_when_packing_then_it_is_not_used() {
    let piece = noise(300, 255);
    let mut data = piece.clone();
    data.extend(vec![0; 70_000]);
    data.extend(&piece);
    assert!(round(&data, 1000) > 600);
}

#[test]
fn given_a_broken_block_when_unpacking_then_it_says_so_without_leaving_its_space() {
    let data = b"tre tigri contro tre tigri ".repeat(40);
    let packed = pack(&data);
    for at in 0..packed.len() {
        for value in [0, 1, 0x0F, 0xF0, 0xFF] {
            let mut space = vec![0; data.len()];
            let start = data.len() - packed.len();
            space[start..].copy_from_slice(&packed);
            space[start + at] = value;
            let mut unpack = Unpack::new(data.len(), packed.len());
            // Può finire con dati sbagliati, o dire che è rovinato: mai uscire dallo spazio o non finire.
            while !unpack.done() && unpack.step(&mut space, 100).is_ok() {}
        }
    }
    // Una copia da prima dell'inizio, e una da zero byte prima.
    for back in [200, 0] {
        let mut space = [0, 0, 0, 0, 0, 0, 0, 0, 0x10, 7, back, 0];
        let mut unpack = Unpack::new(12, 4);
        assert_eq!(unpack.step(&mut space, 100), Err(Broken));
    }
}
