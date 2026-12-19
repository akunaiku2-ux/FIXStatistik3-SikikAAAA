//! Integration tests for `general.crosstabs.association_cramers_v`.
//!
//! Engine outputs are verified against two independent computations:
//! values baked from the exact-arithmetic Python oracle
//! (`oracle/crosstabs_oracle.py`, `out.json`) and a Pearson chi-square
//! recomputed from the observed table inside this test, which pins the
//! algebraic definitions V = sqrt(chi2 / (n min(r-1, c-1))) and
//! phi = sqrt(chi2 / n). Bergsma's bias correction (2013) is checked
//! for its invariants: 0 <= corrected <= V <= 1, phi = V on 2 x 2,
//! the clip to zero and the undefined case r = n. Four synthetic DGP
//! scenarios live under
//! `tests/synthetic_data/general/crosstabs/association_cramers_v/`
//! (independent 2 x 2, associated 3 x 3 with missingness, weak 2 x 3,
//! and edge cases: small n, constant row, all-missing, all-distinct
//! rows), with seeds 0x5001..=0x5004.

#[path = "../../common/realistic_dgp.rs"]
mod realistic_dgp;

use realistic_dgp::{read_csv, read_ground_truth, Json};
use stat_methods::general::crosstabs::association_chi_square::ChiSquareError;
use stat_methods::general::crosstabs::association_cramers_v::association_cramers_v;

/// Independent Pearson chi-square recomputed from the observed table:
/// E_ij = row_i * col_j / n, chi2 = sum (O - E)^2 / E.
fn pearson_chi2(observed: &[Vec<u64>]) -> f64 {
    let row_totals: Vec<u64> =
        observed.iter().map(|r| r.iter().sum()).collect();
    let col_totals: Vec<u64> = (0..observed[0].len())
        .map(|j| observed.iter().map(|r| r[j]).sum())
        .collect();
    let n: u64 = row_totals.iter().sum();
    let mut chi2 = 0.0;
    for (i, row) in observed.iter().enumerate() {
        for (j, &o) in row.iter().enumerate() {
            let e = row_totals[i] as f64 * col_totals[j] as f64 / n as f64;
            let d = o as f64 - e;
            chi2 += d * d / e;
        }
    }
    chi2
}

fn data_dir() -> std::path::PathBuf {
    let mut dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    dir.push("tests/synthetic_data/general/crosstabs/association_cramers_v");
    dir
}

fn column(file: &str, wanted: &str) -> Vec<Option<f64>> {
    let (headers, cols) = read_csv(&data_dir().join(file));
    let idx = headers
        .iter()
        .position(|h| h == wanted)
        .unwrap_or_else(|| panic!("column {wanted} missing in {file}"));
    cols[idx].clone()
}

fn truth<'a>(json: &'a Json, key: &str) -> &'a Json {
    json.get("truth").get(key)
}

/// Scale-aware absolute comparison: 1e-9 relative on |expected| (or
/// 1e-9 absolute near zero).
fn assert_rel(actual: f64, expected: f64, tol: f64) {
    let diff = (actual - expected).abs();
    let tol = tol * expected.abs().max(1.0);
    assert!(
        diff <= tol,
        "actual={actual:.17e} expected={expected:.17e} diff={diff:.3e} tol={tol:.3e}"
    );
}

