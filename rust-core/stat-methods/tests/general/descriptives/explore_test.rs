//! Scenario tests for `general.descriptives.explore`.
//!
//! Every scenario reads its stored dataset from
//! `tests/synthetic_data/general/descriptives/explore` plus the matching
//! `ground_truth.json`, so the assertions always compare against the
//! recorded data-generating parameters. Thresholds were pre-validated
//! with an independent Python oracle (statistics + AS R94 Shapiro-Wilk +
//! Lilliefors table + Acklam quantiles) on the exact stored files; the
//! values quoted in comments are that oracle's output.

#[path = "../../common/realistic_dgp.rs"]
mod realistic_dgp;

use realistic_dgp::{read_csv, read_ground_truth, Json};
use stat_methods::general::descriptives::explore::{
    explore, ExploreOptions, PBound,
};
use stat_methods::special::{
    chi_square_sf, normal_cdf, normal_quantile, student_t_cdf,
    student_t_quantile,
};
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/synthetic_data/general/descriptives/explore")
}

fn options() -> ExploreOptions {
    ExploreOptions::default()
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

fn valid_sorted(values: &[Option<f64>]) -> Vec<f64> {
    let mut out: Vec<f64> = values.iter().flatten().copied().collect();
    out.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    out
}

fn normality_row<'a>(
    out: &'a stat_methods::general::descriptives::explore::ExploreOutput,
    test: &str,
) -> Option<&'a stat_methods::general::descriptives::explore::NormalityRow> {
    out.normality.iter().find(|row| row.test == test)
}

// ---------------------------------------------------------------------------
// Anchor tests for the special functions the intervals and p-values
// depend on (values from standard statistical tables).
// ---------------------------------------------------------------------------

#[test]
fn special_function_anchors() {
    // Standard normal.
    assert!((normal_quantile(0.975) - 1.959963985).abs() < 1e-6);
    assert!(normal_quantile(0.5).abs() < 1e-6); // A&S erfc resolution
    assert!((normal_cdf(1.959963985) - 0.975).abs() < 1e-7);
    // Student t (two-sided 95% table values).
    assert!((student_t_quantile(0.975, 1.0) - 12.706205).abs() < 1e-5);
    assert!((student_t_quantile(0.975, 10.0) - 2.228139).abs() < 1e-5);
    assert!((student_t_quantile(0.975, 799.0) - 1.962937).abs() < 1e-5);
    assert!((student_t_cdf(12.706205, 1.0) - 0.975).abs() < 1e-6);
    // Chi-square upper tail (standard 5% critical values):
    // P(X > 3.841458821 | df 1) = 0.05, P(X > 5.991464547 | df 2) = 0.05,
    // P(X > 9.487729037 | df 4) = 0.05.
    assert!((chi_square_sf(3.841458821, 1.0) - 0.05).abs() < 1e-6);
    assert!((chi_square_sf(5.991464547, 2.0) - 0.05).abs() < 1e-6);
    assert!((chi_square_sf(9.487729037, 4.0) - 0.05).abs() < 1e-6);
}

// ---------------------------------------------------------------------------
// Scenario 1 — baseline ideal: Gaussian, no missing values.
// ---------------------------------------------------------------------------

