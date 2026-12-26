#[derive(Debug, PartialEq)]
pub enum MathError {
    EmptyInput,
    InvalidDimension,
    NonFiniteValue,
    InvalidValue,
    Singular,
    ZeroVector,
    ComplexEigenvalues,
}