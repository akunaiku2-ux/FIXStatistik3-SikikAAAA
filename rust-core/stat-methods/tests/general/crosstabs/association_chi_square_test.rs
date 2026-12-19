//! Scenario and unit tests for `general.crosstabs.association_chi_square`.
//!
//! Each scenario reads its stored dataset from
//! `tests/synthetic_data/general/crosstabs/association_chi_square`
//! plus the matching `ground_truth.json`. Thresholds were pre-validated
//! with an independent Python oracle (chi-square survival function via
//! the regularized incomplete gamma; Lanczos log-gamma matching the
//! crate's `special` module) on the exact stored files; the values
//! quoted in comments are that oracle's output. Unit anchors reproduce
//! the worked 2 x 2 example behind the continuity correction (Yates
//! 1934) and the SPSS Chi-Square Tests table layout.

#[path = "../../common/realistic_dgp.rs"]
mod realistic_dgp;

use realistic_dgp::{read_csv, read_ground_truth, Json};
use stat_methods::general::crosstabs::association_chi_square::{
    association_chi_square, ChiSquareError, ChiSquareOptions, ChiSquareOutput,
    ChiSquareTest,
};
use stat_methods::special::chi_square_sf;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/synthetic_data/general/crosstabs/association_chi_square")
}

fn column(file: &str, name: &str) -> Vec<Option<f64>> {
    let (header, columns) = read_csv(&data_dir().join(file));
    let idx = header
        .iter()
        .position(|h| h == name)
        .unwrap_or_else(|| panic!("column {name} missing in {file}"));
    columns[idx].clone()
}

fn truth<'a>(json: &'a Json, key: &str) -> &'a Json {
    json.get("truth").get(key)
}

/// Relative/absolute tolerance check against an oracle value.
fn assert_rel(actual: f64, expected: f64, tol: f64, what: &str) {
    let diff = (actual - expected).abs();
    let scale = expected.abs().max(1.0);
    assert!(
        diff <= tol * scale,
        "{what}: got {actual:.17e}, want {expected:.17e}"
    );
}

fn assert_test(
    actual: &ChiSquareTest,
    statistic: f64,
    df: u64,
    what: &str,
) {
    assert_eq!(actual.df, df, "{what} df");
    assert_rel(actual.statistic, statistic, 1e-9, &format!("{what} statistic"));
    // p is exactly the survival function of the produced statistic...
    assert_eq!(
        actual.p,
        chi_square_sf(actual.statistic, df as f64),
        "{what} p must be chi2sf(stat, df)"
    );
    // ...and agrees with the oracle's survival function of its own
    // statistic (oracle and engine share the same Lanczos series).
    assert_rel(
        actual.p,
        chi_square_sf(statistic, df as f64),
        1e-8,
        &format!("{what} p"),
    );
}

/// Row-major observed counts, marginals and grid spot checks shared by
/// every non-degenerate scenario.
fn check_table(out: &ChiSquareOutput, observed: &[[u64; 2]]) {
    for (i, row) in observed.iter().enumerate() {
        assert_eq!(&out.observed[i], row, "observed row {i}");
    }
    let n: u64 = observed.iter().flatten().sum();
    assert_eq!(
        out.row_totals.iter().sum::<u64>(),
        n,
        "row totals sum"
    );
    assert_eq!(
        out.col_totals.iter().sum::<u64>(),
        n,
        "col totals sum"
    );
}

// ---------------------------------------------------------------------------
// Scenario 1 — baseline ideal: independent 2 x 2, n = 800.
// ---------------------------------------------------------------------------

