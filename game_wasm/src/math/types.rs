#[derive(Debug, Clone, Default)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Matrix {
    pub data: Vec<Vec<f32>>,
}