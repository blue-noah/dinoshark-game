use super::*;

#[test]
fn given_the_gallery_when_asking_for_a_pose_then_its_pieces_match_the_drawing() {
    for pose in Pose::ALL {
        for facing_right in [true, false] {
            let pieces = Gallery.dinoshark(pose, facing_right);
            let drawing = pose.drawing();
            for (index, (from, shift)) in [(0, 0), (0, 2), (16, 0), (16, 2)].into_iter().enumerate()
            {
                let expected = sprite::data(drawing, facing_right, from, shift);
                assert_eq!(pieces[index], expected.as_flattened(), "{pose:?} {index}");
            }
        }
    }
}

#[test]
fn given_the_gallery_when_asking_for_a_critter_then_it_matches_its_drawing() {
    for species in Species::ALL {
        for demonic in [false, true] {
            for facing_right in [true, false] {
                let kind = Kind { species, demonic };
                let expected = sprite::data(critter(species, demonic).rows, facing_right, 0, 0);
                assert_eq!(Gallery.critter(kind, facing_right), expected.as_flattened());
            }
        }
    }
}
