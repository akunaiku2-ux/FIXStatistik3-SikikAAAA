//! Integration tests for `general.crosstabs.association_contingency`.
//!
//! Pearson's contingency coefficient C = sqrt(chi2 / (chi2 + n)) and
//! its shape ceiling C_max = sqrt((k - 1) / k), k = min(r, c), are
//! verified against values baked from the exact-arithmetic Python
//! oracle (`oracle/crosstabs_oracle.py`, `out.json`) plus a chi-square
//! recomputed from the observed table inside this test, which pins the
//! algebraic definition and the exact V <-> C identity. The Sakoda
//! (1977) adjustment C / C_max stays on [0, 1]. Four synthetic DGP
//! scenarios live under
//! `tests/synthetic_data/general/crosstabs/association_contingency/`
//! (independent 2 x 2, associated 4 x 4, moderate 2 x 3, and edge
//! cases: small n, constant column, all-missing), seeds 0x6001..=0x6004.

#[path = "../../common/realistic_dgp.rs"]
mod realistic_dgp;

use realistic_dgp::{read_csv, read_ground_truth, Json};
use stat_methods::general::crosstabs::association_chi_square::ChiSquareError;
use stat_methods::general::crosstabs::association_contingency::association_contingency;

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
    dir.push("tests/synthetic_data/general/crosstabs/association_contingency");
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
    let out = association_contingency(&rows, &cols).expect("2 x 2 baseline");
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
    assert_eq!(out.observed, [[211, 168], [168, 153]]);
    assert_eq!(out.row_totals, [379, 321]);
    assert_eq!(out.col_totals, [379, 321]);
    let c = out.coefficient.expect("coefficient present");
    let c_max = out.coefficient_max.expect("ceiling present");
    let c_adj = out.coefficient_adjusted.expect("adjusted present");
    assert_rel(c, 0.033_345_192_444_020_9, 1e-9);
    assert_eq!(c_max, 0.5f64.sqrt()); // k = 2
    assert_rel(c_adj, 0.047_157_223_394_275_2, 1e-9);
    // near-independence: C well below the ceiling, adjustment small
    assert!(c < c_max);
    assert!(c_adj > c); // dividing by sqrt(1/2) raises the value
    assert!(c_adj < 1.0);
    // algebraic definition against the independently recomputed
    // chi-square: C = sqrt(chi2 / (chi2 + n))
    let chi2 = pearson_chi2(&out.observed);
    assert_rel(c, (chi2 / (chi2 + 700.0)).sqrt(), 1e-9);
    assert_eq!(out.cells_below_5, 0);
    assert!(out.cochran_ok);
    assert_rel(out.min_expected, 147.201_428_571_428_58, 1e-12);
}