#[test]
fn scenario1_independent_2x2_baseline() {
    let rows = column("scenario1_independent_2x2.csv", "row_var");
    let cols = column("scenario1_independent_2x2.csv", "col_var");
    let out = association_cramers_v(&rows, &cols).expect("2 x 2 baseline");
    let gt = read_ground_truth(
        &data_dir().join("scenario1_independent_2x2_ground_truth.json"),
    );
    assert!(truth(&gt, "independent").as_bool());
    assert_eq!(gt.get("n_rows").as_usize(), 700);
    assert_eq!(out.n_valid, 700);
    assert_eq!(out.n_missing, 0);
    assert!(out.warnings.is_empty());
    assert_eq!(out.row_values, [1.0, 2.0]);
    assert_eq!(out.col_values, [1.0, 2.0]);
    assert_eq!(out.observed, [[235, 171], [153, 141]]);
    assert_eq!(out.row_totals, [406, 294]);
    assert_eq!(out.col_totals, [388, 312]);
    // near-independence: association strength near zero
    let phi = out.phi.expect("phi present");
    let v = out.cramers_v.expect("V present");
    let corrected = out.cramers_v_corrected.expect("corrected V present");
    assert_rel(phi, 0.057_999_938_977_596_71, 1e-9);
    assert_rel(v, 0.057_999_938_977_596_71, 1e-9);
    assert_rel(corrected, 0.044_001_677_684_576_81, 1e-9);
    // 2 x 2 identity: phi == V (both sqrt(chi2 / n))
    assert_eq!(phi, v);
    // the correction only shrinks a positively biased estimate
    assert!(corrected < v);
    assert!(corrected > 0.0);
    // independent recomputation: V^2 * n * min_dim == chi2
    let chi2 = pearson_chi2(&out.observed);
    assert_rel(v * v * 700.0, chi2, 1e-9);
    assert!(v >= 0.0 && v <= 1.0);
    assert!(corrected >= 0.0 && corrected <= 1.0);
    assert_eq!(out.cells_below_5, 0);
    assert_eq!(out.pct_cells_below_5, 0.0);
    assert!(out.cochran_ok);
    assert_rel(out.min_expected, 131.04, 1e-12);
}

#[test]
fn scenario2_associated_3x3_with_missing() {
    let rows = column("scenario2_associated_3x3.csv", "row_var");
    let cols = column("scenario2_associated_3x3.csv", "col_var");
    let out = association_cramers_v(&rows, &cols).expect("3 x 3 table");
    assert_eq!(out.n_valid, 837);
    assert_eq!(out.n_missing, 63);
    assert_eq!(out.warnings, ["63 missing value(s) excluded"]);
    assert_eq!(out.row_values, [1.0, 2.0, 3.0]);
    assert_eq!(out.col_values, [10.0, 11.0, 12.0]);
    assert_eq!(
        out.observed,
        [[245, 60, 33], [44, 186, 57], [24, 63, 125]]
    );
    assert_eq!(out.row_totals, [338, 287, 212]);
    assert_eq!(out.col_totals, [313, 309, 215]);
    let phi = out.phi.expect("phi present");
    let v = out.cramers_v.expect("V present");
    let corrected = out.cramers_v_corrected.expect("corrected V present");
    assert_rel(phi, 0.702_294_042_172_145_2, 1e-9);
    assert_rel(v, 0.496_596_879_606_835_0, 1e-9);
    assert_rel(corrected, 0.494_774_460_230_841_7, 1e-9);
    // on r x c > 2 x 2 the unnormalised phi is sqrt(min_dim) times V
    assert!(phi > v);
    assert!(corrected < v);
    let chi2 = pearson_chi2(&out.observed);
    assert_rel(v * v * 837.0 * 2.0, chi2, 1e-9);
    assert_rel(phi * phi * 837.0, chi2, 1e-9);
    // Bergsma: phi~^2 = max(0, chi2/n - (r-1)(c-1)/(n-1)) divided by
    // min(r~ - 1, c~ - 1) with r~ = r - (r-1)^2/(n-1)
    let bias = 4.0 / 836.0;
    let phi2_tilde = (chi2 / 837.0 - bias).max(0.0);
    let shrunk = 2.0 - 4.0 / 836.0;
    assert_rel(corrected * corrected, phi2_tilde / shrunk, 1e-9);
    assert_eq!(out.cells_below_5, 0);
    assert_rel(out.min_expected, 54.456_391_875_746_72, 1e-12);
}

#[test]
fn scenario3_weak_association_2x3() {
    let rows = column("scenario3_weak_2x3.csv", "row_var");
    let cols = column("scenario3_weak_2x3.csv", "col_var");
    let out = association_cramers_v(&rows, &cols).expect("weak 2 x 3");
    assert_eq!(out.n_valid, 580);
    assert_eq!(out.n_missing, 20);
    assert_eq!(out.warnings, ["20 missing value(s) excluded"]);
    assert_eq!(out.row_values, [1.0, 2.0]);
    assert_eq!(out.col_values, [1.0, 2.0, 3.0]);
    assert_eq!(out.observed, [[157, 90, 35], [167, 83, 48]]);
    assert_eq!(out.row_totals, [282, 298]);
    assert_eq!(out.col_totals, [324, 173, 83]);
    let phi = out.phi.expect("phi present");
    let v = out.cramers_v.expect("V present");
    let corrected = out.cramers_v_corrected.expect("corrected V present");
    // weak association: V stays small and the correction is large
    // relative to V but stays positive (no clip at this n)
    assert_rel(v, 0.061_424_323_196_044_74, 1e-9);
    assert_eq!(phi, v); // min_dim = 1 with two row categories
    assert_rel(corrected, 0.017_868_056_929_375_95, 1e-9);
    assert!(corrected > 0.0 && corrected < v);
    let chi2 = pearson_chi2(&out.observed);
    assert_rel(v * v * 580.0, chi2, 1e-9);
}

