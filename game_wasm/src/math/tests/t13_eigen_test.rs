use super::*;

fn run(rows: [[f32; 2]; 2]) -> Result<T13Output, MathError> {
    analyze_eigen(&GameState::default(), &T13Input { matrix: M2 { data: rows } }).map(|(o, _)| o)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn diagonal_matrix_has_the_axes_as_eigenspaces() {
    let out = run([[2.0, 0.0], [0.0, 3.0]]).unwrap();
    assert_eq!(out.eigenvalues.len(), 2);
    assert!(close(out.eigenvalues[0], 2.0) && close(out.eigenvalues[1], 3.0));
    assert!(close(out.eigenspaces[0][0].x, 1.0) && close(out.eigenspaces[0][0].y, 0.0));
    assert!(close(out.eigenspaces[1][0].x, 0.0) && close(out.eigenspaces[1][0].y, 1.0));
    assert!(out.residuals.iter().all(|r| *r < 1e-5));
}

#[test]
fn symmetric_matrix_gives_orthogonal_unit_eigenvectors() {
    let out = run([[2.0, 1.0], [1.0, 2.0]]).unwrap();
    assert!(close(out.eigenvalues[0], 1.0) && close(out.eigenvalues[1], 3.0));
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let v1 = out.eigenspaces[0][0];
    let v3 = out.eigenspaces[1][0];
    assert!(close(v1.x, s) && close(v1.y, -s), "{v1:?}");
    assert!(close(v3.x, s) && close(v3.y, s), "{v3:?}");
    assert!(close(v1.x * v3.x + v1.y * v3.y, 0.0));
    assert!(close((v1.x * v1.x + v1.y * v1.y).sqrt(), 1.0));
}

#[test]
fn general_matrix_satisfies_the_eigen_equation() {
    // trace 7, det 10, nilai eigen 2 dan 5
    let m = [[4.0, 1.0], [2.0, 3.0]];
    let out = run(m).unwrap();
    assert!(close(out.eigenvalues[0], 2.0) && close(out.eigenvalues[1], 5.0));
    for (lambda, space) in out.eigenvalues.iter().zip(&out.eigenspaces) {
        for v in space {
            let av = (m[0][0] * v.x + m[0][1] * v.y, m[1][0] * v.x + m[1][1] * v.y);
            assert!(close(av.0, lambda * v.x) && close(av.1, lambda * v.y));
        }
    }
    assert!(out.residuals.iter().all(|r| *r < 1e-5), "{:?}", out.residuals);
}

#[test]
fn singular_matrix_has_zero_as_an_eigenvalue() {
    let out = run([[1.0, 2.0], [2.0, 4.0]]).unwrap();
    assert!(close(out.eigenvalues[0], 0.0) && close(out.eigenvalues[1], 5.0));
    assert!(out.residuals.iter().all(|r| *r < 1e-5));
}

#[test]
fn scalar_matrix_has_one_eigenvalue_with_a_two_dimensional_eigenspace() {
    let out = run([[5.0, 0.0], [0.0, 5.0]]).unwrap();
    assert_eq!(out.eigenvalues.len(), 1);
    assert!(close(out.eigenvalues[0], 5.0));
    assert_eq!(out.eigenspaces[0].len(), 2);
    assert!(out.residuals[0] < 1e-6);
}

#[test]
fn defective_matrix_has_a_repeated_eigenvalue_but_only_one_eigenvector() {
    let out = run([[1.0, 1.0], [0.0, 1.0]]).unwrap();
    assert_eq!(out.eigenvalues.len(), 1);
    assert!(close(out.eigenvalues[0], 1.0));
    assert_eq!(out.eigenspaces[0].len(), 1);
    let v = out.eigenspaces[0][0];
    assert!(close(v.x, 1.0) && close(v.y, 0.0));
}

#[test]
fn rotation_matrix_has_complex_eigenvalues() {
    assert_eq!(
        run([[0.0, -1.0], [1.0, 0.0]]).unwrap_err(),
        MathError::ComplexEigenvalues
    );
}

#[test]
fn non_finite_entries_are_rejected() {
    assert_eq!(run([[f32::NAN, 0.0], [0.0, 1.0]]).unwrap_err(), MathError::NonFiniteValue);
    assert_eq!(
        run([[1.0, f32::INFINITY], [0.0, 1.0]]).unwrap_err(),
        MathError::NonFiniteValue
    );
}

#[test]
fn eigenvalue_sum_is_the_trace_and_product_is_the_determinant() {
    let m = [[6.0, 2.0], [1.0, 3.0]]; // trace 9, det 16
    let out = run(m).unwrap();
    assert!(close(out.eigenvalues.iter().sum::<f32>(), 9.0));
    assert!(close(out.eigenvalues.iter().product::<f32>(), 16.0));
}

#[test]
fn result_is_stored_in_a_new_state_and_the_old_state_is_untouched() {
    let mut state = GameState::default();
    state.movement_speed = 2.0;
    let input = T13Input { matrix: M2 { data: [[2.0, 0.0], [0.0, 3.0]] } };
    let (out, next) = analyze_eigen(&state, &input).unwrap();
    assert!(state.eigen_result.is_none());
    assert_eq!(next.eigen_result.as_ref().unwrap().eigenvalues, out.eigenvalues);
    assert_eq!(next.movement_speed, 2.0);
}

#[test]
fn a_failed_call_leaves_no_trace() {
    let state = GameState::default();
    let input = T13Input { matrix: M2 { data: [[0.0, -1.0], [1.0, 0.0]] } };
    assert!(analyze_eigen(&state, &input).is_err());
    assert!(state.eigen_result.is_none());
}