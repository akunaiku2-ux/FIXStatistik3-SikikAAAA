# Literature — `general.crosstabs.association_contingency` (A.8)

Research notes for Pearson's contingency-coefficient engine in
`rust-core/stat-methods/src/general/crosstabs/association_contingency.rs`:
every formula below is transcribed from the recorded sources
(clean-room — no GPL or proprietary source was read; R's source and
SPSS/msparser binaries were never opened). All queries were run on
2026-12-18. Scenario thresholds were cross-checked with an
independent Python oracle before being committed.

## Search log

| # | Query | Source | Verified |
| --- | --- | --- | --- |
| 1 | Pearson contingency coefficient formula sqrt chi-square chi-square plus N maximum sqrt (k-1)/k | metricgate.com/docs/contingency-coefficient; stats.stackexchange.com questions/548321; en.wikipedia.org/wiki/Cross_tabulation | C = √(χ² / (χ² + N)) (Pearson 1904, "mean square contingency"); the coefficient cannot reach 1 — its ceiling for an r × c table is C_max = √((k−1)/k) with k = min(r, c): 0.7071 (2 × 2), 0.8165 (3 × 3), 0.8660 (4 × 4); worked 2 × 2 [[30, 10], [10, 60]] (n = 110, χ² ≈ 40.5485) gives C ≈ 0.5190. |
| 2 | Sakoda adjusted contingency coefficient C divided by C max correct TRUE R DescTools | asasrms.org/Proceedings/y1977 (Sakoda, pp. 777–780); search.r-project.org CRAN DescTools `ContCoef`; gist.github.com marcschwartz Measures.R | Sakoda (1977) states the shortcoming directly — "Its shortcoming is that its maximum value does not reach unity. … It is possible to correct C to achieve unity by calculating C/C_max, although it is not a standard practice"; DescTools' `correct = TRUE` returns "Sakoda's adjusted Pearson's C" on [0, 1]; the R reference implementation is `SC <- C / sqrt((k - 1) / k)` with `k <- min(dim(x))`. |
| 3 | SPSS Crosstabs Statistics Nominal Contingency coefficient checkbox range maximum depends rows columns | ibm.com/docs/en/spss-statistics/25.0.0 (Crosstabs Statistics); sagepub SPSS Tip 19.1 PDF | Crosstabs → Statistics → Nominal has a *Contingency coefficient* checkbox independent of *Phi and Cramér's V*; SPSS documents the coefficient as ranging from 0 to a maximum that depends on the number of rows and columns (the C_max ceiling above); it is reported with an Approx. Sig. row in the output. |
| 4 | contingency coefficient identity Cramer's V k min(r c) relationship derive | stats.stackexchange.com questions/548321; rstudio-pubs s3 558925 | The two chi-square rescalings are algebraically locked together: substituting χ² = V²·N·(k−1) into C's definition gives the exact identity C = √(V²(k−1) / (1 + V²(k−1))) with k = min(r, c) — the scenario tests assert it against an independently recomputed χ². |

## References (DOI as published by the journal)

- Pearson, K. (1904). Mathematical contributions to the theory of
  evolution. XIII. On the theory of contingency and its relation to
  association and normal correlation. *Drapers' Company Research
  Memoirs, Biometric Series* I, 1–37 (no DOI; pre-dates DOI
  assignment).
- Sakoda, J. M. (1977). Measures of association for multivariate
  contingency tables. *Social Statistics Section Proceedings of the
  American Statistical Association*, 777–780 (no DOI; conference
  proceedings).
- Cramér, H. (1946). *Mathematical Methods of Statistics*.
  Princeton University Press (no DOI; monograph).
- Liebetrau, A. M. (2011). *Measures of Association*. Sage Research
  Methods monograph. DOI `10.4135/9781412984942`.
- IBM Corp. (2017). *IBM SPSS Statistics 25 — Crosstabs statistics*
  (online documentation, no DOI):
  `https://www.ibm.com/docs/en/spss-statistics/25.0.0`.

## Decisions

1. **Coefficient** (search 1): `C = sqrt(chi2 / (chi2 + n))`.
      The denominator is positive whenever the chi-square test
      exists (n ≥ 1), and the code still guards it before dividing
      so no panic is possible; the result stays strictly below 1.
2. **Shape ceiling** (searches 1–2):
      `C_max = sqrt((k - 1) / k)` with `k = min(r, c)` — the
      largest value C can take for this table shape (2 × 2:
      √½ ≈ 0.7071, 4 × 4: √¾ ≈ 0.8660). It is reported alongside
      the raw coefficient so users can see how far from 1 the shape
      allows.
3. **Sakoda adjustment** (search 2): `C_adj = C / C_max`, on
      [0, 1]; a final `.min(1.0)` absorbs floating-point overshoot
      so the documented range is exact. This is the quantity R's
      DescTools returns when `correct = TRUE`.
4. **Degenerate input** (search 3): a constant variable leaves the
      chi-square at zero degrees of freedom; all three values become
      `None` and the chi-square engine's zero-df warning is dropped
      by exact string match and replaced with
      `the contingency coefficient requires at least two categories
      in both variables; measures omitted`.
      Table summary fields (`min_expected`, `cells_below_5`,
      `cochran_ok`) still come from the delegation.
5. **Warnings pass-through**: missing-case and sparse-cell warnings
      are inherited unchanged from the chi-square engine, so the
      coefficient can never disagree with the test it rescales; the
      internal `contingency coefficient undefined` branch only fires
      if the denominator were non-positive, which the guard proves
      unreachable for valid tables.
6. **V ↔ C identity** (search 4): because C and V are both
      deterministic rescalings of the same χ² and
      `min(r-1, c-1) = k - 1`, the identity in search 4 holds
      exactly; tests verify it with an χ² recomputed from the
      observed table rather than from engine internals.
7. **Anchors and DGP**: unit anchors cover the perfect diagonal
      (χ² = 4, n = 4 → C = C_max = √½, adjusted = 1) and the
      worked 2 × 2 [[30, 10], [10, 60]] (n = 110, χ² = 31790/784 →
      C ≈ 0.51898, adjusted ≈ 0.73395); four DGP scenarios
      (seeds 0x6001–0x6004) add the near-independent 2 × 2, the
      associated 4 × 4 (ceiling √¾) with missingness, the moderate
      2 × 3 (exercises the identity), and edge cases (small n with
      a sparse-cell warning, constant column, all-missing).
