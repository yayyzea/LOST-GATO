use super::*;

#[test]
fn shifted_line_is_not_subspace() {
    let is_sub = |c: f32| {
        let input = T10Input { a: Matrix { data: vec![vec![0.0, 1.0]] }, c: vec![c] };
        check_subspace(&GameState::default(), &input).unwrap().0.is_subspace
    };
    assert!(is_sub(0.0));
    assert!(!is_sub(1.0));
}