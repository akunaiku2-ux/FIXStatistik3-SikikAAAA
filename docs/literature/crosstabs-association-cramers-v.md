# Literature — `general.crosstabs.association_cramers_v` (A.8)

Research notes for the Cramér's V engine in
`rust-core/stat-methods/src/general/crosstabs/association_cramers_v.rs`:
every formula below is transcribed from the recorded sources
(clean-room — no GPL or proprietary source was read; R's source and
SPSS/msparser binaries were never opened). All queries were run on
2026-12-18. Scenario thresholds were cross-checked with an
independent Python oracle before being committed.

## Search log

| # | Query | Source | Verified |
| --- | --- | --- | --- |
| 1 | Bergsma bias-correction Cramer's V Tschuprow T formula phi tilde r tilde n minus 1 | link.springer.com/article/10.1016/j.jkss.2012.10.002; stats.lse.ac.uk/bergsma/pdf/cramerV3.pdf; researchgate.net PDF excerpt | Single author Wicher Bergsma (LSE), *J. Korean Stat. Soc.* 42, 323–328 (2013): bias term E[φ̂²] = (r−1)(c−1)/(n−1) (conjectured by Tschuprow 1925, proved by Bartlett 1937); φ̃² = φ̂² − (r−1)(c−1)/(n−1) clipped at zero as φ̃²⁺ = max(0, φ̃²); shrunk counts r̃ = r − (r−1)²/(n−1), c̃ = c − (c−1)²/(n−1); corrected Ṽ = √(φ̃²⁺ / min(r̃−1, c̃−1)); Ṽ equals 1 under perfect association by construction; for 2 × 2 tables V equals \|φ\| and correction performance is comparable to the classical estimator. |
| 2 | Cramer's V formula square root chi-square n min(r-1 c-1) bounded 0 1 worked example | en.wikipedia.org/wiki/Cramér's_V; casrai.org/guides/cramers-v | V = √(χ² / (n·min(r−1, c−1))), always in [0, 1]; on a 2 × 2 table V = \|φ\|; worked 3 × 4 table (n = 330, χ² = 39.96) gives V = 0.246 and Bergsma-corrected 0.2275; SPSS prints φ = √(χ²/n) unbounded for tables larger than 2 × 2; Cohen (1988) effect-size benchmarks w = 0.10/0.30/0.50 map to V cutoffs scaled by √df*. |
| 3 | SPSS Crosstabs Statistics Nominal Phi and Cramer's V checkbox phi square root chi square N | ibm.com/docs/en/spss-statistics/25.0.0 (Crosstabs Statistics); sagepub SPSS Tip 19.1 PDF; pressbooks.ric.edu SPSS chapter | Crosstabs → Statistics → Nominal exposes both the *Phi and Cramér's V* checkbox and the separate *Contingency coefficient* checkbox; Phi = √(χ²/N), unsigned, printed for every table shape but interpretable as an association only on 2 × 2 (otherwise use V); Cramér's V = √(χ²/(N·min(r−1, c−1))); the Symmetric Measures table reports Value with an Approx. Sig. row. |
| 4 | Sakoda 1977 measures association multivariate contingency tables Cramer V formula maximum chi square | asasrms.org/Proceedings/y1977 (Sakoda, pp. 777–780); search.r-project.org CRAN DescTools `CramerV` | Independent contemporary restatement: "Cramer (1946) suggested norming χ² by dividing it by its maximum value", V² = χ²/(N·min(I−1, J−1)), "V varies between 0 and 1"; DescTools documents the same formula plus its weak/medium/strong rule of thumb (V in [0, 0.3] weak, [0.3, 0.7] medium, > 0.7 strong). |

## References (DOI as published by the journal)

- Bergsma, W. (2013). A bias-correction for Cramér's V and
  Tschuprow's T. *Journal of the Korean Statistical Society* 42(3),
  323–328. DOI `10.1016/j.jkss.2012.10.002`.
- Cramér, H. (1946). *Mathematical Methods of Statistics*.
  Princeton University Press, p. 282 (no DOI; monograph).
- Cohen, J. (1988). *Statistical Power Analysis for the Behavioral
  Sciences*. 2nd ed. Lawrence Erlbaum (no DOI; monograph).
- Sakoda, J. M. (1977). Measures of association for multivariate
  contingency tables. *Social Statistics Section Proceedings of the
  American Statistical Association*, 777–780 (no DOI; conference
  proceedings).
- IBM Corp. (2017). *IBM SPSS Statistics 25 — Crosstabs statistics*
  (online documentation, no DOI):
  `https://www.ibm.com/docs/en/spss-statistics/25.0.0`.

## Decisions

1. **Phi** (search 3): `phi = sqrt(chi2 / n)` exactly as SPSS's
      Phi row — unsigned and printed for every table shape; on a
      2 × 2 table it equals `cramers_v` bit-for-bit because
      `min(r-1, c-1) = 1`, which the tests assert with `==`.
2. **Cramér's V** (searches 2 and 4):
      `V = sqrt(chi2 / (n * min(r-1, c-1)))`. The identity
      `chi2 <= n * min(r-1, c-1)` holds mathematically, so a final
      `.min(1.0)` only absorbs floating-point overshoot and makes
      the documented `[0, 1]` range exact.
3. **Bergsma correction** (search 1): implemented verbatim —
      bias `(r-1)(c-1)/(n-1)`, clipped numerator
      `max(0, chi2/n - bias)`, shrunk dimensions
      `r - (r-1)^2/(n-1)` and `c - (c-1)^2/(n-1)`, then
      `sqrt(clipped / min(r_tilde - 1, c_tilde - 1))` with the same
      `[0, 1]` clamp. The shrunk minimum is positive exactly when
      each variable has fewer categories than cases; when a variable
      carries one category per case (`r = n`), the corrected value
      is `None` with the warning
      `bias-corrected Cramér's V is undefined when a variable has
      one category per case; corrected value omitted`
      while the raw measures stay available.
4. **Degenerate input** (search 3): if either variable is constant
      the chi-square has zero degrees of freedom, so phi, V and the
      corrected value are all `None`; the chi-square engine's
      zero-df warning is dropped by exact string match and replaced
      with `Cramér's V requires at least two categories in both
      variables; measures omitted`.
      Table summary fields (`min_expected`, `cells_below_5`,
      `cochran_ok`) still come from the delegation.
5. **Warnings pass-through**: missing-case and sparse-cell warnings
      are inherited unchanged from the chi-square engine
      (`K missing value(s) excluded`,
      `expected counts below 5 in N of M cells (P%, limit 20%)`,
      `minimum expected count M is below 1`), so the measure cannot
      disagree with the test it rescales.
6. **Anchors and DGP**: unit anchors cover the perfect diagonal
      (χ² = 4, n = 4 → V = φ = Ṽ = 1), the worked 2 × 2
      [[30, 10], [10, 60]] (n = 110, χ² = 31790/784) and exact
      independence (χ² = 0 → V = 0 with the correction clipped to
      zero); four DGP scenarios (seeds 0x5001–0x5004) add the
      near-independent 2 × 2, the associated 3 × 3 with 3%
      missingness (φ > V > Ṽ), the weak 2 × 3, and edge cases
      where the clip fires (small n) and the corrected value is
      undefined (`r = n`).
