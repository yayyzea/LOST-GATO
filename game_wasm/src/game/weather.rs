//! Termometer hujan, fase cuaca, dan angin bertahap.

use serde::Serialize;

use super::config::GameConfig;
use super::bridge::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum WeatherPhase {
    /// Di bawah ambang angin pertama.
    Clear,
    /// Angin mulai bertiup sampai termometer penuh.
    Cloudy,
    /// Termometer 100%: hujan deras, permainan kalah.
    Rain,
}

#[derive(Clone, Debug)]
pub struct RainClock {
    elapsed: f32,
    duration: f32,
}

impl RainClock {
    pub fn new(duration: f32) -> Self {
        Self { elapsed: 0.0, duration }
    }
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }
    pub fn set_elapsed(&mut self, seconds: f32) {
        self.elapsed = seconds.clamp(0.0, self.duration);
    }
    pub fn advance(&mut self, dt: f32) {
        self.elapsed = (self.elapsed + dt).min(self.duration);
    }
    pub fn percent(&self) -> f32 {
        self.elapsed / self.duration * 100.0
    }
    pub fn remaining(&self) -> f32 {
        self.duration - self.elapsed
    }
    pub fn expired(&self) -> bool {
        self.elapsed >= self.duration
    }
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}

pub fn phase(config: &GameConfig, percent: f32) -> WeatherPhase {
    if percent >= 100.0 {
        WeatherPhase::Rain
    } else if percent >= config.wind_thresholds[0] {
        WeatherPhase::Cloudy
    } else {
        WeatherPhase::Clear
    }
}

/// Indeks tingkat angin (0..6) yang aktif, atau None jika belum ada angin.
pub fn wind_level(config: &GameConfig, percent: f32) -> Option<usize> {
    (0..config.wind_thresholds.len())
        .rev()
        .find(|&i| percent >= config.wind_thresholds[i])
}

/// Tahap 1 = tingkat 0-1 (60%, 70%), tahap 2 = tingkat 2-4 (75%, 80%, 85%), tahap 3 = tingkat 5-6.
/// 0 berarti tidak ada angin.
pub fn wind_stage(level: Option<usize>) -> u8 {
    match level {
        None => 0,
        Some(0) | Some(1) => 1,
        Some(2) | Some(3) | Some(4) => 2,
        Some(_) => 3,
    }
}

/// Angin selalu ke kanan (+X), menjauhkan Gato dari rumah.
pub fn wind_vector(config: &GameConfig, percent: f32) -> Vector2 {
    let push = wind_level(config, percent).map_or(0.0, |i| config.wind_push[i]);
    Vector2::new(push, 0.0)
}
