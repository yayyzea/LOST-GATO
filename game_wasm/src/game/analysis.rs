//! Menjalankan analisis aljabar linear T01-T13 pada vektor gerak Gato saat ini.
//! Hasil berupa teks ringkas (bukan tampilan game) sebagai bukti keterhubungan seluruh modul.

use std::fmt::Debug;

use serde::Serialize;

use super::bridge::*;
use super::game_state::GameState;

#[derive(Clone, Debug)]
pub struct AnalysisInputs {
    /// Kecepatan dari input pemain saja (tanpa angin dan arus).
    pub movement: Vector2,
    pub wind: Vector2,
    pub current: Vector2,
    /// Kecepatan total saat ini.
    pub velocity: Vector2,
    pub terrain_table: Matrix,
    pub terrain_index: usize,
    pub stream_matrix: Matrix2,
    pub stream_half_extent: Vector2,
}

#[derive(Clone, Debug, Serialize)]
pub struct AnalysisEntry {
    pub topic: String,
    pub detail: String,
}

fn show<T: Debug>(result: Result<T, MathError>) -> String {
    match result {
        Ok(value) => format!("{value:?}"),
        Err(error) => format!("galat: {error:?}"),
    }
}

fn entry(topic: &str, detail: String) -> AnalysisEntry {
    AnalysisEntry { topic: topic.to_string(), detail }
}

fn list(v: Vector2) -> Vec<f32> {
    vec![v.x, v.y]
}

pub fn report(i: &AnalysisInputs) -> Vec<AnalysisEntry> {
    let state = GameState::default();
    let m = i.movement;
    let w = i.wind;
    let c = i.current;
    let v = i.velocity;
    let columns = Matrix { data: vec![vec![m.x, w.x], vec![m.y, w.y]] };
    let triple = vec![list(m), list(w), list(c)];

    let mut out = Vec::new();
    out.push(entry("T01 perpindahan per detik", show(t01::displacement(v, 1.0))));
    out.push(entry("T02 koefisien gerak dan angin", show(t02::movement_contributions(m, w, v))));
    let s = vektor::magnitude(m).unwrap_or(0.0);
    out.push(entry(
        "T03 pemulihan arah dari s*I",
        show(linear::recover(&linear::uniform_scaling(s), m)),
    ));
    out.push(entry(
        "T04 SPL nonhomogen [gerak angin] x = v",
        show(t04::solve_nonhomogeneous(&state, &t04::T04Input { a: columns.clone(), b: list(v) }).map(|r| r.0)),
    ));
    out.push(entry(
        "T05 SPL homogen [gerak angin] x = 0",
        show(t05::solve_homogeneous(&state, &t05::T05Input { a: columns }).map(|r| r.0)),
    ));
    out.push(entry(
        "T06 parameter medan",
        show(
            t06::evaluate_terrain(
                &state,
                &t06::T06Input { parameters: i.terrain_table.clone(), terrain_index: i.terrain_index },
            )
            .map(|r| r.0),
        ),
    ));
    out.push(entry(
        "T07 dot, cross, proyeksi gerak pada angin",
        format!(
            "dot={} cross={} proyeksi={}",
            show(vektor::dot(m, w)),
            show(vektor::cross(m, w)),
            show(vektor::project(m, w)),
        ),
    ));
    out.push(entry(
        "T08 kombinasi linear gerak+angin = kecepatan",
        show(
            t08::check_linear_combination(
                &state,
                &t08::T08Input { vectors: vec![list(m), list(w)], target: list(v) },
            )
            .map(|r| r.0),
        ),
    ));
    out.push(entry(
        "T09 subruang arah sejajar angin",
        show(
            t09::check_subspace(
                &state,
                &t09::T09Input { a: Matrix { data: vec![vec![-w.y, w.x]] }, c: vec![0.0] },
            )
            .map(|r| r.0),
        ),
    ));
    out.push(entry(
        "T10 basis dan rank {gerak, angin, arus}",
        show(t10::analyze_basis(&state, &t10::T10Input { vectors: triple.clone() }).map(|r| r.0)),
    ));
    out.push(entry(
        "T11 ortonormalisasi {gerak, angin, arus}",
        show(t11::orthonormalize(&state, &t11::T11Input { vectors: triple }).map(|r| r.0)),
    ));
    out.push(entry(
        "T12 matriks sungai x setengah-ukuran",
        show(linear::apply(&i.stream_matrix, i.stream_half_extent)),
    ));
    out.push(entry(
        "T13 nilai dan vektor eigen matriks sungai",
        show(t13::analyze_eigen(&state, &t13::T13Input { matrix: i.stream_matrix }).map(|r| r.0)),
    ));
    out
}
