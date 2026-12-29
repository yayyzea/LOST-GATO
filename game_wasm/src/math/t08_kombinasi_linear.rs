use super::{errors::MathError, p2_rref::{check, solve}};
use crate::game::game_state::GameState;

#[derive(Debug, Clone)]
pub struct T08Input { pub vectors: Vec<Vec<f32>>, pub target: Vec<f32> }

#[derive(Debug, Clone)]
pub struct T08Output { pub is_combination: bool, pub coefficients: Option<Vec<f32>> }

pub fn check_linear_combination(state: &GameState, input: &T08Input)
    -> Result<(T08Output, GameState), MathError>
{
    let (count, dim) = check(&input.vectors)?;
    let a: Vec<Vec<f32>> = (0..dim)
        .map(|i| (0..count).map(|j| input.vectors[j][i]).collect())
        .collect();
    let (coefficients, _) = solve(&a, &input.target)?;
    let out = T08Output { is_combination: coefficients.is_some(), coefficients };
    let mut next = state.clone();
    next.combination_result = Some(out.clone());
    Ok((out, next))
}

#[cfg(test)]
#[path = "tests/t08_kombinasi_linear_test.rs"]
mod t08_kombinasi_linear_test;