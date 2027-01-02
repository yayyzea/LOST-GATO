//! Semua angka aturan permainan di satu tempat (sumber: dokumen finalisasi ide game).

use super::bridge::*;

pub const MAP_WIDTH: f32 = 15360.0;
pub const MAP_HEIGHT: f32 = 1080.0;
pub const SCREEN_WIDTH: f32 = 1920.0;
pub const WIND_LEVELS: usize = 7;

#[derive(Debug, Clone)]
pub struct GameConfig {
    pub walk_speed: f32,
    pub run_speed: f32,
    pub water_speed: f32,
    pub mud_speed: f32,
    pub wet_speed: f32,
    pub jump_duration: f32,
    /// Durasi termometer hujan sampai 100% (detik).
    pub rain_duration: f32,
    /// Ambang termometer (%) untuk 7 tingkat angin; tahap 1 = 2 tingkat, tahap 2 = 3, tahap 3 = 2.
    pub wind_thresholds: [f32; WIND_LEVELS],
    /// Dorongan angin tiap tingkat (px/detik), selalu ke kanan (+X).
    pub wind_push: [f32; WIND_LEVELS],
    /// Lama jeda saat Gato tertangkap/tertabrak sebelum kembali ke checkpoint.
    pub caught_pause: f32,
    pub catch_radius: f32,
    pub hide_range: f32,
    pub stream_trigger_distance: f32,
    pub stream_expand_seconds: f32,
    /// Arus sungai (px/detik); kolam dan genangan tidak berarus.
    pub river_current: Vector2,
    /// Batas kejar = faktor x jarak deteksi (keputusan tim: 3).
    pub chase_limit_factor: f32,
    /// Langkah simulasi terbesar; dt yang lebih besar dipecah.
    pub max_step: f32,
    /// Sisi kotak tabrakan Gato dan hewan (px).
    pub entity_size: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            walk_speed: 96.0,
            run_speed: 160.0,
            water_speed: 48.0,
            mud_speed: 32.0,
            wet_speed: 48.0,
            jump_duration: 0.6,
            rain_duration: 150.0,
            wind_thresholds: [60.0, 70.0, 75.0, 80.0, 85.0, 90.0, 95.0],
            wind_push: [12.0, 24.0, 32.0, 40.0, 48.0, 60.0, 72.0],
            caught_pause: 1.0,
            catch_radius: 24.0,
            hide_range: 48.0,
            stream_trigger_distance: 96.0,
            stream_expand_seconds: 1.0,
            river_current: Vector2::new(0.0, 40.0),
            chase_limit_factor: 3.0,
            max_step: 1.0 / 30.0,
            entity_size: 32.0,
        }
    }
}

impl GameConfig {
    pub fn validate(&self) -> Result<(), MathError> {
        let scalars = [
            self.walk_speed, self.run_speed, self.water_speed, self.mud_speed, self.wet_speed,
            self.jump_duration, self.rain_duration, self.caught_pause, self.catch_radius,
            self.hide_range, self.stream_trigger_distance, self.stream_expand_seconds,
            self.chase_limit_factor, self.max_step, self.entity_size,
        ];
        let all_finite = scalars
            .iter()
            .chain(&self.wind_thresholds)
            .chain(&self.wind_push)
            .chain([&self.river_current.x, &self.river_current.y])
            .all(|x| x.is_finite());
        if !all_finite {
            return Err(MathError::NonFiniteValue);
        }
        let ascending = self.wind_thresholds.windows(2).all(|w| w[0] <= w[1]);
        let in_range = self.wind_thresholds.iter().all(|t| (0.0..100.0).contains(t));
        if scalars.iter().any(|&x| x <= 0.0)
            || !ascending
            || !in_range
            || self.wind_push.iter().any(|&p| p < 0.0)
            || self.run_speed < self.walk_speed
        {
            return Err(MathError::InvalidValue);
        }
        Ok(())
    }
}
