//! `general.descriptives.frequencies` — category frequency tables in the
//! shape of the SPSS Frequencies procedure.
//!
//! Output blocks:
//!
//! * **Frequency table**: one row per observed category with `Frequency`,
//!   `Percent` (of all cases), `Valid Percent` (of non-missing cases) and
//!   `Cumulative Percent` (running total of Valid Percent), plus the
//!   valid/missing case totals;
//! * **Statistics** (optional): mean, standard error, median, mode,
//!   standard deviation, variance, minimum, maximum, range and requested
//!   percentiles of the numeric category codes, following the SPSS
//!   Frequencies statistics list;
//! * **Chi-square test** (optional): Pearson goodness-of-fit against
//!   equal expected proportions by default, or caller-supplied
//!   proportions, with the Cochran (1954) expected-count footnote that
//!   SPSS prints under the table.
//!
//! Percent conventions (SPSS): `Percent` divides by all cases including
//! missing, `Valid Percent` by non-missing cases only, `Cumulative
//! Percent` accumulates Valid Percent in ascending category order.

use std::fmt;

use crate::special;

/// Failures that make a Frequencies request unrunnable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrequenciesError {
    /// No non-missing observations were supplied.
    NoValidCases,
    /// An option value is outside its admissible range.
    InvalidOption(&'static str),
    /// The input holds a non-finite value at the given 0-based index.
    InvalidValue(usize),
}

impl fmt::Display for FrequenciesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FrequenciesError::NoValidCases => write!(f, "no valid (non-missing) observations"),
            FrequenciesError::InvalidOption(msg) => write!(f, "invalid option: {msg}"),
            FrequenciesError::InvalidValue(idx) => {
                write!(f, "non-finite value at index {idx}")
            }
        }
    }
}

impl std::error::Error for FrequenciesError {}

/// Request options; the defaults reproduce the standard Frequencies
/// output (table plus statistics plus chi-square against equal
/// proportions).
#[derive(Debug, Clone, PartialEq)]
pub struct FrequenciesOptions {
    /// Expected proportions in ascending category order. `None` tests
    /// equal proportions (the SPSS default). When present the vector
    /// must have one positive entry per observed category and sum to 1.
    pub expected_proportions: Option<Vec<f64>>,
    /// Percentiles reported in the statistics block, in percent.
    pub percentiles: Vec<f64>,
    /// Compute the chi-square goodness-of-fit block.
    pub chi_square: bool,
    /// Compute the statistics block.
    pub summary: bool,
}

impl Default for FrequenciesOptions {
    fn default() -> Self {
        FrequenciesOptions {
            expected_proportions: None,
            percentiles: vec![25.0, 50.0, 75.0],
            chi_square: true,
            summary: true,
        }
    }
}

impl FrequenciesOptions {
    fn validate(&self) -> Result<(), FrequenciesError> {
        if let Some(props) = &self.expected_proportions {
            if props.len() < 2 {
                return Err(FrequenciesError::InvalidOption(
                    "expected_proportions needs at least two entries",
                ));
            }
            let total: f64 = props.iter().sum();
            if props.iter().any(|&p| !(p > 0.0) || !p.is_finite()) {
                return Err(FrequenciesError::InvalidOption(
                    "expected_proportions must be finite and positive",
                ));
            }
            if (total - 1.0).abs() > 1e-6 {
                return Err(FrequenciesError::InvalidOption(
                    "expected_proportions must sum to 1",
                ));
            }
        }
        if self.summary && self.percentiles.is_empty() {
            return Err(FrequenciesError::InvalidOption(
                "percentiles must not be empty when summary is enabled",
            ));
        }
        let mut previous = -1.0;
        for &p in &self.percentiles {
            if !(0.0..=100.0).contains(&p) || p <= previous {
                return Err(FrequenciesError::InvalidOption(
                    "percentiles must be strictly increasing in [0, 100]",
                ));
            }
            previous = p;
        }
        Ok(())
    }
}

/// One row of the frequency table.
#[derive(Debug, Clone, PartialEq)]
pub struct FrequencyRow {
    pub value: f64,
    pub count: u64,
    /// Share of all cases (valid + missing), in percent.
    pub percent: f64,
    /// Share of valid cases, in percent.
    pub valid_percent: f64,
    /// Running total of `valid_percent`, in percent.
    pub cumulative_percent: f64,
}

