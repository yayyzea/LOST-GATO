//! T02: determinan 2 x 2 dan aturan Cramer.

use super::{errors::MathError, t01_pengantar::finite_vector, types::*};

/// det [[a, b], [c, d]] = ad - bc.
pub fn determinant_2x2(m: &Matrix2) -> Result<f32, MathError> {
    if m.data.iter().flatten().any(|x| !x.is_finite()) {
        return Err(MathError::NonFiniteValue);
    }
    let [[a, b], [c, d]] = m.data.map(|r| r.map(f64::from));
    let det = (a * d - b * c) as f32;
    if det.is_finite() {
        Ok(det)
    } else {
        Err(MathError::NonFiniteValue)
    }
}

/// Benar jika Ax = b punya solusi tunggal.
/// Uji relatif: |det| dibandingkan dengan panjang kedua kolom (= |sin sudut| antar kolom),
/// sehingga tidak bergantung pada skala satuan.
pub fn has_unique_solution(m: &Matrix2) -> Result<bool, MathError> {
    determinant_2x2(m)?;
    let [[a, b], [c, d]] = m.data.map(|r| r.map(f64::from));
    let scale = a.hypot(c) * b.hypot(d);
    Ok(scale > 0.0 && (a * d - b * c).abs() > f64::from(EPS) * scale)
}

/// Menyelesaikan A [x, y]^T = rhs dengan aturan Cramer.
/// Mengembalikan Singular jika tidak ada solusi tunggal.
pub fn solve_cramer(a: &Matrix2, rhs: Vector2) -> Result<Vector2, MathError> {
    finite_vector(rhs)?;
    if !has_unique_solution(a)? {
        return Err(MathError::Singular);
    }
    let [[p, q], [r, s]] = a.data.map(|row| row.map(f64::from));
    let (e, f) = (f64::from(rhs.x), f64::from(rhs.y));
    let det = p * s - q * r;
    let det_x = e * s - q * f;
    let det_y = p * f - e * r;
    finite_vector(Vector2::new((det_x / det) as f32, (det_y / det) as f32))
}

/// Penerapan game: cari koefisien (x = gerak, y = angin) sehingga
/// displacement = x * movement + y * wind.
/// Singular jika Gato bergerak sejajar angin, diam, atau tidak ada angin.
pub fn movement_contributions(
    movement: Vector2,
    wind: Vector2,
    displacement: Vector2,
) -> Result<Vector2, MathError> {
    let columns = Matrix2 { data: [[movement.x, wind.x], [movement.y, wind.y]] };
    solve_cramer(&columns, displacement)
}

#[cfg(test)]
#[path = "tests/t02_determinan_cramer_test.rs"]
mod tests;
