use super::{errors::MathError, types::*};
use crate::game::game_state::GameState;

/// `vectors` diperlakukan sebagai kolom-kolom sebuah matriks (m x n):
/// n vektor, masing-masing berukuran m.
#[derive(Debug, Clone)]
pub struct T10Input {
    pub vectors: Vec<Vec<f32>>,
}

#[derive(Debug, Clone)]
pub struct T10Output {
    /// Benar jika semua vektor bebas linear (rank = banyak vektor).
    pub is_independent: bool,
    /// Basis untuk span: himpunan bagian maksimal yang bebas linear (urutan asli).
    pub basis: Vec<Vec<f32>>,
    /// Dimensi span = banyak vektor basis.
    pub dimension: usize,
    pub rank: usize,
    /// Nulitas matriks kolom = banyak vektor - rank.
    pub nullity: usize,
}

pub fn analyze_basis(
    state: &GameState,
    input: &T10Input,
) -> Result<(T10Output, GameState), MathError> {
    let n = input.vectors.len();
    if n == 0 {
        return Err(MathError::EmptyInput);
    }
    let m = input.vectors[0].len();
    if m == 0 {
        return Err(MathError::EmptyInput);
    }
    if input.vectors.iter().any(|v| v.len() != m) {
        return Err(MathError::InvalidDimension);
    }
    if input.vectors.iter().flatten().any(|x| !x.is_finite()) {
        return Err(MathError::NonFiniteValue);
    }

    // Matriks m x n dengan vektor sebagai kolom; eliminasi Gauss dengan pivot parsial.
    let mut a: Vec<Vec<f64>> = (0..m)
        .map(|i| (0..n).map(|j| f64::from(input.vectors[j][i])).collect())
        .collect();
    let eps = f64::from(EPS);
    let mut pivot_cols: Vec<usize> = Vec::new();
    let mut row = 0;
    for col in 0..n {
        if row >= m {
            break; // rank sudah penuh: kolom sisanya pasti bergantung
        }
        let mut best = row;
        for r in (row + 1)..m {
            if a[r][col].abs() > a[best][col].abs() {
                best = r;
            }
        }
        if a[best][col].abs() < eps {
            continue; // kolom ini kombinasi kolom sebelumnya
        }
        a.swap(row, best);
        for r in (row + 1)..m {
            let factor = a[r][col] / a[row][col];
            for c in col..n {
                a[r][c] -= factor * a[row][c];
            }
        }
        pivot_cols.push(col);
        row += 1;
    }

    let rank = pivot_cols.len();
    let output = T10Output {
        is_independent: rank == n,
        basis: pivot_cols.iter().map(|&j| input.vectors[j].clone()).collect(),
        dimension: rank,
        rank,
        nullity: n - rank,
    };
    let mut next = state.clone();
    next.basis_result = Some(output.clone());
    Ok((output, next))
}

#[cfg(test)]
#[path = "tests/t10_basis_rank_test.rs"]
mod t10_basis_rank_test;