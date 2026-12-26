use crate::math::{
    t04_spl_nonhomogen::T04Output, t05_spl_homogen::T05Output,
    t09_kombinasi_linear::T09Output, t10_subruang::T10Output,
    t12_gram_schmidt::T12Output, types::Vector2,
};

#[derive(Clone, Default)]
pub struct GameState {
    pub movement_speed: f32,
    pub current_vector: Vector2,
    pub spl_result: Option<T04Output>,
    pub homogeneous_result: Option<T05Output>,
    pub combination_result: Option<T09Output>,
    pub movement_space_result: Option<T10Output>,
    pub orthonormal_basis: Option<T12Output>,
}