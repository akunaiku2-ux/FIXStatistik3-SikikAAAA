//! Scenario tests for `general.descriptives.frequencies`.
//!
//! Each scenario reads its stored dataset from
//! `tests/synthetic_data/general/descriptives/frequencies` plus the
//! matching `ground_truth.json`. Thresholds were pre-validated with an
//! independent Python oracle (chi-square survival function via the
//! regularized incomplete gamma) on the exact stored files; the values
//! quoted in comments are that oracle's output.

#[path = "../../common/realistic_dgp.rs"]
mod realistic_dgp;

use realistic_dgp::{read_csv, read_ground_truth, Json};
use stat_methods::general::descriptives::frequencies::{
    frequencies, FrequencyRow, FrequenciesOptions,
};

fn data_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/synthetic_data/general/descriptives/frequencies")
}

fn options() -> FrequenciesOptions {
    FrequenciesOptions::default()
}

fn column(file: &str, column: &str) -> Vec<Option<f64>> {
    let (header, columns) = read_csv(&data_dir().join(file));
    let idx = header
        .iter()
        .position(|h| h == column)
        .unwrap_or_else(|| panic!("column {column} missing in {file}"));
    columns[idx].clone()
}

fn truth<'a>(json: &'a Json, scenario_column: &str) -> &'a Json {
    json.get("truth").get(scenario_column)
}

fn proportions_of(json: &Json) -> Vec<f64> {
    json.get("proportions")
        .as_array()
        .iter()
        .map(|v| v.as_f64())
        .collect()
}

/// Shared structural checks: percentages are consistent with the case
/// totals and cumulative percent is monotone, ending at 100.
fn check_percentages(rows: &[FrequencyRow], n_total: usize, n_valid: usize) {
    assert!(!rows.is_empty());
    let mut previous = 0.0;
    for row in rows {
        assert!(row.count > 0, "stored rows drop zero-count categories");
        assert!(
            (row.percent - 100.0 * row.count as f64 / n_total as f64).abs()
                < 1e-9,
            "percent mismatch for value {}",
            row.value
        );
        assert!(
            (row.valid_percent - 100.0 * row.count as f64 / n_valid as f64)
                .abs()
                < 1e-9,
            "valid percent mismatch for value {}",
            row.value
        );
        assert!(
            row.cumulative_percent + 1e-9 >= previous,
            "cumulative percent must not decrease"
        );
        previous = row.cumulative_percent;
    }
    assert!(
        (rows.last().expect("rows").cumulative_percent - 100.0).abs() < 1e-9,
        "cumulative percent must end at 100"
    );
}

// ---------------------------------------------------------------------------
// Scenario 1 — baseline ideal: five equally likely nominal categories.
// ---------------------------------------------------------------------------

#[test]
fn scenario1_baseline_uniform() {
    let y = column("scenario1_baseline_uniform.csv", "y");
    let gt = read_ground_truth(
        &data_dir().join("scenario1_baseline_uniform_ground_truth.json"),
    );
    let proportions = proportions_of(truth(&gt, "y"));
    assert_eq!(proportions.len(), 5);
    assert_eq!(truth(&gt, "y").get("n_missing").as_usize(), 0);

    let out = frequencies(&y, &options()).expect("uniform frequencies");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    assert_eq!(out.n_valid, 900);
    assert_eq!(out.n_missing, 0);
    let rows = &out.rows;
    assert_eq!(rows.len(), 5);
    check_percentages(rows, 900, 900);

    // Counts (oracle): 173 163 194 193 177 over n = 900.
    let counts: Vec<u64> = rows.iter().map(|r| r.count).collect();
    assert_eq!(counts, vec![173, 163, 194, 193, 177]);
    let values: Vec<f64> = rows.iter().map(|r| r.value).collect();
    assert_eq!(values, vec![1.0, 2.0, 3.0, 4.0, 5.0]);

    // Summary: percentiles are exact type-7 order statistics of codes.
    let summary = out.summary.as_ref().expect("summary");
    assert_eq!(summary.n_valid, 900);
    assert_eq!(summary.n_missing, 0);
    assert_eq!(summary.mode, Some(3.0), "3 has the largest count (194)");
    assert_eq!(summary.median, 3.0);
    assert_eq!(
        summary.percentiles,
        [(25.0, 2.0), (50.0, 3.0), (75.0, 4.0)]
    );
    assert!(
        summary.mean > 2.8 && summary.mean < 3.2,
        "mean {}",
        summary.mean
    );
    assert!(summary.se_mean.expect("se") > 0.0);
    assert_eq!(summary.min, 1.0);
    assert_eq!(summary.max, 5.0);
    assert!((summary.range - 4.0).abs() < 1e-12);

    // Chi-square against the uniform null: non-significant (oracle
    // X2 = 3.9556, p = 0.4121, df = 4, every expected count 180).
    let chi = out.chi_square.as_ref().expect("chi-square");
    assert_eq!(chi.df, 4);
    assert!(chi.statistic > 2.5 && chi.statistic < 6.0);
    assert!(chi.p > 0.05, "p {}", chi.p);
    assert!(chi.p < 0.99);
    assert!(chi.expected.iter().all(|&e| (e - 180.0).abs() < 1e-9));
    assert!((chi.min_expected - 180.0).abs() < 1e-9);
    assert_eq!(chi.cells_below_5, 0);
    assert!((chi.pct_cells_below_5).abs() < 1e-12);
    assert!(chi.cochran_ok);
    assert!(chi.footnote.starts_with("0 cells (0.0%)"));
}

