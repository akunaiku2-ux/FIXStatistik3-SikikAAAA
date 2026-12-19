//! Cramér's V, phi, and the bias-corrected V for contingency tables.
//!
//! All three measures are rescalings of the Pearson chi-square
//! statistic that the association test produces, so this engine
//! delegates table building, pairwise deletion and expected counts to
//! [`association_chi_square`](super::association_chi_square) and only
//! adds the association-strength formulas:
//!
//! * **Phi** — `sqrt(chi2 / n)`. SPSS prints it in the *Phi and
//!   Cramér's V* row for every table shape; it is interpretable as an
//!   association only on a 2 x 2 table, where it equals Cramér's V
//!   (up to sign, which SPSS drops).
//! * **Cramér's V** — `sqrt(chi2 / (n * min(r - 1, c - 1)))`,
//!   bounded by 1 for every table shape (Cramér, 1946).
//! * **Bias-corrected V** — Bergsma (2013): the empirical V is
//!   upwardly biased because `E[phi2] = (r-1)(c-1)/(n-1)` under
//!   independence. The correction subtracts that term (clipped at
//!   zero), shrinks the effective row/column counts, and re-divides
//!   by the shrunk minimum dimension; it equals 1 under perfect
//!   association, like the raw V.
//!
//! Degenerate input (a constant variable) leaves `chi2` undefined:
//! every measure is `None` and a warning explains the omission. When
//! a variable carries one category per case the shrunk dimension of
//! Bergsma's correction is not positive, the corrected value is
//! `None` with a warning while the raw measures stay available.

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

/// Complete Cramér's V output.
#[derive(Debug, Clone, PartialEq)]
pub struct CramersVOutput {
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
    /// `sqrt(chi2 / n)` — SPSS's phi row; equals Cramér's V on a
    /// 2 x 2 table, unbounded on larger ones.
    pub phi: Option<f64>,
    /// `sqrt(chi2 / (n * min(r - 1, c - 1)))` — Cramér (1946),
    /// always in `[0, 1]` when defined.
    pub cramers_v: Option<f64>,
    /// Bergsma (2013) bias-corrected V; `None` when the shrunk
    /// denominator `min(r_tilde - 1, c_tilde - 1)` is not positive.
    pub cramers_v_corrected: Option<f64>,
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

/// Compute phi, Cramér's V and the bias-corrected V for two
/// categorical columns.
///
/// `row` and `col` must have equal length; `None` marks missing,
/// every present value must be finite. Categories and the Pearson
/// chi-square come from [`association_chi_square`] (pairwise
/// deletion, SPSS CROSSTABS behaviour), so the measures are exactly
/// the rescalings of that test's statistic.
///
/// ```
/// use stat_methods::general::crosstabs::association_cramers_v::{
///     association_cramers_v,
/// };
/// // Perfect diagonal association: chi2 = 4, n = 4.
/// let row = [Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
/// let col = [Some(1.0), Some(1.0), Some(2.0), Some(2.0)];
/// let out = association_cramers_v(&row, &col).unwrap();
/// assert!((out.cramers_v.unwrap() - 1.0).abs() < 1e-12);
/// assert!((out.phi.unwrap() - 1.0).abs() < 1e-12);
/// // Bergsma's correction preserves V = 1 under perfect association.
/// assert!((out.cramers_v_corrected.unwrap() - 1.0).abs() < 1e-12);
/// ```
pub fn association_cramers_v(
    row: &[Option<f64>],
    col: &[Option<f64>],
) -> Result<CramersVOutput, ChiSquareError> {
    let chi: ChiSquareOutput = association_chi_square(
        row,
        col,
        &ChiSquareOptions::default(),
    )?;
    let mut warnings = chi.warnings.clone();

    let r_count = chi.row_values.len();
    let c_count = chi.col_values.len();
    let n = chi.n_valid as f64;

    let (phi, cramers_v, cramers_v_corrected) = match chi.pearson.as_ref()
    {
        None => {
            // Zero degrees of freedom: a constant variable. Drop the
            // chi-square wording and speak about the measures.
            warnings.retain(|w| w != CHI_DEGENERATE_WARNING);
            warnings.push(
                "Cramér's V requires at least two categories in both \
                variables; measures omitted"
                    .to_string(),
            );
            (None, None, None)
        }
        Some(test) => {
            let chi2 = test.statistic;
            let phi_value = (chi2 / n).sqrt();
            let min_dim = (r_count.min(c_count) - 1) as f64;
            // chi2 <= n * min(r-1, c-1) holds mathematically; the
            // clamp absorbs the last bit of floating-point overshoot
            // so the documented [0, 1] range is exact.
            let v_value = (chi2 / (n * min_dim)).sqrt().min(1.0);

            // Bergsma (2013), Journal of the Korean Statistical
            // Society 42(3): phi_tilde^2 = max(0, phi^2 - (r-1)
            // (c-1)/(n-1)) with shrunk dimensions r_tilde = r -
            // (r-1)^2/(n-1) and c_tilde analogously; V_tilde divides
            // by min(r_tilde - 1, c_tilde - 1). The shrunk dimension
            // is positive exactly when the category count is below
            // the number of cases; with one category per case it is
            // zero and the correction is undefined.
            let n1 = n - 1.0;
            let bias = ((r_count - 1) * (c_count - 1)) as f64 / n1;
            let phi2_tilde = ((chi2 / n) - bias).max(0.0);
            let r_tilde =
                r_count as f64 - ((r_count - 1) as f64).powi(2) / n1;
            let c_tilde =
                c_count as f64 - ((c_count - 1) as f64).powi(2) / n1;
            let shrunk = (r_tilde - 1.0).min(c_tilde - 1.0);
            let corrected = if shrunk > 0.0 {
                Some((phi2_tilde / shrunk).sqrt().min(1.0))
            } else {
                warnings.push(
                    "bias-corrected Cramér's V is undefined when a \
                    variable has one category per case; corrected \
                    value omitted"
                        .to_string(),
                );
                None
            };
            (Some(phi_value), Some(v_value), corrected)
        }
    };

    Ok(CramersVOutput {
        n_valid: chi.n_valid,
        n_missing: chi.n_missing,
        row_values: chi.row_values,
        col_values: chi.col_values,
        observed: chi.observed,
        row_totals: chi.row_totals,
        col_totals: chi.col_totals,
        phi,
        cramers_v,
        cramers_v_corrected,
        min_expected: chi.min_expected,
        cells_below_5: chi.cells_below_5,
        pct_cells_below_5: chi.pct_cells_below_5,
        cochran_ok: chi.cochran_ok,
        warnings,
    })
}
