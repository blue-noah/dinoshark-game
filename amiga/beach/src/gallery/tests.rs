use super::*;
use crate::art::{EAGLE, EAGLE_DEMON, FROG, FROG_DEMON, OPOSSUM, OPOSSUM_DEMON};
use dinoshark_core::Species;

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

/// Ogni quadro di un animaletto di specie `species`, normale e demoniaco, nei due versi e nei due
/// pezzi, è il suo disegno.
fn assert_frames<const ROWS: usize, const FRAMES: usize>(
    species: Species,
    frames: [&[&str; ROWS]; FRAMES],
    demons: [&[&str; ROWS]; FRAMES],
) {
    for demonic in [false, true] {
        for frame in 0..FRAMES {
            let art = if demonic {
                demons[frame]
            } else {
                frames[frame]
            };
            for facing_right in [true, false] {
                let pieces = Gallery.critter(Kind { species, demonic }, frame, facing_right);
                for (index, shift) in [0, 2].into_iter().enumerate() {
                    let expected = sprite::data(art, facing_right, shift);
                    assert_eq!(
                        pieces[index],
                        expected.as_flattened(),
                        "{species:?} {frame}"
                    );
                }
            }
        }
    }
}

#[test]
fn given_the_gallery_when_asking_for_a_critter_then_its_pieces_match_its_frame() {
    assert_frames(Species::Crab, OPOSSUM, OPOSSUM_DEMON);
    assert_frames(Species::Penguin, FROG, FROG_DEMON);
    assert_frames(Species::Imp, EAGLE, EAGLE_DEMON);
    // La rana: i quadri ricominciano dopo l'ultimo.
    let frog = Kind {
        species: Species::Snail,
        demonic: false,
    };
    assert_eq!(
        Gallery.critter(frog, 3, true),
        Gallery.critter(frog, 0, true)
    );
    let expected = sprite::data(FROG[1], true, 0);
    assert_eq!(Gallery.critter(frog, 1, true)[0], expected.as_flattened());
}
