use super::{errors::MathError, p2_rref::{solve, EPS}, types::*};
use crate::game::game_state::GameState;

#[derive(Debug, Clone)]
pub struct T09Input { pub a: Matrix, pub c: Vec<f32> }

#[derive(Debug, Clone)]
pub struct T09Output {
    pub contains_zero: bool,
    pub closed_addition: bool,
    pub closed_scalar: bool,
    pub is_subspace: bool,
}

pub fn check_subspace(state: &GameState, input: &T09Input)
    -> Result<(T09Output, GameState), MathError>
{
    let (particular, _) = solve(&input.a.data, &input.c)?;
    if particular.is_none() { return Err(MathError::InvalidValue); }
    // A nonempty set {x : Ax = c} is a subspace exactly when c = 0.
    let zero = input.c.iter().all(|v| v.abs() <= EPS);
    let out = T09Output {
        contains_zero: zero, closed_addition: zero,
        closed_scalar: zero, is_subspace: zero,
    };
    let mut next = state.clone();
    next.movement_space_result = Some(out.clone());
    Ok((out, next))
}

#[cfg(test)]
#[path = "tests/t09_subruang_test.rs"]
mod t09_subruang_test;