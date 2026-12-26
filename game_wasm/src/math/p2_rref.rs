use super::errors::MathError;

pub const EPS: f32 = 1e-5;

pub fn check(m: &[Vec<f32>]) -> Result<(usize, usize), MathError> {
    if m.is_empty() || m[0].is_empty() {
        return Err(MathError::EmptyInput);
    }
    let cols = m[0].len();
    if m.iter().any(|r| r.len() != cols) {
        return Err(MathError::InvalidDimension);
    }
    if m.iter().flatten().any(|x| !x.is_finite()) {
        return Err(MathError::NonFiniteValue);
    }
    Ok((m.len(), cols))
}

fn rref(m: &mut Vec<Vec<f32>>) -> Vec<usize> {
    let (rows, cols) = (m.len(), m[0].len());
    let tol = EPS * m.iter().flatten().fold(1.0_f32, |a, x| a.max(x.abs()));
    let (mut pivots, mut r) = (Vec::new(), 0);
    for c in 0..cols {
        if r == rows { break; }
        let p = (r..rows)
            .max_by(|&i, &j| m[i][c].abs().total_cmp(&m[j][c].abs()))
            .unwrap();
        if m[p][c].abs() <= tol { continue; }
        m.swap(r, p);
        let d = m[r][c];
        for x in m[r].iter_mut() { *x /= d; }
        let pivot_row = m[r].clone();
        for i in 0..rows {
            if i != r {
                let f = m[i][c];
                for (x, y) in m[i].iter_mut().zip(&pivot_row) { *x -= f * y; }
            }
        }
        pivots.push(c);
        r += 1;
    }
    pivots
}

/// Returns (particular solution or None, null space basis)
pub fn solve(a: &[Vec<f32>], b: &[f32])
    -> Result<(Option<Vec<f32>>, Vec<Vec<f32>>), MathError>
{
    let (rows, n) = check(a)?;
    if b.len() != rows { return Err(MathError::InvalidDimension); }
    if b.iter().any(|x| !x.is_finite()) { return Err(MathError::NonFiniteValue); }

    let mut m: Vec<Vec<f32>> = a.to_vec();
    for (row, &v) in m.iter_mut().zip(b) { row.push(v); }
    let pivots = rref(&mut m);
    let consistent = !pivots.contains(&n);

    let mut particular = vec![0.0; n];
    for (row, &p) in pivots.iter().enumerate() {
        if p < n { particular[p] = m[row][n]; }
    }

    let mut basis = Vec::new();
    for free in (0..n).filter(|c| !pivots.contains(c)) {
        let mut v = vec![0.0; n];
        v[free] = 1.0;
        for (row, &p) in pivots.iter().enumerate() {
            if p < n { v[p] = -m[row][free]; }
        }
        basis.push(v);
    }
    Ok((consistent.then_some(particular), basis))
}