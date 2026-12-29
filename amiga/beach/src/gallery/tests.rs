use super::*;

#[test]
fn given_the_gallery_when_asking_for_a_pose_then_its_pieces_match_the_drawing() {
    for pose in Pose::ALL {
        for facing_right in [true, false] {
            let pieces = Gallery.dinoshark(pose, facing_right);
            let drawing = pose.drawing();
            for (index, shift) in [0, 2].into_iter().enumerate() {
                let expected = sprite::data(drawing, facing_right, shift);
                assert_eq!(pieces[index], expected.as_flattened(), "{pose:?} {index}");
            }
        }
    }
}

#[test]
fn given_the_gallery_when_asking_for_a_critter_then_its_pieces_match_its_frame() {
    for species in Species::ALL {
        for demonic in [false, true] {
            let kind = Kind { species, demonic };
            for (frame, art) in critter(species, demonic).into_iter().enumerate() {
                for facing_right in [true, false] {
                    let pieces = Gallery.critter(kind, frame, facing_right);
                    for (index, shift) in [0, 2].into_iter().enumerate() {
                        let expected = sprite::data(art, facing_right, shift);
                        assert_eq!(pieces[index], expected.as_flattened(), "{kind:?} {frame}");
                    }
                }
            }
            // I quadri ricominciano dopo l'ultimo.
            assert_eq!(
                Gallery.critter(kind, CRITTER_FRAMES + 1, true),
                Gallery.critter(kind, 1, true)
            );
        }
    }
}