#[test]
fn scenario1_baseline_ideal() {
    let y = column("scenario1_baseline_normal.csv", "y");
    let gt = read_ground_truth(
        &data_dir().join("scenario1_baseline_normal_ground_truth.json"),
    );
    let truth_y = truth(&gt, "y");
    let mu = truth_y.get("mu").as_f64(); // 50
    let sigma = truth_y.get("sigma").as_f64(); // 10
    assert_eq!(truth_y.get("n_missing").as_usize(), 0);

    let out = explore(&y, &options()).expect("baseline explore must succeed");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);

    let d = &out.stats;
    let n_f = 800.0_f64;
    assert_eq!(d.n_valid, 800);
    assert_eq!(d.n_missing, 0);

    // Location: |mean - mu| < 1.6 (oracle: 50.5486).
    assert!((d.mean - mu).abs() < 1.6, "mean {} far from {mu}", d.mean);
    assert!(d.min < d.mean && d.mean < d.max);

    // Scale: sigma within +/- 10% (oracle: 10.3685).
    let sd = d.sd.expect("sd for n >= 2");
    assert!(
        sd > 0.9 * sigma && sd < 1.1 * sigma,
        "sd {sd} outside 9..11"
    );
    let variance = d.variance.expect("variance for n >= 2");
    assert!((variance - sd * sd).abs() < 1e-12 * sd.max(1.0));
    let se = sd / n_f.sqrt();
    assert!((d.se_mean.expect("se") - se).abs() < 1e-12 * se);

    // 95% t-interval: matches the formula and covers mu.
    let (ci_lo, ci_hi) = d.ci_mean.expect("ci");
    let t = student_t_quantile(0.975, n_f - 1.0);
    assert!((ci_lo - (d.mean - t * se)).abs() < 1e-9);
    assert!((ci_hi - (d.mean + t * se)).abs() < 1e-9);
    assert!(ci_lo < mu && mu < ci_hi, "CI must cover mu");
    let width = ci_hi - ci_lo;
    assert!(width > 1.0 && width < 2.0, "CI width {width}");

    // Order statistics.
    assert!(d.min <= d.q1 && d.q1 <= d.median);
    assert!(d.median <= d.q3 && d.q3 <= d.max);
    assert!(d.q1 > 41.5 && d.q1 < 45.5, "q1 {} (oracle 43.84)", d.q1);
    assert!(d.q3 > 54.5 && d.q3 < 59.0, "q3 {} (oracle 57.74)", d.q3);
    assert!(
        d.median > 48.8 && d.median < 52.6,
        "median {} (oracle 50.73)",
        d.median
    );
    assert!((d.iqr - (d.q3 - d.q1)).abs() < 1e-12);
    assert!(d.iqr > 11.0 && d.iqr < 18.0, "iqr {}", d.iqr);
    assert!((d.range - (d.max - d.min)).abs() < 1e-12);
    assert!(d.range > 50.0 && d.range < 90.0, "range {}", d.range);

    // Shape: near-symmetric, near-mesokurtic (oracle skew -0.05,
    // kurt 0.17).
    let skew = d.skewness.expect("skew for n >= 3");
    assert!(skew > -0.3 && skew < 0.3, "skew {skew}");
    let expected_skew_se =
        (6.0 * n_f * (n_f - 1.0) / ((n_f - 2.0) * (n_f + 1.0) * (n_f + 3.0)))
            .sqrt();
    assert!((d.skewness_se.expect("skew se") - expected_skew_se).abs() < 1e-12);
    let kurt = d.kurtosis.expect("kurt for n >= 4");
    assert!(kurt > -0.5 && kurt < 1.0, "kurt {kurt}");
    let expected_kurt_se = (4.0
        * (n_f * n_f - 1.0)
        * expected_skew_se
        * expected_skew_se
        / ((n_f - 3.0) * (n_f + 5.0)))
    .sqrt();
    assert!(
        (d.kurtosis_se.expect("kurt se") - expected_kurt_se).abs() < 1e-9
    );
    // 5% trimmed mean stays close to the mean (oracle 50.5938).
    assert!((d.trimmed_mean - d.mean).abs() < 0.6);
    assert!(d.trimmed_mean > 48.4 && d.trimmed_mean < 51.6);

    // Percentile block: default 7 rows, type-7 values, Tukey hinges on
    // the quartile rows only.
    let pct = [5.0, 10.0, 25.0, 50.0, 75.0, 90.0, 95.0];
    assert_eq!(out.percentiles.len(), 7);
    for (row, &p) in out.percentiles.iter().zip(pct.iter()) {
        assert_eq!(row.percentile, p);
        assert!(row.value.is_finite());
        match p {
            25.0 | 50.0 | 75.0 => assert!(row.tukey_hinge.is_some()),
            _ => assert!(row.tukey_hinge.is_none()),
        }
    }
    assert_eq!(out.percentiles[3].value, d.median, "50% row = median");

    // Extremes: 5 lowest / 5 highest cases, ranks ascending.
    let sorted = valid_sorted(&y);
    assert_eq!(out.extremes_low.len(), 5);
    assert_eq!(out.extremes_high.len(), 5);
    for (i, row) in out.extremes_low.iter().enumerate() {
        assert_eq!(row.rank, i + 1);
        assert_eq!(row.value, sorted[i]);
    }
    for (i, row) in out.extremes_high.iter().enumerate() {
        assert_eq!(row.rank, i + 1);
        assert_eq!(row.value, sorted[799 - i]);
    }

    // Normality tests: both rows present, both non-significant.
    let sw = normality_row(&out, "Shapiro-Wilk").expect("SW row");
    assert_eq!(sw.df, 800);
    assert!(sw.statistic > 0.0 && sw.statistic <= 1.0);
    assert!(sw.p > 0.05, "SW p {}", sw.p);
    assert!(sw.footnote.is_none());
    assert!(matches!(sw.p_bound, PBound::None));
    let ks = normality_row(&out, "Kolmogorov-Smirnov").expect("KS row");
    assert_eq!(ks.df, 800);
    assert!(ks.statistic < 0.05, "KS D {}", ks.statistic);
    // Large n pushes D below the alpha .200 critical value -> the SPSS
    // lower-bound footnote (oracle: D = 0.0194 < C(800, .200)).
    assert!(
        (ks.p - 0.2).abs() < 1e-9,
        "KS p {} (expected lower bound .200)",
        ks.p
    );
    assert!(matches!(ks.p_bound, PBound::Lower));
    assert_eq!(ks.footnote, Some("Lilliefors Significance Correction"));

    // M-estimators fully populated (oracle runs all four tunings).
    let m = out.m_estimators.expect("M-estimators must run");
    assert!(m.huber.is_finite() && m.huber > 45.0 && m.huber < 55.0);
    assert!(m.andrews.is_finite() && m.hampel.is_finite() && m.tukey.is_finite());
}

