//! Menggabungkan fungsi T01, T07, dan T13 untuk gerak Gato di lingkungannya.
//! Semua nilai (kecepatan, ambang angin) diberikan pemanggil.

use crate::math::{errors::MathError, t01_pengantar as matriks, t13_transformasi_linear as linear, types::*, t07_vektor as vektor};

/// Durasi efek basah setelah keluar dari air (keputusan tim).
pub const WET_DURATION: f32 = 2.0;
const TIMER_EPS: f32 = 1e-4;

#[derive(Debug, Clone, Copy)]
pub struct WindConfig {
    /// Ambang persentase termometer hujan tiap tahap, menaik.
    pub thresholds: [f32; 3],
    /// Besar dorongan tiap tahap (px/detik).
    pub push: [f32; 3],
}

/// Angin selalu ke kanan (+X). Di bawah ambang pertama hasilnya (0, 0).
pub fn wind_vector(config: &WindConfig, rain_percent: f32) -> Result<Vector2, MathError> {
    let t = config.thresholds;
    if !rain_percent.is_finite() || t.iter().chain(&config.push).any(|x| !x.is_finite()) {
        return Err(MathError::NonFiniteValue);
    }
    if !(t[0] <= t[1] && t[1] <= t[2]) || config.push.iter().any(|&p| p < 0.0) {
        return Err(MathError::InvalidValue);
    }
    let strength = (0..3)
        .rev()
        .find(|&i| rain_percent >= t[i])
        .map_or(0.0, |i| config.push[i]);
    Ok(Vector2::new(strength, 0.0))
}

#[derive(Debug, Clone, Copy)]
pub struct MoveInput {
    /// Arah keyboard mentah, mis. (1, -1).
    pub direction: Vector2,
    /// Kecepatan jalan atau lari di darat (px/detik).
    pub base_speed: f32,
    /// Kecepatan medan air/lumpur; MENGGANTIKAN base_speed, tanpa bonus lari.
    pub terrain_speed: Option<f32>,
    pub in_water: bool,
    /// Arus air (px/detik); hanya berlaku jika in_water.
    pub current: Vector2,
    /// Kecepatan selama efek basah (px/detik).
    pub wet_speed: f32,
    pub wind: Vector2,
}

#[derive(Debug, Clone, Copy)]
pub struct MoveResult {
    pub position: Vector2,
    pub velocity: Vector2,
    pub wet_timer: f32,
}

/// v = (s I) d + arus + angin, lalu p_baru = p + v dt.
pub fn step(
    position: Vector2,
    wet_timer: f32,
    input: &MoveInput,
    delta_time: f32,
) -> Result<MoveResult, MathError> {
    let speeds = [input.base_speed, input.wet_speed, input.terrain_speed.unwrap_or(0.0)];
    if speeds.iter().chain([&wet_timer]).any(|x| !x.is_finite()) {
        return Err(MathError::NonFiniteValue);
    }
    if speeds.iter().chain([&wet_timer]).any(|&x| x < 0.0) {
        return Err(MathError::InvalidValue);
    }

    let mut speed = input.terrain_speed.unwrap_or(input.base_speed);
    if !input.in_water && wet_timer > TIMER_EPS {
        speed = speed.min(input.wet_speed);
    }

    let direction = vektor::input_direction(input.direction)?;
    let mut velocity = linear::apply(&linear::uniform_scaling(speed), direction)?;
    if input.in_water {
        velocity = vektor::add(velocity, input.current)?;
    }
    velocity = vektor::add(velocity, input.wind)?;
    let position = matriks::update_position(position, velocity, delta_time)?;

    let wet_timer = if input.in_water {
        WET_DURATION
    } else {
        (wet_timer - delta_time).max(0.0)
    };
    Ok(MoveResult { position, velocity, wet_timer })
}
