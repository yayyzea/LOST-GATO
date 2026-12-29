use super::{errors::MathError, types::*};
use crate::game::game_state::GameState;

#[derive(Debug, Clone)]
pub struct T14Input {
    pub matrix: M2,
}

#[derive(Debug, Clone)]
pub struct T14Output {
    /// Nilai eigen real yang berbeda, terurut naik.
    pub eigenvalues: Vec<f32>,
    /// eigenspaces[i] = basis ruang eigen untuk eigenvalues[i] (vektor satuan).
    pub eigenspaces: Vec<Vec<V2>>,
    /// residuals[i] = terbesar ||(A - lambda I) v|| atas basis ruang eigen ke-i.
    pub residuals: Vec<f32>,
}

/// Basis ruang null (A - lambda I): satu vektor satuan, atau e1 dan e2 jika A - lambda I = 0.
/// Tanda dinormalkan agar komponen taknol pertama positif (hasil deterministik).
fn eigenspace_basis(a: [[f64; 2]; 2], lambda: f64) -> Vec<[f64; 2]> {
    let b = [
        [a[0][0] - lambda, a[0][1]],
        [a[1][0], a[1][1] - lambda],
    ];
    let norm0 = b[0][0].hypot(b[0][1]);
    let norm1 = b[1][0].hypot(b[1][1]);
    if norm0.max(norm1) <= f64::from(EPS) {
        return vec![[1.0, 0.0], [0.0, 1.0]];
    }
    // Pakai baris yang lebih besar supaya pembagian lebih stabil; v tegak lurus baris itu.
    let (p, q) = if norm0 >= norm1 { (b[0][0], b[0][1]) } else { (b[1][0], b[1][1]) };
    let len = p.hypot(q);
    let mut v = [-q / len, p / len];
    let flip = if v[0].abs() > 1e-9 { v[0] < 0.0 } else { v[1] < 0.0 };
    if flip {
        v = [-v[0], -v[1]];
    }
    vec![v]
}

pub fn analyze_eigen(
    state: &GameState,
    input: &T14Input,
) -> Result<(T14Output, GameState), MathError> {
    if input.matrix.data.iter().flatten().any(|x| !x.is_finite()) {
        return Err(MathError::NonFiniteValue);
    }
    let d = input.matrix.data;
    let a = [
        [f64::from(d[0][0]), f64::from(d[0][1])],
        [f64::from(d[1][0]), f64::from(d[1][1])],
    ];
    let trace = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let disc = trace * trace - 4.0 * det;
    let eps = f64::from(EPS);
    if disc < -eps {
        return Err(MathError::ComplexEigenvalues);
    }
    let lambdas: Vec<f64> = if disc.abs() <= eps {
        vec![trace / 2.0] // akar kembar
    } else {
        let root = disc.sqrt();
        vec![(trace - root) / 2.0, (trace + root) / 2.0]
    };

    let mut eigenvalues = Vec::new();
    let mut eigenspaces = Vec::new();
    let mut residuals = Vec::new();
    for &lambda in &lambdas {
        let basis: Vec<V2> = eigenspace_basis(a, lambda)
            .into_iter()
            .map(|v| V2::new(v[0] as f32, v[1] as f32))
            .collect();
        // Residual dihitung dari vektor yang benar-benar dikembalikan (setelah dibulatkan ke f32).
        let residual = basis
            .iter()
            .map(|v| {
                let (x, y) = (f64::from(v.x), f64::from(v.y));
                let r0 = (a[0][0] - lambda) * x + a[0][1] * y;
                let r1 = a[1][0] * x + (a[1][1] - lambda) * y;
                r0.hypot(r1)
            })
            .fold(0.0_f64, f64::max);
        eigenvalues.push(lambda as f32);
        eigenspaces.push(basis);
        residuals.push(residual as f32);
    }

    let output = T14Output { eigenvalues, eigenspaces, residuals };
    let mut next = state.clone();
    next.eigen_result = Some(output.clone());
    Ok((output, next))
}

#[cfg(test)]
#[path = "tests/t13_eigen_test.rs"]
mod t13_eigen_test;