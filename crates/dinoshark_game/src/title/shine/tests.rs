use bevy::mesh::VertexAttributeValues;

use super::*;

#[test]
fn given_time_passing_when_placing_the_shine_then_it_crosses_and_then_waits() {
    assert_eq!(place(0.0), Some(-REACH));
    assert!(place(SWEEP_SECONDS / 2.0).unwrap().abs() < 1e-4);
    assert_eq!(place(SWEEP_SECONDS + 0.1), None);
    assert_eq!(place(EVERY - 0.1), None);
    assert!(place(EVERY + 0.1).unwrap() < 0.0);
}

#[test]
fn given_the_band_when_building_it_then_it_is_full_in_the_middle_and_fades_at_the_sides() {
    let band = band();

    let Some(VertexAttributeValues::Float32x4(colors)) = band.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("la striscia ha i colori");
    };
    let alphas: Vec<f32> = colors.iter().map(|color| color[3]).collect();
    assert_eq!(alphas, [0.0, 0.0, 0.9, 0.9, 0.0, 0.0]);
    assert_eq!(band.indices().unwrap().len(), 12);
}

#[test]
fn given_the_shine_over_a_drawing_when_choosing_its_window_then_it_redraws_what_is_under_it() {
    // Al centro della striscia c'è il punto del disegno che sta lì sotto.
    let middle = window(1.0, 4.0).transform_point2(Vec2::new(0.0, 0.5));
    let edge = window(1.0, 4.0).transform_point2(Vec2::new(0.5, 0.0));

    assert!(middle.distance(Vec2::new(0.75, 0.5)) < 1e-6);
    assert!(edge.distance(Vec2::new(0.75 + WIDTH / 8.0, 0.0)) < 1e-6);
}

#[test]
fn given_a_drawing_when_making_it_shine_then_it_is_the_same_image_but_brighter() {
    let material = material(Handle::default());

    assert_eq!(material.texture, Some(Handle::default()));
    assert!(material.color.to_linear().red > 1.0);
}
