use std::sync::LazyLock;

use super::*;
use crate::lz::Unpack;

/// Farlo prende qualche secondo.
static FILE: LazyLock<Vec<u8>> = LazyLock::new(pack);

#[test]
fn given_the_file_when_unpacking_each_section_in_its_place_then_it_has_its_bytes() {
    let file = &*FILE;
    assert_eq!(file[..SIGNATURE_BYTES], signature());
    assert_eq!(&file[..4], b"DINO");
    let all = sections();
    assert_eq!(all.len(), SECTIONS);
    let mut end = HEADER_BYTES;
    for (index, (section, bytes)) in all.into_iter().enumerate() {
        assert_eq!((section.index, section.bytes), (index, bytes.len()));
        assert_eq!(section.bytes % ALIGN, 0, "{section:?}");
        let Stored { at, packed } = stored(&file[..HEADER_BYTES], section).unwrap();
        assert_eq!(at % BLOCK, 0, "{section:?}");
        assert!(at >= end, "{section:?}");
        // Come sull'Amiga: si legge in fondo allo spazio, allineati, e si scompatta lì.
        let read = packed.next_multiple_of(ALIGN);
        end = at + read;
        let mut space = vec![0; section.bytes];
        space[section.bytes - read..].copy_from_slice(&file[at..end]);
        let mut unpack = Unpack::new(section.bytes, packed);
        while !unpack.done() {
            unpack.step(&mut space, 1024).unwrap();
        }
        assert!(space == bytes, "{section:?}");
    }
    assert_eq!(end.next_multiple_of(BLOCK), file.len());
    // Un dischetto ne tiene 880, e ci deve stare anche il programma, che passa i 360.
    assert!(file.len() < 300 * 1024, "{}", file.len());
}

#[test]
fn given_a_short_or_broken_index_when_looking_for_a_section_then_there_is_none() {
    let mut header = FILE[..HEADER_BYTES].to_vec();
    let last = MOVING.nth(Food::ALL.len() - 1);
    assert!(stored(&header, last).is_some());
    assert_eq!(stored(&header[..HEADER_BYTES - 1], last), None);
    let start = HEADER_BYTES - PLACE_BYTES + 4;
    header[start..].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(stored(&header, last), None);
}
