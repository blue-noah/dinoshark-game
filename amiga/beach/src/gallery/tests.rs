use super::*;

#[test]
fn given_the_gallery_when_asking_for_a_pose_then_its_pieces_match_the_drawing() {
    let gallery = Gallery::new();
    for pose in Pose::ALL {
        for facing_right in [true, false] {
            let pieces = gallery.dinoshark(pose, facing_right);
            let drawing = pose.drawing();
            assert_eq!(pieces[0], sprite::data(drawing, facing_right, 0, 0));
            assert_eq!(pieces[1], sprite::data(drawing, facing_right, 0, 2));
            assert_eq!(pieces[2], sprite::data(drawing, facing_right, 16, 0));
            assert_eq!(pieces[3], sprite::data(drawing, facing_right, 16, 2));
        }
    }
}

#[test]
fn given_the_gallery_when_asking_for_a_critter_then_it_matches_its_drawing() {
    let gallery = Gallery::default();
    for species in Species::ALL {
        for demonic in [false, true] {
            for facing_right in [true, false] {
                let kind = Kind { species, demonic };
                let expected = sprite::data(critter(species, demonic).rows, facing_right, 0, 0);
                assert_eq!(gallery.critter(kind, facing_right), expected);
            }
        }
    }
}
