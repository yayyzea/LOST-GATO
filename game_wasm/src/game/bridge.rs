//! Satu-satunya tempat shell mengimpor modul math. Jika penomoran modul berubah lagi,
//! cukup ubah alias di file ini (dan nama tipe T..Input/T..Output di analysis.rs/river.rs).

pub use crate::math::errors::MathError;
pub use crate::math::t01_pengantar::{displacement, TILE_SIZE};
pub use crate::math::types::*;
pub use crate::math::{
    t01_pengantar as t01, t02_determinan_cramer as t02, t03_invers_matriks as t03,
    t04_spl_nonhomogen as t04, t05_spl_homogen as t05, t06_studi_kasus as t06,
    t07_vektor as vektor, t08_kombinasi_linear as t08, t09_subruang as t09,
    t10_basis_rank as t10, t11_gram_schmidt as t11, t12_transformasi_linear as linear,
    t13_eigen as t13,
};
