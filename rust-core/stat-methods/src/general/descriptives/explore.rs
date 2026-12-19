//! `general.descriptives.explore` — univariate exploration in the shape of
//! the SPSS Explore procedure.
//!
//! Output blocks (SPSS Explore semantics):
//!
//! * **Descriptives**: n, missing, mean, standard error, confidence
//!   interval of the mean (Student-t), 5% trimmed mean, median, variance,
//!   standard deviation, minimum, maximum, range, interquartile range,
//!   skewness (Fisher G1) and kurtosis (Fisher G2) with their standard
//!   errors;
//! * **Percentiles**: requested percentiles by linear interpolation
//!   (Hyndman & Fan type 7) plus Tukey's hinges at 25/50/75;
//! * **Extreme values**: the highest and lowest cases with their original
//!   case numbers;
//! * **Tests of Normality**: Shapiro-Wilk by Royston's AS R94 (1995) and
//!   the Kolmogorov-Smirnov statistic with the Lilliefors (1967)
//!   significance correction;
//! * **M-estimators**: Huber, Andrews wave, Hampel and Tukey biweight
//!   location estimates (standard tuning constants from the robust
//!   statistics literature).
//!
//! Every statistic that is undefined for the given sample (zero variance,
//! too few observations, out-of-table sample size) is reported as `None`
//! with a warning instead of a NaN, per A.7.3.

use std::fmt;

use crate::special;

/// Failures that make an Explore request unrunnable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExploreError {
    /// No non-missing observations were supplied.
    NoValidCases,
    /// An option value is outside its admissible range.
    InvalidOption(&'static str),
    /// The input holds a non-finite value at the given 0-based index.
    InvalidValue(usize),
}

impl fmt::Display for ExploreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExploreError::NoValidCases => write!(f, "no valid (non-missing) observations"),
            ExploreError::InvalidOption(msg) => write!(f, "invalid option: {msg}"),
            ExploreError::InvalidValue(idx) => {
                write!(f, "non-finite value at index {idx}")
            }
        }
    }
}

impl std::error::Error for ExploreError {}

/// Request options; the defaults reproduce the standard Explore output.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreOptions {
    /// Percentiles to report, in percent, each in `[0, 100]`.
    pub percentiles: Vec<f64>,
    /// Proportion trimmed from each tail for the trimmed mean, in `[0, 0.5)`.
    pub trim: f64,
    /// How many extreme cases to report at each tail (SPSS uses 5).
    pub extreme_count: usize,
    /// Confidence level of the mean interval, in `(0, 1)`.
    pub ci_level: f64,
    /// Report the four M-estimators.
    pub m_estimators: bool,
    /// Report the Tests of Normality block.
    pub normality: bool,
}

impl Default for ExploreOptions {
    fn default() -> Self {
        ExploreOptions {
            percentiles: vec![5.0, 10.0, 25.0, 50.0, 75.0, 90.0, 95.0],
            trim: 0.05,
            extreme_count: 5,
            ci_level: 0.95,
            m_estimators: true,
            normality: true,
        }
    }
}

impl ExploreOptions {
    fn validate(&self) -> Result<(), ExploreError> {
        if !(0.0..0.5).contains(&self.trim) {
            return Err(ExploreError::InvalidOption(
                "trim must be in [0, 0.5)",
            ));
        }
        if !(0.0 < self.ci_level && self.ci_level < 1.0) {
            return Err(ExploreError::InvalidOption("ci_level must be in (0, 1)"));
        }
        if self.extreme_count == 0 {
            return Err(ExploreError::InvalidOption("extreme_count must be >= 1"));
        }
        if self.percentiles.is_empty() {
            return Err(ExploreError::InvalidOption("percentiles must not be empty"));
        }
        let mut previous = -1.0;
        for &p in &self.percentiles {
            if !(0.0..=100.0).contains(&p) {
                return Err(ExploreError::InvalidOption(
                    "each percentile must be in [0, 100]",
                ));
            }
            if p <= previous {
                return Err(ExploreError::InvalidOption(
                    "percentiles must be strictly increasing",
                ));
            }
            previous = p;
        }
        Ok(())
    }
}

