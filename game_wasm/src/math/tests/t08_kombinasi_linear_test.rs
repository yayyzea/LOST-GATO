use super::*;

#[test]
fn finds_coefficients() {
    let input = T08Input { vectors: vec![vec![1.0, 0.0], vec![0.0, 1.0]], target: vec![2.0, 3.0] };
    let out = check_linear_combination(&GameState::default(), &input).unwrap().0;
    assert_eq!(out.coefficients, Some(vec![2.0, 3.0]));
}