use super::*;

fn m2(data: [[f32; 2]; 2]) -> Matrix2 {
    Matrix2 { data }
}

#[test]
fn determinant_values() {
    assert_eq!(determinant_2x2(&m2([[3.0, 8.0], [4.0, 6.0]])), Ok(-14.0));
    assert_eq!(determinant_2x2(&m2([[1.0, 2.0], [2.0, 4.0]])), Ok(0.0));
    assert_eq!(determinant_2x2(&m2([[f32::INFINITY, 0.0], [0.0, 1.0]])), Err(MathError::NonFiniteValue));
}

#[test]
fn cramer_solves_manual_system() {
    // x + y = 7, x - y = 1  ->  (4, 3)
    let s = solve_cramer(&m2([[1.0, 1.0], [1.0, -1.0]]), Vector2::new(7.0, 1.0));
    assert_eq!(s, Ok(Vector2::new(4.0, 3.0)));
}

#[test]
fn cramer_rejects_singular_and_invalid() {
    let singular = m2([[1.0, 2.0], [2.0, 4.0]]);
    assert_eq!(has_unique_solution(&singular), Ok(false));
    assert_eq!(solve_cramer(&singular, Vector2::new(1.0, 1.0)), Err(MathError::Singular));
    assert_eq!(solve_cramer(&singular, Vector2::new(f32::NAN, 1.0)), Err(MathError::NonFiniteValue));
}

#[test]
fn contributions_of_movement_and_wind() {
    // Gerak ke atas (0, -96), angin (32, 0), 0.5 detik tiap pengaruh -> (16, -48)
    let r = movement_contributions(
        Vector2::new(0.0, -96.0),
        Vector2::new(32.0, 0.0),
        Vector2::new(16.0, -48.0),
    );
    assert_eq!(r, Ok(Vector2::new(0.5, 0.5)));
}

#[test]
fn contributions_are_singular_when_parallel_to_wind_or_idle() {
    let wind = Vector2::new(32.0, 0.0);
    for movement in [Vector2::new(-96.0, 0.0), Vector2::new(96.0, 0.0), Vector2::new(0.0, 0.0)] {
        assert_eq!(movement_contributions(movement, wind, wind), Err(MathError::Singular));
    }
}