/// Statistics block over the numeric category codes.
#[derive(Debug, Clone, PartialEq)]
pub struct FrequenciesSummary {
    pub n_valid: usize,
    pub n_missing: usize,
    pub mean: f64,
    /// Standard error of the mean; `None` when `n < 2`.
    pub se_mean: Option<f64>,
    pub median: f64,
    /// Smallest value among the most frequent categories; `None` when
    /// there are no valid cases (impossible in a successful run).
    pub mode: Option<f64>,
    /// Sample standard deviation; `None` when `n < 2`.
    pub sd: Option<f64>,
    pub variance: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    /// Requested percentiles as `(percentile, value)` pairs.
    pub percentiles: Vec<(f64, f64)>,
}

/// Pearson chi-square goodness-of-fit block.
#[derive(Debug, Clone, PartialEq)]
pub struct ChiSquareGof {
    pub statistic: f64,
    /// `k - 1` for `k` observed categories.
    pub df: u64,
    /// Upper-tail p-value of the chi-square distribution.
    pub p: f64,
    /// Expected count per observed category, ascending order.
    pub expected: Vec<f64>,
    pub min_expected: f64,
    pub cells_below_5: usize,
    pub pct_cells_below_5: f64,
    /// Cochran (1954): no expected count below 1 and at most 20% of
    /// cells below 5.
    pub cochran_ok: bool,
    /// SPSS-style footnote describing the expected counts.
    pub footnote: String,
}

/// Complete Frequencies output.
#[derive(Debug, Clone, PartialEq)]
pub struct FrequenciesOutput {
    pub rows: Vec<FrequencyRow>,
    pub n_valid: usize,
    pub n_missing: usize,
    pub summary: Option<FrequenciesSummary>,
    /// `None` when disabled or when fewer than two categories are
    /// observed (df would be 0); a warning explains the omission.
    pub chi_square: Option<ChiSquareGof>,
    pub warnings: Vec<String>,
}

/// Run Frequencies on one column.
///
/// `values` are the raw column entries: `None` marks missing, every
/// present value must be finite. Categories are the observed values in
/// ascending order; zero-count categories are not reported (SPSS
/// behaviour).
///
/// ```
/// use stat_methods::general::descriptives::frequencies::{frequencies, FrequenciesOptions};
/// let out = frequencies(&[Some(1.0), Some(2.0), Some(1.0)], &FrequenciesOptions::default())
///     .unwrap();
/// assert_eq!(out.rows[0].count, 2);
/// assert!((out.rows[0].valid_percent - 200.0 / 3.0).abs() < 1e-12);
/// ```
pub fn frequencies(
    values: &[Option<f64>],
    options: &FrequenciesOptions,
) -> Result<FrequenciesOutput, FrequenciesError> {
    options.validate()?;

    let mut valid: Vec<f64> = Vec::with_capacity(values.len());
    for (idx, &value) in values.iter().enumerate() {
        if let Some(v) = value {
            if !v.is_finite() {
                return Err(FrequenciesError::InvalidValue(idx));
            }
            valid.push(v);
        }
    }
    if valid.is_empty() {
        return Err(FrequenciesError::NoValidCases);
    }

    let n_total = values.len();
    let n_valid = valid.len();
    let n_missing = n_total - n_valid;
    let mut warnings: Vec<String> = Vec::new();
    if n_missing > 0 {
        warnings.push(format!("{n_missing} missing value(s) excluded"));
    }

    // Ascending category order with counts (run-length over the sorted
    // values; f64 has no Ord, so sorting replaces a keyed map).
    let mut sorted = valid.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite values"));
    let mut counts: Vec<(f64, u64)> = Vec::new();
    for &v in &sorted {
        match counts.last_mut() {
            Some((last, count)) if *last == v => *count += 1,
            _ => counts.push((v, 1)),
        }
    }

    let n_valid_f = n_valid as f64;
    let n_total_f = n_total as f64;
    let mut cumulative = 0.0f64;
    let rows: Vec<FrequencyRow> = counts
        .iter()
        .map(|&(value, count)| {
            let valid_percent = 100.0 * count as f64 / n_valid_f;
            cumulative += valid_percent;
            FrequencyRow {
                value,
                count,
                percent: 100.0 * count as f64 / n_total_f,
                valid_percent,
                cumulative_percent: cumulative,
            }
        })
        .collect();

    let summary = if options.summary {
        Some(summarize(&sorted, n_missing, &options.percentiles))
    } else {
        None
    };

    let mut chi_square = None;
    if options.chi_square {
        if rows.len() < 2 {
            warnings.push(
                "chi-square goodness-of-fit requires at least two observed categories"
                    .to_string(),
            );
        } else {
            chi_square = Some(goodness_of_fit(&rows, n_valid, options)?);
        }
    }

    Ok(FrequenciesOutput {
        rows,
        n_valid,
        n_missing,
        summary,
        chi_square,
        warnings,
    })
}