/// Descriptive statistics block.
#[derive(Debug, Clone, PartialEq)]
pub struct Descriptives {
    pub n_valid: usize,
    pub n_missing: usize,
    pub mean: f64,
    /// Standard error of the mean; `None` when `n < 2`.
    pub se_mean: Option<f64>,
    /// Confidence interval of the mean `(lower, upper)`; `None` when
    /// `n < 2` or the standard deviation is undefined.
    pub ci_mean: Option<(f64, f64)>,
    /// Mean after dropping `floor(n * trim)` observations per tail.
    pub trimmed_mean: f64,
    pub median: f64,
    /// Sample variance (`n - 1` denominator); `None` when `n < 2`.
    pub variance: Option<f64>,
    pub sd: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub q1: f64,
    pub q3: f64,
    pub iqr: f64,
    /// Fisher G1; `None` when `n < 3` or `sd == 0`.
    pub skewness: Option<f64>,
    pub skewness_se: Option<f64>,
    /// Fisher excess G2; `None` when `n < 4` or `sd == 0`.
    pub kurtosis: Option<f64>,
    pub kurtosis_se: Option<f64>,
}

/// One percentile row: interpolated value plus Tukey's hinge when the
/// percentile is a quartile.
#[derive(Debug, Clone, PartialEq)]
pub struct PercentileRow {
    pub percentile: f64,
    /// Linear-interpolated sample quantile (Hyndman & Fan type 7).
    pub value: f64,
    /// Tukey's hinge; `Some` only for 25, 50 and 75.
    pub tukey_hinge: Option<f64>,
}

/// An extreme case, numbered as in the original file (1-based, missing
/// rows included).
#[derive(Debug, Clone, PartialEq)]
pub struct ExtremeRow {
    pub rank: usize,
    pub value: f64,
    pub case: usize,
}

/// Which tail bound a p-value hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PBound {
    /// The p-value is at least the reported value (SPSS `.200*`).
    Lower,
    /// The p-value is at most the reported value (SPSS `.000`).
    Upper,
    /// The p-value is an interior table interpolation.
    None,
}

/// One row of the Tests of Normality table.
#[derive(Debug, Clone, PartialEq)]
pub struct NormalityRow {
    /// `"Shapiro-Wilk"` or `"Kolmogorov-Smirnov"`.
    pub test: &'static str,
    pub statistic: f64,
    /// Degrees of freedom = valid sample size.
    pub df: usize,
    pub p: f64,
    pub p_bound: PBound,
    /// SPSS-style footnote (`Lilliefors Significance Correction`).
    pub footnote: Option<&'static str>,
}

/// The four robust location estimators of the SPSS M-estimators table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MEstimators {
    pub huber: f64,
    pub andrews: f64,
    pub hampel: f64,
    pub tukey: f64,
}

/// Complete Explore output.
#[derive(Debug, Clone, PartialEq)]
pub struct ExploreOutput {
    pub stats: Descriptives,
    pub percentiles: Vec<PercentileRow>,
    pub extremes_high: Vec<ExtremeRow>,
    pub extremes_low: Vec<ExtremeRow>,
    /// Empty when the normality block was disabled or no test applies.
    pub normality: Vec<NormalityRow>,
    pub m_estimators: Option<MEstimators>,
    pub warnings: Vec<String>,
}

