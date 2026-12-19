//! Scenario and unit tests for `general.crosstabs.association_fisher`.
//!
//! Each scenario reads its stored dataset from
//! `tests/synthetic_data/general/crosstabs/association_fisher` plus the
//! matching `ground_truth.json`. Thresholds were pre-validated with an
//! independent Python oracle (exact hypergeometric probabilities as
//! `fractions.Fraction`, two-sided tail = sum of table probabilities no
//! greater than the observed table) on the exact stored files; the
//! values quoted in comments are that oracle's output. Unit anchors
//! reproduce published worked examples: Fisher's tea-tasting table
//! [[3, 1], [1, 3]] with two-sided p = 34/70, and the symmetry checks
//! on [[6, 1], [1, 6]].

#[path = "../../common/realistic_dgp.rs"]
mod realistic_dgp;

use realistic_dgp::{read_csv, read_ground_truth, Json};
use stat_methods::general::crosstabs::association_fisher::{
    association_fisher, Alternative, FisherError, FisherOptions,
    FisherOutput,
};
use stat_methods::special::log_gamma;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/synthetic_data/general/crosstabs/association_fisher")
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

/// Observed-table probability under the fixed margins, computed from
/// the same log-gamma series as the engine: P = prod R! prod C! /
/// (N! prod n!). Used for the one-sided identity checks.
fn log_table_probability<T: AsRef<[u64]>>(
    table: &[T],
    row_totals: &[u64],
    col_totals: &[u64],
) -> f64 {
    let n: u64 = row_totals.iter().sum();
    let log_marginal = row_totals
        .iter()
        .map(|&v| log_gamma(v as f64 + 1.0))
        .sum::<f64>()
        + col_totals
            .iter()
            .map(|&v| log_gamma(v as f64 + 1.0))
            .sum::<f64>()
        - log_gamma(n as f64 + 1.0);
    log_marginal
        - table
            .iter()
            .flat_map(|row| row.as_ref())
            .map(|&v| log_gamma(v as f64 + 1.0))
            .sum::<f64>()
}

/// Shared checks: marginals, category codes and the observed grid.
fn check_table(out: &FisherOutput, observed: &[[u64; 2]]) {
    for (i, row) in observed.iter().enumerate() {
        assert_eq!(&out.observed[i], row, "observed row {i}");
    }
    let n: u64 = observed.iter().flatten().sum();
    assert_eq!(out.row_totals.iter().sum::<u64>(), n, "row totals sum");
    assert_eq!(out.col_totals.iter().sum::<u64>(), n, "col totals sum");
}

// ---------------------------------------------------------------------------
// Scenario 1 — baseline ideal: independent 2 x 2, n = 600. Also carries
// the two-sided/one-sided identity p(>=) + p(<=) = 1 + p(obs).
// ---------------------------------------------------------------------------

#[test]
fn scenario1_independent_2x2() {
    let row = column("scenario1_independent_2x2.csv", "row_var");
    let col = column("scenario1_independent_2x2.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario1_independent_2x2_ground_truth.json"),
    );
    assert!(truth(&gt, "independent").as_bool());

    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("independent 2 x 2");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    assert_eq!(out.n_valid, 600);
    assert_eq!(out.n_missing, 0);
    assert_eq!(out.alternative, Alternative::TwoSided);
    assert_eq!(out.row_values, [1.0, 2.0]);
    assert_eq!(out.col_values, [1.0, 2.0]);

    // Oracle: [[163, 145], [160, 132]]; marginals 308/292 x 323/277.
    check_table(&out, &[[163, 145], [160, 132]]);
    assert_eq!(out.row_totals, [308, 292]);
    assert_eq!(out.col_totals, [323, 277]);

    // Oracle: 278 tables share these margins; two-sided p =
    // 0.68228833831280933, observed table p = 0.058755330791148648.
    assert_eq!(out.tables_enumerated, 278);
    let p = out.p_value.expect("two-sided p");
    assert_rel(p, 0.68228833831280933, 1e-9, "two-sided p");
    let p_obs = log_table_probability(
        &[[163, 145], [160, 132]],
        &[308, 292],
        &[323, 277],
    )
    .exp();
    assert_rel(p_obs, 0.058755330791148648, 1e-9, "observed p");
    assert!(p >= p_obs, "two-sided includes the observed table");

    // One-sided tails on the same table: p(>=) = 0.7059763419228251,
    // p(<=) = 0.35277898886832348 with p(>=) + p(<=) = 1 + p(obs).
    let greater = association_fisher(
        &row,
        &col,
        &FisherOptions {
            alternative: Alternative::Greater,
            ..FisherOptions::default()
        },
    )
    .expect("greater");
    let less = association_fisher(
        &row,
        &col,
        &FisherOptions {
            alternative: Alternative::Less,
            ..FisherOptions::default()
        },
    )
    .expect("less");
    let g = greater.p_value.expect("greater p");
    let l = less.p_value.expect("less p");
    assert_rel(g, 0.7059763419228251, 1e-9, "greater p");
    assert_rel(l, 0.35277898886832348, 1e-9, "less p");
    assert_eq!(greater.tables_enumerated, 278);
    assert_eq!(less.tables_enumerated, 278);
    // Exact identity: p(>=) + p(<=) = 1 + p(obs). The engine sums
    // Lanczos log-gamma terms whose intrinsic noise (~1e-11 per term)
    // bounds the achievable agreement, so 1e-9 still pins the
    // combinatorics (any wrong-tail bug moves this by orders of
    // magnitude more).
    assert!(
        ((g + l) - (1.0 + p_obs)).abs() < 1e-9,
        "one-sided identity violated: g + l = {:.17e}, 1 + p_obs = {:.17e}",
        g + l,
        1.0 + p_obs
    );
}