#[test]
fn scenario1_independent_2x2() {
    let row = column("scenario1_independent_2x2.csv", "row_var");
    let col = column("scenario1_independent_2x2.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario1_independent_2x2_ground_truth.json"),
    );
    assert!(truth(&gt, "independent").as_bool());

    let out =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect("independent 2 x 2");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    assert_eq!(out.n_valid, 800);
    assert_eq!(out.n_missing, 0);
    assert_eq!(out.row_values, [1.0, 2.0]);
    assert_eq!(out.col_values, [1.0, 2.0]);

    // Oracle: [[202, 199], [221, 178]]; marginals 401/399 x 423/377.
    check_table(&out, &[[202, 199], [221, 178]]);
    assert_eq!(out.row_totals, [401, 399]);
    assert_eq!(out.col_totals, [423, 377]);
    assert_rel(out.expected[0][0], 401.0 * 423.0 / 800.0, 1e-12, "E11");
    assert_rel(out.expected[1][1], 399.0 * 377.0 / 800.0, 1e-12, "E22");

    // Oracle statistics: Pearson 2.0182017829517807 (p = 0.1554),
    // Yates 1.8219767917231415, LR 2.0190820470166244,
    // linear-by-linear 2.0156790307230885.
    let pearson = out.pearson.expect("pearson");
    assert_test(&pearson, 2.0182017829517807, 1, "pearson");
    let yates = out.continuity_correction.expect("yates");
    assert_test(&yates, 1.8219767917231415, 1, "yates");
    let lr = out.likelihood_ratio.expect("lr");
    assert_test(&lr, 2.0190820470166244, 1, "lr");
    let lbyl = out.linear_by_linear.expect("lbyl");
    assert_test(&lbyl, 2.0156790307230885, 1, "lbyl");
    // 2 x 2 identity: chi-square = N * r^2 and LbyL = (N - 1) * r^2,
    // so the trend row is Pearson scaled by (N - 1) / N.
    assert_rel(
        lbyl.statistic,
        pearson.statistic * 799.0 / 800.0,
        1e-10,
        "lbyl vs pearson scaling",
    );
    // Yates never exceeds Pearson on the same table.
    assert!(yates.statistic < pearson.statistic);

    // Expected-count summary and SPSS-style footnote.
    assert_rel(out.min_expected, 188.02875, 1e-12, "min expected");
    assert_eq!(out.cells_below_5, 0);
    assert_rel(out.pct_cells_below_5, 0.0, 1e-12, "pct below 5");
    assert!(out.cochran_ok);
    assert_eq!(
        out.footnote,
        "0 cells (0.0%) have expected count less than 5. \
        The minimum expected count is 188.03."
    );
}

// ---------------------------------------------------------------------------
// Scenario 2 — heterogeneous/non-linear: 3 x 3 diagonal association with
// 3% missingness and non-contiguous column codes (n = 900, 845 valid).
// ---------------------------------------------------------------------------

#[test]
fn scenario2_associated_3x3() {
    let row = column("scenario2_associated_3x3.csv", "row_var");
    let col = column("scenario2_associated_3x3.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario2_associated_3x3_ground_truth.json"),
    );
    assert!(!truth(&gt, "independent").as_bool());
    assert_eq!(truth(&gt, "n_missing").as_usize(), 55);

    let out =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect("associated 3 x 3");
    assert_eq!(out.n_valid, 845);
    assert_eq!(out.n_missing, 55);
    assert_eq!(
        out.warnings,
        ["55 missing value(s) excluded".to_string()],
        "pairwise-deletion warning"
    );
    assert_eq!(out.row_values, [1.0, 2.0, 3.0]);
    assert_eq!(out.col_values, [10.0, 11.0, 12.0]);

    // Oracle: [[252, 57, 47], [38, 177, 62], [20, 63, 129]].
    for (i, expected) in [[252u64, 57, 47], [38, 177, 62], [20, 63, 129]]
        .iter()
        .enumerate()
    {
        assert_eq!(&out.observed[i], expected, "observed row {i}");
    }
    assert_eq!(out.row_totals, [356, 277, 212]);
    assert_eq!(out.col_totals, [310, 297, 238]);

    // Oracle statistics: Pearson 411.59644449845348 (df 4,
    // p = 8.6798954213911502e-88), LR 402.00544863311274,
    // linear-by-linear 260.92813118016176. No continuity correction on
    // tables larger than 2 x 2.
    let pearson = out.pearson.expect("pearson");
    assert_test(&pearson, 411.59644449845348, 4, "pearson");
    assert!(out.continuity_correction.is_none(), "yates is 2 x 2 only");
    let lr = out.likelihood_ratio.expect("lr");
    assert_test(&lr, 402.00544863311274, 4, "lr");
    let lbyl = out.linear_by_linear.expect("lbyl");
    assert_test(&lbyl, 260.92813118016176, 1, "lbyl");

    // Well-populated grid: every expected count far above 5.
    assert_rel(out.min_expected, 59.711242603550296, 1e-12, "min expected");
    assert_eq!(out.cells_below_5, 0);
    assert!(out.cochran_ok);
    assert_eq!(
        out.footnote,
        "0 cells (0.0%) have expected count less than 5. \
        The minimum expected count is 59.71."
    );
}

