pub mod errors;
pub mod types;
mod p2_rref;
pub mod t01_pengantar;
pub mod t02_determinan_cramer;
pub mod t03_invers_matriks;
pub mod t04_spl_nonhomogen;
pub mod t05_spl_homogen;
pub mod t06_studi_kasus;
pub mod t07_vektor;
pub mod t08_kombinasi_linear;
pub mod t09_subruang;
pub mod t10_basis_rank;
pub mod t11_gram_schmidt;
pub mod t12_transformasi_linear;
pub mod t13_eigen;

#[cfg(test)]
#[path = "tests/p1_integrasi_test.rs"]
mod p1_integrasi;
