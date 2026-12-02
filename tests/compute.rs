use phigpu::compute::{add, dot, matmul, scale, Error, Shape, MAX_WORK};
use phigpu::queue::{Outcome, Queue};

#[test]
fn vector_add_known_answer_and_widening() {
    let mut out = [0; 3];
    add(&[1, -2, i32::MAX], &[3, -4, i32::MAX], &mut out).unwrap();
    assert_eq!(out, [4, -6, 4_294_967_294]);
}

#[test]
fn scalar_multiply_known_answer_and_widening() {
    let mut out = [0; 3];
    scale(&[1, -2, i32::MIN], i32::MIN, &mut out).unwrap();
    assert_eq!(out, [-2_147_483_648, 4_294_967_296, 1_i64 << 62]);
}

#[test]
fn dot_known_answer() {
    assert_eq!(dot(&[1, 2, 3], &[4, -5, 6]), Ok(12));
}

#[test]
fn dot_overflow_rejected() {
    let a = [i32::MIN; 2];
    assert_eq!(dot(&a, &a), Err(Error::Overflow));
}

#[test]
fn dot_exact_cancellation_before_narrowing() {
    let a = [i32::MIN; 3];
    let b = [i32::MIN, i32::MIN, i32::MAX];
    assert_eq!(dot(&a, &b), Ok((1_i64 << 62) + (1_i64 << 31)));
}

#[test]
fn rectangular_matrix_known_answer() {
    let shape = Shape {
        rows: 2,
        inner: 3,
        cols: 2,
    };
    let mut out = [0; 4];
    let a = [1, 2, 3, 4, 5, 6];
    let b = [7, 8, 9, 10, 11, 12];
    matmul(shape, &a, &b, &mut out).unwrap();
    assert_eq!(out, [58, 64, 139, 154]);
    let mut replay = [0; 4];
    matmul(shape, &a, &b, &mut replay).unwrap();
    assert_eq!(out, replay);
}

#[test]
fn matrix_overflow_leaves_all_output_unchanged() {
    let shape = Shape {
        rows: 1,
        inner: 2,
        cols: 2,
    };
    let mut out = [77; 2];
    let a = [i32::MIN; 2];
    let b = [0, i32::MIN, 0, i32::MIN];
    assert_eq!(matmul(shape, &a, &b, &mut out), Err(Error::Overflow));
    assert_eq!(out, [77; 2]);
}

#[test]
fn bad_shapes_leave_output_unchanged() {
    let mut out = [99; 2];
    assert_eq!(add(&[1], &[2], &mut out), Err(Error::InvalidShape));
    assert_eq!(scale(&[1], 2, &mut out), Err(Error::InvalidShape));
    assert_eq!(dot(&[], &[]), Err(Error::InvalidShape));
    assert_eq!(dot(&[1], &[]), Err(Error::InvalidShape));
    let shape = Shape {
        rows: 1,
        inner: 1,
        cols: 1,
    };
    assert_eq!(
        matmul(shape, &[1], &[1], &mut out),
        Err(Error::InvalidShape)
    );
    assert_eq!(out, [99; 2]);
}

#[test]
fn work_budget_bounds_vectors_and_matrix() {
    let a = vec![1; MAX_WORK];
    assert_eq!(dot(&a, &a), Ok(MAX_WORK as i64));
    let oversized = vec![1; MAX_WORK + 1];
    assert_eq!(dot(&oversized, &oversized), Err(Error::WorkLimit));
    let shape = Shape {
        rows: 1,
        inner: MAX_WORK / 2 + 1,
        cols: 1,
    };
    let mut out = [99];
    assert_eq!(matmul(shape, &[], &[], &mut out), Err(Error::WorkLimit));
    assert_eq!(out, [99]);
}

#[test]
fn dimension_overflow_and_zero_rejected() {
    let shape = Shape {
        rows: usize::MAX,
        inner: 2,
        cols: 1,
    };
    let mut out = [99];
    assert_eq!(matmul(shape, &[], &[], &mut out), Err(Error::WorkLimit));
    let zero = Shape { rows: 0, ..shape };
    assert_eq!(matmul(zero, &[], &[], &mut out), Err(Error::InvalidShape));
    assert_eq!(out, [99]);
}

#[test]
fn synthetic_dispatch_reference_completion() {
    let mut q = Queue::<2>::new(1, 4).unwrap();
    let ticket = q.submit(7, 1, 10).unwrap();
    let dispatch = q.dispatch().unwrap().unwrap();
    assert_eq!(dispatch.work, 1);
    assert_eq!(dispatch.owner, 7);
    let answer = dot(&[3, 6, 9], &[1, 2, 3]).unwrap();
    assert_eq!(answer, 42);
    q.finish(dispatch.ticket, true).unwrap();
    assert_eq!(q.reap(7, ticket), Ok(Outcome::Complete));
}
