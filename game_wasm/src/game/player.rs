use super::bridge::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlayerState {
    Normal,
    /// Sisa waktu lompatan (detik).
    Jumping(f32),
    /// Indeks kardus tempat Gato bersembunyi.
    Hiding(usize),
}

#[derive(Clone, Debug)]
pub struct Player {
    pub position: Vector2,
    pub facing: Vector2,
    pub state: PlayerState,
    pub wet_timer: f32,
    pub velocity: Vector2,
    pub in_water: bool,
    pub in_mud: bool,
    pub running: bool,
}

impl Player {
    pub fn new(position: Vector2) -> Player {
        Player {
            position,
            facing: Vector2::new(-1.0, 0.0), // menghadap ke rumah
            state: PlayerState::Normal,
            wet_timer: 0.0,
            velocity: Vector2::new(0.0, 0.0),
            in_water: false,
            in_mud: false,
            running: false,
        }
    }

    pub fn reset_at(&mut self, position: Vector2) {
        *self = Player::new(position);
    }

    pub fn hiding(&self) -> bool {
        matches!(self.state, PlayerState::Hiding(_))
    }

    pub fn airborne(&self) -> bool {
        matches!(self.state, PlayerState::Jumping(_))
    }

    /// Nama animasi untuk UI.
    pub fn animation(&self, moving: bool) -> &'static str {
        match self.state {
            PlayerState::Hiding(_) => "hide",
            PlayerState::Jumping(_) => "jump",
            PlayerState::Normal if self.in_water => "swim",
            PlayerState::Normal if moving && self.running => "run",
            PlayerState::Normal if moving => "walk",
            PlayerState::Normal => "idle",
        }
    }
}
