use super::*;

#[test]
fn given_the_sections_when_laying_them_out_then_they_start_on_a_block_and_do_not_overlap() {
    let mut sections = vec![HEADER, PICTURE, PATCHES, LETTERS];
    sections.extend(Species::ALL.map(critters));
    sections.extend(Place::ALL.map(background));
    sections.push(FOODS);
    sections.extend(Food::ALL.map(moving));
    for pair in sections.windows(2) {
        assert!(pair[0].at + pair[0].bytes <= pair[1].at, "{pair:?}");
    }
    for section in &sections {
        assert_eq!(section.at % BLOCK, 0, "{section:?}");
        assert_ne!(section.bytes, 0);
    }
    let last = sections.last().unwrap();
    assert_eq!((last.at + last.bytes).next_multiple_of(BLOCK), END);
}

#[test]
fn given_the_file_when_packing_it_then_it_starts_with_its_signature_and_fits_a_floppy() {
    let file = pack();
    assert_eq!(file[..HEADER.bytes], signature());
    assert_eq!(&file[..4], b"DINO");
    assert_eq!(file.len(), END);
    // Un dischetto ne tiene 880, e ci deve stare anche il programma.
    assert!(file.len() < 560 * 1024, "{}", file.len());
}
