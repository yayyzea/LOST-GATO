//! Integrasi T01, T02, T03, T07, T13 dengan gerak Gato.
//! Nilai ambang/dorongan angin, arus, dan wet_speed di sini hanya CONTOH.

use super::{t02_determinan_cramer::movement_contributions, errors::MathError, t06_studi_kasus::*,
    t12_transformasi_linear::*, types::*, t07_vektor as vektor};
use crate::game::{environment::*, game_state::GameState};

const WIND: WindConfig = WindConfig { thresholds: [50.0, 70.0, 90.0], push: [16.0, 32.0, 48.0] };

fn v(x: f32, y: f32) -> Vector2 {
    Vector2::new(x, y)
}

fn land(direction: Vector2) -> MoveInput {
    MoveInput {
        direction,
        base_speed: 96.0,
        terrain_speed: None,
        in_water: false,
        current: v(0.0, 0.0),
        wet_speed: 48.0,
        wind: v(0.0, 0.0),
    }
}

#[test]
fn wind_stages() {
    for (rain, x) in [(0.0, 0.0), (49.9, 0.0), (50.0, 16.0), (70.0, 32.0), (100.0, 48.0)] {
        assert_eq!(wind_vector(&WIND, rain), Ok(v(x, 0.0)));
    }
    assert_eq!(wind_vector(&WIND, f32::NAN), Err(MathError::NonFiniteValue));
    let bad = WindConfig { thresholds: [90.0, 70.0, 50.0], ..WIND };
    assert_eq!(wind_vector(&bad, 60.0), Err(MathError::InvalidValue));
}

#[test]
fn gato_can_walk_against_wind_but_slower() {
    let input = MoveInput { wind: wind_vector(&WIND, 90.0).unwrap(), ..land(v(-1.0, 0.0)) };
    let r = step(v(500.0, 100.0), 0.0, &input, 1.0).unwrap();
    assert_eq!(r.velocity, v(-48.0, 0.0));
    assert_eq!(r.position, v(452.0, 100.0));
}

#[test]
fn water_uses_t06_parameters_then_wet_for_two_seconds() {
    // Baris T06: [kecepatan, arus_x, arus_y]
    let table = Matrix { data: vec![vec![48.0, 0.0, 16.0]] };
    let (water, _) = evaluate_terrain(
        &GameState::default(),
        &T06Input { parameters: table, terrain_index: 0 },
    )
    .unwrap();
    let in_water = MoveInput {
        base_speed: 160.0, // Shift ditahan: tidak memberi bonus di air
        terrain_speed: Some(water.speed),
        current: water.current,
        in_water: true,
        ..land(v(1.0, 0.0))
    };
    let mut r = step(v(0.0, 0.0), 0.0, &in_water, 0.5).unwrap();
    assert_eq!(r.velocity, v(48.0, 16.0));
    assert_eq!(r.wet_timer, WET_DURATION);

    // Keluar air: arus berhenti, lambat tepat 4 langkah x 0.5 detik.
    let out = MoveInput { current: water.current, ..land(v(1.0, 0.0)) };
    for _ in 0..4 {
        r = step(r.position, r.wet_timer, &out, 0.5).unwrap();
        assert_eq!(r.velocity, v(48.0, 0.0));
    }
    r = step(r.position, r.wet_timer, &out, 0.5).unwrap();
    assert_eq!(r.velocity, v(96.0, 0.0));
}

#[test]
fn mud_while_wet_takes_the_slower_speed() {
    let mud = MoveInput { terrain_speed: Some(32.0), ..land(v(1.0, 0.0)) };
    assert_eq!(step(v(0.0, 0.0), 1.0, &mud, 0.1).unwrap().velocity, v(32.0, 0.0));
    assert_eq!(step(v(0.0, 0.0), -1.0, &mud, 0.1).unwrap_err(), MathError::InvalidValue);
}

#[test]
fn analysis_of_a_windy_step() {
    let wind = wind_vector(&WIND, 70.0).unwrap();
    let r = step(v(0.0, 0.0), 0.0, &MoveInput { wind, ..land(v(0.0, -1.0)) }, 0.5).unwrap();
    // T02: d = 0.5 * gerak + 0.5 * angin
    assert_eq!(movement_contributions(v(0.0, -96.0), wind, r.position), Ok(v(0.5, 0.5)));
    // T07: proyeksi kecepatan akhir pada arah angin
    assert_eq!(vektor::project(r.velocity, wind), Ok(wind));
    // T03/T13: kurangi angin (bukan linear), lalu balik skala untuk mendapat arah input
    let scaled = vektor::subtract(r.velocity, wind).unwrap();
    assert_eq!(recover(&uniform_scaling(96.0), scaled), Ok(v(0.0, -1.0)));
}
