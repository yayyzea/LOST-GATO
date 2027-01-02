use super::*;
use crate::game::config::GameConfig;
use crate::game::map::StreamSpec;

fn spec(matrix: [[f32; 2]; 2]) -> StreamSpec {
    StreamSpec {
        center: Vector2::new(9000.0, 540.0),
        half_extent: Vector2::new(16.0, 540.0),
        matrix: Matrix2 { data: matrix },
    }
}

#[test]
fn eigen_analysis_of_diag_3_1_finds_the_horizontal_and_vertical_axes() {
    let s = Stream::new(spec([[3.0, 0.0], [0.0, 1.0]])).unwrap();
    assert_eq!(s.eigenvalues().len(), 2);
    assert!((s.eigenvalues()[0] - 1.0).abs() < 1e-5 && (s.eigenvalues()[1] - 3.0).abs() < 1e-5);
}

#[test]
fn starts_narrow_and_jumpable_and_ends_three_times_wider() {
    let cfg = GameConfig::default();
    let mut s = Stream::new(spec([[3.0, 0.0], [0.0, 1.0]])).unwrap();
    assert!(s.jumpable().unwrap());
    let r0 = s.rect().unwrap();
    assert_eq!((r0.w, r0.h), (32.0, 1080.0));
    s.update(Vector2::new(9050.0, 540.0), 2.0, &cfg).unwrap();
    let r1 = s.rect().unwrap();
    assert!((r1.w - 96.0).abs() < 1e-3, "lebar x3");
    assert_eq!(r1.h, 1080.0, "panjang vertikal tetap");
    assert_eq!(r1.center(), r0.center(), "pusat tetap");
    assert!(!s.jumpable().unwrap());
}

#[test]
fn expansion_is_gradual_and_follows_one_plus_t_times_lambda_minus_one() {
    let cfg = GameConfig::default();
    let mut s = Stream::new(spec([[3.0, 0.0], [0.0, 1.0]])).unwrap();
    s.update(Vector2::new(9050.0, 540.0), 0.5, &cfg).unwrap();
    // t = 0,5 -> faktor 1 + 0,5 * (3 - 1) = 2 -> setengah-lebar 32
    assert!((s.half_extent().unwrap().x - 32.0).abs() < 1e-3);
    assert!((s.half_extent().unwrap().y - 540.0).abs() < 1e-3);
}

#[test]
fn far_gato_does_not_trigger_and_reset_restores_the_small_stream() {
    let cfg = GameConfig::default();
    let mut s = Stream::new(spec([[3.0, 0.0], [0.0, 1.0]])).unwrap();
    assert!(!s.update(Vector2::new(9500.0, 540.0), 1.0, &cfg).unwrap());
    assert!(!s.triggered());
    assert!(s.update(Vector2::new(9100.0, 540.0), 0.1, &cfg).unwrap(), "jarak 84 px < 96 px");
    assert!(!s.update(Vector2::new(9100.0, 540.0), 0.1, &cfg).unwrap(), "hanya memicu sekali");
    s.reset();
    assert_eq!((s.progress(), s.triggered()), (0.0, false));
    assert_eq!(s.rect().unwrap().w, 32.0);
}

#[test]
fn eigen_path_and_direct_matrix_path_agree() {
    // Matriks simetris non-diagonal: sumbu eigen diputar 45 derajat; hasil harus sama dengan A h.
    let a = [[2.0, 1.0], [1.0, 2.0]];
    let mut s = Stream::new(spec(a)).unwrap();
    let cfg = GameConfig::default();
    s.update(Vector2::new(9000.0, 540.0), 5.0, &cfg).unwrap();
    let direct = linear::apply(&Matrix2 { data: a }, Vector2::new(16.0, 540.0)).unwrap();
    let e = s.half_extent().unwrap();
    assert!((e.x - direct.x.abs()).abs() < 1e-2 && (e.y - direct.y.abs()).abs() < 1e-2, "{e:?} vs {direct:?}");
}

#[test]
fn non_positive_eigenvalues_or_complex_ones_are_rejected() {
    assert_eq!(Stream::new(spec([[0.0, 0.0], [0.0, 1.0]])).unwrap_err(), MathError::InvalidValue);
    assert_eq!(Stream::new(spec([[0.0, -1.0], [1.0, 0.0]])).unwrap_err(), MathError::ComplexEigenvalues);
}