// ---------------------------------------------------------------------------
// Scenario 3 — high noise/heavy-tail: rare row category, one sparse cell
// and an expected count below 1 (n = 600).
// ---------------------------------------------------------------------------

#[test]
fn scenario3_sparse_rare_2x2() {
    let row = column("scenario3_sparse_rare_2x2.csv", "row_var");
    let col = column("scenario3_sparse_rare_2x2.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario3_sparse_rare_2x2_ground_truth.json"),
    );
    assert_eq!(truth(&gt, "row_codes").as_array().len(), 2);

    let out =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect("sparse 2 x 2");
    assert_eq!(out.n_valid, 600);
    assert_eq!(out.n_missing, 0);

    // Oracle: [[539, 52], [4, 5]]; marginals 591/9 x 543/57 — the
    // rare row leaves one cell with expected count 0.855 < 1.
    check_table(&out, &[[539, 52], [4, 5]]);
    assert_eq!(out.row_totals, [591, 9]);
    assert_eq!(out.col_totals, [543, 57]);

    let pearson = out.pearson.expect("pearson");
    assert_test(&pearson, 22.542295854246113, 1, "pearson");
    assert_rel(pearson.p, 2.055672761899526e-06, 1e-9, "pearson p");
    let yates = out.continuity_correction.expect("yates");
    assert_test(&yates, 17.431876519410817, 1, "yates");
    let lr = out.likelihood_ratio.expect("lr");
    assert_test(&lr, 12.317911497590426, 1, "lr");
    let lbyl = out.linear_by_linear.expect("lbyl");
    assert_test(&lbyl, 22.504725361155703, 1, "lbyl");

    // Cochran (1954) rule violated twice: one cell below 5 (25% > 20%)
    // and a minimum expected count below 1.
    assert_rel(out.min_expected, 0.85499999999999998, 1e-12, "min expected");
    assert_eq!(out.cells_below_5, 1);
    assert_rel(out.pct_cells_below_5, 25.0, 1e-12, "pct below 5");
    assert!(!out.cochran_ok);
    assert_eq!(
        out.warnings,
        [
            "expected counts below 5 in 1 of 4 cells (25.0%, limit 20%)"
                .to_string(),
            "minimum expected count 0.85 is below 1".to_string(),
        ]
    );
    assert_eq!(
        out.footnote,
        "1 cells (25.0%) have expected count less than 5. \
        The minimum expected count is 0.85."
    );
}

// ---------------------------------------------------------------------------
// Scenario 4 — edge cases: small n with missingness, a constant row
// variable (zero df) and an all-missing column pair.
// ---------------------------------------------------------------------------

