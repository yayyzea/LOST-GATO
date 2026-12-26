use super::{errors::MathError, p2_rref::solve, types::*};
use crate::game::game_state::GameState;

#[derive(Debug, Clone)]
pub struct T04Input { pub a: Matrix, pub b: Vec<f32> }

#[derive(Debug, Clone, PartialEq)]
pub enum SolutionKind { Unique, NoSolution, Infinite }

#[derive(Debug, Clone)]
pub struct T04Output {
    pub kind: SolutionKind,
    pub particular: Option<Vec<f32>>,
    pub directions: Vec<Vec<f32>>,
}

pub fn solve_nonhomogeneous(state: &GameState, input: &T04Input)
    -> Result<(T04Output, GameState), MathError>
{
    let (particular, mut directions) = solve(&input.a.data, &input.b)?;
    let kind = match &particular {
        None => { directions.clear(); SolutionKind::NoSolution }
        Some(_) if directions.is_empty() => SolutionKind::Unique,
        Some(_) => SolutionKind::Infinite,
    };
    let out = T04Output { kind, particular, directions };
    let mut next = state.clone();
    next.spl_result = Some(out.clone());
    Ok((out, next))
}

#[cfg(test)]
#[path = "tests/t04_spl_nonhomogen_test.rs"]
mod tests;