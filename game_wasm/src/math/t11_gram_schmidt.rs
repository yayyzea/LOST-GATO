use super::{errors::MathError, p2_rref::{check, EPS}, types::*};
use crate::game::game_state::GameState;

#[derive(Debug, Clone)]
pub struct T12Input { pub vectors: Vec<Vec<f32>> }

#[derive(Debug, Clone)]
pub struct T12Output {
    pub q_basis: Vec<Vec<f32>>,
    pub qtq: Matrix,
    pub skipped_indices: Vec<usize>,
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn orthonormalize(state: &GameState, input: &T12Input)
    -> Result<(T12Output, GameState), MathError>
{
    check(&input.vectors)?;
    let mut q: Vec<Vec<f32>> = Vec::new();
    let mut skipped = Vec::new();
    for (index, v) in input.vectors.iter().enumerate() {
        let mut u = v.clone();
        for e in &q {
            let k = dot(&u, e);
            for (x, y) in u.iter_mut().zip(e) { *x -= k * y; }
        }
        let norm = dot(&u, &u).sqrt();
        if norm <= EPS * dot(v, v).sqrt().max(1.0) {
            skipped.push(index);
            continue;
        }
        q.push(u.iter().map(|x| x / norm).collect());
    }
    if q.is_empty() { return Err(MathError::ZeroVector); }

    let data = q.iter().map(|a| q.iter().map(|b| dot(a, b)).collect()).collect();
    let out = T12Output { q_basis: q, qtq: Matrix { data }, skipped_indices: skipped };
    let mut next = state.clone();
    next.orthonormal_basis = Some(out.clone());
    Ok((out, next))
}

#[cfg(test)]
#[path = "tests/t11_gram_schmidt_test.rs"]
mod t11_gram_schmidt_test;