#[test]
fn scenario4_edge_cases() {
    // 4a — small n = 42 3 x 3 with missingness: sampling noise
    // dominates, so the bias correction clips to exactly zero while
    // phi and V stay positive; sparse-cell warnings fire.
    {
        let rows = column("scenario4a_small_3x3.csv", "row_var");
        let cols = column("scenario4a_small_3x3.csv", "col_var");
        let out = association_cramers_v(&rows, &cols).expect("small 3 x 3");
        assert_eq!(out.n_valid, 42);
        assert_eq!(out.n_missing, 8);
        assert_eq!(
            out.warnings,
            [
                "8 missing value(s) excluded",
                "expected counts below 5 in 5 of 9 cells (55.6%, limit 20%)",
            ]
        );
        assert_eq!(out.observed, [[6, 8, 2], [4, 5, 5], [4, 5, 3]]);
        let phi = out.phi.expect("phi present");
        let v = out.cramers_v.expect("V present");
        let corrected = out.cramers_v_corrected.expect("corrected V present");
        assert_rel(phi, 0.230_923_742_292_442_03, 1e-9);
        assert_rel(v, 0.163_287_744_111_960_5, 1e-9);
        assert_eq!(corrected, 0.0); // Bergsma clip fires: bias > phi^2
        assert!(!out.cochran_ok);
        assert_eq!(out.cells_below_5, 5);
        assert_rel(out.min_expected, 2.857_142_857_142_857, 1e-12);
    }

    // 4b — constant row variable (df = 0): every measure is omitted.
    {
        let rows = column("scenario4b_constant_row.csv", "row_var");
        let cols = column("scenario4b_constant_row.csv", "col_var");
        let out = association_cramers_v(&rows, &cols).expect("degenerate");
        assert_eq!(out.n_valid, 200);
        assert_eq!(out.n_missing, 0);
        assert_eq!(out.row_values, [1.0]);
        assert_eq!(out.col_values, [1.0, 2.0, 3.0]);
        assert!(out.phi.is_none());
        assert!(out.cramers_v.is_none());
        assert!(out.cramers_v_corrected.is_none());
        // expected counts still exist: E = [50, 85, 65]
        assert_eq!(out.min_expected, 50.0);
        assert_eq!(out.cells_below_5, 0);
        assert_eq!(
            out.warnings,
            ["Cramér's V requires at least two categories in both \
            variables; measures omitted"]
        );
    }

    // 4c — all-missing pair: hard error.
    {
        let rows = column("scenario4c_all_missing.csv", "row_var");
        let cols = column("scenario4c_all_missing.csv", "col_var");
        let err = association_cramers_v(&rows, &cols)
            .expect_err("all-missing pair must error");
        assert!(matches!(err, ChiSquareError::NoValidCases));
        assert_eq!(
            err.to_string(),
            "no valid cases with both variables present"
        );
    }

    // 4d — one row category per case (r = n): Bergsma's shrunk
    // dimension min(r~, c~) - 1 is not positive, so only the raw
    // measures are defined and the corrected value is omitted with an
    // explicit warning.
    {
        let rows = column("scenario4d_all_distinct_rows.csv", "row_var");
        let cols = column("scenario4d_all_distinct_rows.csv", "col_var");
        let out = association_cramers_v(&rows, &cols).expect("r = n");
        assert_eq!(out.n_valid, 30);
        assert_eq!(out.n_missing, 0);
        assert_eq!(out.row_values.len(), 30);
        assert_eq!(out.row_values[0], 1.0);
        assert_eq!(out.row_values[29], 30.0);
        let v = out.cramers_v.expect("V present");
        let phi = out.phi.expect("phi present");
        // every case alone in its row category: chi2 = n exactly, so
        // phi = V = 1 (up to the last bit of the summation)
        assert_rel(v, 1.0, 1e-9);
        assert_rel(phi, 1.0, 1e-9);
        assert!(out.cramers_v_corrected.is_none());
        assert_eq!(
            out.warnings,
            [
                "expected counts below 5 in 60 of 60 cells (100.0%, \
                limit 20%)",
                "minimum expected count 0.37 is below 1",
                "bias-corrected Cramér's V is undefined when a variable \
                has one category per case; corrected value omitted",
            ]
        );
    }
}

