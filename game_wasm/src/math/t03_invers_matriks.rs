//! T03: invers matriks dengan eliminasi Gauss-Jordan.

use super::{errors::MathError, t01_pengantar::finite_matrix, p2_rref::check, types::*};

/// Invers matriks persegi dengan eliminasi Gauss-Jordan pada [A | I].
/// Pivot parsial; pivot <= EPS x |entri terbesar| dianggap nol (singular).
pub fn invert_matrix(a: &Matrix) -> Result<Matrix, MathError> {
    let (n, cols) = check(&a.data)?;
    if n != cols {
        return Err(MathError::InvalidDimension);
    }
    // Susun [A | I] dalam f64 untuk mengurangi galat pembulatan.
    let mut m: Vec<Vec<f64>> = a
        .data
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let identity = (0..n).map(|j| if i == j { 1.0 } else { 0.0 });
            row.iter().map(|&x| f64::from(x)).chain(identity).collect()
        })
        .collect();
    let largest = a.data.iter().flatten().fold(0.0_f64, |acc, &x| acc.max(f64::from(x).abs()));
    let tolerance = f64::from(EPS) * largest;

    for c in 0..n {
        let mut p = c;
        for r in (c + 1)..n {
            if m[r][c].abs() > m[p][c].abs() {
                p = r;
            }
        }
        if m[p][c].abs() <= tolerance {
            return Err(MathError::Singular);
        }
        m.swap(c, p);
        let pivot = m[c][c];
        for x in m[c].iter_mut() {
            *x /= pivot;
        }
        let pivot_row = m[c].clone();
        for (r, row) in m.iter_mut().enumerate() {
            if r != c {
                let factor = row[c];
                for (x, y) in row.iter_mut().zip(&pivot_row) {
                    *x -= factor * y;
                }
            }
        }
    }
    // Sisi kiri sudah I, sisi kanan adalah invers.
    finite_matrix(m.iter().map(|r| r[n..].iter().map(|&x| x as f32).collect()).collect())
}

/// Pembungkus invert_matrix untuk matriks 2 x 2.
pub fn invert_matrix2(a: &Matrix2) -> Result<Matrix2, MathError> {
    let general = Matrix { data: a.data.iter().map(|r| r.to_vec()).collect() };
    let inv = invert_matrix(&general)?.data;
    Ok(Matrix2 { data: [[inv[0][0], inv[0][1]], [inv[1][0], inv[1][1]]] })
}

#[cfg(test)]
#[path = "tests/t03_invers_matriks_test.rs"]
mod tests;
