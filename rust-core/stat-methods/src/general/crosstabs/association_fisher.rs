//! `general.crosstabs.association_fisher` — Fisher's exact test of
//! association for two categorical variables (2 x 2 hypergeometric and
//! r x c Fisher-Freeman-Halton enumeration).
//!
//! For a table with fixed margins the probability of observing counts
//! `n_ij` is
//!
//! ```text
//! P(table) = (prod_i R_i! · prod_j C_j!) / (N! · prod_ij n_ij!)
//! ```
//!
//! * **2 x 2** — the cell count `a = n_11` follows the hypergeometric
//!   law `P(a) = C(C1, a) C(C2, R1 - a) / C(N, R1)` (R `fisher.test`);
//! * **r x c (Fisher-Freeman-Halton, Freeman & Halton 1951)** — every
//!   table with the same margins is enumerated recursively; the last row
//!   is determined by the column remainders.
//!
//! The two-sided p-value is the sum of the probabilities of all tables
//! whose probability does not exceed the observed table's probability
//! (a relative tolerance of `1e-7` absorbs floating-point noise in
//! ties). One-sided tests (`Greater` / `Less`, on `n_11` versus its
//! observed value) are defined for 2 x 2 tables only; requesting them
//! for larger tables is rejected with [`FisherError::InvalidOption`].
//!
//! Enumeration is exact but grows fast; [`FisherOptions::max_tables`]
//! (default 1,000,000) bounds the number of tables, and exceeding it
//! fails with [`FisherError::TooManyTables`] — never a silent
//! approximation. There is no Monte-Carlo fallback: a table too large to
//! enumerate is reported as such.
//!
//! Cases are used pairwise, categories are observed values in ascending
//! order, and a constant variable omits the test with a warning
//! (the exact test would be degenerate).
//!
//! References: Fisher (1922) *JRSS* LXXXV 87-94 (pre-DOI); Freeman &
//! Halton (1951) DOI `10.1093/biomet/38.1-2.141`; Mehta & Patel (1983)
//! DOI `10.1080/01621459.1983.10477989`; R `fisher.test` documentation.
//! Search log: `docs/literature/crosstabs-association_fisher.md`.

use std::fmt;

use crate::special;

/// Failures that make a Fisher exact-test request unrunnable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FisherError {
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
    /// The requested option combination is not defined (for example a
    /// one-sided alternative on a table larger than 2 x 2).
    InvalidOption(&'static str),
    /// Exact enumeration exceeded [`FisherOptions::max_tables`].
    TooManyTables {
        /// The configured table limit.
        limit: usize,
    },
}

impl fmt::Display for FisherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FisherError::NoValidCases => {
                write!(f, "no valid cases with both variables present")
            }
            FisherError::LengthMismatch { row, col } => write!(
                f,
                "row variable has {row} cases but column variable has {col}"
            ),
            FisherError::InvalidValue(idx) => {
                write!(f, "non-finite value at case index {idx}")
            }
            FisherError::InvalidOption(msg) => write!(f, "{msg}"),
            FisherError::TooManyTables { limit } => write!(
                f,
                "exact enumeration exceeded the table limit of {limit}"
            ),
        }
    }
}

impl std::error::Error for FisherError {}

/// Tail of the exact test (2 x 2 tables only for one-sided variants).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alternative {
    /// Sum of probabilities of all tables no more probable than the
    /// observed table (default; the only variant defined for r x c).
    #[default]
    TwoSided,
    /// `P(n_11 >= observed)`.
    Greater,
    /// `P(n_11 <= observed)`.
    Less,
}

/// Request options for [`association_fisher`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FisherOptions {
    /// Which tail to sum.
    pub alternative: Alternative,
    /// Hard cap on enumerated tables (must be at least 1).
    pub max_tables: usize,
}

impl Default for FisherOptions {
    fn default() -> Self {
        FisherOptions {
            alternative: Alternative::TwoSided,
            max_tables: 1_000_000,
        }
    }
}

impl FisherOptions {
    /// Check option sanity.
    pub fn validate(&self) -> Result<(), FisherError> {
        if self.max_tables < 1 {
            return Err(FisherError::InvalidOption(
                "max_tables must be at least 1",
            ));
        }
        Ok(())
    }
}