/// Run Explore on one column.
///
/// `values` are the raw column entries: `None` marks missing, every
/// present value must be finite.
///
/// ```
/// use stat_methods::general::descriptives::explore::{explore, ExploreOptions};
/// let out = explore(&[Some(3.0), Some(1.0), Some(2.0)], &ExploreOptions::default()).unwrap();
/// assert_eq!(out.stats.median, 2.0);
/// ```
pub fn explore(
    values: &[Option<f64>],
    options: &ExploreOptions,
) -> Result<ExploreOutput, ExploreError> {
    options.validate()?;

    let mut valid: Vec<(usize, f64)> = Vec::with_capacity(values.len());
    for (idx, &value) in values.iter().enumerate() {
        if let Some(v) = value {
            if !v.is_finite() {
                return Err(ExploreError::InvalidValue(idx));
            }
            valid.push((idx, v));
        }
    }
    if valid.is_empty() {
        return Err(ExploreError::NoValidCases);
    }

    let n_missing = values.len() - valid.len();
    let mut sorted: Vec<f64> = valid.iter().map(|&(_, v)| v).collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite values"));
    let n = sorted.len();

    let mut warnings: Vec<String> = Vec::new();
    if n_missing > 0 {
        warnings.push(format!("{n_missing} missing value(s) excluded"));
    }

    let stats = descriptives(&sorted, n_missing, options, &mut warnings);
    let percentiles = percentile_rows(&sorted, options);
    let (extremes_low, extremes_high) = extremes(&valid, options.extreme_count);

    let mut normality = Vec::new();
    if options.normality {
        if let Some((w, p)) = shapiro_wilk(&sorted) {
            normality.push(NormalityRow {
                test: "Shapiro-Wilk",
                statistic: w,
                df: n,
                p,
                p_bound: PBound::None,
                footnote: None,
            });
        } else if n < 3 || n > 5000 {
            warnings.push(format!(
                "Shapiro-Wilk requires 3 <= n <= 5000 (got {n}); row omitted"
            ));
        } else {
            warnings.push(
                "Shapiro-Wilk undefined: all values are equal (zero range)".to_string(),
            );
        }
        if let Some((d, p, bound)) = ks_lilliefors(&sorted, stats.sd) {
            normality.push(NormalityRow {
                test: "Kolmogorov-Smirnov",
                statistic: d,
                df: n,
                p,
                p_bound: bound,
                footnote: Some("Lilliefors Significance Correction"),
            });
        } else if n < 4 {
            warnings.push(format!(
                "Lilliefors table starts at n = 4 (got {n}); row omitted"
            ));
        } else {
            warnings.push(
                "Kolmogorov-Smirnov undefined: zero standard deviation".to_string(),
            );
        }
    }

    let m_estimators = if options.m_estimators {
        match m_estimators(&sorted) {
            Some(est) => Some(est),
            None => {
                warnings.push("M-estimators undefined: zero MAD or no convergence".to_string());
                None
            }
        }
    } else {
        None
    };

    Ok(ExploreOutput {
        stats,
        percentiles,
        extremes_high,
        extremes_low,
        normality,
        m_estimators,
        warnings,
    })
}

