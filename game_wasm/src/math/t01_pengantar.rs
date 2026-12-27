//! T01: matriks, vektor kolom, dan posisi.
//! Satuan: posisi px, kecepatan px/detik, waktu detik. Y positif ke bawah.

use super::{errors::MathError, p2_rref::check, types::*};

/// Ukuran satu tile dalam pixel (kesepakatan tim: 32 x 32).
pub const TILE_SIZE: f32 = 32.0;

pub(crate) fn finite_vector(v: Vector2) -> Result<Vector2, MathError> {
    if v.x.is_finite() && v.y.is_finite() {
        Ok(v)
    } else {
        Err(MathError::NonFiniteValue)
    }
}

/// Perpindahan (px) = v (px/detik) x delta_time (detik). delta_time tidak boleh negatif.
pub fn displacement(velocity: Vector2, delta_time: f32) -> Result<Vector2, MathError> {
    finite_vector(velocity)?;
    if !delta_time.is_finite() {
        return Err(MathError::NonFiniteValue);
    }
    if delta_time < 0.0 {
        return Err(MathError::InvalidValue);
    }
    finite_vector(Vector2::new(velocity.x * delta_time, velocity.y * delta_time))
}

/// p_baru = p_awal + v * delta_time.
pub fn update_position(
    position: Vector2,
    velocity: Vector2,
    delta_time: f32,
) -> Result<Vector2, MathError> {
    finite_vector(position)?;
    let d = displacement(velocity, delta_time)?;
    finite_vector(Vector2::new(position.x + d.x, position.y + d.y))
}

pub(crate) fn finite_matrix(data: Vec<Vec<f32>>) -> Result<Matrix, MathError> {
    if data.iter().flatten().all(|x| x.is_finite()) {
        Ok(Matrix { data })
    } else {
        Err(MathError::NonFiniteValue)
    }
}

fn zip_matrices(a: &Matrix, b: &Matrix, op: fn(f32, f32) -> f32) -> Result<Matrix, MathError> {
    if check(&a.data)? != check(&b.data)? {
        return Err(MathError::InvalidDimension);
    }
    finite_matrix(
        a.data
            .iter()
            .zip(&b.data)
            .map(|(ra, rb)| ra.iter().zip(rb).map(|(&x, &y)| op(x, y)).collect())
            .collect(),
    )
}

/// A + B (dimensi harus sama).
pub fn add_matrices(a: &Matrix, b: &Matrix) -> Result<Matrix, MathError> {
    zip_matrices(a, b, |x, y| x + y)
}

/// A - B (dimensi harus sama).
pub fn subtract_matrices(a: &Matrix, b: &Matrix) -> Result<Matrix, MathError> {
    zip_matrices(a, b, |x, y| x - y)
}

/// kA.
pub fn scale_matrix(a: &Matrix, k: f32) -> Result<Matrix, MathError> {
    check(&a.data)?;
    if !k.is_finite() {
        return Err(MathError::NonFiniteValue);
    }
    finite_matrix(a.data.iter().map(|r| r.iter().map(|x| x * k).collect()).collect())
}

/// AB, berlaku jika banyak kolom A = banyak baris B.
pub fn multiply_matrices(a: &Matrix, b: &Matrix) -> Result<Matrix, MathError> {
    let (_, a_cols) = check(&a.data)?;
    let (b_rows, b_cols) = check(&b.data)?;
    if a_cols != b_rows {
        return Err(MathError::InvalidDimension);
    }
    finite_matrix(
        a.data
            .iter()
            .map(|row| {
                (0..b_cols)
                    .map(|j| row.iter().zip(&b.data).map(|(x, b_row)| x * b_row[j]).sum())
                    .collect()
            })
            .collect(),
    )
}

#[cfg(test)]
#[path = "tests/t01_pengantar_test.rs"]
mod tests;
