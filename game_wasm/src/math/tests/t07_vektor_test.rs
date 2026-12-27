use super::*;

fn v(x: f32, y: f32) -> Vector2 {
    Vector2::new(x, y)
}

#[test]
fn basic_operations() {
    assert_eq!(add(v(1.0, 2.0), v(3.0, 4.0)), Ok(v(4.0, 6.0)));
    assert_eq!(subtract(v(4.0, 6.0), v(1.0, 2.0)), Ok(v(3.0, 4.0)));
    assert_eq!(scale(v(3.0, -4.0), 2.0), Ok(v(6.0, -8.0)));
    assert_eq!(dot(v(1.0, 2.0), v(3.0, 4.0)), Ok(11.0));
    assert_eq!(magnitude(v(3.0, 4.0)), Ok(5.0));
    assert_eq!(normalize(v(3.0, 4.0)), Ok(v(0.6, 0.8)));
    assert_eq!(project(v(4.0, 2.0), v(5.0, 0.0)), Ok(v(4.0, 0.0)));
}

#[test]
fn cross_sign_follows_screen_orientation() {
    // Hadap kanan, target di bawah layar -> positif (searah jarum jam).
    assert_eq!(cross(v(1.0, 0.0), v(0.0, 1.0)), Ok(1.0));
    assert_eq!(cross(v(0.0, 1.0), v(1.0, 0.0)), Ok(-1.0));
    assert_eq!(cross(v(2.0, 2.0), v(4.0, 4.0)), Ok(0.0));
}

#[test]
fn diagonal_input_is_not_faster_and_idle_is_zero() {
    let d = input_direction(v(1.0, -1.0)).unwrap();
    assert!((magnitude(d).unwrap() - 1.0).abs() < EPS);
    assert_eq!(input_direction(v(0.0, 0.0)), Ok(v(0.0, 0.0)));
}

#[test]
fn zero_and_non_finite_vectors() {
    assert_eq!(normalize(v(0.0, 0.0)), Err(MathError::ZeroVector));
    assert_eq!(project(v(1.0, 1.0), v(0.0, 0.0)), Err(MathError::ZeroVector));
    assert_eq!(dot(v(f32::NAN, 0.0), v(1.0, 0.0)), Err(MathError::NonFiniteValue));
    assert_eq!(add(v(f32::MAX, 0.0), v(f32::MAX, 0.0)), Err(MathError::NonFiniteValue));
}

#[test]
fn cone_and_circle_detection() {
    let origin = v(0.0, 0.0);
    let right = v(1.0, 0.0);
    let see = |t, cone, hidden| is_detected(origin, right, t, 128.0, cone, hidden).unwrap();
    assert!(see(v(128.0, 0.0), Some(90.0), false)); // tepat di batas jarak
    assert!(!see(v(129.0, 0.0), Some(90.0), false));
    assert!(see(v(50.0, 50.0), Some(90.0), false)); // tepat 45 derajat
    assert!(!see(v(50.0, 60.0), Some(90.0), false));
    assert!(!see(v(-50.0, 0.0), Some(90.0), false)); // di belakang
    assert!(see(v(-50.0, 0.0), None, false)); // lingkaran
    assert!(!see(v(50.0, 0.0), None, true)); // terhalang / sembunyi
}

#[test]
fn detection_rejects_invalid_parameters() {
    let o = v(0.0, 0.0);
    assert_eq!(is_detected(o, o, o, -1.0, None, false), Err(MathError::InvalidValue));
    assert_eq!(is_detected(o, o, o, 1.0, Some(0.0), false), Err(MathError::InvalidValue));
    assert_eq!(is_detected(o, o, v(1.0, 0.0), 5.0, Some(90.0), false), Err(MathError::ZeroVector));
}
