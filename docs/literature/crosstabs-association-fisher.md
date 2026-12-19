# Literature — `general.crosstabs.association_fisher` (A.8)

Research notes for the Fisher Exact Test engine in
`rust-core/stat-methods/src/general/crosstabs/association_fisher.rs`:
every formula and output convention below is transcribed from the
recorded sources (clean-room — no GPL or proprietary source was read;
R's source and SPSS/msparser binaries were never opened). All queries
were run on 2026-12-18. Thresholds in the scenario tests were
cross-checked with an independent Python oracle (exact
`fractions.Fraction` hypergeometric arithmetic) before being committed.

## Search log

| # | Query | Source | Verified |
| --- | --- | --- | --- |
| 1 | R fisher.test two-sided p-value sum probabilities not greater than observed hypergeometric 2x2 worked example 3 1 1 3 tea tasting 34/70 | stat.ethz.ch R fisher.test documentation; medcalc.org Fisher exact test page | Two-sided p = Σ P(tables) over all tables of the margin whose probability ≤ P_obs; 2×2 with fixed margins: P(a) = C(m1,a)·C(m2,n1−a)/C(n,n1) (hypergeometric); one-sided `greater`/`less` order the odds ratio (equivalently n11); worked tea table `[[3,1],[1,3]]` → two-sided **34/70 ≈ 0.485714** (sum of P(0), P(1), P(3), P(4); only the balanced table with P = 36/70 is excluded). |
| 2 | Fisher-Freeman-Halton exact test r x c contingency table enumeration network algorithm Mehta Patel 1983 | metricgate.com Freeman-Halton exact-test documentation; Mehta & Patel (1983) JASA 78(382) | P(table) = (∏ R_i! · ∏ C_j!) / (N! · ∏ n_ij!); two-sided = Σ P ≤ P_obs (same rule as 2×2); naive enumeration explodes (3×3 margins summing to 20 exceed 100,000 tables), so production implementations use network/branch-and-bound enumeration (Mehta–Patel) with a Monte-Carlo fallback (Patefield) above a size limit — this engine enumerates exhaustively behind `max_tables` (default 1,000,000) and errors with `TooManyTables` rather than silently sampling. |
| 3 | Freeman Halton 1951 note exact treatment contingency tables Biometrika DOI; SPSS crosstabs Fisher exact when expected count less than 5 2x2 | Freeman & Halton (1951) *Biometrika* 38(1–2); ibm.com SPSS Chi-Square Tests documentation | Original r×c exact-test paper (DOI below); SPSS prints the Fisher's Exact Test row on 2×2 tables only, switching to it from Yates when any expected count < 5 — the same 2×2-only scope this engine enforces by rejecting one-sided/r×c requests with `InvalidOption`. |

## References (DOI as published by the journal)

- Fisher, R. A. (1922). On the interpretation of χ² from contingency
  tables, and the calculation of P. *JRSS* 85(1), 87–94 (no DOI
  located).
- Freeman, J. H., & Halton, J. H. (1951). Note on an exact treatment
  of contingency tables involving small numbers and the χ² test.
  *Biometrika* 38(1–2), 141–149. DOI `10.1093/biomet/38.1-2.141`.
- Mehta, C. R., & Patel, N. R. (1983). A network algorithm for
  performing Fisher's exact test in r×c contingency tables.
  *JASA* 78(382), 427–434. DOI `10.1080/01621459.1983.10477989`.
- Yates, F. (1934). Contingency tables involving small numbers and the
  χ² test. *JRSS Supplement* 1(2), 217–235.
  DOI `10.2307/2983604` — the asymptotic alternative for small 2×2
  tables (SPSS switches per search 3).
- Abramowitz, M., & Stegun, I. A. (1964). *Handbook of Mathematical
  Functions*. NBS Applied Mathematics Series 55 — log-gamma via
  Press et al. *Numerical Recipes* §6.1 (Lanczos) for exact
  table probabilities (no DOI; public-domain US Government
  publication).

## Decisions

1. **Two-sided rule** (search 1): sum P(tables) ≤ P_obs over every
      table with the observed margins — the R/SPSS convention, verified
      against the oracle's exact rational arithmetic. The comparison uses
      a relative tolerance `LOG_REL_TOL = 1e-7` on the log scale so
      floating-point noise cannot drop exactly tied tables (the oracle
      additionally confirms no table lands in the tolerance window on any
      stored scenario, so the rule agrees with exact arithmetic there).
2. **Table probabilities**: P = exp(log-marginal − Σ log(n_ij!)) with
      Lanczos log-gamma (search 2 formula); the enumeration places cells
      row by row with capacity bounds and forces the last row from the
      column remainders, so `tables_enumerated` counts *all* tables of
      the margin (2×2: a = n11 over [max(0, R1+C1−N), min(R1, C1)]).
3. **One-sided tails** (search 1): `greater`/`less` filter on n11
      (monotone in the odds ratio) and are defined for 2×2 tables only;
      any larger table returns
      `InvalidOption("one-sided alternatives are only defined for 2x2
      tables")` — matching SPSS, which prints Fisher's row on 2×2 only
      (search 3).
4. **r×c scope** (search 2): the Fisher–Freeman–Halton tail uses the
      same ≤ P_obs rule for every table shape; exhaustive enumeration is
      bounded by `max_tables` (default 1,000,000) with a `TooManyTables`
      error — no Monte-Carlo fallback, so results stay deterministic.
5. **Degenerate margins**: a constant variable leaves a single table
      with those margins — the test is omitted (`p_value = None`,
      `tables_enumerated = 0`) with the crate-wide
      `... requires at least two categories ... test omitted` warning;
      no valid pairs raise `NoValidCases`.
6. **Pairwise deletion and warning wording** match the chi-square
      engine and the descriptives engines (search 1, `N of Valid
      Cases`): ascending observed categories over cases where both
      variables are present, `K missing value(s) excluded`.
7. **Precision**: log-gamma sums carry ~1e-11 intrinsic noise on
      moderate tables; the scenario tolerances (1e-9 relative against the
      exact-rational oracle) and the one-sided identity
      p(≥) + p(≤) = 1 + p(obs) are set accordingly — far tighter than
      any reporting precision a p-value needs.
