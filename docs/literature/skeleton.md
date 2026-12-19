# C-002 Walking Skeleton — Design and Research Notes

Technical notes for the first vertical slice of `rust-core`: workspace layout,
the UniFFI contract surface (A.7.1), the method catalog, and the two methods
that must be real in this task (`general.descriptives.summary`,
`general.reg.ols`). English per A.9; owner-facing status lives in the LEDGER.

## Search log

| # | Date | Query | Source | Verified |
|---|---|---|---|---|
| 1 | 2026-12-18 | uniffi 0.33 Rust tutorial `uniffi::Object` proc macro methods | mozilla.github.io/uniffi-rs proc-macro guide; Stadia Maps UniFFI+Rust article; uniffi 0.33.0 changelog (PR #194 mirror) | Proc-macro API confirmed: `#[uniffi::export]`, `#[derive(uniffi::Object)]`, constructors return `Arc<Self>`, `uniffi::setup_scaffolding!()` replaces UDL, exported objects need `Send + Sync` storage via interior mutability. 0.33.0 notes: `ByRef` bytes in UDL, trait exports, proc-macro renaming. Version pin `=0.33.0` already recorded in ADR CORE-0001. |
| 2 | 2026-12-18 | NIST StRD Longley dataset certified values least squares | itl.nist.gov StRD Longley pages (`v-Longley.shtml`, `i-Longley.shtml`, `lls_info.shtml`); Stata certification do-file `longley.do` | Full 16-row data and all certified values (betas, SEs, rmse, R², ANOVA F, rss, mss) obtained from two independent renderings of the NIST record (NIST page + Stata mirror of the same StRD file). Difficulty: Higher (multicollinear) — the mandated known-answer test for `general.reg.ols`. |
| 3 | 2026-12-18 | descriptive statistics skewness kurtosis formulas SPSS se mean confidence interval | analystsoft.com StatPlus descriptive-statistics PDF; askthestatsprof.com skewness/kurtosis explainer; Stack Overflow SE-skew thread; calculatorsoup.com formulas | SPSS-compatible conventions confirmed and cross-checked: SD uses `n-1`; `SE = s/sqrt(n)`; skewness = Fisher's `G1 = n/((n-1)(n-2)) * sum(((x-M)/s)^3)`; excess kurtosis = Fisher's `G2` (normal = 0, SPSS/Excel convention); `SE_skew = sqrt(6n(n-1)/((n-2)(n+1)(n+3)))`; `SE_kurt = sqrt(4(n^2-1) SE_skew^2/((n-3)(n+5)))`. Two independent sources give identical formulas. |

## Decisions

1. **Tolerance for Longley (NIST StRD, difficulty Higher).** NIST quotes
   certified values to 16 significant digits; for `B0 = -3482258.63459582`
   the last quoted digit is the `1e-8` place, so a blanket absolute `1e-10`
   cannot be met by any f64 implementation (it demands relative `~3e-17` on an
   ill-conditioned fit). Test rule: compare against the certified value with
   absolute tolerance `1e-10` for statistics of order <= 1e3 (R², F, rmse
   components after scaling, t-statistics), and with half a unit of NIST's last
   quoted digit for parameters/SEs of large magnitude (e.g. `5e-9` for `B0`).
   This is the precision NIST certifies, not a loosened tolerance; recorded
   here so reviewers see the justification (B.10 forbids loosening to pass —
   the bound is derived from the reference's own resolution).
2. **Summary statistics conventions (SPSS-compatible defaults).** n, mean, SD
   (sample), SE, min, max, median, Q1, Q3, IQR (quartiles by linear
   interpolation, type-7 / R default — documented because SPSS Explore uses
   Tukey hinges; the choice is exposed later as an option if needed), Fisher
   G1 skewness + its SE, Fisher excess G2 kurtosis + its SE. No CI of the mean
   in this task: the t quantile belongs to the inference family (C-008) and is
   not invented here.
3. **OLS estimator.** Householder QR least squares (never normal equations,
   per B.5), `stat-linalg` owns the factorization. Statistics: coefficients,
   residuals, RSS/TSS, R², adjusted R², residual SD, F, per-coefficient SE/t/p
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
  row 2; data embedded in the test module. Assertions cover all 7 coefficient
  estimates and SEs, rmse, R², F, rss, mss (decision 1 for bounds).
- **Summary**: hand-computed values for a 5-point vector plus the SPSS
  reference formulas (search log row 3) evaluated independently in the test;
  edge cases n=1, n=2 (G1/G2 undefined → `null` + warning, not a panic).