// ---------------------------------------------------------------------------
// Scenario 2 — heterogeneous/non-linear: 70/30 Gaussian mixture.
// ---------------------------------------------------------------------------

#[test]
fn scenario2_mixture_skewed() {
    let y = column("scenario2_mixture_skewed.csv", "y");
    let gt = read_ground_truth(
        &data_dir().join("scenario2_mixture_skewed_ground_truth.json"),
    );
    let truth_y = truth(&gt, "y");
    let mu = truth_y.get("mean").as_f64(); // 0.9
    let variance = truth_y.get("variance").as_f64(); // 3.265

    let out = explore(&y, &options()).expect("mixture explore");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    let d = &out.stats;
    assert_eq!(d.n_valid, 600);
    assert_eq!(d.n_missing, 0);

    // Mean close to the analytic mixture mean (oracle 0.9346).
    assert!((d.mean - mu).abs() < 0.35, "mean {}", d.mean);
    // Sample variance near the analytic value (oracle 3.3576).
    let var = d.variance.expect("variance");
    assert!(
        (var - variance).abs() < 0.45,
        "variance {var} vs {variance}"
    );
    // Clearly right-skewed and non-normal (oracle skew 0.68).
    let skew = d.skewness.expect("skew");
    assert!(skew > 0.3, "skew {skew}");
    let kurt = d.kurtosis.expect("kurt");
    assert!(kurt > -1.5 && kurt < 2.0, "kurt {kurt}");
    // The mixture mean sits above the median (oracle gap 0.39).
    assert!(
        d.mean - d.median > 0.15,
        "mean {} median {}",
        d.mean,
        d.median
    );
    // Trimmed mean tracks the central mass (oracle 0.8632).
    assert!(d.trimmed_mean > 0.5 && d.trimmed_mean < 1.3);
    assert_eq!(out.percentiles[3].value, d.median);

    // Normality decisively rejected.
    let sw = normality_row(&out, "Shapiro-Wilk").expect("SW row");
    assert!(sw.p < 0.01, "SW p {}", sw.p);
    let ks = normality_row(&out, "Kolmogorov-Smirnov").expect("KS row");
    assert!(ks.statistic > 0.05, "KS D {}", ks.statistic);
    // D exceeds the .001 critical value for n = 600 -> SPSS `.000`.
    assert!((ks.p - 0.0).abs() < 1e-12, "KS p {}", ks.p);
    assert!(matches!(ks.p_bound, PBound::Upper));

    // M-estimators exist (positive spread).
    assert!(out.m_estimators.is_some());
}

