use super::{errors::MathError, p2_rref::check, types::*};
use crate::game::game_state::GameState;

#[derive(Debug, Clone)]
pub struct T06Input { pub parameters: Matrix, pub terrain_index: usize }

#[derive(Debug, Clone)]
pub struct T06Output { pub speed: f32, pub current: Vector2 }

pub fn evaluate_terrain(state: &GameState, input: &T06Input)
    -> Result<(T06Output, GameState), MathError>
{
    let (rows, cols) = check(&input.parameters.data)?;
    if cols != 3 || input.terrain_index >= rows {
        return Err(MathError::InvalidDimension);
    }
    let row = &input.parameters.data[input.terrain_index];
    if row[0] < 0.0 { return Err(MathError::InvalidValue); }

    let out = T06Output { speed: row[0], current: Vector2 { x: row[1], y: row[2] } };
    let mut next = state.clone();
    next.movement_speed = out.speed;
    next.current_vector = out.current.clone();
    Ok((out, next))
}

#[cfg(test)]
#[path = "tests/t06_studi_kasus_test.rs"]
mod tests;