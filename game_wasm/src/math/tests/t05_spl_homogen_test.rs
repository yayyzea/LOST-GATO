use super::*;

#[test]
fn finds_nontrivial_solution() {
    let input = T05Input { a: Matrix { data: vec![vec![1.0, -1.0]] } };
    let out = solve_homogeneous(&GameState::default(), &input).unwrap().0;
    assert!(!out.trivial_only);
    assert_eq!(out.solution_basis, vec![vec![1.0, 1.0]]);
}