// ---------------------------------------------------------------------------
// Scenario 3 — heavy noise: t3 rescaled to sd 10 + 2% gross outliers.
// ---------------------------------------------------------------------------

#[test]
fn scenario3_heavy_tail_outliers() {
    let y = column("scenario3_heavy_tail_outliers.csv", "y");
    let gt = read_ground_truth(
        &data_dir().join("scenario3_heavy_tail_outliers_ground_truth.json"),
    );
    let truth_y = truth(&gt, "y");
    let outlier_count = truth_y.get("outlier_count").as_usize();
    let outlier_shift = truth_y.get("outlier_shift").as_f64(); // 80

    let out = explore(&y, &options()).expect("heavy-tail explore");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    let d = &out.stats;
    assert_eq!(d.n_valid, 500);
    assert_eq!(d.n_missing, 0);

    // Heavy tails inflate the sd far beyond the nominal 10 (oracle
    // 16.3917).
    let sd = d.sd.expect("sd");
    assert!(sd > 11.0, "sd {sd} should exceed 11");
    // Median stays near the centre while the mean is dragged by outliers
    // (oracle median 0.537, mean -1.017).
    assert!(d.median.abs() < 2.0, "median {}", d.median);
    // Gross outliers: exactly the injected count lies beyond +/-60
    // (t3 draws essentially never reach that far on their own).
    let far = y
        .iter()
        .filter_map(|v| v.as_ref())
        .filter(|v| v.abs() > 0.75 * outlier_shift)
        .count();
    assert!(
        far >= outlier_count && far <= outlier_count + 2,
        "extreme values {far} must cover the {outlier_count} injected outliers"
    );
    // Tail diagnostics explode (oracle skew -1.95, kurt 16.69).
    let kurt = d.kurtosis.expect("kurt");
    assert!(kurt > 4.0, "kurt {kurt}");
    let skew = d.skewness.expect("skew");
    assert!(skew.abs() > 1.0, "skew {skew}");
    // The 5% trimmed mean is far less outlier-sensitive than the mean.
    assert!(d.trimmed_mean.abs() < 2.0, "trim {}", d.trimmed_mean);
    assert!(
        d.trimmed_mean.abs() < d.mean.abs(),
        "trim {} should beat mean {}",
        d.trimmed_mean,
        d.mean
    );

    // Normality decisively rejected.
    let sw = normality_row(&out, "Shapiro-Wilk").expect("SW row");
    assert!(sw.p < 0.001, "SW p {}", sw.p);
    let ks = normality_row(&out, "Kolmogorov-Smirnov").expect("KS row");
    assert!(ks.p < 0.001, "KS p {}", ks.p);

    // Order statistics stay coherent despite the contamination, and the
    // low extremes start at the minimum.
    assert!(d.min <= d.q1 && d.q1 <= d.median);
    assert!(d.median <= d.q3 && d.q3 <= d.max);
    assert_eq!(out.extremes_low[0].value, d.min);
    assert_eq!(out.extremes_high[0].value, d.max);
    for pair in out.extremes_low.windows(2) {
        assert!(pair[0].value <= pair[1].value);
    }
}

// ---------------------------------------------------------------------------
// Scenario 4 — edge cases: small n with missing values, constant column,
// tiny n = 8.
// ---------------------------------------------------------------------------

