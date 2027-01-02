use super::bridge::*;
use super::map::{Rect, VehicleKind, VehicleLane};

#[derive(Clone, Debug)]
pub struct Vehicle {
    pub kind: VehicleKind,
    lane: VehicleLane,
    pub position: Vector2,
}

impl Vehicle {
    pub fn new(lane: VehicleLane) -> Vehicle {
        Vehicle { kind: lane.kind, lane, position: lane.start }
    }

    pub fn reset(&mut self) {
        self.position = self.lane.start;
    }

    /// Bergerak lurus dari start ke end dengan kecepatan tetap lalu muncul lagi di start.
    pub fn update(&mut self, dt: f32) -> Result<(), MathError> {
        let to_end = vektor::subtract(self.lane.end, self.position)?;
        let remaining = vektor::magnitude(to_end)?;
        let step = self.lane.speed * dt;
        if step >= remaining {
            self.position = self.lane.start;
        } else {
            let dir = vektor::normalize(to_end)?;
            let delta = displacement(vektor::scale(dir, self.lane.speed)?, dt)?;
            self.position = vektor::add(self.position, delta)?;
        }
        Ok(())
    }

    pub fn rect(&self) -> Rect {
        let horizontal = (self.lane.end.x - self.lane.start.x).abs() > (self.lane.end.y - self.lane.start.y).abs();
        if horizontal {
            Rect::from_center(self.position, 64.0, 32.0)
        } else {
            Rect::from_center(self.position, 32.0, 64.0)
        }
    }
}
