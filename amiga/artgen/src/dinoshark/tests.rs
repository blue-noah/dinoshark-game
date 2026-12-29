use super::*;
use crate::lint::{bare, lone};

/// Le righe di una posa come testo, per i controlli di `lint` e per leggere i fallimenti.
fn text(pose: &Pose) -> Vec<String> {
    frame(pose)
        .iter()
        .map(|row| {
            row.iter()
                .map(|&c| if c == 0 { '.' } else { char::from(b'0' + c) })
                .collect()
        })
        .collect()
}

#[test]
fn given_the_body_when_reading_it_then_it_is_32_by_24_in_the_palette() {
    for row in BODY {
        assert_eq!(row.len(), WIDTH, "{row}");
        assert!(
            row.bytes().all(|c| c == b'.' || (b'1'..=b'7').contains(&c)),
            "{row}"
        );
    }
}

#[test]
fn given_every_pose_when_drawing_it_then_it_has_no_lone_points_and_an_outline_all_round() {
    for pose in &POSES {
        let rows = text(pose);
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        assert_eq!(lone(&rows), Vec::new(), "{}", pose.name);
        // Tocca il fuori solo il contorno, o la bocca che lo sostituisce.
        for (x, y) in bare(&rows, b'2') {
            assert_eq!(rows[y].as_bytes()[x], b'1', "{} ({x}, {y})", pose.name);
        }
    }
}

#[test]
fn given_the_poses_when_drawing_them_then_feet_touch_the_ground_but_in_the_jump() {
    for pose in &POSES {
        let drawing = frame(pose);
        let grounded = drawing[HEIGHT - 1].iter().any(|&c| c != 0);
        assert_eq!(grounded, pose.name != "JUMP", "{}", pose.name);
    }
}

#[test]
fn given_the_poses_when_comparing_them_then_they_are_all_different() {
    for (index, pose) in POSES.iter().enumerate() {
        for other in &POSES[index + 1..] {
            assert_ne!(frame(pose), frame(other), "{} {}", pose.name, other.name);
        }
    }
}

#[test]
fn given_the_walk_when_the_pairs_swap_then_the_two_strides_mirror_each_other() {
    let [_, _, walk_0, _, walk_2, ..] = POSES;
    assert_eq!(walk_0.first, walk_2.second);
    assert_eq!(walk_0.second, walk_2.first);
}

#[test]
fn given_a_slanted_leg_when_drawing_it_then_the_foot_moves_by_steps_of_one() {
    let mut drawing = vec![vec![0u8; WIDTH]; HEIGHT];
    leg(&mut drawing, 4, 0, 4, 4, 2);
    let starts: Vec<usize> = drawing[..5]
        .iter()
        .map(|row| row.iter().position(|&c| c != 0).unwrap())
        .collect();
    assert_eq!(starts, [4, 4, 5, 5, 6]);
    assert_eq!(drawing[4][6..10], [2; 4]);
}