#[test]
fn scenario4_edge_small_missing_constant() {
    let gt =
        read_ground_truth(&data_dir().join("scenario4_edge_cases_ground_truth.json"));

    // (a) n = 60 with missing values: one informational warning, all
    // statistics computed on the 53 valid cases.
    let y_small = column("scenario4a_small_n_missing.csv", "y");
    let truth_small = truth(&gt, "y_small_n_missing");
    let n_missing = truth_small.get("n_missing").as_usize(); // 7
    let n_valid = truth_small.get("n_valid").as_usize(); // 53
    assert_eq!(n_valid + n_missing, 60);

    let out = explore(&y_small, &options()).expect("small-n explore");
    let d = &out.stats;
    assert_eq!(d.n_valid, n_valid);
    assert_eq!(d.n_missing, n_missing);
    assert_eq!(out.warnings.len(), 1, "warnings: {:?}", out.warnings);
    assert!(
        out.warnings[0].contains(&format!("{n_missing} missing value(s)")),
        "warning {}",
        out.warnings[0]
    );
    // SW (3..=5000), KS (>= 4), skew/kurt (n >= 3) and the CI all run.
    assert!(
        normality_row(&out, "Shapiro-Wilk").is_some(),
        "SW must run for n = 53"
    );
    assert!(
        normality_row(&out, "Kolmogorov-Smirnov").is_some(),
        "KS must run for n >= 4"
    );
    let mean = d.mean;
    let sd = d.sd.expect("sd");
    assert!((mean - 10.0).abs() < 4.0, "mean {mean} (true 10)");
    assert!(sd > 1.2 && sd < 3.5, "sd {sd} (true 2)");
    assert!(d.skewness.is_some() && d.ci_mean.is_some());
    let sw = normality_row(&out, "Shapiro-Wilk").expect("SW row");
    assert!(sw.p > 0.05, "SW p {}", sw.p);
    let ks = normality_row(&out, "Kolmogorov-Smirnov").expect("KS row");
    assert!(
        (ks.p - 0.2).abs() < 1e-9,
        "KS p {} (oracle lower bound)",
        ks.p
    );
    assert!(matches!(ks.p_bound, PBound::Lower));

    // (b) constant column: Ok, zero spread, tests omitted with warnings.
    let y_constant = column("scenario4b_constant.csv", "y");
    let out = explore(&y_constant, &options()).expect("constant column");
    let d = &out.stats;
    assert_eq!(d.n_valid, 60);
    assert_eq!(d.sd, Some(0.0));
    assert_eq!(d.variance, Some(0.0));
    assert_eq!(d.se_mean, Some(0.0));
    assert_eq!(d.min, 7.0);
    assert_eq!(d.max, 7.0);
    assert_eq!(d.median, 7.0);
    assert_eq!(d.trimmed_mean, 7.0);
    // With zero standard error the t-interval collapses to the point.
    assert_eq!(d.ci_mean, Some((7.0, 7.0)));
    // Shape statistics are undefined (zero variance).
    assert!(d.skewness.is_none());
    assert!(d.kurtosis.is_none());
    assert!(d.skewness_se.is_none());
    assert!(d.kurtosis_se.is_none());
    // Both normality rows and the M-estimators are omitted.
    assert!(out.normality.is_empty());
    assert!(out.m_estimators.is_none());
    let joined = out.warnings.join(" | ");
    assert_eq!(out.warnings.len(), 4, "warnings: {joined}");
    for expected in [
        "zero variance",
        "Shapiro-Wilk undefined: all values are equal",
        "Kolmogorov-Smirnov undefined: zero standard deviation",
        "M-estimators undefined",
    ] {
        assert!(joined.contains(expected), "missing {expected} in {joined}");
    }
    // Percentiles of a constant column are all 7.
    for row in &out.percentiles {
        assert_eq!(row.value, 7.0);
    }
    assert_eq!(out.extremes_low.len(), 5);
    assert!(out.extremes_low.iter().all(|r| r.value == 7.0));
    assert!(out.extremes_high.iter().all(|r| r.value == 7.0));

    // (c) tiny n = 8 column.
    let y_tiny = column("scenario4c_tiny.csv", "y");
    let out = explore(&y_tiny, &options()).expect("tiny column");
    assert_eq!(out.stats.n_valid, 8);
    assert_eq!(out.stats.n_missing, 0);
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    let d = &out.stats;
    assert!(d.min < d.median && d.median < d.max);
    assert!(d.q1 <= d.median && d.median <= d.q3);
    assert!(d.sd.expect("sd") > 0.0);
    assert!(d.ci_mean.is_some());
    assert!(d.skewness.is_some() && d.kurtosis.is_some());
    let sw = normality_row(&out, "Shapiro-Wilk").expect("SW row");
    assert_eq!(sw.df, 8);
    assert!(sw.statistic > 0.0 && sw.statistic <= 1.0);
    assert!((0.0..=1.0).contains(&sw.p));
    let ks = normality_row(&out, "Kolmogorov-Smirnov").expect("KS row");
    assert!(ks.statistic <= 0.6, "KS D {}", ks.statistic);
    assert!((0.0..=1.0).contains(&ks.p));
    // n = 8 > extreme_count = 5: five cases per side.
    assert_eq!(out.extremes_low.len(), 5);
    assert_eq!(out.extremes_high.len(), 5);
}

