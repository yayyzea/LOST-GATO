use super::*;

fn m(rows: &[&[f32]]) -> Matrix {
    Matrix { data: rows.iter().map(|r| r.to_vec()).collect() }
}

fn close(a: &Matrix, b: &Matrix) -> bool {
    a.data.len() == b.data.len()
        && a.data.iter().flatten().zip(b.data.iter().flatten()).all(|(x, y)| (x - y).abs() < 1e-4)
}

#[test]
fn inverse_2x2_matches_manual_result() {
    // det = 10, invers = 1/10 [[6, -7], [-2, 4]]
    let a = m(&[&[4.0, 7.0], &[2.0, 6.0]]);
    let inv = invert_matrix(&a).unwrap();
    assert!(close(&inv, &m(&[&[0.6, -0.7], &[-0.2, 0.4]])));
}

#[test]
fn inverse_needs_row_swap_and_works_for_3x3() {
    let swap = m(&[&[0.0, 1.0], &[1.0, 0.0]]);
    assert!(close(&invert_matrix(&swap).unwrap(), &swap));
    let a = m(&[&[1.0, 2.0, 3.0], &[0.0, 1.0, 4.0], &[5.0, 6.0, 0.0]]);
    let expected = m(&[&[-24.0, 18.0, 5.0], &[20.0, -15.0, -4.0], &[-5.0, 4.0, 1.0]]);
    assert!(close(&invert_matrix(&a).unwrap(), &expected));
}

#[test]
fn singular_and_invalid_inverse() {
    for s in [m(&[&[1.0, 2.0], &[2.0, 4.0]]), m(&[&[0.0, 0.0], &[0.0, 0.0]])] {
        assert_eq!(invert_matrix(&s), Err(MathError::Singular));
    }
    assert_eq!(invert_matrix(&m(&[&[f32::NAN]])), Err(MathError::NonFiniteValue));
    // Entri kecil tetapi tidak singular: tetap dapat dibalik.
    assert!(invert_matrix(&m(&[&[1e-6, 0.0], &[0.0, 1e-6]])).is_ok());
}
#[test]
fn inverse_rejects_non_square() {
    let a = m(&[&[1.0, 2.0]]);
    assert_eq!(invert_matrix(&a), Err(MathError::InvalidDimension));
    assert_eq!(invert_matrix(&m(&[&[1.0, 2.0], &[3.0]])), Err(MathError::InvalidDimension));
}
