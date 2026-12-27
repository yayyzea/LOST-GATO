//! T07: operasi dasar vektor 2D dan deteksi hewan.

use super::{errors::MathError, t01_pengantar::finite_vector, types::*};

pub fn add(a: Vector2, b: Vector2) -> Result<Vector2, MathError> {
    finite_vector(Vector2::new(a.x + b.x, a.y + b.y))
}

pub fn subtract(a: Vector2, b: Vector2) -> Result<Vector2, MathError> {
    finite_vector(Vector2::new(a.x - b.x, a.y - b.y))
}

pub fn scale(v: Vector2, k: f32) -> Result<Vector2, MathError> {
    finite_vector(Vector2::new(v.x * k, v.y * k))
}

/// a . b = ax bx + ay by.
pub fn dot(a: Vector2, b: Vector2) -> Result<f32, MathError> {
    finite_vector(a)?;
    finite_vector(b)?;
    let r = a.x * b.x + a.y * b.y;
    if r.is_finite() { Ok(r) } else { Err(MathError::NonFiniteValue) }
}

/// Hasil kali silang 2D (komponen z dari a x b): ax by - ay bx.
/// Karena Y ke bawah, hasil positif berarti b berada searah jarum jam dari a di layar.
pub fn cross(a: Vector2, b: Vector2) -> Result<f32, MathError> {
    finite_vector(a)?;
    finite_vector(b)?;
    let r = a.x * b.y - a.y * b.x;
    if r.is_finite() { Ok(r) } else { Err(MathError::NonFiniteValue) }
}

pub fn magnitude(v: Vector2) -> Result<f32, MathError> {
    finite_vector(v)?;
    let r = v.x.hypot(v.y);
    if r.is_finite() { Ok(r) } else { Err(MathError::NonFiniteValue) }
}

/// Vektor satuan searah v. Error ZeroVector jika panjang v <= EPS.
pub fn normalize(v: Vector2) -> Result<Vector2, MathError> {
    let len = magnitude(v)?;
    if len <= EPS {
        return Err(MathError::ZeroVector);
    }
    finite_vector(Vector2::new(v.x / len, v.y / len))
}

/// Arah gerak dari input keyboard: diagonal dinormalisasi, tanpa input = (0, 0).
pub fn input_direction(input: Vector2) -> Result<Vector2, MathError> {
    match normalize(input) {
        Err(MathError::ZeroVector) => Ok(Vector2::default()),
        other => other,
    }
}

/// proj_onto(v) = ((v . u) / (u . u)) u.
pub fn project(v: Vector2, onto: Vector2) -> Result<Vector2, MathError> {
    let unit = normalize(onto)?;
    scale(unit, dot(v, unit)?)
}

/// Apakah target berada dalam jangkauan deteksi hewan.
/// `cone_degrees`: Some(sudut kerucut penuh) untuk MPL/anjing, None untuk deteksi lingkaran.
/// Halangan (line of sight) dan sembunyi di kardus ditentukan pemanggil.
pub fn is_detected(
    animal: Vector2,
    facing: Vector2,
    target: Vector2,
    range_px: f32,
    cone_degrees: Option<f32>,
    blocked_or_hidden: bool,
) -> Result<bool, MathError> {
    if !range_px.is_finite() {
        return Err(MathError::NonFiniteValue);
    }
    if range_px < 0.0 || cone_degrees.is_some_and(|c| !(c > 0.0 && c <= 360.0)) {
        return Err(MathError::InvalidValue);
    }
    let to_target = subtract(target, animal)?;
    let distance = magnitude(to_target)?;
    if blocked_or_hidden || distance > range_px {
        return Ok(false);
    }
    let Some(cone) = cone_degrees else { return Ok(true) };
    if distance <= EPS {
        return Ok(true); // menempel: arah tidak terdefinisi, anggap terdeteksi
    }
    let cos_angle = dot(normalize(facing)?, normalize(to_target)?)?;
    Ok(cos_angle >= (cone.to_radians() / 2.0).cos() - EPS)
}

#[cfg(test)]
#[path = "tests/t07_vektor_test.rs"]
mod tests;