// ---------------------------------------------------------------------------
// Integrity: the stored files are exactly what the generator produces.
// ---------------------------------------------------------------------------

#[test]
fn stored_datasets_match_generator() {
    let tmp = std::env::temp_dir().join(format!(
        "stat-methods-regen-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    realistic_dgp::write_all(&tmp);
    let stored = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/synthetic_data");
    compare_trees(&stored, &tmp);
    let _ = std::fs::remove_dir_all(&tmp);
}

fn compare_trees(stored: &PathBuf, regenerated: &PathBuf) {
    // The generator owns the CSV + ground_truth.json pairs; the folder
    // READMEs are hand-maintained documentation and are not produced by
    // `write_all`, so they are excluded from the byte comparison.
    let is_generated = |name: &String| !name.ends_with("README.md");
    let stored_names: Vec<String> =
        walk(stored, "").into_iter().filter(is_generated).collect();
    let regen_names: Vec<String> =
        walk(regenerated, "").into_iter().filter(is_generated).collect();
    if stored_names != regen_names {
        let missing: Vec<&String> = stored_names
            .iter()
            .filter(|n| !regen_names.contains(n))
            .collect();
        let extra: Vec<&String> = regen_names
            .iter()
            .filter(|n| !stored_names.contains(n))
            .collect();
        println!(
            "::error::integrity file-set mismatch; missing-in-regen={missing:?} \
             extra-in-regen={extra:?}"
        );
    }
    assert_eq!(stored_names, regen_names, "file sets must match");
    for name in &stored_names {
        let a = std::fs::read(stored.join(name)).expect("read stored");
        let b = std::fs::read(regenerated.join(name)).expect("read regen");
        if a != b {
            let idx = a
                .iter()
                .zip(b.iter())
                .position(|(x, y)| x != y)
                .unwrap_or(a.len().min(b.len()));
            println!(
                "::error::integrity content mismatch {name}: stored_len={} \
                 regen_len={} first_diff_byte={idx} stored_snip={:?} regen_snip={:?}",
                a.len(),
                b.len(),
                &a[idx.saturating_sub(16)..(idx + 16).min(a.len())],
                &b[idx.saturating_sub(16)..(idx + 16).min(b.len())],
            );
            panic!("content mismatch for {name}");
        }
    }
}

/// All files under `root`, as sorted `/`-separated relative paths.
fn walk(root: &PathBuf, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let entries = std::fs::read_dir(root).unwrap_or_else(|e| {
        panic!("read_dir {}: {e}", root.display());
    });
    for entry in entries {
        let entry = entry.expect("dir entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if entry.file_type().expect("file type").is_dir() {
            out.extend(walk(&entry.path(), &rel));
        } else {
            out.push(rel);
        }
    }
    out.sort();
    out
}
