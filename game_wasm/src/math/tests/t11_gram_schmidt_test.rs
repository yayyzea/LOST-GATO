use super::*;

#[test]
fn skips_dependent_vector() {
    let input = T11Input { vectors: vec![vec![3.0, 0.0], vec![6.0, 0.0], vec![1.0, 1.0]] };
    let out = orthonormalize(&GameState::default(), &input).unwrap().0;
    assert_eq!(out.skipped_indices, vec![1]);
    assert!(out.qtq.data[0][1].abs() < 1e-5);
}