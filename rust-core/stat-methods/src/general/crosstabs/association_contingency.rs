//! Pearson's contingency coefficient for contingency tables.
//!
//! The coefficient rescales the Pearson chi-square statistic into
//! `[0, 1)`:
//!
//! * **Contingency coefficient** — `C = sqrt(chi2 / (chi2 + n))`
//!   (Pearson, 1904). It never reaches 1 on a finite table.
//! * **Maximum** — for `k = min(r, c)` the attainable ceiling is
//!   `C_max = sqrt((k - 1) / k)` (0.707 on 2 x 2, 0.816 on 3 x 3,
//!   approaching 1 as the table grows).
//! * **Adjusted coefficient** — `C_adj = C / C_max` (Sakoda's
//!   correction), rescaled to `[0, 1]` so different table shapes can
//!   be compared.
//!
//! Table building, pairwise deletion and expected counts come from
//! [`association_chi_square`](super::association_chi_square); this
//! engine only adds the coefficient formulas. Degenerate input (a
//! constant variable) leaves `chi2` undefined: every field is `None`
//! with a warning, and the adjusted value is never produced without
//! its ceiling.

use super::association_chi_square::{
    association_chi_square, ChiSquareError, ChiSquareOptions,
    ChiSquareOutput,
};

// The chi-square engine's zero-df warning is reworded for this
// measure; the exact string is owned by this crate and asserted in
// the tests, so matching on it is safe.
const CHI_DEGENERATE_WARNING: &str =
    "chi-square test requires at least two categories in both variables; \
    test omitted";

/// Complete contingency-coefficient output.
#[derive(Debug, Clone, PartialEq)]
pub struct ContingencyOutput {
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
    /// Row marginal totals.
    pub row_totals: Vec<u64>,
    /// Column marginal totals.
    pub col_totals: Vec<u64>,
    /// `sqrt(chi2 / (chi2 + n))` — Pearson's contingency
    /// coefficient, in `[0, 1)`.
    pub coefficient: Option<f64>,
    /// `sqrt((k - 1) / k)` with `k = min(r, c)` — the largest
    /// value the coefficient can take for this table shape.
    pub coefficient_max: Option<f64>,
    /// `coefficient / coefficient_max` — the adjusted coefficient
    /// on `[0, 1]`.
    pub coefficient_adjusted: Option<f64>,
    /// Smallest expected count (Cochran context for reliability).
    pub min_expected: f64,
    /// Cells with expected count below 5.
    pub cells_below_5: usize,
    /// Percentage of cells with expected count below 5.
    pub pct_cells_below_5: f64,
    /// Cochran (1954): no expected count below 1 and at most 20% of
    /// cells below 5.
    pub cochran_ok: bool,
    /// Warnings (missing cases, omitted measures, sparse counts).
    pub warnings: Vec<String>,
}

/// Compute Pearson's contingency coefficient (raw, maximum and
/// adjusted) for two categorical columns.
///
/// `row` and `col` must have equal length; `None` marks missing,
/// every present value must be finite. Categories and the Pearson
/// chi-square come from [`association_chi_square`] (pairwise
/// deletion, SPSS CROSSTABS behaviour), so the coefficient is
/// exactly the rescaling of that test's statistic.
///
/// ```
/// use stat_methods::general::crosstabs::association_contingency::{
///     association_contingency,
/// };
/// // Perfect diagonal association: chi2 = 4, n = 4.
/// let row = [Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
/// let col = [Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
/// let out = association_contingency(&row, &col).unwrap();
/// // C = sqrt(4/8) = sqrt(1/2) hits the 2 x 2 ceiling exactly.
/// let c = out.coefficient.unwrap();
/// assert!((c - 0.5f64.sqrt()).abs() < 1e-12);
/// assert!((out.coefficient_max.unwrap() - 0.5f64.sqrt()).abs() < 1e-12);
/// assert!((out.coefficient_adjusted.unwrap() - 1.0).abs() < 1e-12);
/// ```
pub fn association_contingency(
    row: &[Option<f64>],
    col: &[Option<f64>],
) -> Result<ContingencyOutput, ChiSquareError> {
    let chi: ChiSquareOutput = association_chi_square(
        row,
        col,
        &ChiSquareOptions::default(),
    )?;
    let mut warnings = chi.warnings.clone();

    let r_count = chi.row_values.len();
    let c_count = chi.col_values.len();
    let n = chi.n_valid as f64;

    let (coefficient, coefficient_max, coefficient_adjusted) =
        match chi.pearson.as_ref() {
            None => {
                // Zero degrees of freedom: a constant variable. Drop
                // the chi-square wording and speak about the
                // coefficient.
                warnings.retain(|w| w != CHI_DEGENERATE_WARNING);
                warnings.push(
                    "the contingency coefficient requires at least two \
                    categories in both variables; measures omitted"
                        .to_string(),
                );
                (None, None, None)
            }
            Some(test) => {
                let chi2 = test.statistic;
                // chi2 + n > 0 whenever the test exists, so the
                // denominator is safe; the guard keeps the promise of
                // no panics without an unreachable!().
                let denominator = chi2 + n;
                let c_value = if denominator > 0.0 {
                    Some((chi2 / denominator).sqrt())
                } else {
                    warnings.push(
                        "contingency coefficient undefined; measures \
                        omitted"
                            .to_string(),
                    );
                    None
                };
                // k = min(r, c) >= 2 on this path, so the ceiling is
                // at least sqrt(1/2) > 0 and the division is safe.
                let k = r_count.min(c_count) as f64;
                let c_max = if k > 1.0 {
                    Some(((k - 1.0) / k).sqrt())
                } else {
                    None
                };
                // C <= C_max holds mathematically; clamp the last
                // bit of floating-point overshoot so the documented
                // [0, 1] range of the adjusted value is exact.
                let adjusted = match (c_value, c_max) {
                    (Some(c), Some(max)) if max > 0.0 => {
                        Some((c / max).min(1.0))
                    }
                    _ => None,
                };
                (c_value, c_max, adjusted)
            }
        };

    Ok(ContingencyOutput {
        n_valid: chi.n_valid,
        n_missing: chi.n_missing,
        row_values: chi.row_values,
        col_values: chi.col_values,
        observed: chi.observed,
        row_totals: chi.row_totals,
        col_totals: chi.col_totals,
        coefficient,
        coefficient_max,
        coefficient_adjusted,
        min_expected: chi.min_expected,
        cells_below_5: chi.cells_below_5,
        pct_cells_below_5: chi.pct_cells_below_5,
        cochran_ok: chi.cochran_ok,
        warnings,
    })
}
