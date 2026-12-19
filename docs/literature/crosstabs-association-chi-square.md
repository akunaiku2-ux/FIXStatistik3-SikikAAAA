# Literature — `general.crosstabs.association_chi_square` (A.8)

Research notes for the Chi-Square Tests engine in
`rust-core/stat-methods/src/general/crosstabs/association_chi_square.rs`:
every formula and output convention below is transcribed from the
recorded sources (clean-room — no GPL or proprietary source was read;
R's source and SPSS/msparser binaries were never opened). All queries
were run on 2026-12-18. Thresholds in the scenario tests were
cross-checked with an independent Python oracle before being committed.

## Search log

| # | Query | Source | Verified |
| --- | --- | --- | --- |
| 1 | SPSS Chi-Square Tests table Pearson continuity correction likelihood ratio Fisher exact linear-by-linear N of valid cases footnote expected count | ibm.com/docs/en/spss-statistics/25.0.0 (Chi-Square Tests table); sjsu.edu Week 5/6 prep PDF reproducing the SPSS output table | Table rows in fixed order: **Pearson Chi-Square**, **Continuity Correction** (2×2 only), **Likelihood Ratio**, **Fisher's Exact Test** (2×2 only), **Linear-by-Linear Association**, **N of Valid Cases**; df = (r−1)(c−1) (1 for Continuity Correction and Linear-by-Linear); footnote `N cells (P%) have expected count less than 5. The minimum expected count is M.`; SPSS decides Fisher-vs-Yates on a 2×2 by expected counts (Fisher when any expected < 5, else Yates). |
| 2 | Yates 1934 continuity correction contingency tables worked example 12 3 6 9 Pearson 5.0 Yates 3.4722 R chisq.test correct TRUE 2x2 | contentxprtz.com research-FAQ Yates correction; calculator.academy; suchibrata.in; R `chisq.test` documentation (`correct = TRUE` default for 2×2) | χ²_Y = Σ max(0, \|O−E\| − 0.5)²/E, **2×2 only**; closed form N(\|ad−bc\| − N/2)²/((a+b)(c+d)(a+c)(b+d)); worked table `[[12,3],[6,9]]` → Pearson 5.0000 (p ≈ .0254), Yates 3.4722 (p ≈ .0624) — the significance flip the correction was designed for; R applies it by default exactly like SPSS's Continuity Correction row. |
| 3 | linear-by-linear association Mantel-Haenszel trend test chi-square (N minus 1) r squared degrees of freedom 2x2 closed form | imaging.mrc-cbu.cam.ac.uk/statswiki FAQ ChiTrend; support.sas.com STATUG linear-by-linear; DescTools `MHChisqTest` | χ²_LbyL = (N−1)·r², **r = Pearson correlation of the row/column category scores** (codes as scores), df = 1; on a 2×2 this reduces to N(ad−bc)²/((a+b)(c+d)(a+c)(b+d)) ≡ Pearson·(N−1)/N — the identity the tests assert; SPSS prints the row only when both variables are treated as quantitative (codes by default). |
| 4 | Cochran 1954 rule chi-square test of association expected counts less than 5 20 percent warning SPSS crosstabs | crosstabs.com expected-count article; peterstatistics.com Pearson chi-square; studentstats.net SPSS footnote article | Same rule as the GOF engine: **no expected count below 1 and at most 20% of cells below 5**, applied to *expected* counts; SPSS reports violations as the footnote (not an error), so `cochran_ok = false` is a warning-grade condition; expected counts E_ij = R_i·C_j/N under independence (Cochran 1954, DOI below). |

## References (DOI as published by the journal)

- Pearson, K. (1900). On the criterion of goodness of fit as deduced
  from the theory of probability. *Biometrika* 1(2–4), 215–244.
  DOI `10.1093/biomet/1.2-4.215`.
- Cochran, W. G. (1954). Some methods for strengthening the common
  χ² tests. *Biometrika* 41(3–4), 227–237.
  DOI `10.1093/biomet/41.3-4.227`.
- Yates, F. (1934). Contingency tables involving small numbers and the
  χ² test. *JRSS Supplement* 1(2), 217–235.
  DOI `10.2307/2983604`.
- Mantel, N. (1963). Chi-square tests with one degree of freedom;
  extensions of the Mantel-Haenszel procedure. *JASA* 58(303),
  690–700. DOI `10.1080/01621459.1963.10500879`.
- Fisher, R. A. (1922). On the interpretation of χ² from contingency
  tables, and the calculation of P. *JRSS* 85(1), 87–94 (no DOI
  located); Yule, G. U. (1922). *JRSS* 85(1), 95–104 (no DOI).
- Abramowitz, M., & Stegun, I. A. (1964). *Handbook of Mathematical
  Functions*. NBS Applied Mathematics Series 55 — incomplete gamma via
  Press et al. *Numerical Recipes* §6.2 for the χ² survival function
  (no DOI; public-domain US Government publication).

## Decisions

1. **SPSS table shape** (search 1): one call produces all four
      statistics as separate optional rows — Pearson (always), Continuity
      Correction (2×2 only), Likelihood Ratio, Linear-by-Linear — each
      with `statistic`, `df` and `p`; `N of Valid Cases` maps to
      `n_valid`/`n_missing`. Requesting rows can be disabled through
      `ChiSquareOptions`, but Pearson and the expected-count summary are
      unconditional.
2. **Statistic definitions** (searches 2–3): Pearson
      χ² = Σ (O−E)²/E with E_ij = R_i·C_j/N; Yates with the 0.5
      adjustment on \|O−E\| (2×2 only, disabled option → `None`); LR
      G² = 2 Σ O·ln(O/E) over O > 0; LbyL = (N−1)r² from the Pearson
      correlation of the numeric codes (df = 1). p-values all come from
      `special::chi_square_sf`.
3. **df rule**: (r−1)(c−1); either variable constant → zero degrees of
      freedom → all four rows `None` plus the
      `... requires at least two categories ... test omitted` warning —
      the table summary (expected counts, footnote) is still produced.
4. **Cochran footnote** (search 4): always computed from *expected*
      counts: `cells_below_5`, `pct_cells_below_5` (limit 20%),
      `min_expected` (limit 1) and the SPSS sentence
      `N cells (P%) have expected count less than 5. The minimum expected
      count is M.`; violations additionally raise warnings
      `expected counts below 5 in N of M cells (P%, limit 20%)` and
      `minimum expected count M is below 1`.
5. **Pairwise deletion** (search 1, `N of Valid Cases`): categories
      are the observed values in ascending order over cases where *both*
      variables are present; missing cases produce
      `K missing value(s) excluded` — the crate-wide wording shared with
      the descriptives engines.
6. **Linear-by-linear guard**: when a variance factor is zero the r
      computation is skipped, the row becomes `None` and a warning is
      emitted instead of dividing by zero.
