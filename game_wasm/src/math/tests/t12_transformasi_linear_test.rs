use super::*;

const ROTATE: Matrix2 = Matrix2 { data: [[0.0, -1.0], [1.0, 0.0]] };
const STRETCH_X: Matrix2 = Matrix2 { data: [[2.0, 0.0], [0.0, 1.0]] };

#[test]
fn apply_and_identity() {
    let v = Vector2::new(3.0, 4.0);
    assert_eq!(apply(&IDENTITY, v), Ok(v));
    assert_eq!(apply(&ROTATE, v), Ok(Vector2::new(-4.0, 3.0)));
    assert_eq!(apply(&uniform_scaling(0.0), v), Ok(Vector2::new(0.0, 0.0)));
    assert_eq!(apply(&uniform_scaling(f32::NAN), v), Err(MathError::NonFiniteValue));
}

#[test]
fn composition_order_matters() {
    let v = Vector2::new(1.0, 1.0);
    let rs = compose(&ROTATE, &STRETCH_X).unwrap();
    let sr = compose(&STRETCH_X, &ROTATE).unwrap();
    assert_eq!(apply(&rs, v), Ok(Vector2::new(-2.0, 1.0)));
    assert_eq!(apply(&sr, v), Ok(Vector2::new(-1.0, 2.0)));
}

#[test]
fn linearity_property() {
    let (u, v) = (Vector2::new(1.0, 2.0), Vector2::new(-3.0, 5.0));
    let left = apply(&ROTATE, Vector2::new(2.0 * u.x + 3.0 * v.x, 2.0 * u.y + 3.0 * v.y)).unwrap();
    let (au, av) = (apply(&ROTATE, u).unwrap(), apply(&ROTATE, v).unwrap());
    assert_eq!(left, Vector2::new(2.0 * au.x + 3.0 * av.x, 2.0 * au.y + 3.0 * av.y));
}

#[test]
fn recover_original_vector_or_report_singular() {
    let v = Vector2::new(96.0, -48.0);
    let t = apply(&STRETCH_X, v).unwrap();
    assert_eq!(recover(&STRETCH_X, t), Ok(v));
    assert_eq!(recover(&uniform_scaling(0.0), t), Err(MathError::Singular));
}