fn descriptives(
    sorted: &[f64],
    n_missing: usize,
    options: &ExploreOptions,
    warnings: &mut Vec<String>,
) -> Descriptives {
    let n = sorted.len();
    let n_f = n as f64;
    let sum: f64 = sorted.iter().sum();
    let mean = sum / n_f;
    let min = sorted[0];
    let max = sorted[n - 1];
    let range = max - min;

    let variance = if n >= 2 {
        let ss: f64 = sorted.iter().map(|&x| (x - mean) * (x - mean)).sum();
        Some(ss / (n_f - 1.0))
    } else {
        None
    };
    let sd = variance.map(|v| v.sqrt());
    if sd == Some(0.0) {
        warnings.push("zero variance: dispersion and shape statistics are undefined".to_string());
    }

    let se_mean = sd.map(|s| s / n_f.sqrt());
    let ci_mean = match (se_mean, sd) {
        (Some(se), Some(_)) if n >= 2 => {
            let t = special::student_t_quantile(
                0.5 + options.ci_level / 2.0,
                n_f - 1.0,
            );
            Some((mean - t * se, mean + t * se))
        }
        _ => None,
    };

    let trimmed_mean = {
        let k = (n_f * options.trim).floor() as usize;
        let slice = &sorted[k..n - k];
        slice.iter().sum::<f64>() / slice.len() as f64
    };

    let median = quantile_type7(sorted, 50.0);
    let q1 = quantile_type7(sorted, 25.0);
    let q3 = quantile_type7(sorted, 75.0);
    let iqr = q3 - q1;

    let (skewness, skewness_se, kurtosis, kurtosis_se) = match (sd, n) {
        (Some(s), _) if s > 0.0 && n >= 3 => {
            let m3: f64 = sorted.iter().map(|&x| ((x - mean) / s).powi(3)).sum();
            let g1 = n_f / ((n_f - 1.0) * (n_f - 2.0)) * m3;
            let se_skew =
                (6.0 * n_f * (n_f - 1.0) / ((n_f - 2.0) * (n_f + 1.0) * (n_f + 3.0))).sqrt();
            if n >= 4 {
                let m4: f64 = sorted.iter().map(|&x| ((x - mean) / s).powi(4)).sum();
                let g2 = n_f * (n_f + 1.0) / ((n_f - 1.0) * (n_f - 2.0) * (n_f - 3.0)) * m4
                    - 3.0 * (n_f - 1.0) * (n_f - 1.0) / ((n_f - 2.0) * (n_f - 3.0));
                let se_kurt = (4.0
                    * (n_f * n_f - 1.0)
                    * se_skew
                    * se_skew
                    / ((n_f - 3.0) * (n_f + 5.0)))
                    .sqrt();
                (Some(g1), Some(se_skew), Some(g2), Some(se_kurt))
            } else {
                (Some(g1), Some(se_skew), None, None)
            }
        }
        _ => (None, None, None, None),
    };

    Descriptives {
        n_valid: n,
        n_missing,
        mean,
        se_mean,
        ci_mean,
        trimmed_mean,
        median,
        variance,
        sd,
        min,
        max,
        range,
        q1,
        q3,
        iqr,
        skewness,
        skewness_se,
        kurtosis,
        kurtosis_se,
    }
}

/// Linear-interpolated sample quantile, Hyndman & Fan (1996) type 7
/// (the R default and the convention recorded in `skeleton.md`).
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

/// Tukey's hinges (Tukey 1977): the median of the lower half and the
/// median of the upper half, including the median itself when `n` is odd.
fn tukey_hinges(sorted: &[f64]) -> (f64, f64) {
    let n = sorted.len();
    let (lower, upper) = if n % 2 == 0 {
        (&sorted[..n / 2], &sorted[n / 2..])
    } else {
        (&sorted[..=n / 2], &sorted[n / 2..])
    };
    (quantile_type7(lower, 50.0), quantile_type7(upper, 50.0))
}

fn percentile_rows(sorted: &[f64], options: &ExploreOptions) -> Vec<PercentileRow> {
    let (hinge_low, hinge_high) = tukey_hinges(sorted);
    options
        .percentiles
        .iter()
        .map(|&p| {
            let tukey_hinge = match p {
                25.0 => Some(hinge_low),
                50.0 => Some(quantile_type7(sorted, 50.0)),
                75.0 => Some(hinge_high),
                _ => None,
            };
            PercentileRow {
                percentile: p,
                value: quantile_type7(sorted, p),
                tukey_hinge,
            }
        })
        .collect()
}

fn extremes(valid: &[(usize, f64)], count: usize) -> (Vec<ExtremeRow>, Vec<ExtremeRow>) {
    let mut by_value = valid.to_vec();
    // Lowest: ascending value, ties by ascending case number.
    by_value.sort_by(|a, b| {
        a.1.partial_cmp(&b.1)
            .expect("finite values")
            .then(a.0.cmp(&b.0))
    });
    let low: Vec<ExtremeRow> = by_value
        .iter()
        .take(count)
        .enumerate()
        .map(|(i, &(case, value))| ExtremeRow {
            rank: i + 1,
            value,
            case: case + 1,
        })
        .collect();
    // Highest: descending value, ties by ascending case number.
    by_value.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .expect("finite values")
            .then(a.0.cmp(&b.0))
    });
    let high: Vec<ExtremeRow> = by_value
        .iter()
        .take(count)
        .enumerate()
        .map(|(i, &(case, value))| ExtremeRow {
            rank: i + 1,
            value,
            case: case + 1,
        })
        .collect();
    (low, high)
}

