use super::*;

#[test]
fn given_a_point_without_twins_when_linting_then_it_is_lone() {
    let rows = ["....", ".1..", "...2", "..22"];
    assert_eq!(lone(&rows), [(1, 1)]);
}

#[test]
fn given_a_diagonal_line_when_linting_then_no_point_is_lone() {
    let rows = ["1...", ".1..", "..1.", "...1"];
    assert_eq!(lone(&rows), Vec::new());
}

#[test]
fn given_an_outlined_shape_when_linting_then_nothing_is_bare() {
    let rows = ["111", "121", "111"];
    assert_eq!(bare(&rows, b'1'), Vec::new());
}

#[test]
fn given_colour_on_the_edge_when_linting_then_it_is_bare() {
    // Il 2 tocca il trasparente a destra; il 3 tocca il bordo in basso.
    let rows = ["111.", "12..", "131."];
    assert_eq!(bare(&rows, b'1'), [(1, 1), (1, 2)]);
}