#[test]
fn anchor_perfect_diagonal_2x2() {
    // [[2, 0], [0, 2]]: chi2 = 4, n = 4 -> phi = V = corrected V = 1
    let rows = vec![Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
    let cols = vec![Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
    let out = association_cramers_v(&rows, &cols).expect("perfect table");
    assert_eq!(out.n_valid, 4);
    assert_eq!(out.observed, [[2, 0], [0, 2]]);
    assert_eq!(out.phi, Some(1.0));
    assert_eq!(out.cramers_v, Some(1.0));
    // Bergsma's correction is 1 under perfect association by
    // construction (and the clamp absorbs fp overshoot)
    assert_eq!(out.cramers_v_corrected, Some(1.0));
    // every expected count is exactly 1 on this table, so Cochran's
    // rule is violated and the sparse-cell warning is the only one
    assert_eq!(
        out.warnings,
        ["expected counts below 5 in 4 of 4 cells (100.0%, limit 20%)"]
    );
    assert!(!out.cochran_ok);
    assert_eq!(out.cells_below_5, 4);
    assert_eq!(out.min_expected, 1.0);
}

#[test]
fn anchor_worked_2x2_30_10_10_60() {
    // [[30, 10], [10, 60]]: n = 110, chi2 = 31790/784 (about 40.5485)
    let rows = vec![Some(1.0); 40]
        .into_iter()
        .chain(vec![Some(2.0); 70])
        .collect::<Vec<_>>();
    let cols = vec![Some(1.0); 30]
        .into_iter()
        .chain(vec![Some(2.0); 10])
        .chain(vec![Some(1.0); 10])
        .chain(vec![Some(2.0); 60])
        .collect::<Vec<_>>();
    let out = association_cramers_v(&rows, &cols).expect("worked table");
    assert_eq!(out.n_valid, 110);
    assert_eq!(out.observed, [[30, 10], [10, 60]]);
    let phi = out.phi.expect("phi present");
    let v = out.cramers_v.expect("V present");
    let corrected = out.cramers_v_corrected.expect("corrected V present");
    assert_eq!(phi, v); // 2 x 2
    assert_rel(phi, 0.607_142_857_142_857_1, 1e-9);
    assert_rel(corrected, 0.602_309_190_154_207_8, 1e-9);
    assert!(corrected < v);
    // exact identity against the independently recomputed chi-square:
    // V = sqrt(chi2 / n)
    let chi2 = pearson_chi2(&out.observed);
    assert_rel(v * v * 110.0, chi2, 1e-9);
    assert_rel(chi2, 40.548_469_387_755_1, 1e-9);
}

#[test]
fn anchor_exact_independence_clips_to_zero() {
    // [[5, 5], [5, 5]]: chi2 = 0 -> phi = V = 0 and the correction
    // clips to exactly zero
    let rows = vec![Some(1.0); 10]
        .into_iter()
        .chain(vec![Some(2.0); 10])
        .collect::<Vec<_>>();
    let cols: Vec<Option<f64>> =
        (0..20).map(|i| Some((i % 2) as f64 + 1.0)).collect();
    let out = association_cramers_v(&rows, &cols).expect("independence");
    assert_eq!(out.observed, [[5, 5], [5, 5]]);
    assert_eq!(out.phi, Some(0.0));
    assert_eq!(out.cramers_v, Some(0.0));
    assert_eq!(out.cramers_v_corrected, Some(0.0));
}

#[test]
fn range_and_order_invariants() {
    // phi >= V >= corrected >= 0 and V <= 1 on every scenario table
    for name in [
        "scenario1_independent_2x2",
        "scenario2_associated_3x3",
        "scenario3_weak_2x3",
        "scenario4a_small_3x3",
        "scenario4b_constant_row",
        "scenario4c_all_missing",
        "scenario4d_all_distinct_rows",
    ] {
        let rows = column(&format!("{name}.csv"), "row_var");
        let cols = column(&format!("{name}.csv"), "col_var");
        let Ok(out) = association_cramers_v(&rows, &cols) else {
            // only the all-missing scenario may fail
            assert_eq!(name, "scenario4c_all_missing");
            continue;
        };
        let (Some(phi), Some(v)) = (out.phi, out.cramers_v) else {
            // degenerate: only None is allowed
            assert!(out.phi.is_none() && out.cramers_v.is_none());
            assert!(out.cramers_v_corrected.is_none());
            continue;
        };
        assert!(phi.is_finite() && v.is_finite());
        assert!(phi + 1e-12 >= v, "{name}: phi {phi} < V {v}");
        assert!((0.0..=1.0).contains(&v), "{name}: V {v} out of range");
        if let Some(c) = out.cramers_v_corrected {
            assert!(c.is_finite());
            assert!(
                c + 1e-12 >= 0.0 && c <= v + 1e-12,
                "{name}: corrected {c} outside [0, V {v}]"
            );
        }
    }
}

#[test]
fn errors_and_display() {
    let rows = vec![Some(1.0), Some(2.0)];
    let cols = vec![Some(1.0)];
    let err = association_cramers_v(&rows, &cols)
        .expect_err("length mismatch must error");
    assert!(matches!(
        err,
        ChiSquareError::LengthMismatch { row: 2, col: 1 }
    ));
    assert_eq!(
        err.to_string(),
        "row variable has 2 cases but column variable has 1"
    );

    let rows = vec![Some(1.0), Some(f64::NAN)];
    let cols = vec![Some(1.0), Some(2.0)];
    let err = association_cramers_v(&rows, &cols)
        .expect_err("NaN must error");
    assert!(matches!(err, ChiSquareError::InvalidValue(1)));
    assert_eq!(err.to_string(), "non-finite value at case index 1");

    let rows: Vec<Option<f64>> = vec![];
    let cols: Vec<Option<f64>> = vec![];
    let err = association_cramers_v(&rows, &cols)
        .expect_err("no cases must error");
    assert!(matches!(err, ChiSquareError::NoValidCases));
    assert_eq!(
            err.to_string(),
            "no valid cases with both variables present"
        );

    // Error trait is implemented (std::error::Error bound)
    let e: &dyn std::error::Error = &ChiSquareError::NoValidCases;
    assert_eq!(e.to_string(), "no valid cases with both variables present");
}

#[test]
fn margin_bookkeeping_is_consistent() {
    // row/col totals and the observed matrix must agree on every
    // scenario with valid cases
    for name in [
        "scenario1_independent_2x2",
        "scenario2_associated_3x3",
        "scenario3_weak_2x3",
        "scenario4a_small_3x3",
        "scenario4d_all_distinct_rows",
    ] {
        let rows = column(&format!("{name}.csv"), "row_var");
        let cols = column(&format!("{name}.csv"), "col_var");
        let out = association_cramers_v(&rows, &cols).expect("valid cases");
        let row_sums: Vec<u64> =
            out.observed.iter().map(|r| r.iter().sum()).collect();
        let col_sums: Vec<u64> = (0..out.observed[0].len())
            .map(|j| out.observed.iter().map(|r| r[j]).sum())
            .collect();
        assert_eq!(row_sums, out.row_totals, "{name}: row margins");
        assert_eq!(col_sums, out.col_totals, "{name}: col margins");
        let n: u64 = out.row_totals.iter().sum();
        assert_eq!(n as usize, out.n_valid, "{name}: n_valid");
        assert_eq!(out.row_values.len(), out.observed.len());
        assert_eq!(out.col_values.len(), out.observed[0].len());
        // no NaN/Inf anywhere; phi is unbounded by SPSS convention
        // on tables larger than 2 x 2, V and the corrected value
        // carry the [0, 1] promise
        for v in [out.phi, out.cramers_v, out.cramers_v_corrected]
            .into_iter()
            .flatten()
        {
            assert!(v.is_finite());
        }
        for v in [out.cramers_v, out.cramers_v_corrected]
            .into_iter()
            .flatten()
        {
            assert!((0.0..=1.0).contains(&v));
        }
    }
}