/// Shapiro-Wilk W and p-value, Royston (1995) algorithm AS R94.
///
/// Returns `None` for `n` outside `3..=5000` or for zero range.
fn shapiro_wilk(sorted: &[f64]) -> Option<(f64, f64)> {
    let n = sorted.len();
    if n < 3 || n > 5000 {
        return None;
    }
    if sorted[n - 1] - sorted[0] < 1e-19 {
        return None;
    }
    let n_f = n as f64;

    // Expected normal order statistics at Blom positions, first half only.
    let nn2 = n / 2;
    let an25 = n_f + 0.25;
    let mut m = vec![0.0f64; nn2];
    let mut summ2 = 0.0f64;
    for (i, slot) in m.iter_mut().enumerate() {
        let p = (i as f64 + 1.0 - 0.375) / an25;
        let v = special::normal_quantile(p);
        *slot = v;
        summ2 += v * v;
    }
    summ2 *= 2.0; // symmetry; the middle Blom score is 0 for odd n

    // Weight magnitudes for the lower half (AS R94 polynomial fits).
    let mut a = vec![0.0f64; nn2];
    if n == 3 {
        a[0] = std::f64::consts::FRAC_1_SQRT_2;
    } else {
        let ssumm2 = summ2.sqrt();
        let rsn = 1.0 / n_f.sqrt();
        let poly1 = ascending_poly(&[
            0.0, 0.221157, -0.147981, -2.07119, 4.434685, -2.706056,
        ], rsn);
        let a1 = poly1 - m[0] / ssumm2;
        if n > 5 {
            let poly2 = ascending_poly(&[
                0.0, 0.042981, -0.293762, -1.752461, 5.682633, -3.582633,
            ], rsn);
            let a2 = -m[1] / ssumm2 + poly2;
            let fac = ((summ2 - 2.0 * m[0] * m[0] - 2.0 * m[1] * m[1])
                / (1.0 - 2.0 * a1 * a1 - 2.0 * a2 * a2))
                .sqrt();
            a[0] = a1;
            a[1] = a2;
            for (i, slot) in a.iter_mut().enumerate().skip(2) {
                *slot = -m[i] / fac;
            }
        } else {
            let fac =
                ((summ2 - 2.0 * m[0] * m[0]) / (1.0 - 2.0 * a1 * a1)).sqrt();
            a[0] = a1;
            for (i, slot) in a.iter_mut().enumerate().skip(1) {
                *slot = -m[i] / fac;
            }
        }
    }

    // W = (sum of pair-weighted ranges)^2 / total sum of squares.
    let mut numerator = 0.0f64;
    for (i, &weight) in a.iter().enumerate() {
        numerator += weight * (sorted[n - 1 - i] - sorted[i]);
    }
    let mean: f64 = sorted.iter().sum::<f64>() / n_f;
    let ssx: f64 = sorted.iter().map(|&x| (x - mean) * (x - mean)).sum();
    let w = (numerator * numerator / ssx).clamp(0.0, 1.0);

    let p = if n == 3 {
        // Exact null distribution for n = 3 (AS R94).
        1.909859 * (w.sqrt().asin() - 1.047198)
    } else {
        let y = (1.0 - w).ln();
        if n <= 11 {
            let gamma = -2.273 + 0.459 * n_f;
            if y >= gamma {
                1e-19
            } else {
                let y2 = -(gamma - y).ln();
                let m_p = ascending_poly(&[0.544, -0.39978, 0.025054, -6.714e-4], n_f);
                let s_p =
                    ascending_poly(&[1.3822, -0.77857, 0.062767, -0.0020322], n_f).exp();
                1.0 - special::normal_cdf((y2 - m_p) / s_p)
            }
        } else {
            let xx = n_f.ln();
            let m_p = ascending_poly(&[-1.5861, -0.31082, -0.083751, 0.0038915], xx);
            let s_p = ascending_poly(&[-0.4803, -0.082676, 0.0030302], xx).exp();
            1.0 - special::normal_cdf((y - m_p) / s_p)
        }
    };
    Some((w, p.clamp(0.0, 1.0)))
}