#[test]
fn scenario4_edge_cases() {
    // 4a — n = 80 drawn, 59 complete pairs, 21 missing.
    let row = column("scenario4a_small_missing.csv", "row_var");
    let col = column("scenario4a_small_missing.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario4_edge_cases_ground_truth.json"),
    );
    assert_eq!(
        truth(&gt, "small_missing").get("n_missing").as_usize(),
        21
    );
    let out =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect("small 2 x 2");
    assert_eq!(out.n_valid, 59);
    assert_eq!(out.n_missing, 21);
    assert_eq!(
        out.warnings,
        ["21 missing value(s) excluded".to_string()]
    );
    check_table(&out, &[[13, 9], [11, 26]]);
    assert_eq!(out.row_totals, [22, 37]);
    assert_eq!(out.col_totals, [24, 35]);

    // Oracle: Pearson 4.9288332163332171 (p = 0.02641214519218835),
    // Yates 3.7871837340587353, LR 4.9281184012091632,
    // linear-by-linear 4.8452936702936702.
    let pearson = out.pearson.expect("pearson");
    assert_test(&pearson, 4.9288332163332171, 1, "4a pearson");
    assert_rel(pearson.p, 0.02641214519218835, 1e-9, "4a pearson p");
    let yates = out.continuity_correction.expect("4a yates");
    assert_test(&yates, 3.7871837340587353, 1, "4a yates");
    let lr = out.likelihood_ratio.expect("4a lr");
    assert_test(&lr, 4.9281184012091632, 1, "4a lr");
    let lbyl = out.linear_by_linear.expect("4a lbyl");
    assert_test(&lbyl, 4.8452936702936702, 1, "4a lbyl");
    assert_rel(out.min_expected, 8.9491525423728806, 1e-12, "4a min");
    assert!(out.cochran_ok);
    assert_eq!(
        out.footnote,
        "0 cells (0.0%) have expected count less than 5. \
        The minimum expected count is 8.95."
    );

    // 4b — constant row variable: one row of categories, zero degrees
    // of freedom; the table summary stays but every test is omitted.
    let row = column("scenario4b_constant_row.csv", "row_var");
    let col = column("scenario4b_constant_row.csv", "col_var");
    let out =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect("constant row runs");
    assert_eq!(out.n_valid, 200);
    assert_eq!(out.row_values, [1.0]);
    assert_eq!(out.col_values, [1.0, 2.0, 3.0]);
    assert_eq!(out.observed, [[67, 76, 57]]);
    assert!(out.pearson.is_none());
    assert!(out.continuity_correction.is_none());
    assert!(out.likelihood_ratio.is_none());
    assert!(out.linear_by_linear.is_none());
    assert_eq!(
        out.warnings,
        ["chi-square test requires at least two categories in both \
            variables; test omitted"
            .to_string()]
    );
    assert_rel(out.min_expected, 57.0, 1e-12, "4b min");
    assert_eq!(out.cells_below_5, 0);
    assert!(out.cochran_ok);
    assert_eq!(
        out.footnote,
        "0 cells (0.0%) have expected count less than 5. \
        The minimum expected count is 57.00."
    );

    // 4c — every case missing: no valid pairs at all.
    let row = column("scenario4c_all_missing.csv", "row_var");
    let col = column("scenario4c_all_missing.csv", "col_var");
    let err =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect_err("all missing");
    assert_eq!(err, ChiSquareError::NoValidCases);
}

// ---------------------------------------------------------------------------
// Unit anchors and option/error handling.
// ---------------------------------------------------------------------------

/// Cases built from a 2 x 2 count table with codes 1 and 2.
fn pairs(table: &[[u64; 2]; 2]) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let mut row = Vec::new();
    let mut col = Vec::new();
    for (i, counts) in table.iter().enumerate() {
        for (j, &n) in counts.iter().enumerate() {
            for _ in 0..n {
                row.push(Some((i + 1) as f64));
                col.push(Some((j + 1) as f64));
            }
        }
    }
    (row, col)
}

