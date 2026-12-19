//! `general.crosstabs.association_chi_square` — Pearson chi-square test of
//! association (independence) for two categorical variables, reported in
//! the shape of the SPSS CROSSTABS "Chi-Square Tests" table.
//!
//! Output rows (SPSS naming, one [`ChiSquareTest`] per row):
//!
//! * **Pearson Chi-Square** — `X² = Σ (O - E)² / E` over the r x c table,
//!   `df = (r - 1)(c - 1)`, upper-tail p from [`special::chi_square_sf`];
//! * **Continuity Correction** (2 x 2 tables only, Yates 1934) —
//!   `Σ max(0, |O - E| - 0.5)² / E`, `df = 1`;
//! * **Likelihood Ratio** — `G² = 2 Σ O ln(O/E)` over cells with `O > 0`,
//!   `df = (r - 1)(c - 1)`;
//! * **Linear-by-Linear Association** (Mantel 1963 trend test) —
//!   `(N - 1) r²` where `r` is the Pearson correlation of the numeric
//!   category codes, `df = 1`; for 2 x 2 tables this equals
//!   `N(ad - bc)² / ((a+b)(c+d)(a+c)(b+d))`.
//!
//! Expected counts are `E_ij = R_i C_j / N`; the SPSS footnote reports how
//! many cells fall below 5 together with the minimum expected count, and
//! [`ChiSquareOutput::cochran_ok`] applies Cochran's (1954) rule (no
//! expected count below 1 and at most 20% of cells below 5).
//!
//! Cases are used pairwise: a case counts only when both variables are
//! present. Categories are the observed values in ascending order;
//! zero-count categories are not reported (SPSS behaviour). When either
//! variable is constant (`r < 2` or `c < 2`) the test has zero degrees of
//! freedom and is omitted with a warning.
//!
//! References: Pearson (1900) DOI `10.1093/biomet/1.2-4.215`;
//! Yates (1934) DOI `10.2307/2983604`; Mantel (1963) DOI
//! `10.1080/01621459.1963.10500879`; Cochran (1954) DOI
//! `10.1093/biomet/41.3-4.227`. Search log:
//! `docs/literature/crosstabs-association_chi_square.md`.

use std::fmt;

use crate::special;

/// Failures that make a chi-square association request unrunnable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChiSquareError {
    /// No case has both variables present.
    NoValidCases,
    /// The two columns have different lengths.
    LengthMismatch {
        /// Entries in the row-variable column.
        row: usize,
        /// Entries in the column-variable column.
        col: usize,
    },
    /// The input holds a non-finite value at the given 0-based case index.
    InvalidValue(usize),
}

impl fmt::Display for ChiSquareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChiSquareError::NoValidCases => {
                write!(f, "no valid cases with both variables present")
            }
            ChiSquareError::LengthMismatch { row, col } => write!(
                f,
                "row variable has {row} cases but column variable has {col}"
            ),
            ChiSquareError::InvalidValue(idx) => {
                write!(f, "non-finite value at case index {idx}")
            }
        }
    }
}

impl std::error::Error for ChiSquareError {}

/// Request options; the defaults reproduce the standard SPSS Chi-Square
/// Tests table (Pearson plus all companion rows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChiSquareOptions {
    /// Compute the Yates continuity-correction row (applies to 2 x 2
    /// tables only; ignored otherwise).
    pub continuity_correction: bool,
    /// Compute the likelihood-ratio row.
    pub likelihood_ratio: bool,
    /// Compute the linear-by-linear (Mantel trend) row.
    pub linear_by_linear: bool,
}

impl Default for ChiSquareOptions {
    fn default() -> Self {
        ChiSquareOptions {
            continuity_correction: true,
            likelihood_ratio: true,
            linear_by_linear: true,
        }
    }
}

/// One row of the SPSS Chi-Square Tests table.
#[derive(Debug, Clone, PartialEq)]
pub struct ChiSquareTest {
    /// Test statistic.
    pub statistic: f64,
    /// Degrees of freedom.
    pub df: u64,
    /// Upper-tail p-value of the chi-square distribution.
    pub p: f64,
}

/// Complete chi-square association output.
#[derive(Debug, Clone, PartialEq)]
pub struct ChiSquareOutput {
    /// Cases with both variables present.
    pub n_valid: usize,
    /// Cases excluded because at least one variable is missing.
    pub n_missing: usize,
    /// Row-variable categories, ascending.
    pub row_values: Vec<f64>,
    /// Column-variable categories, ascending.
    pub col_values: Vec<f64>,
    /// Observed counts, `row x col`.
    pub observed: Vec<Vec<u64>>,
    /// Expected counts under independence, `row x col`.
    pub expected: Vec<Vec<f64>>,
    /// Row marginal totals.
    pub row_totals: Vec<u64>,
    /// Column marginal totals.
    pub col_totals: Vec<u64>,
    /// `None` when either variable is constant (df would be 0).
    pub pearson: Option<ChiSquareTest>,
    /// `None` unless the table is 2 x 2 and the option is enabled.
    pub continuity_correction: Option<ChiSquareTest>,
    /// `None` when disabled or when the test is omitted.
    pub likelihood_ratio: Option<ChiSquareTest>,
    /// `None` when disabled or when the test is omitted.
    pub linear_by_linear: Option<ChiSquareTest>,
    /// Smallest expected count in the table.
    pub min_expected: f64,
    /// Cells with expected count below 5.
    pub cells_below_5: usize,
    /// Percentage of cells with expected count below 5.
    pub pct_cells_below_5: f64,
    /// Cochran (1954): no expected count below 1 and at most 20% of
    /// cells below 5.
    pub cochran_ok: bool,
    /// SPSS-style footnote describing the expected counts.
    pub footnote: String,
    /// Warnings (missing cases, omitted tests, sparse expected counts).
    pub warnings: Vec<String>,
}

