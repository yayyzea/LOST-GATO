//! Sungai yang melebar saat Gato mendekat (penerapan T13: nilai eigen dan vektor eigen).
//!
//! Matriks A bekerja pada setengah-ukuran sungai h. Untuk A = diag(3, 1): vektor eigen
//! (1, 0) dengan lambda = 3 (lebar x3) dan (0, 1) dengan lambda = 1 (panjang tetap).
//! Selama animasi, A_t = I + t (A - I) memiliki vektor eigen yang sama dengan nilai
//! eigen 1 + t (lambda - 1), sehingga ukuran tiap arah eigen berubah mulus dari 1 ke lambda.

use super::bridge::*;
use super::config::GameConfig;
use super::game_state::GameState;
use super::map::{Rect, StreamSpec};

#[derive(Clone, Debug)]
pub struct EigenAxis {
    pub lambda: f32,
    pub direction: Vector2,
}

#[derive(Clone, Debug)]
pub struct Stream {
    spec: StreamSpec,
    progress: f32,
    triggered: bool,
    axes: Option<[EigenAxis; 2]>,
    eigenvalues: Vec<f32>,
}

impl Stream {
    pub fn new(spec: StreamSpec) -> Result<Stream, MathError> {
        let input = t13::T13Input { matrix: spec.matrix };
        let (out, _) = t13::analyze_eigen(&GameState::default(), &input)?;
        // Pelebaran hanya bermakna jika semua faktor positif (tidak membalik atau meruntuhkan sungai).
        if out.eigenvalues.iter().any(|&l| l <= 0.0) {
            return Err(MathError::InvalidValue);
        }
        let axes = if out.eigenvalues.len() == 2 && out.eigenspaces.iter().all(|s| s.len() == 1) {
            let (e1, e2) = (out.eigenspaces[0][0], out.eigenspaces[1][0]);
            // Dekomposisi per arah eigen hanya dipakai jika kedua arah saling tegak lurus.
            if vektor::dot(e1, e2)?.abs() < 1e-3 {
                Some([
                    EigenAxis { lambda: out.eigenvalues[0], direction: e1 },
                    EigenAxis { lambda: out.eigenvalues[1], direction: e2 },
                ])
            } else {
                None
            }
        } else {
            None
        };
        Ok(Stream { spec, progress: 0.0, triggered: false, axes, eigenvalues: out.eigenvalues })
    }

    pub fn reset(&mut self) {
        self.progress = 0.0;
        self.triggered = false;
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }
    pub fn triggered(&self) -> bool {
        self.triggered
    }
    pub fn eigenvalues(&self) -> &[f32] {
        &self.eigenvalues
    }
    pub fn spec(&self) -> &StreamSpec {
        &self.spec
    }

    /// Setengah-ukuran sungai saat ini: sum_i (1 + t (lambda_i - 1)) (e_i . h) e_i.
    pub fn half_extent(&self) -> Result<Vector2, MathError> {
        let h = self.spec.half_extent;
        let t = self.progress;
        let v = match &self.axes {
            Some(axes) => {
                let mut sum = Vector2::new(0.0, 0.0);
                for axis in axes {
                    let factor = 1.0 + t * (axis.lambda - 1.0);
                    let part = vektor::scale(axis.direction, factor * vektor::dot(axis.direction, h)?)?;
                    sum = vektor::add(sum, part)?;
                }
                sum
            }
            None => {
                // Cadangan: A_t = I + t (A - I) diterapkan langsung (T12).
                let a = self.spec.matrix.data;
                let m = Matrix2 {
                    data: [
                        [1.0 + t * (a[0][0] - 1.0), t * a[0][1]],
                        [t * a[1][0], 1.0 + t * (a[1][1] - 1.0)],
                    ],
                };
                linear::apply(&m, h)?
            }
        };
        Ok(Vector2::new(v.x.abs(), v.y.abs()))
    }

    pub fn rect(&self) -> Result<Rect, MathError> {
        let e = self.half_extent()?;
        Ok(Rect::from_center(self.spec.center, 2.0 * e.x, 2.0 * e.y))
    }

    pub fn jumpable(&self) -> Result<bool, MathError> {
        Ok(self.rect()?.jumpable())
    }

    /// Mengembalikan true pada saat sungai mulai melebar (sekali per percobaan).
    pub fn update(&mut self, gato: Vector2, dt: f32, config: &GameConfig) -> Result<bool, MathError> {
        let mut just_triggered = false;
        if !self.triggered && self.rect()?.distance_to(gato) <= config.stream_trigger_distance {
            self.triggered = true;
            just_triggered = true;
        }
        if self.triggered {
            self.progress = (self.progress + dt / config.stream_expand_seconds).min(1.0);
        }
        Ok(just_triggered)
    }
}

#[cfg(test)]
#[path = "tests/river_test.rs"]
mod tests;