// ---------------------------------------------------------------------------
// Scenario 2 — heterogeneous/non-linear: strong population odds ratio
// 7 (n = 500) driving an extreme exact p-value.
// ---------------------------------------------------------------------------

#[test]
fn scenario2_associated_2x2() {
    let row = column("scenario2_associated_2x2.csv", "row_var");
    let col = column("scenario2_associated_2x2.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario2_associated_2x2_ground_truth.json"),
    );
    assert!(!truth(&gt, "independent").as_bool());

    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("associated 2 x 2");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    assert_eq!(out.n_valid, 500);
    assert_eq!(out.n_missing, 0);

    // Oracle: [[193, 64], [71, 172]]; marginals 257/243 x 264/236.
    check_table(&out, &[[193, 64], [71, 172]]);
    assert_eq!(out.row_totals, [257, 243]);
    assert_eq!(out.col_totals, [264, 236]);

    // Oracle: 237 tables; two-sided p = 2.4417585725886275e-25 with
    // observed table p = 1.5090900687962898e-25 — the observed table
    // is essentially the most probable one, yet thousands of tables
    // are no more probable under the strong association.
    assert_eq!(out.tables_enumerated, 237);
    let p = out.p_value.expect("two-sided p");
    assert_rel(p, 2.4417585725886275e-25, 1e-9, "two-sided p");

    let greater = association_fisher(
        &row,
        &col,
        &FisherOptions {
            alternative: Alternative::Greater,
            ..FisherOptions::default()
        },
    )
    .expect("greater");
    let less = association_fisher(
        &row,
        &col,
        &FisherOptions {
            alternative: Alternative::Less,
            ..FisherOptions::default()
        },
    )
    .expect("less");
    assert_rel(
        greater.p_value.expect("greater p"),
        1.7437228782139236e-25,
        1e-9,
        "greater p",
    );
    // The observed cell sits in the upper tail: p(<=) covers (almost)
    // the whole support; Lanczos term noise (~1e-11) keeps it just
    // below 1 instead of exactly 1.
    let l = less.p_value.expect("less p");
    assert!((l - 1.0).abs() < 1e-9, "less p {l}");
    // Extremity sanity: one-sided tail no larger than two-sided sum.
    assert!(greater.p_value.expect("g") <= p * 1.000001);
}

// ---------------------------------------------------------------------------
// Scenario 3 — heavy-tail/r×c: 2 x 3 table (n = 600) where the exact
// Fisher-Freeman-Halton tail runs over 28,989 tables; one-sided
// variants are undefined and rejected.
// ---------------------------------------------------------------------------

#[test]
fn scenario3_rxc_2x3() {
    let row = column("scenario3_rxc_2x3.csv", "row_var");
    let col = column("scenario3_rxc_2x3.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario3_rxc_2x3_ground_truth.json"),
    );
    assert_eq!(truth(&gt, "col_codes").as_array().len(), 3);

    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("2 x 3 exact");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    assert_eq!(out.n_valid, 600);
    assert_eq!(out.row_values, [1.0, 2.0]);
    assert_eq!(out.col_values, [1.0, 2.0, 3.0]);

    // Oracle: [[184, 77, 26], [55, 102, 156]].
    for (i, expected) in [[184u64, 77, 26], [55, 102, 156]]
        .iter()
        .enumerate()
    {
        assert_eq!(&out.observed[i], expected, "observed row {i}");
    }
    assert_eq!(out.row_totals, [287, 313]);
    assert_eq!(out.col_totals, [239, 179, 182]);

    // Oracle: 28,989 tables; two-sided p = 2.1516930614977923e-39.
    assert_eq!(out.tables_enumerated, 28989);
    let p = out.p_value.expect("two-sided p");
    assert_rel(p, 2.1516930614977923e-39, 1e-9, "two-sided p");

    // One-sided tails order n_11 and exist only for 2 x 2 tables.
    for alternative in [Alternative::Greater, Alternative::Less] {
        let err = association_fisher(
            &row,
            &col,
            &FisherOptions {
                alternative,
                ..FisherOptions::default()
            },
        )
        .expect_err("one-sided on 2 x 3");
        assert_eq!(
            err,
            FisherError::InvalidOption(
                "one-sided alternatives are only defined for 2x2 tables"
            )
        );
    }
}

