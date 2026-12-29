//! T13: transformasi linear v_baru = A v.
//! Catatan: menambah gaya konstan (v + w, w != 0) BUKAN transformasi linear
//! karena T(0) != 0. Angin dan arus ditambahkan lewat vektor::add, bukan lewat matriks.

use super::{
    errors::MathError,
    t01_pengantar::{finite_vector, multiply_matrices},
    t03_invers_matriks::invert_matrix2,
    types::*,
};

pub const IDENTITY: Matrix2 = Matrix2 { data: [[1.0, 0.0], [0.0, 1.0]] };

/// Matriks skala seragam s I.
pub fn uniform_scaling(s: f32) -> Matrix2 {
    Matrix2 { data: [[s, 0.0], [0.0, s]] }
}

/// A v.
pub fn apply(a: &Matrix2, v: Vector2) -> Result<Vector2, MathError> {
    finite_vector(v)?;
    if a.data.iter().flatten().any(|x| !x.is_finite()) {
        return Err(MathError::NonFiniteValue);
    }
    let [[p, q], [r, s]] = a.data;
    finite_vector(Vector2::new(p * v.x + q * v.y, r * v.x + s * v.y))
}

/// Komposisi "first lalu second" = second x first (urutan berpengaruh).
pub fn compose(first: &Matrix2, second: &Matrix2) -> Result<Matrix2, MathError> {
    let general = |m: &Matrix2| Matrix { data: m.data.iter().map(|r| r.to_vec()).collect() };
    let c = multiply_matrices(&general(second), &general(first))?.data;
    Ok(Matrix2 { data: [[c[0][0], c[0][1]], [c[1][0], c[1][1]]] })
}

/// Memulihkan v dari v_baru = A v. Error Singular jika A tidak dapat dibalik.
pub fn recover(a: &Matrix2, transformed: Vector2) -> Result<Vector2, MathError> {
    apply(&invert_matrix2(a)?, transformed)
}

#[cfg(test)]
#[path = "tests/t12_transformasi_linear_test.rs"]
mod t12_transformasi_linear_test;