/// Summarise the numeric category codes. `sorted` must be ascending.
fn summarize(sorted: &[f64], n_missing: usize, percentiles: &[f64]) -> FrequenciesSummary {
    let n = sorted.len();
    let n_f = n as f64;

    let sum: f64 = sorted.iter().sum();
    let mean = sum / n_f;
    let variance = if n >= 2 {
        let ss: f64 = sorted.iter().map(|&x| (x - mean) * (x - mean)).sum();
        Some(ss / (n_f - 1.0))
    } else {
        None
    };
    let sd = variance.map(|v| v.sqrt());
    let se_mean = sd.map(|s| s / n_f.sqrt());

    // Mode: smallest value among the categories with the highest count
    // (ascending scan keeps the smallest on ties).
    let mut mode = sorted[0];
    let mut mode_count = 0u64;
    let mut current = sorted[0];
    let mut current_count = 0u64;
    for &v in sorted {
        if v == current {
            current_count += 1;
        } else {
            if current_count > mode_count {
                mode = current;
                mode_count = current_count;
            }
            current = v;
            current_count = 1;
        }
    }
    if current_count > mode_count {
        mode = current;
    }

    let percentiles: Vec<(f64, f64)> = percentiles
        .iter()
        .map(|&p| (p, quantile_type7(sorted, p)))
        .collect();

    FrequenciesSummary {
        n_valid: n,
        n_missing,
        mean,
        se_mean,
        median: quantile_type7(sorted, 50.0),
        mode: Some(mode),
        sd,
        variance,
        min: sorted[0],
        max: sorted[n - 1],
        range: sorted[n - 1] - sorted[0],
        percentiles,
    }
}

/// Linear-interpolated sample quantile, Hyndman & Fan (1996) type 7.
fn quantile_type7(sorted: &[f64], percentile: f64) -> f64 {
    let n = sorted.len();
    if n == 1 {
        return sorted[0];
    }
    let pos = (percentile / 100.0) * (n as f64 - 1.0);
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - lo as f64;
    sorted[lo] + frac * (sorted[hi] - sorted[lo])
}

fn goodness_of_fit(
    rows: &[FrequencyRow],
    n_valid: usize,
    options: &FrequenciesOptions,
) -> Result<ChiSquareGof, FrequenciesError> {
    let k = rows.len();
    let expected: Vec<f64> = match &options.expected_proportions {
        Some(props) => {
            if props.len() != k {
                return Err(FrequenciesError::InvalidOption(
                    "expected_proportions length must equal the observed category count",
                ));
            }
            props.iter().map(|&p| p * n_valid as f64).collect()
        }
        None => {
            let uniform = n_valid as f64 / k as f64;
            vec![uniform; k]
        }
    };

    let statistic: f64 = rows
        .iter()
        .zip(&expected)
        .map(|(row, &e)| {
            let diff = row.count as f64 - e;
            diff * diff / e
        })
        .sum();
    let df = (k - 1) as u64;
    let p = special::chi_square_sf(statistic, df as f64);

    let min_expected = expected.iter().copied().fold(f64::INFINITY, f64::min);
    let cells_below_5 = expected.iter().filter(|&&e| e < 5.0).count();
    let pct_cells_below_5 = 100.0 * cells_below_5 as f64 / k as f64;
    let cochran_ok = min_expected >= 1.0 && pct_cells_below_5 <= 20.0;
    let footnote = format!(
        "{cells_below_5} cells ({pct_cells_below_5:.1}%) have expected frequencies \
         less than 5. The minimum expected cell frequency is {min_expected:.1}."
    );

    Ok(ChiSquareGof {
        statistic,
        df,
        p,
        expected,
        min_expected,
        cells_below_5,
        pct_cells_below_5,
        cochran_ok,
        footnote,
    })
}