/// Evaluate `c[0] + c[1]*x + c[2]*x^2 + ...` (the ascending convention
/// of the AS R94 coefficient arrays).
fn ascending_poly(coeff: &[f64], x: f64) -> f64 {
    coeff
        .iter()
        .rev()
        .fold(0.0, |acc, &c| acc * x + c)
}

/// Lilliefors (1967) corrected Kolmogorov-Smirnov test: statistic `D`
/// against the simulated critical-value table, p by interpolation.
///
/// `sd` must be the sample standard deviation with the `n - 1`
/// denominator, matching the table's simulation convention. Returns
/// `None` when `n < 4` or `sd` is `None`/zero.
fn ks_lilliefors(sorted: &[f64], sd: Option<f64>) -> Option<(f64, f64, PBound)> {
    let n = sorted.len();
    let s = sd?;
    if n < 4 || s <= 0.0 {
        return None;
    }
    let mean: f64 = sorted.iter().sum::<f64>() / n as f64;

    // Supremum of |ECDF - Phi((x - mean)/sd)|.
    let mut d_max = 0.0f64;
    for (i, &x) in sorted.iter().enumerate() {
        let f = special::normal_cdf((x - mean) / s);
        let fn_low = i as f64 / n as f64;
        let fn_high = (i + 1) as f64 / n as f64;
        d_max = d_max.max((f - fn_low).abs()).max((fn_high - f).abs());
    }

    // Critical values at alpha = .20, .15, .10, .05, .01, .001.
    let critical: [f64; 6] = (0..6)
        .map(|col| lilliefors_critical(n, col))
        .collect::<Vec<f64>>()
        .try_into()
        .expect("six columns");

    let p = if d_max < critical[0] {
        (0.2, PBound::Lower)
    } else if d_max >= critical[5] {
        (0.0, PBound::Upper)
    } else {
        let alphas = [0.2, 0.15, 0.1, 0.05, 0.01, 0.001];
        let idx = (0..5)
            .find(|&i| d_max < critical[i + 1])
            .unwrap_or(4);
        let (c_lo, c_hi) = (critical[idx], critical[idx + 1]);
        let (a_lo, a_hi) = (alphas[idx], alphas[idx + 1]);
        let frac = (d_max - c_lo) / (c_hi - c_lo);
        (a_lo + frac * (a_hi - a_lo), PBound::None)
    };
    Some((d_max, p.0, p.1))
}

