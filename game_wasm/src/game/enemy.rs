//! Hewan pengejar: MPL, anjing (kerucut), kucing liar dan ular (lingkaran, diam).

use serde::Serialize;

use super::bridge::*;
use super::collision::{move_and_slide, segment_intersects};
use super::map::{EnemyKind, EnemySpawn, Rect};

#[derive(Clone, Copy, Debug)]
pub struct EnemyProfile {
    pub range: f32,
    pub cone_degrees: Option<f32>,
    pub patrol_speed: f32,
    pub chase_speed: f32,
}

/// Nilai tengah dari rentang pada dokumen finalisasi (satuan: px dan px/detik).
pub fn profile(kind: EnemyKind) -> EnemyProfile {
    match kind {
        EnemyKind::Mpl => EnemyProfile { range: 176.0, cone_degrees: Some(70.0), patrol_speed: 96.0, chase_speed: 128.0 },
        EnemyKind::Dog => EnemyProfile { range: 144.0, cone_degrees: Some(90.0), patrol_speed: 96.0, chase_speed: 160.0 },
        EnemyKind::WildCat => EnemyProfile { range: 104.0, cone_degrees: None, patrol_speed: 0.0, chase_speed: 160.0 },
        EnemyKind::Snake => EnemyProfile { range: 72.0, cone_degrees: None, patrol_speed: 0.0, chase_speed: 128.0 },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EnemyMode {
    Patrol,
    Chase,
    Return,
}

pub struct EnemyContext<'a> {
    pub gato: Vector2,
    pub gato_hidden: bool,
    pub wind: Vector2,
    pub sight_blockers: &'a [Rect],
    pub solids: &'a [Rect],
    pub bounds: &'a Rect,
    pub chase_factor: f32,
    pub size: f32,
    pub dt: f32,
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub position: Vector2,
    pub facing: Vector2,
    pub mode: EnemyMode,
    spawn: Vector2,
    spawn_facing: Vector2,
    patrol: Vec<Vector2>,
    patrol_index: usize,
    patrol_forward: bool,
    chase_origin: Vector2,
    profile: EnemyProfile,
}

const ARRIVE_DISTANCE: f32 = 3.0;

impl Enemy {
    pub fn new(spec: &EnemySpawn) -> Enemy {
        let facing = vektor::normalize(spec.facing).unwrap_or(Vector2::new(-1.0, 0.0));
        Enemy {
            kind: spec.kind,
            position: spec.position,
            facing,
            mode: EnemyMode::Patrol,
            spawn: spec.position,
            spawn_facing: facing,
            patrol: spec.patrol.clone(),
            patrol_index: if spec.patrol.len() > 1 { 1 } else { 0 },
            patrol_forward: true,
            chase_origin: spec.position,
            profile: profile(spec.kind),
        }
    }

    pub fn reset(&mut self) {
        self.position = self.spawn;
        self.facing = self.spawn_facing;
        self.mode = EnemyMode::Patrol;
        self.patrol_index = if self.patrol.len() > 1 { 1 } else { 0 };
        self.patrol_forward = true;
        self.chase_origin = self.spawn;
    }

    pub fn profile(&self) -> &EnemyProfile {
        &self.profile
    }

    fn advance_patrol_index(&mut self) {
        let last = self.patrol.len() - 1;
        if self.patrol_forward {
            if self.patrol_index >= last {
                self.patrol_forward = false;
                self.patrol_index = last.saturating_sub(1);
            } else {
                self.patrol_index += 1;
            }
        } else if self.patrol_index == 0 {
            self.patrol_forward = true;
            self.patrol_index = 1.min(last);
        } else {
            self.patrol_index -= 1;
        }
    }

    pub fn update(&mut self, ctx: &EnemyContext) -> Result<(), MathError> {
        let p = self.profile;
        let blocked = ctx.sight_blockers.iter().any(|r| segment_intersects(self.position, ctx.gato, r));
        let sees = vektor::is_detected(
            self.position,
            self.facing,
            ctx.gato,
            p.range,
            p.cone_degrees,
            blocked || ctx.gato_hidden,
        )?;

        match self.mode {
            EnemyMode::Patrol | EnemyMode::Return => {
                if sees {
                    self.mode = EnemyMode::Chase;
                    self.chase_origin = self.position;
                }
            }
            EnemyMode::Chase => {
                let travelled = vektor::magnitude(vektor::subtract(self.position, self.chase_origin)?)?;
                if ctx.gato_hidden || travelled > ctx.chase_factor * p.range {
                    self.mode = EnemyMode::Return;
                }
            }
        }

        let (target, speed) = match self.mode {
            EnemyMode::Chase => (Some(ctx.gato), p.chase_speed),
            EnemyMode::Return => (Some(self.spawn), p.patrol_speed.max(96.0)),
            EnemyMode::Patrol if self.patrol.len() > 1 && p.patrol_speed > 0.0 => {
                (Some(self.patrol[self.patrol_index]), p.patrol_speed)
            }
            EnemyMode::Patrol => (None, 0.0),
        };
        let Some(target) = target else { return Ok(()) };

        let to_target = vektor::subtract(target, self.position)?;
        let distance = vektor::magnitude(to_target)?;
        if distance <= ARRIVE_DISTANCE {
            match self.mode {
                EnemyMode::Return => {
                    self.position = self.spawn;
                    self.mode = EnemyMode::Patrol;
                    self.facing = self.spawn_facing;
                }
                EnemyMode::Patrol => self.advance_patrol_index(),
                EnemyMode::Chase => {}
            }
            return Ok(());
        }

        let dir = vektor::normalize(to_target)?;
        self.facing = dir;
        // Jangan melewati target dalam satu langkah; angin tetap mendorong hewan yang bergerak.
        let effective = if ctx.dt > 0.0 { speed.min(distance / ctx.dt) } else { speed };
        let velocity = vektor::add(vektor::scale(dir, effective)?, ctx.wind)?;
        let delta = displacement(velocity, ctx.dt)?;
        self.position = move_and_slide(self.position, delta, ctx.size, ctx.solids, ctx.bounds);
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/enemy_test.rs"]
mod tests;