/// Worked example behind the continuity correction: the table
/// [[12, 3], [6, 9]] gives Pearson 5.0000 (p about 0.0254) and
/// Yates-corrected 3.4722 (p about 0.0624) — the classic flip from
/// significance to non-significance (Yates 1934).
#[test]
fn anchor_worked_example_yates() {
    let (row, col) = pairs(&[[12, 3], [6, 9]]);
    let out =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect("worked example");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    assert_eq!(out.n_valid, 30);
    check_table(&out, &[[12, 3], [6, 9]]);
    assert_eq!(out.row_totals, [15, 15]);
    assert_eq!(out.col_totals, [18, 12]);

    let pearson = out.pearson.expect("pearson");
    assert_eq!(pearson.df, 1);
    assert_rel(pearson.statistic, 5.0, 1e-12, "pearson");
    assert_rel(pearson.p, chi_square_sf(5.0, 1.0), 1e-12, "pearson p");

    let yates = out.continuity_correction.expect("yates");
    assert_eq!(yates.df, 1);
    // 125 / 36 = 3.472222...
    assert_rel(yates.statistic, 3.4722222222222223, 1e-12, "yates");
    assert_rel(yates.p, chi_square_sf(3.4722222222222223, 1.0), 1e-12, "yates p");
    assert!(yates.statistic < pearson.statistic);

    // LbyL = Pearson * (N - 1) / N on a 2 x 2 table.
    let lbyl = out.linear_by_linear.expect("lbyl");
    assert_rel(lbyl.statistic, 5.0 * 29.0 / 30.0, 1e-12, "lbyl");
    assert_eq!(lbyl.df, 1);

    // Expected grid: 15*18/30, 15*12/30, 15*18/30, 15*12/30 = 9, 6, 9, 6.
    assert_rel(out.expected[0][0], 9.0, 1e-12, "E11");
    assert_rel(out.min_expected, 6.0, 1e-12, "min expected");
    assert_eq!(out.cells_below_5, 0);
    assert!(out.cochran_ok);
}

/// Companion rows are optional; the Pearson row, expected counts and
/// footnote are always produced.
#[test]
fn options_toggle_companion_rows() {
    let (row, col) = pairs(&[[12, 3], [6, 9]]);
    let options = ChiSquareOptions {
        continuity_correction: false,
        likelihood_ratio: false,
        linear_by_linear: false,
    };
    let out = association_chi_square(&row, &col, &options)
        .expect("options off");
    assert!(out.pearson.is_some(), "pearson is unconditional");
    assert!(out.continuity_correction.is_none());
    assert!(out.likelihood_ratio.is_none());
    assert!(out.linear_by_linear.is_none());
    assert!(out.footnote.starts_with("0 cells (0.0%)"));
    assert_eq!(out.cells_below_5, 0);

    let defaults =
        association_chi_square(&row, &col, &ChiSquareOptions::default())
            .expect("defaults");
    assert!(defaults.continuity_correction.is_some());
    assert!(defaults.likelihood_ratio.is_some());
    assert!(defaults.linear_by_linear.is_some());
}

#[test]
fn errors_length_mismatch_non_finite_and_empty() {
    let options = ChiSquareOptions::default();
    let err = association_chi_square(&[Some(1.0)], &[Some(1.0), Some(2.0)], &options)
        .expect_err("length mismatch");
    assert_eq!(
        err,
        ChiSquareError::LengthMismatch { row: 1, col: 2 }
    );

    let mut row = vec![Some(1.0); 4];
    row[1] = Some(f64::NAN);
    let err = association_chi_square(&row, &[Some(1.0); 4], &options)
        .expect_err("non-finite");
    assert_eq!(err, ChiSquareError::InvalidValue(1));

    let none = vec![None::<f64>; 4];
    let err = association_chi_square(&none, &none, &options)
        .expect_err("no valid cases");
    assert_eq!(err, ChiSquareError::NoValidCases);

    assert_eq!(
        err.to_string(),
        "no valid cases with both variables present"
    );
    let _: &dyn std::error::Error = &ChiSquareError::NoValidCases;
}

/// The chi-square survival function matches the published critical
/// value: chi2sf(3.841458820694124, 1) = 0.05.
#[test]
fn chi_square_sf_critical_value() {
    assert_rel(chi_square_sf(3.841458820694124, 1.0), 0.05, 1e-9, "0.05 quantile");
    assert_rel(chi_square_sf(0.0, 1.0), 1.0, 1e-12, "sf at 0");
}