// ---------------------------------------------------------------------------
// Scenario 4 — edge cases: small 3 x 3 with missingness, a constant
// column variable and an all-missing column pair.
// ---------------------------------------------------------------------------

#[test]
fn scenario4_edge_cases() {
    // 4a — n = 60 drawn, 55 complete pairs, 5 missing.
    let row = column("scenario4a_small_3x3.csv", "row_var");
    let col = column("scenario4a_small_3x3.csv", "col_var");
    let gt = read_ground_truth(
        &data_dir().join("scenario4_edge_cases_ground_truth.json"),
    );
    assert_eq!(truth(&gt, "small_3x3").get("n_missing").as_usize(), 5);
    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("small 3 x 3");
    assert_eq!(out.n_valid, 55);
    assert_eq!(out.n_missing, 5);
    assert_eq!(out.warnings, ["5 missing value(s) excluded".to_string()]);
    for (i, expected) in [[11u64, 6, 5], [3, 11, 5], [3, 2, 9]]
        .iter()
        .enumerate()
    {
        assert_eq!(&out.observed[i], expected, "observed row {i}");
    }

    // Oracle: 16,580 tables; two-sided p = 0.011638676345279897 with
    // observed table p = 1.1448396395834616e-05 — small samples make
    // the exact tail far wider than the observed table alone.
    assert_eq!(out.tables_enumerated, 16580);
    let p = out.p_value.expect("two-sided p");
    assert_rel(p, 0.011638676345279897, 1e-9, "two-sided p");
    let p_obs = log_table_probability(
        &[[11, 6, 5], [3, 11, 5], [3, 2, 9]],
        &[22, 19, 14],
        &[17, 19, 19],
    )
    .exp();
    assert_rel(p_obs, 1.1448396395834616e-05, 1e-9, "observed p");
    assert!(p >= p_obs, "two-sided includes the observed table");

    // 4b — constant column variable: every case shares one column
    // category; the exact test is omitted with a warning.
    let row = column("scenario4b_constant_col.csv", "row_var");
    let col = column("scenario4b_constant_col.csv", "col_var");
    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("constant column runs");
    assert_eq!(out.n_valid, 150);
    assert_eq!(out.row_values, [1.0, 2.0]);
    assert_eq!(out.col_values, [1.0]);
    assert_eq!(out.observed, [[59], [91]]);
    assert_eq!(out.row_totals, [59, 91]);
    assert_eq!(out.col_totals, [150]);
    assert!(out.p_value.is_none());
    assert_eq!(out.tables_enumerated, 0);
    assert_eq!(
        out.warnings,
        ["fisher's exact test requires at least two categories in both \
            variables; test omitted"
            .to_string()]
    );

    // 4c — every case missing: no valid pairs at all.
    let row = column("scenario4c_all_missing.csv", "row_var");
    let col = column("scenario4c_all_missing.csv", "col_var");
    let err = association_fisher(&row, &col, &FisherOptions::default())
        .expect_err("all missing");
    assert_eq!(err, FisherError::NoValidCases);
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

/// Symmetry anchor: for [[6, 1], [1, 6]] the eight tables of the
/// margin have probabilities P(a) = C(7,a)^2 / C(14, 7); the
/// two-sided tail is (P0 + P1 + P6 + P7) = 100/3432, the upper tail
/// P(6) + P7 = 50/3432 and the lower tail 1 - P7 = 3431/3432.
#[test]
fn anchor_symmetry_six_one_six() {
    let (row, col) = pairs(&[[6, 1], [1, 6]]);
    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("6 1 1 6");
    assert!(out.warnings.is_empty(), "warnings: {:?}", out.warnings);
    assert_eq!(out.n_valid, 14);
    check_table(&out, &[[6, 1], [1, 6]]);
    assert_eq!(out.row_totals, [7, 7]);
    assert_eq!(out.col_totals, [7, 7]);
    assert_eq!(out.tables_enumerated, 8);
    let p = out.p_value.expect("two-sided");
    assert_rel(p, 100.0 / 3432.0, 1e-12, "two-sided");

    let greater = association_fisher(
        &row,
        &col,
        &FisherOptions {
            alternative: Alternative::Greater,
            ..FisherOptions::default()
        },
    )
    .expect("greater");
    assert_rel(
        greater.p_value.expect("greater"),
        50.0 / 3432.0,
        1e-12,
        "greater",
    );

    let less = association_fisher(
        &row,
        &col,
        &FisherOptions {
            alternative: Alternative::Less,
            ..FisherOptions::default()
        },
    )
    .expect("less");
    // The lower tail sums seven near-1-scale terms; the Lanczos
    // series' ~1e-11 term noise accumulates, so this anchor pins the
    // combinatorics at 1e-10 rather than machine precision.
    assert_rel(
        less.p_value.expect("less"),
        3431.0 / 3432.0,
        1e-10,
        "less",
    );
    // And the exact one-sided identity holds at the same accuracy.
    let greater_p = greater.p_value.expect("greater");
    let p_obs = 49.0 / 3432.0;
    assert!(
        ((greater_p + less.p_value.expect("less")) - (1.0 + p_obs)).abs()
            < 1e-10,
        "identity"
    );
}

/// Fisher's tea-tasting example: [[3, 1], [1, 3]] has two-sided
/// p = 34/70 = 0.4857... (sum of P(0), P(1), P(3), P(4)).
#[test]
fn anchor_tea_tasting() {
    let (row, col) = pairs(&[[3, 1], [1, 3]]);
    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("tea table");
    assert_eq!(out.n_valid, 8);
    check_table(&out, &[[3, 1], [1, 3]]);
    assert_eq!(out.tables_enumerated, 5);
    let p = out.p_value.expect("two-sided");
    assert_rel(p, 34.0 / 70.0, 1e-12, "tea two-sided");
    // Exactly one table of the margin is more probable than the
    // observed one: the balanced table with P = 36/70, so the tail
    // covers 1 - 36/70 = 34/70.
    assert_rel(1.0 - p, 36.0 / 70.0, 1e-12, "excluded balanced table");
}

#[test]
fn errors_and_option_guards() {
    let options = FisherOptions::default();

    let err = association_fisher(&[Some(1.0)], &[Some(1.0), Some(2.0)], &options)
        .expect_err("length mismatch");
    assert_eq!(
        err,
        FisherError::LengthMismatch { row: 1, col: 2 }
    );

    let mut row = vec![Some(1.0); 4];
    row[2] = Some(f64::INFINITY);
    let err = association_fisher(&row, &[Some(1.0); 4], &options)
        .expect_err("non-finite");
    assert_eq!(err, FisherError::InvalidValue(2));

    let none = vec![None::<f64>; 4];
    let err = association_fisher(&none, &none, &options)
        .expect_err("no valid cases");
    assert_eq!(err, FisherError::NoValidCases);
    assert_eq!(
        err.to_string(),
        "no valid cases with both variables present"
    );
    let _: &dyn std::error::Error = &FisherError::NoValidCases;

    // max_tables must leave room for at least one table.
    let err = association_fisher(
        &[Some(1.0), Some(2.0)],
        &[Some(1.0), Some(2.0)],
        &FisherOptions {
            max_tables: 0,
            ..FisherOptions::default()
        },
    )
    .expect_err("max_tables 0");
    assert_eq!(
        err,
        FisherError::InvalidOption("max_tables must be at least 1")
    );

    // The enumeration limit is enforced before any summing.
    let (row, col) = pairs(&[[6, 1], [1, 6]]);
    let err = association_fisher(
        &row,
        &col,
        &FisherOptions {
            max_tables: 5,
            ..FisherOptions::default()
        },
    )
    .expect_err("table limit");
    assert_eq!(err, FisherError::TooManyTables { limit: 5 });
}

/// The two-sided tail always contains the observed table and never
/// exceeds one.
#[test]
fn two_sided_bounds() {
    let (row, col) = pairs(&[[12, 3], [6, 9]]);
    let out = association_fisher(&row, &col, &FisherOptions::default())
        .expect("bounds table");
    let p = out.p_value.expect("p");
    let p_obs =
        log_table_probability(&[[12, 3], [6, 9]], &[15, 15], &[18, 12]).exp();
    assert!(p >= p_obs, "p {p} < p_obs {p_obs}");
    assert!(p <= 1.0, "p {p}");
    // a = n11 ranges over [max(0, 15+18-30), min(15, 18)] = [3, 15].
    assert_eq!(out.tables_enumerated, 13);
}
