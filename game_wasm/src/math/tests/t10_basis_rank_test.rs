use super::*;

fn run(vectors: Vec<Vec<f32>>) -> Result<T11Output, MathError> {
    analyze_basis(&GameState::default(), &T11Input { vectors }).map(|(out, _)| out)
}

#[test]
fn independent_vectors_form_their_own_basis() {
    let out = run(vec![vec![1.0, 0.0, 0.0], vec![0.0, 1.0, 0.0], vec![0.0, 0.0, 1.0]]).unwrap();
    assert!(out.is_independent);
    assert_eq!((out.rank, out.dimension, out.nullity), (3, 3, 0));
    assert_eq!(out.basis.len(), 3);
}

#[test]
fn dependent_vector_is_dropped_and_counted_in_the_nullity() {
    // v3 = v1 + v2
    let v1 = vec![1.0, 2.0, 0.0];
    let v2 = vec![0.0, 1.0, 1.0];
    let v3 = vec![1.0, 3.0, 1.0];
    let out = run(vec![v1.clone(), v2.clone(), v3]).unwrap();
    assert!(!out.is_independent);
    assert_eq!((out.rank, out.dimension, out.nullity), (2, 2, 1));
    assert_eq!(out.basis, vec![v1, v2]);
}

#[test]
fn basis_keeps_original_vectors_and_skips_a_dependent_one_in_the_middle() {
    let out = run(vec![vec![1.0, 1.0], vec![2.0, 2.0], vec![0.0, 1.0]]).unwrap();
    assert_eq!(out.basis, vec![vec![1.0, 1.0], vec![0.0, 1.0]]);
    assert_eq!((out.rank, out.nullity), (2, 1));
}

#[test]
fn zero_vector_never_enters_the_basis() {
    let out = run(vec![vec![0.0, 0.0], vec![1.0, 1.0]]).unwrap();
    assert_eq!(out.basis, vec![vec![1.0, 1.0]]);
    assert_eq!((out.rank, out.nullity), (1, 1));
    assert!(!out.is_independent);
}

#[test]
fn all_zero_vectors_give_rank_zero_and_an_empty_basis() {
    let out = run(vec![vec![0.0, 0.0], vec![0.0, 0.0]]).unwrap();
    assert_eq!((out.rank, out.dimension, out.nullity), (0, 0, 2));
    assert!(out.basis.is_empty());
    assert!(!out.is_independent);
}

#[test]
fn more_vectors_than_dimensions_must_be_dependent() {
    let out = run(vec![vec![1.0, 0.0], vec![0.0, 1.0], vec![1.0, 1.0]]).unwrap();
    assert!(!out.is_independent);
    assert_eq!((out.rank, out.nullity), (2, 1));
}

#[test]
fn rank_plus_nullity_equals_the_number_of_vectors() {
    let sets = vec![
        vec![vec![1.0, 2.0, 3.0], vec![2.0, 4.0, 6.0], vec![1.0, 0.0, 1.0], vec![0.0, 1.0, 1.0]],
        vec![vec![5.0], vec![-1.0], vec![0.0]],
    ];
    for set in sets {
        let n = set.len();
        let out = run(set).unwrap();
        assert_eq!(out.rank + out.nullity, n);
        assert_eq!(out.basis.len(), out.dimension);
    }
}

#[test]
fn single_nonzero_vector_is_independent() {
    let out = run(vec![vec![3.0, -4.0]]).unwrap();
    assert!(out.is_independent);
    assert_eq!((out.rank, out.nullity), (1, 0));
}

#[test]
fn invalid_input_is_rejected_with_the_right_error() {
    assert_eq!(run(vec![]).unwrap_err(), MathError::EmptyInput);
    assert_eq!(run(vec![vec![]]).unwrap_err(), MathError::EmptyInput);
    assert_eq!(
        run(vec![vec![1.0, 2.0], vec![1.0]]).unwrap_err(),
        MathError::InvalidDimension
    );
    assert_eq!(
        run(vec![vec![1.0, f32::NAN]]).unwrap_err(),
        MathError::NonFiniteValue
    );
    assert_eq!(
        run(vec![vec![f32::INFINITY, 0.0]]).unwrap_err(),
        MathError::NonFiniteValue
    );
}

#[test]
fn result_is_stored_in_a_new_state_and_the_old_state_is_untouched() {
    let mut state = GameState::default();
    state.movement_speed = 7.5;
    let input = T11Input { vectors: vec![vec![1.0, 0.0], vec![0.0, 1.0]] };
    let (out, next) = analyze_basis(&state, &input).unwrap();
    assert!(state.basis_result.is_none());
    assert_eq!(next.basis_result.as_ref().unwrap().rank, out.rank);
    assert_eq!(next.movement_speed, 7.5); // field lain tidak berubah
}

#[test]
fn a_failed_call_leaves_no_trace() {
    let state = GameState::default();
    assert!(analyze_basis(&state, &T11Input { vectors: vec![] }).is_err());
    assert!(state.basis_result.is_none());
}