/// Result of one Fisher exact test.
#[derive(Debug, Clone, PartialEq)]
pub struct FisherOutput {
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
    /// Exact p-value; `None` when either variable is constant.
    pub p_value: Option<f64>,
    /// The tail that was computed.
    pub alternative: Alternative,
    /// Number of tables with the observed margins (the enumeration
    /// size, before the probability filter).
    pub tables_enumerated: usize,
    /// Warnings (missing cases, omitted test).
    pub warnings: Vec<String>,
}

/// Run Fisher's exact test of association on two categorical columns.
///
/// `row` and `col` must have equal length; `None` marks missing, every
/// present value must be finite. Categories are the observed values in
/// ascending order over cases where **both** variables are present
/// (pairwise deletion, SPSS CROSSTABS behaviour).
///
/// ```
/// use stat_methods::general::crosstabs::association_fisher::{
///     association_fisher, Alternative, FisherOptions,
/// };
/// // Table [[3, 1], [1, 3]] — the classic tea-tasting example.
/// let row = [Some(1.0), Some(1.0), Some(1.0), Some(1.0),
///            Some(2.0), Some(2.0), Some(2.0), Some(2.0)];
/// let col = [Some(1.0), Some(1.0), Some(1.0), Some(2.0),
///            Some(1.0), Some(2.0), Some(2.0), Some(2.0)];
/// let out = association_fisher(&row, &col, &FisherOptions::default())
///     .unwrap();
/// // Two-sided p = 34 / 70 (sum of P(0), P(1), P(3), P(4)).
/// assert!((out.p_value.unwrap() - 34.0 / 70.0).abs() < 1e-9);
/// assert_eq!(out.alternative, Alternative::TwoSided);
/// ```
pub fn association_fisher(
    row: &[Option<f64>],
    col: &[Option<f64>],
    options: &FisherOptions,
) -> Result<FisherOutput, FisherError> {
    options.validate()?;
    if row.len() != col.len() {
        return Err(FisherError::LengthMismatch {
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
                return Err(FisherError::InvalidValue(idx));
            }
        }
        if let Some(v) = c {
            if !v.is_finite() {
                return Err(FisherError::InvalidValue(idx));
            }
        }
        if let (Some(r), Some(c)) = (r, c) {
            valid.push((r, c));
        }
    }
    if valid.is_empty() {
        return Err(FisherError::NoValidCases);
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
    // sort replaces a keyed map). Rows are grouped by the sort, so
    // consecutive pushes dedup; the column sequence interleaves across
    // row blocks, so it is collected whole and deduplicated after its
    // own sort.
    let mut sorted = valid.clone();
    sorted.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .expect("finite row values")
            .then(a.1.partial_cmp(&b.1).expect("finite col values"))
    });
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

    // A constant variable leaves a single table with the given margins;
    // the exact test carries no information and is omitted.
    if r_count < 2 || c_count < 2 {
        warnings.push(
            "fisher's exact test requires at least two categories in both \
            variables; test omitted"
                .to_string(),
        );
        return Ok(FisherOutput {
            n_valid,
            n_missing,
            row_values,
            col_values,
            observed,
            row_totals,
            col_totals,
            p_value: None,
            alternative: options.alternative,
            tables_enumerated: 0,
            warnings,
        });
    }

    // One-sided tails are defined on n_11, which only orders tables of
    // a 2 x 2 layout.
    if options.alternative != Alternative::TwoSided
        && !(r_count == 2 && c_count == 2)
    {
        return Err(FisherError::InvalidOption(
            "one-sided alternatives are only defined for 2x2 tables",
        ));
    }

    // log P(margins) = sum log(R_i!) + sum log(C_j!) - log(N!); every
    // table probability is this constant minus sum log(n_ij!).
    let log_marginal: f64 = row_totals
        .iter()
        .map(|&total| special::log_gamma(total as f64 + 1.0))
        .sum::<f64>()
        + col_totals
            .iter()
            .map(|&total| special::log_gamma(total as f64 + 1.0))
            .sum::<f64>()
        - special::log_gamma(n_valid as f64 + 1.0);

    // Observed table probability (the reference for the two-sided sum).
    let log_p_obs: f64 = log_marginal
        - observed
            .iter()
            .flatten()
            .map(|&count| special::log_gamma(count as f64 + 1.0))
            .sum::<f64>();
    let obs_first = observed[0][0];

    // Column capacities start at the observed column totals.
    let mut rem_cols = col_totals.clone();
    // The enumerator borrows the margins; scope it so the borrows end
    // before the totals move into the output.
    let (p_sum, tables_enumerated) = {
        let mut state = Enumerate {
            r_count,
            c_count,
            row_totals: &row_totals,
            alternative: options.alternative,
            max_tables: options.max_tables,
            log_marginal,
            log_p_obs,
            obs_first,
            log_cell_sum: 0.0,
            first_cell: 0,
            tables: 0,
            p_sum: 0.0,
        };
        state.rec(0, 0, row_totals[0], &mut rem_cols)?;
        (state.p_sum, state.tables)
    };

    let p_value = Some(p_sum);

    Ok(FisherOutput {
        n_valid,
        n_missing,
        row_values,
        col_values,
        observed,
        row_totals,
        col_totals,
        p_value,
        alternative: options.alternative,
        tables_enumerated,
        warnings,
    })
}

