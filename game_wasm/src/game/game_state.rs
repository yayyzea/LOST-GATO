use crate::math::{
    t04_spl_nonhomogen::T04Output,
    t05_spl_homogen::T05Output,
    t08_kombinasi_linear::T08Output,
    t09_subruang::T09Output,
    t10_basis_rank::T10Output,
    t11_gram_schmidt::T11Output,
    t13_eigen::T13Output,
    types::Vector2,
};

#[derive(Clone, Default)]
pub struct GameState {
    pub movement_speed: f32,
    pub current_vector: Vector2,
    pub spl_result: Option<T04Output>,
    pub homogeneous_result: Option<T05Output>,
    pub combination_result: Option<T08Output>,
    pub movement_space_result: Option<T09Output>,
    pub basis_result: Option<T10Output>,
    pub orthonormal_basis: Option<T11Output>,
    pub eigen_result: Option<T13Output>,
}