/// Critical value of the Lilliefors table for sample size `n` and column
/// `col` (0 = alpha .20 ... 5 = alpha .001), interpolating linearly
/// between table rows and scaling the n = 100 row by `10 / sqrt(n)`
/// above n = 100 (the table's own extrapolation rule).
fn lilliefors_critical(n: usize, col: usize) -> f64 {
    // (n, [c(.20), c(.15), c(.10), c(.05), c(.01), c(.001)])
    const ROWS: &[(usize, [f64; 6])] = &[
        (4, [0.3028, 0.3215, 0.3453, 0.3752, 0.4130, 0.4327]),
        (5, [0.2894, 0.3027, 0.3189, 0.3430, 0.3968, 0.4388]),
        (6, [0.2687, 0.2809, 0.2972, 0.3234, 0.3705, 0.4234]),
        (7, [0.2523, 0.2643, 0.2802, 0.3041, 0.3507, 0.4008]),
        (8, [0.2388, 0.2503, 0.2651, 0.2879, 0.3328, 0.3827]),
        (9, [0.2272, 0.2381, 0.2522, 0.2742, 0.3171, 0.3653]),
        (10, [0.2171, 0.2275, 0.2411, 0.2621, 0.3034, 0.3508]),
        (11, [0.2081, 0.2181, 0.2311, 0.2513, 0.2914, 0.3377]),
        (12, [0.2002, 0.2099, 0.2224, 0.2420, 0.2806, 0.3254]),
        (13, [0.1932, 0.2025, 0.2146, 0.2335, 0.2710, 0.3146]),
        (14, [0.1869, 0.1958, 0.2076, 0.2259, 0.2622, 0.3047]),
        (15, [0.1811, 0.1898, 0.2012, 0.2189, 0.2543, 0.2955]),
        (16, [0.1759, 0.1844, 0.1954, 0.2127, 0.2472, 0.2876]),
        (17, [0.1710, 0.1792, 0.1900, 0.2068, 0.2403, 0.2799]),
        (18, [0.1666, 0.1746, 0.1851, 0.2015, 0.2342, 0.2729]),
        (19, [0.1625, 0.1703, 0.1806, 0.1965, 0.2285, 0.2666]),
        (20, [0.1587, 0.1663, 0.1763, 0.1919, 0.2232, 0.2603]),
        (21, [0.1551, 0.1626, 0.1724, 0.1877, 0.2183, 0.2547]),
        (22, [0.1518, 0.1591, 0.1687, 0.1836, 0.2136, 0.2493]),
        (23, [0.1487, 0.1559, 0.1652, 0.1799, 0.2093, 0.2444]),
        (24, [0.1458, 0.1528, 0.1620, 0.1763, 0.2052, 0.2396]),
        (25, [0.1430, 0.1499, 0.1589, 0.1730, 0.2013, 0.2350]),
        (26, [0.1404, 0.1471, 0.1560, 0.1698, 0.1977, 0.2310]),
        (27, [0.1379, 0.1445, 0.1533, 0.1669, 0.1943, 0.2270]),
        (28, [0.1356, 0.1421, 0.1506, 0.1640, 0.1910, 0.2229]),
        (29, [0.1334, 0.1398, 0.1482, 0.1614, 0.1879, 0.2198]),
        (30, [0.1312, 0.1375, 0.1458, 0.1588, 0.1848, 0.2162]),
        (35, [0.1220, 0.1279, 0.1356, 0.1476, 0.1719, 0.2012]),
        (40, [0.1145, 0.1200, 0.1272, 0.1385, 0.1614, 0.1889]),
        (45, [0.1082, 0.1134, 0.1202, 0.1309, 0.1525, 0.1784]),
        (50, [0.1029, 0.1078, 0.1143, 0.1245, 0.1450, 0.1696]),
        (60, [0.0943, 0.0988, 0.1047, 0.1140, 0.1329, 0.1557]),
        (70, [0.0875, 0.0917, 0.0972, 0.1058, 0.1233, 0.1445]),
        (80, [0.0820, 0.0859, 0.0911, 0.0992, 0.1156, 0.1355]),
        (90, [0.0775, 0.0811, 0.0860, 0.0936, 0.1091, 0.1279]),
        (100, [0.0736, 0.0771, 0.0817, 0.0890, 0.1037, 0.1215]),
    ];
    debug_assert!(col < 6);
    if n >= 100 {
        return ROWS[ROWS.len() - 1].1[col] * 10.0 / (n as f64).sqrt();
    }
    // Rows are dense through n = 30 and sparse afterwards.
    let pos = ROWS
        .iter()
        .position(|&(row_n, _)| row_n >= n)
        .unwrap_or(ROWS.len() - 1);
    if ROWS[pos].0 == n || pos == 0 {
        return ROWS[pos].1[col];
    }
    let (n_hi, c_hi) = ROWS[pos];
    let (n_lo, c_lo) = ROWS[pos - 1];
    let frac = (n - n_lo) as f64 / (n_hi - n_lo) as f64;
    c_lo[col] + frac * (c_hi[col] - c_lo[col])
}

