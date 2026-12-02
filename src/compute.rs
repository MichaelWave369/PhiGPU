//! Bounded CPU reference arithmetic. No GPU instructions or device access.

pub const MAX_WORK: usize = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidShape,
    WorkLimit,
    Overflow,
}

fn budget(work: usize) -> Result<(), Error> {
    if work == 0 {
        return Err(Error::InvalidShape);
    }
    if work > MAX_WORK {
        return Err(Error::WorkLimit);
    }
    Ok(())
}

fn product(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_mul(b).ok_or(Error::WorkLimit)
}

/// Exact i32 addition widened to i64. Output is unchanged on error.
pub fn add(a: &[i32], b: &[i32], out: &mut [i64]) -> Result<(), Error> {
    if a.len() != b.len() || a.len() != out.len() {
        return Err(Error::InvalidShape);
    }
    budget(a.len())?;
    for ((x, y), dst) in a.iter().zip(b).zip(out) {
        *dst = i64::from(*x) + i64::from(*y);
    }
    Ok(())
}

/// Exact i32 multiplication widened to i64.
pub fn scale(a: &[i32], scalar: i32, out: &mut [i64]) -> Result<(), Error> {
    if a.len() != out.len() {
        return Err(Error::InvalidShape);
    }
    budget(a.len())?;
    for (x, dst) in a.iter().zip(out) {
        *dst = i64::from(*x) * i64::from(scalar);
    }
    Ok(())
}

/// Exact accumulation in i128, followed by checked narrowing to i64.
/// MAX_WORK bounds the worst-case magnitude below i128::MAX.
pub fn dot(a: &[i32], b: &[i32]) -> Result<i64, Error> {
    if a.len() != b.len() {
        return Err(Error::InvalidShape);
    }
    budget(a.len())?;
    let sum: i128 = a
        .iter()
        .zip(b)
        .map(|(x, y)| i128::from(*x) * i128::from(*y))
        .sum();
    i64::try_from(sum).map_err(|_| Error::Overflow)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub rows: usize,
    pub inner: usize,
    pub cols: usize,
}

fn cell(shape: Shape, a: &[i32], b: &[i32], index: usize) -> Result<i64, Error> {
    let row = index / shape.cols;
    let col = index % shape.cols;
    let mut sum = 0_i128;
    for k in 0..shape.inner {
        sum += i128::from(a[row * shape.inner + k]) * i128::from(b[k * shape.cols + col]);
    }
    i64::try_from(sum).map_err(|_| Error::Overflow)
}

/// Row-major (rows x inner) times (inner x cols).
/// Two passes ensure output is unchanged on any validation/arithmetic error.
/// The work budget counts both passes, including validation of results.
pub fn matmul(shape: Shape, a: &[i32], b: &[i32], out: &mut [i64]) -> Result<(), Error> {
    if shape.rows == 0 || shape.inner == 0 || shape.cols == 0 {
        return Err(Error::InvalidShape);
    }
    let left = product(shape.rows, shape.inner)?;
    let right = product(shape.inner, shape.cols)?;
    let output = product(shape.rows, shape.cols)?;
    let work = product(product(output, shape.inner)?, 2)?;
    budget(work)?;
    if a.len() != left || b.len() != right || out.len() != output {
        return Err(Error::InvalidShape);
    }
    for index in 0..output {
        cell(shape, a, b, index)?;
    }
    // The inputs are immutable, so the second pass has identical results.
    for (index, dst) in out.iter_mut().enumerate() {
        *dst = cell(shape, a, b, index)?;
    }
    Ok(())
}
