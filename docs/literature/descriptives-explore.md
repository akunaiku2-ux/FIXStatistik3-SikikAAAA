# Literature — `general.descriptives.explore` (A.8)

Research notes for the Explore engine in
`rust-core/stat-methods/src/general/descriptives/explore.rs`: every
formula, constant, and output convention below is transcribed from the
recorded sources (clean-room — no GPL or proprietary source was read;
in particular R's `swilk.c` and SPSS/msparser binaries were never
opened). All queries were run on 2026-12-18. Thresholds in the scenario
tests were cross-checked with an independent Python oracle before being
committed.

## Search log

| # | Query | Source | Verified |
| --- | --- | --- | --- |
| 1 | Lilliefors test critical values table alpha .20 .15 .10 .05 .01 .001 | clinicalbiostats.com/tables/lilliefors-test-table/ | Full 40-row table (n = 4..30 dense, then 35..100), columns α = .20/.15/.10/.05/.01/.001 — embedded as the `ROWS` const in `explore.rs`. Sentinels: n=4 → .3028/.3215/.3453/.3752/.4130/.4327; n=20 → .1587/.1663/.1763/.1919/.2232/.2603; n=100 → .0736/.0771/.0817/.0890/.1037/.1215. Rules from the table's notes: sample SD ÷ (n−1), simulation error < .0002, linear interpolation between rows, n > 100 → C(n, α) = C(100, α)·10/√n. |
| 2 | SPSS Explore output descriptives M-estimators Tests of Normality | libguides.library.kent.edu/SPSS/Explore; casrai.org descriptive-statistics guide; scribd Unit-5 SPSS slides | Output shape confirmed: Descriptives (mean + 95% CI, 5% trimmed, median, variance, SD, min/max, range, IQR, skew/kurt + SE), M-estimators (Huber/Andrews/Hampel/Tukey), percentiles 5/10/25/50/75/90/95 with "Weighted Average (definition 1)" and Tukey's Hinges columns, Tests of Normality = KS + Lilliefors + Shapiro-Wilk (df = n), `.200*` lower-bound footnote. |
| 3 | Shapiro-Wilk AS R94 algorithm coefficients Royston 1995 | scistatcalc.com AS181; jblevins.org/mirror/amiller/as181.f90; R `?shapiro.test` manual | Algorithm transcribed clean-room from the published AS R94 description: m_i = qnorm((i−0.375)/(n+0.25)), summ2 = 2Σm_i², ascending polynomial coefficients c1 = {0, .221157, −.147981, −2.07119, 4.434685, −2.706056}, c2 = {0, .042981, −.293762, −1.752461, 5.682633, −3.582633}, remainder a_i = −m_i/fac, n=3 → a1 = √½, W from pair-weighted ranges, p from y = ln(1−W) with the n ≤ 11 / n ≥ 12 polynomial branches, exact n = 3 case. Applicability 3 ≤ n ≤ 5000. |
| 4 | Acklam approximation inverse normal CDF coefficients relative error | Peter Acklam (2003) "An approximation to the inverse normal CDF" (coefficient tables, multiple independent mirrors) | Rational minimax with breakpoints p_low = .02425; relative error < 1.15e-9. Implemented as `special::normal_quantile` plus one Halley refinement step against `special::normal_cdf` (measured: Φ⁻¹(.975) within 4e-8 of 1.959963985). |
| 5 | standard error of kurtosis formula 24n(n-1)^2 (n-3)(n-2)(n+3)(n+5) SPSS skewness kurtosis SE | Stack Overflow 38328167 (`spssSkewKurtosis` reference implementation); genstat22.kb.vsni.co.uk DESCRIBE procedure; DescTools `Skew` docs (Cramer 1997) | SPSS-compatible SEs confirmed identical to the implementation: SE_skew = √(6n(n−1)/((n−2)(n+1)(n+3))); SE_kurt = √(4(n²−1)·SE_skew²/((n−3)(n+5))) = √(24n(n−1)²/((n−2)(n−3)(n+3)(n+5))) — the (n+5) denominator is the SPSS/Genstat/Cramer form (the (n+4) variant found elsewhere is *not* what SPSS prints). Valid under normality; the docs note they are not valid for other shapes. |

## References (DOI as published by the journal)

- Royston, P. (1995). Shapiro and Wilk's *W* test for normality.
  *Applied Statistics* 44(4), 547–551. DOI `10.2307/2986146`.
