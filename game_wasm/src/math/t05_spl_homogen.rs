use super::{errors::MathError, p2_rref::{check, solve}, types::*};
use crate::game::game_state::GameState;

#[derive(Debug, Clone)]
pub struct T05Input { pub a: Matrix }

#[derive(Debug, Clone)]
pub struct T05Output { pub trivial_only: bool, pub solution_basis: Vec<Vec<f32>> }

pub fn solve_homogeneous(state: &GameState, input: &T05Input)
    -> Result<(T05Output, GameState), MathError>
{
    let (rows, _) = check(&input.a.data)?;
    let (_, basis) = solve(&input.a.data, &vec![0.0; rows])?;
    let out = T05Output { trivial_only: basis.is_empty(), solution_basis: basis };
    let mut next = state.clone();
    next.homogeneous_result = Some(out.clone());
    Ok((out, next))
}

#[cfg(test)]
#[path = "tests/t05_spl_homogen_test.rs"]
mod tests;