// ---------------------------------------------------------------------------
// Scenario 2 — heterogeneous/non-linear: skewed ordinal population.
// ---------------------------------------------------------------------------

#[test]
fn scenario2_ordinal_skewed() {
    let y = column("scenario2_ordinal_skewed.csv", "y");
    let gt = read_ground_truth(
        &data_dir().join("scenario2_ordinal_skewed_ground_truth.json"),
    );
    let truth_y = truth(&gt, "y");
    let proportions = proportions_of(truth_y);
    let cumulative: Vec<f64> = truth_y
        .get("cumulative")
        .as_array()
        .iter()
        .map(|v| v.as_f64())
        .collect();

    let out = frequencies(&y, &options()).expect("ordinal frequencies");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    let rows = &out.rows;
    assert_eq!(rows.len(), 5);
    check_percentages(rows, 700, 700);

    // Counts (oracle): 30 85 127 226 232 over n = 700.
    let counts: Vec<u64> = rows.iter().map(|r| r.count).collect();
    assert_eq!(
        counts,
        vec![30, 85, 127, 226, 232],
        "counts must match the stored sample"
    );
    // The running cumulative percent equals the empirical CDF and stays
    // within 3 points of the true CDF (sampling error at n = 700;
    // oracle max deviation 1.86); the last row is exactly 100.
    for (i, (row, true_cdf)) in rows.iter().zip(cumulative.iter()).enumerate() {
        // The ground truth stores fractions; the table reports percent.
        let true_percent = 100.0 * true_cdf;
        let tolerance = if i + 1 == cumulative.len() {
            1e-9
        } else {
            3.0
        };
        assert!(
            (row.cumulative_percent - true_percent).abs() <= tolerance,
            "cumulative[{i}] {} vs true {true_percent}",
            row.cumulative_percent
        );
    }

    // Summary: median 4, mode 5, exact type-7 percentiles [3, 4, 5].
    let summary = out.summary.as_ref().expect("summary");
    assert_eq!(summary.n_valid, 700);
    assert_eq!(summary.median, 4.0);
    assert_eq!(summary.mode, Some(5.0));
    assert_eq!(
        summary.percentiles,
        [(25.0, 3.0), (50.0, 4.0), (75.0, 5.0)]
    );
    assert!(
        summary.mean > 3.5 && summary.mean < 4.0,
        "mean {} (oracle 3.779)",
        summary.mean
    );

    // GOF vs uniform: decisively rejected (oracle X2 = 222.53,
    // p < 1e-6).
    let chi = out.chi_square.as_ref().expect("chi-square vs uniform");
    assert_eq!(chi.df, 4);
    assert!(chi.statistic > 150.0, "X2 {}", chi.statistic);
    assert!(chi.p < 0.001, "p {}", chi.p);
    assert!(chi.cochran_ok);

    // GOF vs the true population proportions: not rejected (oracle
    // X2 = 7.045, p = 0.1336).
    let opts = FrequenciesOptions {
        expected_proportions: Some(proportions),
        ..FrequenciesOptions::default()
    };
    let out_true = frequencies(&y, &opts).expect("gof vs truth");
    assert!(out_true.warnings.is_empty());
    let chi_true = out_true.chi_square.as_ref().expect("chi-square vs truth");
    assert_eq!(chi_true.df, 4);
    assert!(chi_true.statistic > 5.0 && chi_true.statistic < 9.0);
    assert!(
        chi_true.p > 0.05 && chi_true.p < 0.5,
        "p {} (oracle 0.1336)",
        chi_true.p
    );
    assert!(chi_true.cochran_ok);
}

