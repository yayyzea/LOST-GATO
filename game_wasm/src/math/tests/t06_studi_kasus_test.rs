use super::*;

#[test]
fn reads_water_row() {
    let parameters = Matrix { data: vec![vec![96.0, 0.0, 0.0], vec![48.0, 10.0, 0.0]] };
    let input = T06Input { parameters, terrain_index: 1 };
    let (out, next) = evaluate_terrain(&GameState::default(), &input).unwrap();
    assert_eq!(out.speed, 48.0);
    assert_eq!(next.movement_speed, 48.0);
}