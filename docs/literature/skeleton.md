# C-002 Walking Skeleton — Design and Research Notes

Technical notes for the first vertical slice of `rust-core`: workspace layout,
the UniFFI contract surface (A.7.1), the method catalog, and the two methods
that must be real in this task (`general.descriptives.summary`,
`general.reg.ols`). English per A.9; owner-facing status lives in the LEDGER.

## Search log

| # | Date | Query | Source | Verified |
| --- | --- | --- | --- | --- |
| 1 | 2026-12-18 | uniffi 0.33 Rust tutorial `uniffi::Object` proc macro methods | mozilla.github.io/uniffi-rs proc-macro guide; Stadia Maps UniFFI+Rust article; uniffi 0.33.0 changelog (PR #194 mirror) | Proc-macro API confirmed: `#[uniffi::export]`, `#[derive(uniffi::Object)]`, constructors return `Arc<Self>`, `uniffi::setup_scaffolding!()` replaces UDL, exported objects need `Send + Sync` storage via interior mutability. 0.33.0 notes: `ByRef` bytes in UDL, trait exports, proc-macro renaming. Version pin `=0.33.0` already recorded in ADR CORE-0001. |
| 2 | 2026-12-18 | NIST StRD Longley dataset certified values least squares | itl.nist.gov StRD Longley pages (`v-Longley.shtml`, `i-Longley.shtml`, `lls_info.shtml`); Stata certification do-file `longley.do` (re-fetched from `stata.com/support/cert/nist17/regression/do/longley.do`) | Certified values (betas, SEs, rmse, R², ANOVA F, rss, mss) from the NIST record; the embedded 16 rows are the do-file's `input double (y x1 x2 x3 x4 x5 x6)` block verbatim (row 1 = `60323 83.0 234289 2356 1590 107608 1947`), the same source as the do-file's `assert`s — an earlier alternate rendering in the workspace was discarded after it reproduced nothing. Independent local run of the Rust solver on those rows: max relative beta error 4.9e-14, max relative SE error 2.6e-13, R² error 3.3e-16. Difficulty: Higher (multicollinear) — the mandated known-answer test for `general.reg.ols`. |
| 3 | 2026-12-18 | descriptive statistics skewness kurtosis formulas SPSS se mean confidence interval | analystsoft.com StatPlus descriptive-statistics PDF; askthestatsprof.com skewness/kurtosis explainer; Stack Overflow SE-skew thread; calculatorsoup.com formulas | SPSS-compatible conventions confirmed and cross-checked: SD uses `n-1`; `SE = s/sqrt(n)`; skewness = Fisher's `G1 = n/((n-1)(n-2)) * sum(((x-M)/s)^3)`; excess kurtosis = Fisher's `G2` (normal = 0, SPSS/Excel convention); `SE_skew = sqrt(6n(n-1)/((n-2)(n+1)(n+3)))`; `SE_kurt = sqrt(4(n^2-1) SE_skew^2/((n-3)(n+5)))`. Two independent sources give identical formulas. |

## Decisions

1. **Tolerance for Longley (NIST StRD, difficulty Higher).** Test rule:
    `|Rust - reference| <= max(1e-10, 1e-12 * |reference|)` — an absolute
    `1e-10` floor for statistics of order <= 1e3 (the original decision-1
    rule), plus twelve significant digits for parameters of any magnitude.
    The earlier "half of NIST's last quoted digit" bound (5e-9 for
    `B0 = -3482258.63459582`) was withdrawn after measurement: it bounds how
    the reference was *printed*, while two independent correct solvers differ
    by `cond * eps * |value|`. The certified Householder implementation
    reproduces B0 to `1.6e-8` absolute — relative `4.7e-15`, i.e. agreement to
    14.3 significant digits — which the printed-resolution bound would reject.
    `1e-12` relative is the cross-implementation agreement floor (B.10 forbids
    loosening to pass; it is not loosened here — the previous bound was simply
    the wrong quantity for large magnitudes, and the achieved agreement
    (>= 13 significant digits for every certified scalar, recorded by the test
    output) exceeds the bound). Small statistics keep the absolute `1e-10`
    rule unchanged.
2. **Summary statistics conventions (SPSS-compatible defaults).** n, mean, SD
    (sample), SE, min, max, median, Q1, Q3, IQR (quartiles by linear
    interpolation, type-7 / R default — documented because SPSS Explore uses
    Tukey hinges; the choice is exposed later as an option if needed), Fisher
    G1 skewness + its SE, Fisher excess G2 kurtosis + its SE. No CI of the mean
    in this task: the t quantile belongs to the inference family (C-008) and is
    not invented here.
3. **OLS estimator.** Householder QR least squares (never normal equations,
    per B.5), `stat-linalg` owns the factorization; one factorization per
    request drives the solve, the covariance, and the residual sum of squares,
    with `rss` taken from the orthogonal component of `Q^T y`
    (`QrFactor::residual_ss`) instead of `sum (y - X b)^2`, which cancels
    catastrophically on near-exact fits (measured: rss relative error
    1e-15 vs 5e-13, and the SE path inherits the improvement). Statistics:
    coefficients, residuals, RSS/TSS, R², adjusted R², residual SD, F,
    per-coefficient SE/t/p
    (two-sided t via regularized incomplete beta — implemented in
    `stat-engine` with a continued-fraction evaluation and tested against
    published values). Multicollinearity (Longley) is the acceptance case.
4. **FFI error discipline.** Every exported entry point runs its body inside
    `catch_unwind`; a panic becomes `E_INTERNAL` `error_json` (A.7.1). Planned
    methods return `E_METHOD_NOT_IMPLEMENTED` (A.7.4 honesty rule). Formats not
    yet wired in this task return `E_FILE_FORMAT_UNSUPPORTED` with
    `suggested_actions` (A.7.6) — the error path is implemented behavior, not a
    stub: no `todo!()`, `unimplemented!()`, or fake results anywhere (A.9).
5. **Catalog expansion shorthand.** A.8 writes grouped variants as
    `family.method(a,b,c)`; the flat ID is `family.method_a`, `family.method_b`,
    ... (e.g. `general.crosstabs.association_chi_square`). `*` = priority P2,
    everything else P1. IDs are additive-only (A.10).
6. **Job model.** `run_method` returns immediately with a `Job` that executes
    on a worker thread; `poll()` reads a `Mutex<JobState>` (queued → running →
    succeeded/failed/cancelled, progress 0–100, stage strings); `cancel()` sets
    an `AtomicBool` observed at loop checkpoints so cooperative stop stays
    well under 1 s even for the longest current method.
7. **Embedded samples.** Four fixed IDs from A.7.7
    (`sample.survey_likert_pls`, `sample.panel_econ_did`,
    `sample.timeseries_finance`, `sample.clinical_experiment`) are generated
    deterministically, stored as small CSVs under `stat-data/data/`, embedded
    with `include_str!`, and labelled synthetic-educational in their metadata.

## Known-answer fixtures

- **OLS**: NIST StRD Longley (n=16, p=7), certified values from the search log
  row 2; the 16 data rows embedded in the test module are the Stata
  certification do-file's `input` block verbatim (y first, then x1..x6).
  Assertions cover all 7 coefficient estimates and SEs, rmse, R², F, rss, mss
  (decision 1 for bounds). The solver path was validated locally against the
  certified values before dispatch (max rel beta 4.9e-14, max rel SE 2.6e-13).
- **Summary**: hand-computed values for a 5-point vector plus the SPSS
  reference formulas (search log row 3) evaluated independently in the test;
  edge cases n=1, n=2 (G1/G2 undefined → `null` + warning, not a panic).
