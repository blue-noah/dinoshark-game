use dinoshark_core::{Fixed, FixedVec2};

use super::*;

fn dinoshark(x: Fixed, velocity: FixedVec2, grounded: bool) -> Dinoshark {
    let mut dinoshark = Dinoshark::new(FixedVec2::new(x, Fixed::from_int(2)));
    dinoshark.velocity = velocity;
    dinoshark.grounded = grounded;
    dinoshark
}

#[test]
fn given_the_dinoshark_in_the_air_when_choosing_the_pose_then_it_jumps_up_and_falls_down() {
    let mut gait = Gait::default();
    let up = FixedVec2::new(Fixed::ZERO, Fixed::from_int(3));
    let down = FixedVec2::new(Fixed::ZERO, Fixed::from_int(-3));
    assert_eq!(gait.pose(&dinoshark(Fixed::ZERO, up, false)), Pose::Jump);
    assert_eq!(gait.pose(&dinoshark(Fixed::ZERO, down, false)), Pose::Fall);
    assert_eq!(
        gait.pose(&dinoshark(Fixed::ZERO, FixedVec2::ZERO, false)),
        Pose::Fall
    );
}

#[test]
fn given_the_dinoshark_walking_when_choosing_poses_then_the_steps_follow_the_road() {
    let mut gait = Gait::default();
    let speed = FixedVec2::new(Fixed::from_int(4), Fixed::ZERO);
    // Un ciclo di passi è 1,4 caselle: a passi di 0,175 caselle cambia passo ogni volta.
    let step = Fixed::ratio(7, 40);
    let poses: Vec<Pose> = (0..10)
        .map(|index| gait.pose(&dinoshark(step * index, speed, true)))
        .collect();
    assert_eq!(
        poses,
        [
            Pose::Walk0,
            Pose::Walk1,
            Pose::Walk2,
            Pose::Walk3,
            Pose::Walk4,
            Pose::Walk5,
            Pose::Walk6,
            Pose::Walk7,
            Pose::Walk0,
            Pose::Walk1
        ]
    );
}

#[test]
fn given_the_dinoshark_walking_left_when_choosing_poses_then_the_steps_go_on_the_same() {
    let mut gait = Gait::default();
    let speed = FixedVec2::new(Fixed::from_int(-4), Fixed::ZERO);
    let step = Fixed::ratio(7, 40);
    let poses: Vec<Pose> = (0..3)
        .map(|index| gait.pose(&dinoshark(Fixed::from_int(10) - step * index, speed, true)))
        .collect();
    assert_eq!(poses, [Pose::Walk0, Pose::Walk1, Pose::Walk2]);
}

#[test]
fn given_the_dinoshark_standing_when_choosing_poses_then_it_breathes_every_eight_tenths() {
    let mut gait = Gait::default();
    let slow = FixedVec2::new(Fixed::ratio(3, 10), Fixed::ZERO);
    let poses: Vec<Pose> = (0..81)
        .map(|_| gait.pose(&dinoshark(Fixed::ZERO, slow, true)))
        .collect();
    assert_eq!(poses[..39], [Pose::Stand; 39]);
    assert_eq!(poses[39..79], [Pose::Breathe; 40]);
    assert_eq!(poses[79..], [Pose::Stand; 2]);
}