// ---------------------------------------------------------------------------
// Scenario 3 — high noise: dominant class + rare categories with expected
// counts below 5 (Cochran violation).
// ---------------------------------------------------------------------------

#[test]
fn scenario3_rare_imbalance() {
    let y = column("scenario3_rare_imbalance.csv", "y");
    let gt = read_ground_truth(
        &data_dir().join("scenario3_rare_imbalance_ground_truth.json"),
    );
    let proportions = proportions_of(truth(&gt, "y"));
    assert_eq!(proportions.len(), 6);

    let out = frequencies(&y, &options()).expect("rare frequencies");
    let rows = &out.rows;
    assert_eq!(rows.len(), 6);
    check_percentages(rows, 600, 600);

    // Counts (oracle): 574 3 2 3 10 8 over n = 600; every category is
    // observed (the stored sample confirms no zero counts).
    let counts: Vec<u64> = rows.iter().map(|r| r.count).collect();
    assert_eq!(counts, vec![574, 3, 2, 3, 10, 8]);
    assert!(counts.iter().all(|&c| c > 0));

    let summary = out.summary.as_ref().expect("summary");
    assert_eq!(summary.n_valid, 600);
    assert_eq!(summary.mode, Some(1.0));
    assert_eq!(summary.median, 1.0);
    assert_eq!(
        summary.percentiles,
        [(25.0, 1.0), (50.0, 1.0), (75.0, 1.0)]
    );
    assert!(
        summary.mean > 1.0 && summary.mean < 1.3,
        "mean {} (oracle 1.16)",
        summary.mean
    );

    // GOF against the true (rare) proportions: expected counts 576, 3,
    // 3, 3, 6, 9 — three cells below 5 (50% > 20% -> Cochran violated),
    // X2 = 3.1181, p = 0.6818 (oracle).
    let opts = FrequenciesOptions {
        expected_proportions: Some(proportions),
        ..FrequenciesOptions::default()
    };
    let out_true = frequencies(&y, &opts).expect("gof vs truth");
    assert!(
        out_true.warnings.is_empty(),
        "violations surface as a footnote, not a warning: {:?}",
        out_true.warnings
    );
    let chi = out_true.chi_square.as_ref().expect("chi-square vs truth");
    assert_eq!(chi.df, 5);
    assert!(chi.statistic > 2.0 && chi.statistic < 5.0);
    assert!(
        chi.p > 0.2 && chi.p < 0.95,
        "p {} (oracle 0.6818)",
        chi.p
    );
    assert!(!chi.cochran_ok, "expected counts below 5 violate Cochran");
    assert_eq!(chi.cells_below_5, 3);
    assert!((chi.pct_cells_below_5 - 50.0).abs() < 1e-9);
    assert!(
        (chi.min_expected - 3.0).abs() < 1e-9,
        "min expected {} (oracle 3.0)",
        chi.min_expected
    );
    assert!(
        chi.footnote.contains("3 cells (50.0%)")
            && chi
                .footnote
                .contains("minimum expected cell frequency is 3.0"),
        "footnote: {}",
        chi.footnote
    );

    // Against the uniform null the same data is overwhelmingly
    // non-uniform (oracle X2 = 2696.62).
    let chi_uniform = out.chi_square.as_ref().expect("chi-square vs uniform");
    assert_eq!(chi_uniform.df, 5);
    assert!(chi_uniform.statistic > 1000.0);
    assert!(chi_uniform.p < 0.001);
    assert!(chi_uniform.cochran_ok, "uniform expected counts are 100");
    assert!(chi_uniform.expected.iter().all(|&e| (e - 100.0).abs() < 1e-9));
}

// ---------------------------------------------------------------------------
// Scenario 4 — edge cases: missing values, one category only, all missing.
// ---------------------------------------------------------------------------