/// Relative tolerance on the two-sided probability filter: a table is
/// counted when `P <= P_obs · (1 + 1e-7)`; `ln(1 + 1e-7) ≈ 1e-7`
/// absorbs floating-point noise in exactly tied probabilities.
const LOG_REL_TOL: f64 = 1e-7;

/// Mutable state of the recursive table enumeration.
struct Enumerate<'a> {
    r_count: usize,
    c_count: usize,
    row_totals: &'a [u64],
    alternative: Alternative,
    max_tables: usize,
    log_marginal: f64,
    log_p_obs: f64,
    obs_first: u64,
    /// Running sum of `log(n_ij!)` over placed cells (rows above the
    /// last row).
    log_cell_sum: f64,
    /// Value of cell (0, 0) on the current path (one-sided filter).
    first_cell: u64,
    /// Complete tables seen so far.
    tables: usize,
    /// Accumulated p-value.
    p_sum: f64,
}

impl Enumerate<'_> {
    /// Place cells of row `i` from column `j` onward; `rem_row` is the
    /// demand still to place in this row, `rem_cols` the remaining
    /// column capacities (mutated in place).
    fn rec(
        &mut self,
        i: usize,
        j: usize,
        rem_row: u64,
        rem_cols: &mut [u64],
    ) -> Result<(), FisherError> {
        if i == self.r_count - 1 {
            // Last row is forced by the column remainders.
            debug_assert_eq!(
                rem_row,
                rem_cols.iter().sum::<u64>(),
                "margin invariants keep the forced last row consistent"
            );
            return self.handle(rem_cols);
        }
        if j == self.c_count {
            // Row complete; start the next row with its full total.
            return self.rec(i + 1, 0, self.row_totals[i + 1], rem_cols);
        }
        // The rest of the row must fit in the later columns, so the
        // value at (i, j) cannot be below rem_row - sum(rest).
        let rest: u64 = rem_cols[j + 1..].iter().sum();
        let lo = rem_row.saturating_sub(rest);
        let hi = rem_row.min(rem_cols[j]);
        for v in lo..=hi {
            rem_cols[j] -= v;
            self.log_cell_sum += special::log_gamma(v as f64 + 1.0);
            if i == 0 && j == 0 {
                self.first_cell = v;
            }
            self.rec(i, j + 1, rem_row - v, rem_cols)?;
            self.log_cell_sum -= special::log_gamma(v as f64 + 1.0);
            rem_cols[j] += v;
        }
        Ok(())
    }

    /// Score one complete table and accumulate it into the p-value.
    fn handle(&mut self, last_row: &[u64]) -> Result<(), FisherError> {
        self.tables += 1;
        if self.tables > self.max_tables {
            return Err(FisherError::TooManyTables {
                limit: self.max_tables,
            });
        }
        let mut log_p = self.log_marginal - self.log_cell_sum;
        for &count in last_row {
            log_p -= special::log_gamma(count as f64 + 1.0);
        }
        match self.alternative {
            Alternative::TwoSided => {
                if log_p <= self.log_p_obs + LOG_REL_TOL {
                    self.p_sum += log_p.exp();
                }
            }
            Alternative::Greater => {
                if self.first_cell >= self.obs_first {
                    self.p_sum += log_p.exp();
                }
            }
            Alternative::Less => {
                if self.first_cell <= self.obs_first {
                    self.p_sum += log_p.exp();
                }
            }
        }
        Ok(())
    }
}
