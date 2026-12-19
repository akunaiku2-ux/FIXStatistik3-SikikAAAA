//! Residual and identity tests for the Householder QR least-squares path.

use stat_linalg::{lstsq, qr_decompose, QrError};

fn mat(rows: &[&[f64]]) -> Vec<Vec<f64>> {
    rows.iter().map(|r| r.to_vec()).collect()
}

fn matvec(a: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    a.iter()
        .map(|row| row.iter().zip(x).map(|(ai, xi)| ai * xi).sum())
        .collect()
}

fn max_abs_diff(xs: &[f64], ys: &[f64]) -> f64 {
    xs.iter().zip(ys).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
}

#[test]
fn lstsq_recovers_exact_solution() {
    // Full-rank system with exact solution x = [1, -2, 0.5].
    let a = mat(&[
        &[1.0, 2.0, -1.0],
        &[3.0, -1.0, 2.0],
        &[0.5, 4.0, 1.0],
        &[2.0, 0.0, 3.0],
    ]);
    let x_true = [1.0, -2.0, 0.5];
    let b = matvec(&a, &x_true);
    let x = lstsq(&a, &b).expect("full-rank system solves");
    assert!(
        max_abs_diff(&x, &x_true) < 1e-12,
        "recovered {x:?}, want {x_true:?}"
    );
}

#[test]
fn lstsq_residual_is_orthogonal_to_column_space() {
    // Overdetermined, inconsistent system: normal-equation residual must be
    // ~0 (this is the property Householder QR preserves without forming A^T A).
    let a = mat(&[&[1.0, 0.0], &[1.0, 1.0], &[1.0, 2.0], &[1.0, 3.0]]);
    let b = [1.0, 2.5, 2.8, 4.4];
    let x = lstsq(&a, &b).expect("solves");
    let fitted = matvec(&a, &x);
    let resid: Vec<f64> = b.iter().zip(&fitted).map(|(bi, fi)| bi - fi).collect();
    for j in 0..a[0].len() {
        let dot: f64 = a
            .iter()
            .zip(&resid)
            .map(|(row, r)| row[j] * r)
            .sum();
        assert!(dot.abs() < 1e-12, "column {j} residual dot = {dot}");
    }
}

#[test]
fn qr_rank_detects_collinear_columns() {
    // Third column = first + second: rank 2 of 3.
    let a = mat(&[
        &[1.0, 0.0, 1.0],
        &[0.0, 1.0, 1.0],
        &[2.0, 3.0, 5.0],
        &[1.0, -1.0, 0.0],
    ]);
    let f = qr_decompose(&a).expect("factorizes");
    assert_eq!(f.rank(), 2);
    let b = [1.0, 2.0, 3.0, 4.0];
    match lstsq(&a, &b) {
        Err(QrError::RankDeficient { rank, cols }) => {
            assert_eq!((rank, cols), (2, 3));
        }
        other => panic!("expected RankDeficient, got {other:?}"),
    }
}

#[test]
fn lstsq_rejects_underdetermined_and_empty() {
    let wide = mat(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]]);
    match lstsq(&wide, &[1.0, 2.0]) {
        Err(QrError::Underdetermined { rows, cols }) => assert_eq!((rows, cols), (2, 3)),
        other => panic!("expected Underdetermined, got {other:?}"),
    }
    assert!(matches!(
        qr_decompose(&[]),
        Err(QrError::Empty)
    ));
}

#[test]
fn proptest_lstsq_meets_normal_equations_on_well_conditioned_systems() {
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn residual_normal_equations_near_zero(
            entries in prop::collection::vec(-5.0f64..5.0, 48),
            noise in prop::collection::vec(-1.0f64..1.0, 12),
        ) {
            // 12x4 system: columns [1, t, t^2, t^3] plus a seeded perturbation
            // keeps it well conditioned while exercising generic entries.
            let mut a = Vec::with_capacity(12);
            for i in 0..12 {
                let t = (i as f64 - 5.5) / 5.5;
                let p = &entries[i * 4..i * 4 + 4];
                a.push(vec![
                    1.0 + 1e-3 * p[0],
                    t + 1e-3 * p[1],
                    t * t + 1e-3 * p[2],
                    t * t * t + 1e-3 * p[3],
                ]);
            }
            let b: Vec<f64> = (0..12).map(|i| (i as f64) * 0.5 + noise[i]).collect();
            let x = lstsq(&a, &b).expect("well-conditioned system solves");
            prop_assert!(x.iter().all(|v| v.is_finite()));
            let fitted = matvec(&a, &x);
            let resid: Vec<f64> = b.iter().zip(&fitted).map(|(bi, fi)| bi - fi).collect();
            for j in 0..4 {
                let dot: f64 = a.iter().zip(&resid).map(|(row, r)| row[j] * r).sum();
                prop_assert!(dot.abs() < 1e-9, "column {j} dot {dot}");
            }
        }
    }
}
