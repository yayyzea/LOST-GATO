use super::*;

fn kind(a: Vec<Vec<f32>>, b: Vec<f32>) -> SolutionKind {
    let input = T04Input { a: Matrix { data: a }, b };
    solve_nonhomogeneous(&GameState::default(), &input).unwrap().0.kind
}

#[test]
fn three_solution_types() {
    let same = vec![vec![1.0, 1.0], vec![2.0, 2.0]];
    assert_eq!(kind(vec![vec![1.0, 0.0], vec![0.0, 1.0]], vec![2.0, 3.0]), SolutionKind::Unique);
    assert_eq!(kind(same.clone(), vec![1.0, 3.0]), SolutionKind::NoSolution);
    assert_eq!(kind(same, vec![1.0, 2.0]), SolutionKind::Infinite);
}