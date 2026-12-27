use super::*;

fn m(rows: &[&[f32]]) -> Matrix {
    Matrix { data: rows.iter().map(|r| r.to_vec()).collect() }
}

#[test]
fn position_uses_velocity_times_delta_time() {
    // (100, 200) + (96, -48) * 0.5 = (148, 176)
    let p = update_position(Vector2::new(100.0, 200.0), Vector2::new(96.0, -48.0), 0.5).unwrap();
    assert_eq!(p, Vector2::new(148.0, 176.0));
    // 3 tile/detik = 96 px/detik
    assert_eq!(3.0 * TILE_SIZE, 96.0);
}

#[test]
fn position_boundaries_and_invalid_input() {
    let p = Vector2::new(1.0, 2.0);
    assert_eq!(update_position(p, Vector2::new(96.0, 0.0), 0.0).unwrap(), p);
    assert_eq!(update_position(p, p, -0.1), Err(MathError::InvalidValue));
    assert_eq!(update_position(p, p, f32::NAN), Err(MathError::NonFiniteValue));
    assert_eq!(displacement(Vector2::new(f32::MAX, 0.0), 2.0), Err(MathError::NonFiniteValue));
}

#[test]
fn matrix_operations_match_manual_results() {
    let a = m(&[&[1.0, 2.0], &[3.0, 4.0]]);
    let b = m(&[&[5.0, 6.0], &[7.0, 8.0]]);
    assert_eq!(add_matrices(&a, &b).unwrap(), m(&[&[6.0, 8.0], &[10.0, 12.0]]));
    assert_eq!(subtract_matrices(&b, &a).unwrap(), m(&[&[4.0, 4.0], &[4.0, 4.0]]));
    assert_eq!(scale_matrix(&a, 2.0).unwrap(), m(&[&[2.0, 4.0], &[6.0, 8.0]]));
    assert_eq!(multiply_matrices(&a, &b).unwrap(), m(&[&[19.0, 22.0], &[43.0, 50.0]]));
    let column = m(&[&[1.0], &[1.0]]);
    assert_eq!(multiply_matrices(&a, &column).unwrap(), m(&[&[3.0], &[7.0]]));
}

#[test]
fn matrix_dimension_errors() {
    let a = m(&[&[1.0, 2.0]]);
    assert_eq!(add_matrices(&a, &m(&[&[1.0]])), Err(MathError::InvalidDimension));
    assert_eq!(multiply_matrices(&a, &a), Err(MathError::InvalidDimension));
    assert_eq!(add_matrices(&m(&[]), &a), Err(MathError::EmptyInput));
}