#[test]
fn scenario4_edge_missing_single_allmissing() {
    let gt =
        read_ground_truth(&data_dir().join("scenario4_edge_cases_ground_truth.json"));

    // (a) missing values: Percent uses all rows, Valid Percent uses the
    // valid rows (oracle: 37 missing, 263 valid of 300).
    let y_missing = column("scenario4a_missing.csv", "y");
    let truth_missing = truth(&gt, "y_missing");
    let n_missing = truth_missing.get("n_missing").as_usize(); // 37
    let n_valid = truth_missing.get("n_valid").as_usize(); // 263
    assert_eq!(n_missing + n_valid, 300);
    assert_eq!(n_missing, 37);

    let out = frequencies(&y_missing, &options()).expect("missing frequencies");
    assert_eq!(out.n_valid, 263);
    assert_eq!(out.n_missing, 37);
    assert_eq!(out.warnings.len(), 1, "warnings: {:?}", out.warnings);
    assert!(
        out.warnings[0].contains("37 missing value(s) excluded"),
        "warning {}",
        out.warnings[0]
    );
    let rows = &out.rows;
    assert_eq!(rows.len(), 3);
    check_percentages(rows, 300, 263);
    assert_eq!(rows[0].count, 115);
    assert_eq!(rows[1].count, 92);
    assert_eq!(rows[2].count, 56);
    // Percent vs valid percent differ exactly by the missing share.
    assert!((rows[0].percent - 100.0 * 115.0 / 300.0).abs() < 1e-9);
    assert!(
        (rows[0].valid_percent - 100.0 * 115.0 / 263.0).abs() < 1e-9
    );

    let summary = out.summary.as_ref().expect("summary");
    assert_eq!(summary.n_valid, 263);
    assert_eq!(summary.n_missing, 37);
    assert_eq!(summary.median, 2.0, "cumulative crosses 50% at code 2");
    assert_eq!(summary.mode, Some(1.0));
    assert_eq!(
        summary.percentiles,
        [(25.0, 1.0), (50.0, 2.0), (75.0, 2.0)]
    );

    // GOF vs uniform: rejected (oracle X2 = 20.1749, p = 4.2e-5,
    // df = 2); Cochran holds (expected 87.7).
    let chi = out.chi_square.as_ref().expect("chi-square vs uniform");
    assert_eq!(chi.df, 2);
    assert!(chi.statistic > 15.0 && chi.statistic < 25.0);
    assert!(chi.p < 0.001, "p {}", chi.p);
    assert!(chi.cochran_ok);
    assert_eq!(chi.cells_below_5, 0);

    // GOF vs the true proportions: not rejected (oracle X2 = 2.36,
    // p = 0.307).
    let opts = FrequenciesOptions {
        expected_proportions: Some(proportions_of(truth_missing)),
        ..FrequenciesOptions::default()
    };
    let out_true = frequencies(&y_missing, &opts).expect("gof vs truth");
    let chi_true = out_true.chi_square.as_ref().expect("chi-square vs truth");
    assert!(chi_true.p > 0.05, "p {}", chi_true.p);

    // (b) single category: chi-square is undefined -> warning, no panic.
    let y_single = column("scenario4b_single.csv", "y");
    let out = frequencies(&y_single, &options()).expect("single category");
    assert!(out.chi_square.is_none());
    assert_eq!(out.rows.len(), 1);
    assert_eq!(out.rows[0].count, 100);
    assert!((out.rows[0].valid_percent - 100.0).abs() < 1e-12);
    assert_eq!(out.warnings.len(), 1, "warnings: {:?}", out.warnings);
    assert!(
        out.warnings[0].contains("at least two observed categories"),
        "warning {}",
        out.warnings[0]
    );
    let summary = out.summary.as_ref().expect("summary");
    assert_eq!(summary.mode, Some(1.0));
    assert_eq!(summary.n_missing, 0);
    assert_eq!(summary.n_valid, 100);
    assert_eq!(
        summary.percentiles,
        [(25.0, 1.0), (50.0, 1.0), (75.0, 1.0)]
    );

    // (c) all values missing -> hard error.
    let y_all = column("scenario4c_all_missing.csv", "y");
    assert!(y_all.iter().all(Option::is_none));
    let err = frequencies(&y_all, &options()).expect_err("all missing must fail");
    assert!(
        err.to_string().contains("no valid (non-missing) observations"),
        "unexpected error: {err}"
    );
}
