# Literature — `general.descriptives.frequencies` (A.8)

Research notes for the Frequencies engine in
`rust-core/stat-methods/src/general/descriptives/frequencies.rs`: every
formula and output convention below is transcribed from the recorded
sources (clean-room — no GPL or proprietary source was read; R's source
and SPSS/msparser binaries were never opened). All queries were run on
2026-12-18. Thresholds in the scenario tests were cross-checked with an
independent Python oracle before being committed.

## Search log

| # | Query | Source | Verified |
| --- | --- | --- | --- |
| 1 | SPSS Frequencies procedure percent valid percent cumulative percent missing values statistics mode median | libguides.library.kent.edu/SPSS/FrequenciesCategorical; casrai.org SPSS descriptive-stats guide; researchbench.co.uk SPSS guide; thesis-edit.com SPSS thesis guide | Column semantics confirmed: **Frequency** (count), **Percent** = count / all cases *including* missing, **Valid Percent** = count / non-missing cases, **Cumulative Percent** = running total of *Valid Percent* in ascending category order (first row = first valid percent). Valid vs Missing sections with their own totals; the Statistics dialog supplies mean/SE/median/mode/SD/variance/min/max/range/percentiles. |
| 2 | Cochran 1954 rule chi-square goodness of fit expected frequencies less than 5 20 percent footnote | crosstabs.com chi-square expected-count article; theanalysisfactor.com "Do you need 5 observations per cell?"; peterstatistics.com Pearson chi-square; studentstats.net SPSS footnote article | Cochran (1954, p. 420) conditions: **no expected count below 1 and at most 20% of cells with expected count < 5** (rule applies to *expected*, never observed, counts). SPSS footnote text: "N cells (P%) have expected frequencies less than 5. The minimum expected frequency is X." — reproduced verbatim by `ChiSquareGof::footnote`. Fisher (1925, p. 83) is stricter (all cells ≥ 5); the permissive Cochran form is the one SPSS prints. |
| 3 | chi-square goodness of fit test degrees of freedom k minus 1 categories unequal expected proportions | statisticsfundamentals.com GOF guide; albert.io AP Statistics GOF lesson; datanovia.com chisq test in R; casrai.org chi-squared null hypothesis; varsitytutors GOF lesson | Statistic χ² = Σ (O_i − E_i)²/E_i with E_i = n·p_i; **df = k − 1** when the null proportions are fully specified externally, reduced by one per estimated parameter (df = k − 1 − m); right-tailed; null proportions need not be equal and must sum to 1; equal proportions (E = n/k) are the SPSS default. |

## References (DOI as published by the journal)

- Pearson, K. (1900). On the criterion of goodness of fit as deduced
  from the theory of probability. *Biometrika* 1(2–4), 215–244.
  DOI `10.1093/biomet/1.2-4.215`.
- Cochran, W. G. (1954). Some methods for strengthening the common
  χ² tests. *Biometrika* 41(3–4), 227–237.
  DOI `10.1093/biomet/41.3-4.227`.
- Fisher, R. A. (1925). *Statistical Methods for Research Workers*.
  Oliver & Boyd (no DOI; book) — the stricter "every expected count
  ≥ 5" variant.
- Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical
  packages. *The American Statistician* 50(4), 361–365.
  DOI `10.1080/00031305.1996.10478881` — type-7 percentiles used in
  the statistics block.
- Abramowitz, M., & Stegun, I. A. (1964). *Handbook of Mathematical
  Functions*. NBS Applied Mathematics Series 55 — incomplete gamma
  via Press et al. *Numerical Recipes* §6.2 for the χ² survival
  function (no DOI; public-domain US Government publication).

## Decisions

1. **Table shape follows SPSS Frequencies** (search 1): one row per
    *observed* category in ascending order (zero-count categories are not
    reported — SPSS behaviour), Percent over all cases, Valid Percent
    over valid cases, Cumulative Percent accumulating Valid Percent and
    ending at exactly 100.
2. **Statistics block**: mean, SE of the mean (None when n < 2), median
    and percentiles by Hyndman–Fan type 7 on the numeric codes, mode =
    *smallest* value among the most frequent categories (deterministic
    tie rule, documented because SPSS can report several), SD/variance
    (÷ n−1), min/max/range.
3. **Chi-square goodness-of-fit**: Pearson statistic against caller
    proportions or the uniform default (search 3): E_i = n·p_i,
    df = k − 1, p from `special::chi_square_sf` (regularized upper
    incomplete gamma). A single observed category means df = 0: the
    block is omitted with a warning rather than producing a
    meaningless p-value.
4. **Cochran footnote** (search 2): `cells_below_5`,
    `pct_cells_below_5`, `min_expected` and the SPSS sentence are always
    computed; `cochran_ok` = (min ≥ 1) ∧ (pct ≤ 20). Violations are a
    footnote, not a warning — exactly how SPSS reports them.
5. **Missing values**: Percent keeps them in the denominator, Valid
    Percent excludes them, one informational warning counts them; an
    all-missing column is the hard error `NoValidCases`.
6. **Determinism**: the DGP seeds for the four scenarios are fixed
    constants (`0x2001..0x2004`) in `tests/common/realistic_dgp.rs`, and
    the stored CSVs are proven reproducible by
    `stored_datasets_match_generator`.