- Shapiro, S. S., & Wilk, M. B. (1965). An analysis of variance test
  for normality (complete samples). *Biometrika* 52(3–4), 591–611.
  DOI `10.1093/biomet/52.3-4.591`.
- Lilliefors, H. W. (1967). On the Kolmogorov–Smirnov test for
  normality with mean and variance unknown. *Biometrika* 54(1–2),
  159–161. DOI `10.1093/biomet/54.1-2.159`.
- Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical
  packages. *The American Statistician* 50(4), 361–365.
  DOI `10.1080/00031305.1996.10478881`.
- Joanes, D. N., & Gill, C. A. (1998). Comparing measures of sample
  skewness and kurtosis. *Journal of the Royal Statistical Society:
  Series C (Applied Statistics)* 47(1), 183–189.
  DOI `10.1111/1467-9876.00101`.
- Huber, P. J. (1964). Robust estimation of a location parameter.
  *The Annals of Mathematical Statistics* 35(1), 73–101.
  DOI `10.1214/aoms/1177703732`.
- Hampel, F. R. (1974). The influence curve and its role in robust
  estimation. *Journal of the Royal Statistical Society: Series B*
  36(2), 121–181. DOI `10.1111/j.2517-6161.1974.tb00996.x`.
- Abramowitz, M., & Stegun, I. A. (1964). *Handbook of Mathematical
  Functions*. NBS Applied Mathematics Series 55 — formula 7.1.26
  (complementary error function), as transcribed in Press et al.,
  *Numerical Recipes*, §6.2 (no DOI; public-domain US Government
  publication).
- Acklam, P. (2003). *An approximation to the inverse normal
  cumulative distribution function* (algorithm; no DOI; error
  < 1.15e-9).
- Tukey, J. W. (1977). *Exploratory Data Analysis*. Addison-Wesley
  (no DOI; book). — Tukey hinges.
- Andrews, D. F., Bickel, P. J., Hampel, F. R., Huber, P. J.,
  Rogers, W. H., & Tukey, J. W. (1972). *Robust Estimates of
  Location*. Princeton University Press (no DOI; book). —
  M-estimator tuning constants.

## Decisions

1. **Output shape follows SPSS Explore** (search 2): Descriptives,
    Percentiles (7 default rows with Tukey hinges on 25/50/75), Extremes
    (low/high, case numbers, tie order by ascending case), Tests of
    Normality (Shapiro-Wilk + KS-Lilliefors rows), M-estimators,
    warnings. Constant columns stay `Ok` with zero spread; shape
    statistics become `None` with a warning instead of erroring.
2. **Quartiles**: Hyndman–Fan type 7 for `q1/median/q3` and every
    percentile row (R default, recorded in `skeleton.md`); Tukey hinges
    reported alongside as the SPSS "Hinges" column. Both are exposed, so
    the SPSS-vs-type-7 difference is visible rather than hidden.
3. **Skewness/kurtosis**: Fisher G1/G2 (Joanes & Gill method 2 — the
    SPSS/Excel convention), SEs exactly as SPSS (search 5; also recorded
    in `skeleton.md` search 3).
4. **95% CI of the mean**: mean ± t(1−α/2, n−1)·s/√n with the t
    quantile from `special::student_t_quantile` (bisection, monotone).
    Verified against table values 12.706205 (df 1), 2.228139 (df 10),
    1.962937 (df 799).
5. **5% trimmed mean**: k = ⌊n·trim⌋ dropped from each tail (SPSS
    definition), mean of the remaining slice.
6. **Shapiro-Wilk**: AS R94 (search 3) with `normal_quantile` for the
    expected order statistics; omitted with a warning outside
    3 ≤ n ≤ 5000 or on zero range (SPSS shows no row either).
7. **KS-Lilliefors**: D against the fitted-normal CDF with sample SD
    ÷ (n−1); p from the embedded table by linear interpolation; D below
    the α = .200 column → p = .200 + `Lower` bound (SPSS `.200*`), D at
    or above α = .001 → p = 0 + `Upper` bound (SPSS `.000`).
8. **M-estimators**: fixed scale s = 1.4826·MAD; tunings Huber 1.345,
    Andrews 1.339, Hampel (2, 4, 8), Tukey 4.685; Newton iteration with
    a hard iteration cap; `None` + warning when the MAD is zero or the
    iteration does not converge.
9. **Determinism**: no RNG in the engine itself; the DGP seeds for the
    four scenarios are fixed constants (`0x1001..0x1004`) in
    `tests/common/realistic_dgp.rs`, and the stored CSVs are proven
    reproducible by `stored_datasets_match_generator`.