#[test]
fn scenario2_associated_4x4_with_missing() {
    let rows = column("scenario2_associated_4x4.csv", "row_var");
    let cols = column("scenario2_associated_4x4.csv", "col_var");
    let out = association_contingency(&rows, &cols).expect("4 x 4 table");
    assert_eq!(out.n_valid, 962);
    assert_eq!(out.n_missing, 38);
    assert_eq!(out.warnings, ["38 missing value(s) excluded"]);
    assert_eq!(out.row_values, [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(out.col_values, [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(
        out.observed,
        [
            [179, 50, 27, 4],
            [34, 135, 40, 29],
            [35, 47, 135, 40],
            [10, 28, 45, 124],
        ]
    );
    assert_eq!(out.row_totals, [260, 238, 257, 207]);
    assert_eq!(out.col_totals, [258, 260, 247, 197]);
    let c = out.coefficient.expect("coefficient present");
    let c_max = out.coefficient_max.expect("ceiling present");
    let c_adj = out.coefficient_adjusted.expect("adjusted present");
    assert_rel(c, 0.638_461_603_549_711_8, 1e-9);
    assert_eq!(c_max, 0.75f64.sqrt()); // k = 4: sqrt(3/4)
    assert_rel(c_adj, 0.737_231_957_353_332_6, 1e-9);
    // strong association: C close to (but below) the 4 x 4 ceiling
    assert!(c < c_max);
    assert!(c_adj > c);
    let chi2 = pearson_chi2(&out.observed);
    assert_rel(c, (chi2 / (chi2 + 962.0)).sqrt(), 1e-9);
    assert_eq!(out.cells_below_5, 0);
    assert_rel(out.min_expected, 42.389_812_889_812_89, 1e-12);
}

#[test]
fn scenario3_moderate_2x3() {
    let rows = column("scenario3_moderate_2x3.csv", "row_var");
    let cols = column("scenario3_moderate_2x3.csv", "col_var");
    let out = association_contingency(&rows, &cols).expect("moderate 2 x 3");
    assert_eq!(out.n_valid, 600);
    assert_eq!(out.n_missing, 0);
    assert!(out.warnings.is_empty());
    assert_eq!(out.row_values, [1.0, 2.0]);
    assert_eq!(out.col_values, [1.0, 2.0, 3.0]);
    assert_eq!(out.observed, [[192, 75, 32], [102, 126, 73]]);
    assert_eq!(out.row_totals, [299, 301]);
    assert_eq!(out.col_totals, [294, 201, 105]);
    let c = out.coefficient.expect("coefficient present");
    let c_max = out.coefficient_max.expect("ceiling present");
    let c_adj = out.coefficient_adjusted.expect("adjusted present");
    assert_rel(c, 0.293_351_697_613_570_7, 1e-9);
    assert_eq!(c_max, 0.5f64.sqrt()); // k = min(2, 3) = 2
    assert_rel(c_adj, 0.414_861_949_310_282_8, 1e-9);
    let chi2 = pearson_chi2(&out.observed);
    // exact V <-> C identity: with k = min(r, c) and
    // V = sqrt(chi2 / (n (k - 1))) one gets
    // C = sqrt(V^2 (k - 1) / (1 + V^2 (k - 1)))
    let v = (chi2 / 600.0).sqrt(); // min_dim = 1 here
    let c_from_v = ((v * v) / (1.0 + v * v)).sqrt();
    assert_rel(c, c_from_v, 1e-12);
    assert_eq!(out.cells_below_5, 0);
    assert_rel(out.min_expected, 52.325, 1e-12);
}

#[test]
fn scenario4_edge_cases() {
    // 4a — small n = 27 2 x 2 with missingness: C is tiny, the
    // sparse-cell warning fires (25% of cells below 5).
    {
        let rows = column("scenario4a_small_2x2.csv", "row_var");
        let cols = column("scenario4a_small_2x2.csv", "col_var");
        let out = association_contingency(&rows, &cols).expect("small 2 x 2");
        assert_eq!(out.n_valid, 27);
        assert_eq!(out.n_missing, 3);
        assert_eq!(
            out.warnings,
            [
                "3 missing value(s) excluded",
                "expected counts below 5 in 1 of 4 cells (25.0%, limit 20%)",
            ]
        );
        assert_eq!(out.observed, [[9, 6], [7, 5]]);
        let c = out.coefficient.expect("coefficient present");
        let c_max = out.coefficient_max.expect("ceiling present");
        let c_adj = out.coefficient_adjusted.expect("adjusted present");
        assert_rel(c, 0.016_852_602_895_934_96, 1e-9);
        assert_eq!(c_max, 0.5f64.sqrt());
        assert_rel(c_adj, 0.023_833_179_576_719_31, 1e-9);
        assert!(!out.cochran_ok);
        assert_eq!(out.cells_below_5, 1);
        assert_rel(out.min_expected, 4.888_888_888_888_889, 1e-12);
    }

    // 4b — constant column variable (df = 0): every measure is
    // omitted with a measure-specific warning.
    {
        let rows = column("scenario4b_constant_col.csv", "row_var");
        let cols = column("scenario4b_constant_col.csv", "col_var");
        let out = association_contingency(&rows, &cols).expect("degenerate");
        assert_eq!(out.n_valid, 150);
        assert_eq!(out.n_missing, 0);
        assert_eq!(out.row_values, [1.0, 2.0]);
        assert_eq!(out.col_values, [1.0]);
        assert!(out.coefficient.is_none());
        assert!(out.coefficient_max.is_none());
        assert!(out.coefficient_adjusted.is_none());
        // expected counts still exist: E = [61, 89]
        assert_eq!(out.min_expected, 61.0);
        assert_eq!(out.cells_below_5, 0);
        assert_eq!(
            out.warnings,
            ["the contingency coefficient requires at least two \
            categories in both variables; measures omitted"]
        );
    }

    // 4c — all-missing pair: hard error.
    {
        let rows = column("scenario4c_all_missing.csv", "row_var");
        let cols = column("scenario4c_all_missing.csv", "col_var");
        let err = association_contingency(&rows, &cols)
            .expect_err("all-missing pair must error");
        assert!(matches!(err, ChiSquareError::NoValidCases));
        assert_eq!(
            err.to_string(),
            "no valid cases with both variables present"
        );
    }
}

#[test]
fn anchor_perfect_diagonal_2x2() {
    // [[2, 0], [0, 2]]: chi2 = 4, n = 4 -> C = sqrt(1/2) exactly
    // equals the 2 x 2 ceiling and the adjusted value is 1
    let rows = vec![Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
    let cols = vec![Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
    let out = association_contingency(&rows, &cols).expect("perfect table");
    assert_eq!(out.n_valid, 4);
    assert_eq!(out.observed, [[2, 0], [0, 2]]);
    let c = out.coefficient.expect("coefficient present");
    let c_max = out.coefficient_max.expect("ceiling present");
    let c_adj = out.coefficient_adjusted.expect("adjusted present");
    assert_eq!(c, 0.5f64.sqrt());
    assert_eq!(c_max, 0.5f64.sqrt());
    assert_eq!(c_adj, 1.0);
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
    let out = association_contingency(&rows, &cols).expect("worked table");
    assert_eq!(out.n_valid, 110);
    assert_eq!(out.observed, [[30, 10], [10, 60]]);
    let c = out.coefficient.expect("coefficient present");
    let c_max = out.coefficient_max.expect("ceiling present");
    let c_adj = out.coefficient_adjusted.expect("adjusted present");
    assert_eq!(c_max, 0.5f64.sqrt());
    assert_rel(c, 0.518_978_134_241_764, 1e-9);
    assert_rel(c_adj, 0.733_945_916_019_787_3, 1e-9);
    // algebraic definition against the independently recomputed
    // chi-square: C = sqrt(chi2 / (chi2 + n))
    let chi2 = pearson_chi2(&out.observed);
    assert_rel(chi2, 40.548_469_387_755_1, 1e-9);
    assert_rel(c, (chi2 / (chi2 + 110.0)).sqrt(), 1e-9);
}

#[test]
fn range_and_order_invariants() {
    // 0 <= C < 1, 0 <= adjusted <= 1, C <= C_max and adjusted >= C
    for name in [
        "scenario1_independent_2x2",
        "scenario2_associated_4x4",
        "scenario3_moderate_2x3",
        "scenario4a_small_2x2",
        "scenario4b_constant_col",
        "scenario4c_all_missing",
    ] {
        let rows = column(&format!("{name}.csv"), "row_var");
        let cols = column(&format!("{name}.csv"), "col_var");
        let Ok(out) = association_contingency(&rows, &cols) else {
            // only the all-missing scenario may fail
            assert_eq!(name, "scenario4c_all_missing");
            continue;
        };
        let (Some(c), Some(c_max), Some(c_adj)) =
            (out.coefficient, out.coefficient_max, out.coefficient_adjusted)
        else {
            assert!(out.coefficient.is_none());
            assert!(out.coefficient_max.is_none());
            assert!(out.coefficient_adjusted.is_none());
            continue;
        };
        assert!(c.is_finite() && c_max.is_finite() && c_adj.is_finite());
        assert!((0.0..1.0).contains(&c), "{name}: C {c} out of [0, 1)");
        assert!((0.0..1.0).contains(&c_max), "{name}: C_max {c_max}");
        assert!(
            (0.0..=1.0).contains(&c_adj),
            "{name}: adjusted {c_adj} out of [0, 1]"
        );
        assert!(c <= c_max + 1e-12, "{name}: C {c} > C_max {c_max}");
        assert!(c_adj + 1e-12 >= c, "{name}: adjusted {c_adj} < C {c}");
    }
}

#[test]
fn errors_and_display() {
    let rows = vec![Some(1.0), Some(2.0)];
    let cols = vec![Some(1.0)];
    let err = association_contingency(&rows, &cols)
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
    let err = association_contingency(&rows, &cols)
        .expect_err("NaN must error");
    assert!(matches!(err, ChiSquareError::InvalidValue(1)));
    assert_eq!(err.to_string(), "non-finite value at case index 1");

    let rows: Vec<Option<f64>> = vec![];
    let cols: Vec<Option<f64>> = vec![];
    let err = association_contingency(&rows, &cols)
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
    for name in [
        "scenario1_independent_2x2",
        "scenario2_associated_4x4",
        "scenario3_moderate_2x3",
        "scenario4a_small_2x2",
    ] {
        let rows = column(&format!("{name}.csv"), "row_var");
        let cols = column(&format!("{name}.csv"), "col_var");
        let out = association_contingency(&rows, &cols).expect("valid cases");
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
        for v in [out.coefficient, out.coefficient_max, out.coefficient_adjusted]
            .into_iter()
            .flatten()
        {
            assert!(v.is_finite() && (0.0..=1.0).contains(&v));
        }
    }
}