/// Run the chi-square test of association on two categorical columns.
///
/// `row` and `col` must have equal length; `None` marks missing, every
/// present value must be finite. Categories are the observed values in
/// ascending order over cases where **both** variables are present
/// (pairwise deletion, SPSS CROSSTABS behaviour).
///
/// ```
/// use stat_methods::general::crosstabs::association_chi_square::{
///     association_chi_square, ChiSquareOptions,
/// };
/// let row = [Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
/// let col = [Some(1.0), Some(2.0), Some(1.0), Some(2.0)];
/// let out = association_chi_square(&row, &col, &ChiSquareOptions::default())
///     .unwrap();
/// let pearson = out.pearson.unwrap();
/// assert_eq!(pearson.df, 1);
/// assert!((pearson.statistic - 0.0).abs() < 1e-12);
/// assert!((pearson.p - 1.0).abs() < 1e-9);
/// ```
pub fn association_chi_square(
    row: &[Option<f64>],
    col: &[Option<f64>],
    options: &ChiSquareOptions,
) -> Result<ChiSquareOutput, ChiSquareError> {
    if row.len() != col.len() {
        return Err(ChiSquareError::LengthMismatch {
            row: row.len(),
            col: col.len(),
        });
    }

    // Pairwise-complete cases; a non-finite entry is reported by case
    // index (both columns share the case index).
    let mut valid: Vec<(f64, f64)> = Vec::with_capacity(row.len());
    for (idx, (&r, &c)) in row.iter().zip(col).enumerate() {
        if let Some(v) = r {
            if !v.is_finite() {
                return Err(ChiSquareError::InvalidValue(idx));
            }
        }
        if let Some(v) = c {
            if !v.is_finite() {
                return Err(ChiSquareError::InvalidValue(idx));
            }
        }
        if let (Some(r), Some(c)) = (r, c) {
            valid.push((r, c));
        }
    }
    if valid.is_empty() {
        return Err(ChiSquareError::NoValidCases);
    }

    let n_valid = valid.len();
    let n_missing = row.len() - n_valid;
    let mut warnings: Vec<String> = Vec::new();
    if n_missing > 0 {
        warnings.push(format!(
            "{n_missing} missing value(s) excluded"
        ));
    }

    // Categories from the valid pairs, ascending (f64 has no Ord, so a
    // sort replaces a keyed map).
    let mut sorted = valid.clone();
    sorted.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .expect("finite row values")
            .then(a.1.partial_cmp(&b.1).expect("finite col values"))
    });
    // Rows are grouped by the sort, so consecutive pushes dedup; the
    // column sequence interleaves across row blocks, so it is collected
    // whole and deduplicated after its own sort.
    let mut row_values: Vec<f64> = Vec::new();
    let mut col_values: Vec<f64> = Vec::new();
    for &(r, c) in &sorted {
        if row_values.last() != Some(&r) {
            row_values.push(r);
        }
        col_values.push(c);
    }
    col_values.sort_by(|a, b| a.partial_cmp(b).expect("finite col values"));
    col_values.dedup();

    let r_count = row_values.len();
    let c_count = col_values.len();
    let mut observed = vec![vec![0u64; c_count]; r_count];
    for &(r, c) in &sorted {
        let i = row_values
            .iter()
            .position(|&v| v == r)
            .expect("row category present");
        let j = col_values
            .iter()
            .position(|&v| v == c)
            .expect("col category present");
        observed[i][j] += 1;
    }
    let row_totals: Vec<u64> = observed.iter().map(|r| r.iter().sum()).collect();
    let mut col_totals = vec![0u64; c_count];
    for row in &observed {
        for (j, &count) in row.iter().enumerate() {
            col_totals[j] += count;
        }
    }

    // Expected counts under independence.
    let n_f = n_valid as f64;
    let expected: Vec<Vec<f64>> = observed
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, &_)| row_totals[i] as f64 * col_totals[j] as f64 / n_f)
                .collect()
        })
        .collect();

    let min_expected = expected
        .iter()
        .flatten()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let cells_below_5 = expected.iter().flatten().filter(|&&e| e < 5.0).count();
    let total_cells = r_count * c_count;
    let pct_cells_below_5 = 100.0 * cells_below_5 as f64 / total_cells as f64;
    let cochran_ok = min_expected >= 1.0 && pct_cells_below_5 <= 20.0;
    let footnote = format!(
        "{cells_below_5} cells ({pct_cells_below_5:.1}%) have expected count \
        less than 5. The minimum expected count is {min_expected:.2}."
    );
    if !cochran_ok {
        warnings.push(format!(
            "expected counts below 5 in {cells_below_5} of {total_cells} \
            cells ({pct_cells_below_5:.1}%, limit 20%)"
        ));
        if min_expected < 1.0 {
            warnings.push(format!(
                "minimum expected count {min_expected:.2} is below 1"
            ));
        }
    }

    // Zero degrees of freedom: either variable is constant.
    if r_count < 2 || c_count < 2 {
        warnings.push(
            "chi-square test requires at least two categories in both \
            variables; test omitted"
                .to_string(),
        );
        return Ok(ChiSquareOutput {
            n_valid,
            n_missing,
            row_values,
            col_values,
            observed,
            expected,
            row_totals,
            col_totals,
            pearson: None,
            continuity_correction: None,
            likelihood_ratio: None,
            linear_by_linear: None,
            min_expected,
            cells_below_5,
            pct_cells_below_5,
            cochran_ok,
            footnote,
            warnings,
        });
    }

    let df = ((r_count - 1) * (c_count - 1)) as u64;

    // Pearson chi-square.
    let statistic: f64 = observed
        .iter()
        .zip(&expected)
        .flat_map(|(o_row, e_row)| o_row.iter().zip(e_row))
        .map(|(&o, &e)| {
            let diff = o as f64 - e;
            diff * diff / e
        })
        .sum();
    let pearson = Some(ChiSquareTest {
        statistic,
        df,
        p: special::chi_square_sf(statistic, df as f64),
    });

    // Yates continuity correction: 2 x 2 tables only.
    let continuity_correction = if options.continuity_correction
        && r_count == 2
        && c_count == 2
    {
        let yates: f64 = observed
            .iter()
            .zip(&expected)
            .flat_map(|(o_row, e_row)| o_row.iter().zip(e_row))
            .map(|(&o, &e)| {
                let diff = (o as f64 - e).abs() - 0.5;
                let adj = diff.max(0.0);
                adj * adj / e
            })
            .sum();
        Some(ChiSquareTest {
            statistic: yates,
            df: 1,
            p: special::chi_square_sf(yates, 1.0),
        })
    } else {
        None
    };

    // Likelihood ratio G².
    let likelihood_ratio = if options.likelihood_ratio {
        let g2: f64 = observed
            .iter()
            .zip(&expected)
            .flat_map(|(o_row, e_row)| o_row.iter().zip(e_row))
            .filter(|(&o, _)| o > 0)
            .map(|(&o, &e)| o as f64 * (o as f64 / e).ln())
            .sum::<f64>()
            * 2.0;
        Some(ChiSquareTest {
            statistic: g2,
            df,
            p: special::chi_square_sf(g2, df as f64),
        })
    } else {
        None
    };

    // Linear-by-linear association: (N - 1) r² with r the Pearson
    // correlation of the numeric category codes. Scores are the codes
    // themselves, so the sums run over the observed table.
    let linear_by_linear = if options.linear_by_linear {
        let mean_row: f64 = row_totals
            .iter()
            .zip(&row_values)
            .map(|(&count, &value)| count as f64 * value)
            .sum::<f64>()
            / n_f;
        let mean_col: f64 = col_totals
            .iter()
            .zip(&col_values)
            .map(|(&count, &value)| count as f64 * value)
            .sum::<f64>()
            / n_f;
        let cov: f64 = observed
            .iter()
            .enumerate()
            .flat_map(|(i, o_row)| {
                o_row
                    .iter()
                    .enumerate()
                    .map(move |(j, &o)| (i, j, o))
            })
            .map(|(i, j, o)| {
                o as f64
                    * (row_values[i] - mean_row)
                    * (col_values[j] - mean_col)
            })
            .sum();
        let var_row: f64 = row_totals
            .iter()
            .zip(&row_values)
            .map(|(&count, &value)| {
                count as f64 * (value - mean_row) * (value - mean_row)
            })
            .sum();
        let var_col: f64 = col_totals
            .iter()
            .zip(&col_values)
            .map(|(&count, &value)| {
                count as f64 * (value - mean_col) * (value - mean_col)
            })
            .sum();
        let denom = (var_row * var_col).sqrt();
        if denom > 0.0 {
            let r = cov / denom;
            let mhl = (n_f - 1.0) * r * r;
            Some(ChiSquareTest {
                statistic: mhl,
                df: 1,
                p: special::chi_square_sf(mhl, 1.0),
            })
        } else {
            warnings.push(
                "linear-by-linear association undefined: zero score \
                variance"
                    .to_string(),
            );
            None
        }
    } else {
        None
    };

    Ok(ChiSquareOutput {
        n_valid,
        n_missing,
        row_values,
        col_values,
        observed,
        expected,
        row_totals,
        col_totals,
        pearson,
        continuity_correction,
        likelihood_ratio,
        linear_by_linear,
        min_expected,
        cells_below_5,
        pct_cells_below_5,
        cochran_ok,
        footnote,
        warnings,
    })
}