/// The four SPSS M-estimators with standard tuning constants: Huber
/// `k = 1.345`, Andrews wave `a = 1.339`, Hampel `k1/k2/k3 = 2/4/8`,
/// Tukey biweight `c = 4.685`. The scale is held at `1.4826 * MAD`
/// (Huber 1981; Maronna, Martin & Yohai 2006).
fn m_estimators(sorted: &[f64]) -> Option<MEstimators> {
    let n = sorted.len();
    if n < 2 {
        return None;
    }
    let median = quantile_type7(sorted, 50.0);
    let abs_dev: Vec<f64> = sorted.iter().map(|&x| (x - median).abs()).collect();
    let mut abs_sorted = abs_dev.clone();
    abs_sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite values"));
    let scale = 1.4826 * quantile_type7(&abs_sorted, 50.0);
    if scale <= 0.0 {
        return None;
    }
    let huber = newton_location(sorted, median, scale, Tuning::Huber(1.345))?;
    let andrews = newton_location(sorted, median, scale, Tuning::Andrews(1.339))?;
    let hampel = newton_location(sorted, median, scale, Tuning::Hampel(2.0, 4.0, 8.0))?;
    let tukey = newton_location(sorted, median, scale, Tuning::Tukey(4.685))?;
    Some(MEstimators {
        huber,
        andrews,
        hampel,
        tukey,
    })
}

#[derive(Debug, Clone, Copy)]
enum Tuning {
    Huber(f64),
    Andrews(f64),
    Hampel(f64, f64, f64),
    Tukey(f64),
}

fn psi(tuning: Tuning, u: f64) -> f64 {
    match tuning {
        Tuning::Huber(k) => {
            if u.abs() <= k {
                u
            } else {
                k * u.signum()
            }
        }
        Tuning::Andrews(a) => {
            if u.abs() <= std::f64::consts::PI * a {
                (u / a).sin()
            } else {
                0.0
            }
        }
        Tuning::Hampel(k1, k2, k3) => {
            let au = u.abs();
            if au <= k1 {
                u
            } else if au <= k2 {
                k1 * u.signum()
            } else if au <= k3 {
                k1 * (k3 - au) / (k3 - k2) * u.signum()
            } else {
                0.0
            }
        }
        Tuning::Tukey(c) => {
            if u.abs() <= c {
                u * (1.0 - (u / c) * (u / c))
            } else {
                0.0
            }
        }
    }
}

fn psi_prime(tuning: Tuning, u: f64) -> f64 {
    match tuning {
        Tuning::Huber(k) => {
            if u.abs() <= k {
                1.0
            } else {
                0.0
            }
        }
        Tuning::Andrews(a) => {
            if u.abs() <= std::f64::consts::PI * a {
                (u / a).cos() / a
            } else {
                0.0
            }
        }
        Tuning::Hampel(k1, k2, k3) => {
            let au = u.abs();
            if au <= k1 {
                1.0
            } else if au <= k2 {
                0.0
            } else if au <= k3 {
                -k1 / (k3 - k2)
            } else {
                0.0
            }
        }
        Tuning::Tukey(c) => {
            if u.abs() <= c {
                1.0 - 3.0 * (u / c) * (u / c)
            } else {
                0.0
            }
        }
    }
}

/// Newton iteration for `sum psi((x - loc)/scale) = 0` with the scale
/// held fixed. Returns `None` when the derivative vanishes or the
/// iteration fails to converge.
fn newton_location(
    values: &[f64],
    start: f64,
    scale: f64,
    tuning: Tuning,
) -> Option<f64> {
    let mut loc = start;
    for _ in 0..500 {
        let mut sum_psi = 0.0;
        let mut sum_prime = 0.0;
        for &x in values {
            let u = (x - loc) / scale;
            sum_psi += psi(tuning, u);
            sum_prime += psi_prime(tuning, u);
        }
        if sum_prime == 0.0 || !sum_prime.is_finite() {
            return None;
        }
        let delta = scale * sum_psi / sum_prime;
        if !delta.is_finite() {
            return None;
        }
        loc += delta;
        if delta.abs() <= 1e-10 * (1.0 + loc.abs()) {
            return Some(loc);
        }
    }
    None
}
