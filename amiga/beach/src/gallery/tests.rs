use super::*;

/// I due pezzi di `pieces`, girati a sinistra, sono il disegno `art` girato.
fn assert_turns<const ROWS: usize>(pieces: [&[u16]; PIECES], art: &[&str; ROWS]) {
    for (piece, shift) in pieces.into_iter().zip([0, 2]) {
        assert_eq!(piece, sprite::data(art, true, shift).as_flattened());
        let turned: Vec<u16> = piece
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|plane| mirrored(*plane, art[0].len()))
            .collect();
        assert_eq!(turned, sprite::data(art, false, shift).as_flattened());
    }
}

#[test]
fn given_the_gallery_when_asking_for_a_pose_then_its_pieces_match_the_drawing_both_ways() {
    for pose in Pose::ALL {
        assert_turns(Gallery.dinoshark(pose), pose.drawing());
    }
}

#[test]
fn given_the_gallery_when_asking_for_a_critter_then_its_pieces_match_its_frame_both_ways() {
    for species in Species::ALL {
        for demonic in [false, true] {
            let kind = Kind { species, demonic };
            for (frame, art) in critter(species, demonic).into_iter().enumerate() {
                assert_turns(Gallery.critter(kind, frame), art);
            }
            // I quadri ricominciano dopo l'ultimo.
            assert_eq!(
                Gallery.critter(kind, CRITTER_FRAMES + 1),
                Gallery.critter(kind, 1)
            );
        }
    }
}

#[test]
fn given_drawings_of_any_width_when_mirroring_a_row_then_the_first_point_becomes_the_last() {
    for width in [1, 15, 16, 17, 40, 48, 63, 64] {
        let last = width - 1;
        let mut expected = [0; 4];
        expected[last / 16] = 0x8000 >> (last % 16);
        assert_eq!(mirrored([0x8000, 0, 0, 0], width), expected, "{width}");
        assert_eq!(mirrored(expected, width), [0x8000, 0, 0, 0], "{width}");
    }
}
