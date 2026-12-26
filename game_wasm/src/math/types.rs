/// Toleransi numerik bersama untuk seluruh modul T01-T14.
pub const EPS: f32 = 1e-5;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}
pub type V2 = Vector2;

impl Vector2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub type V3 = Vector3;

impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// Matriks 2 x 2, disimpan per baris: data[baris][kolom].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Matrix2 {
    pub data: [[f32; 2]; 2],
}
pub type M2 = Matrix2;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Matrix {
    pub data: Vec<Vec<f32>>,
}
pub type M = Matrix;