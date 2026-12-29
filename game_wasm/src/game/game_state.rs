use crate::math::{
    t04_spl_nonhomogen::T04Output,
    t05_spl_homogen::T05Output,
    t08_kombinasi_linear::T09Output,
    t09_subruang::T10Output,
    t10_basis_rank::T11Output,
    t11_gram_schmidt::T12Output,
    t13_eigen::T14Output,
    types::Vector2,
};

#[derive(Clone, Default)]
pub struct GameState {
    pub movement_speed: f32,
    pub current_vector: Vector2,
    pub spl_result: Option<T04Output>,
    pub homogeneous_result: Option<T05Output>,
    pub combination_result: Option<T09Output>,
    pub movement_space_result: Option<T10Output>,
    pub basis_result: Option<T11Output>,
    pub orthonormal_basis: Option<T12Output>,
    pub eigen_result: Option<T14Output>,
}