# PROGRESS — implementasi metode (Master Prompt A.8)

File ini adalah **sumber kebenaran** status implementasi metode.
Dibuat dari daftar A.8 pada Master Prompt, audit crate `stat-methods`,
dan `git log`. Status FFI tetap mengikuti `catalog.rs` (stat-engine);
metode yang sudah beres tetapi belum di-wire ke FFI ditandai terpisah.

## Ringkasan

Total: **8 / 292 Metode Selesai — 2,7% (target 100%)**

- Registry parsed dari `rust-core/stat-engine/src/catalog.rs`
  = **292 = 131 P1 + 161 P2**
  (divalidasi `rust-core/stat-engine/tests/validate_api.rs`).
- Estimasi pemilik ±283 total / ±122 P1 berbeda ±9 dari registry yang
  diparse; angka registry (292/131) dipakai karena terverifikasi test,
  estimasi pemilik dicatat apa adanya.
- Status FFI di `catalog.rs` masih 2 (`IMPLEMENTED` = summary + ols);
  explore, frequencies, association_chi_square, association_fisher,
  association_cramers_v + association_contingency sudah beres di crate
  `stat-methods` tetapi wiring FFI-nya di luar lingkup batch ini
  (lihat catatan per metode).

## Part 1 — Selesai sebelum batch ini (4)

- [x] `general.descriptives.summary` —
  Rust: `rust-core/stat-engine/src/methods/summary.rs` —
  dataset: NIST StRD Longley (rows known-answer di
  `rust-core/stat-engine/tests/known_answer.rs`) —
  referensi: NIST Statistical Reference Datasets (Longley),
  konvensi SPSS dicatat di `docs/literature/skeleton.md`.
- [x] `general.reg.ols` —
  Rust: `rust-core/stat-engine/src/methods/ols.rs` —
  dataset: NIST StRD Longley (sama, difficulty Higher) —
  referensi: NIST StRD `lls_info.shtml`; Householder QR via
  `stat-linalg` (B.5).
- [x] `general.descriptives.explore` —
  Rust: `rust-core/stat-methods/src/general/descriptives/explore.rs` —
  dataset: `rust-core/stat-methods/tests/synthetic_data/general/descriptives/explore/`
  (4 skenario, 6 file CSV + `ground_truth.json`, README) —
  tests: `rust-core/stat-methods/tests/general/descriptives/explore_test.rs` —
  referensi Scopus-indexed: Royston (1995) DOI `10.2307/2986146`;
  Lilliefors (1967) DOI `10.1093/biomet/54.1-2.159`;
  Hyndman & Fan (1996) DOI `10.1080/00031305.1996.10478881`;
  log pencarian: `docs/literature/descriptives-explore.md`.
- [x] `general.descriptives.frequencies` —
  Rust: `rust-core/stat-methods/src/general/descriptives/frequencies.rs` —
  dataset: `rust-core/stat-methods/tests/synthetic_data/general/descriptives/frequencies/`
  (4 skenario, 6 file CSV + `ground_truth.json`, README) —
  tests:
  `rust-core/stat-methods/tests/general/descriptives/frequencies_test.rs` —
  referensi Scopus-indexed: Pearson (1900) DOI `10.1093/biomet/1.2-4.215`;
  Cochran (1954) DOI `10.1093/biomet/41.3-4.227`;
  log pencarian: `docs/literature/descriptives-frequencies.md`.

## Part 2 — Selesai batch ini (4)

- [x] `general.crosstabs.association_chi_square` —
  Rust:
  `rust-core/stat-methods/src/general/crosstabs/association_chi_square.rs` —
  dataset: `rust-core/stat-methods/tests/synthetic_data/general/crosstabs/association_chi_square/`
  (4 skenario, 6 file CSV + `ground_truth.json`, README) —
  tests:
  `rust-core/stat-methods/tests/general/crosstabs/association_chi_square_test.rs`
  referensi Scopus-indexed: Pearson (1900) DOI `10.1093/biomet/1.2-4.215`;
  Yates (1934) DOI `10.2307/2983604`; Cochran (1954)
  DOI `10.1093/biomet/41.3-4.227`; Mantel (1963)
  DOI `10.1080/01621459.1963.10500879`;
  log pencarian: `docs/literature/crosstabs-association-chi-square.md`.
- [x] `general.crosstabs.association_fisher` —
  Rust: `rust-core/stat-methods/src/general/crosstabs/association_fisher.rs` —
  dataset: `rust-core/stat-methods/tests/synthetic_data/general/crosstabs/association_fisher/`
  (4 skenario, 6 file CSV + `ground_truth.json`, README) —
  tests:
  `rust-core/stat-methods/tests/general/crosstabs/association_fisher_test.rs` —
  referensi Scopus-indexed: Freeman & Halton (1951)
  DOI `10.1093/biomet/38.1-2.141`; Mehta & Patel (1983)
  DOI `10.1080/01621459.1983.10477989`; Yates (1934)
  DOI `10.2307/2983604`;
  log pencarian: `docs/literature/crosstabs-association-fisher.md`.
- [x] `general.crosstabs.association_cramers_v` —
  Rust:
  `rust-core/stat-methods/src/general/crosstabs/association_cramers_v.rs` —
  dataset: `rust-core/stat-methods/tests/synthetic_data/general/crosstabs/association_cramers_v/`
  (4 skenario, 7 file CSV + `ground_truth.json`, README) —
  tests:
  `rust-core/stat-methods/tests/general/crosstabs/association_cramers_v_test.rs`
  (10 test) —
  referensi Scopus-indexed: Bergsma (2013)
  DOI `10.1016/j.jkss.2012.10.002`; Cramér (1946) p. 282 (tanpa DOI);
  log pencarian: `docs/literature/crosstabs-association-cramers-v.md`.
- [x] `general.crosstabs.association_contingency` —
  Rust:
  `rust-core/stat-methods/src/general/crosstabs/association_contingency.rs` —
  dataset: `rust-core/stat-methods/tests/synthetic_data/general/crosstabs/association_contingency/`
  (4 skenario, 6 file CSV + `ground_truth.json`, README) —
  tests:
  `rust-core/stat-methods/tests/general/crosstabs/association_contingency_test.rs`
  (9 test) —
  referensi: Pearson (1904) *Drapers' Company Research Memoirs*
  Biometric Series I (tanpa DOI); Sakoda (1977) ASA Proceedings
  777–780 (tanpa DOI); Liebetrau (2011)
  DOI `10.4135/9781412984942`;
  log pencarian: `docs/literature/crosstabs-association-contingency.md`.

## Part 3 — Antrian (284 berikutnya)

- [ ] `general.crosstabs.association_gamma` ← **NEXT**
- [ ] `general.crosstabs.association_somers_d` ← **NEXT**
- [ ] `general.crosstabs.mcnemar`
- [ ] `general.crosstabs.cochran_q`
- [ ] `general.crosstabs.mantel_haenszel`
- [ ] `general.crosstabs.cohens_kappa`
- [ ] `general.assumptions.shapiro_wilk`
- [ ] `general.assumptions.ks_lilliefors`
- [ ] `general.assumptions.levene`
- [ ] `general.assumptions.bartlett`
- [ ] `general.assumptions.anderson_darling`
- [ ] `general.assumptions.brown_forsythe`
- [ ] `general.assumptions.mauchly_sphericity`
- [ ] `general.assumptions.box_m`
- [ ] `general.assumptions.mahalanobis_outliers`
- [ ] `general.assumptions.little_mcar`
- [ ] `general.ttest.one_sample`
- [ ] `general.ttest.independent`
- [ ] `general.ttest.paired`
- [ ] `general.anova.oneway`
- [ ] `general.anova.twoway`
- [ ] `general.anova.ancova`
- [ ] `general.anova.manova`
- [ ] `general.anova.welch_oneway`
- [ ] `general.anova.repeated_measures`
- [ ] `general.anova.mixed_design`
- [ ] `general.posthoc.tukey`
- [ ] `general.posthoc.bonferroni`
- [ ] `general.posthoc.games_howell`
- [ ] `general.posthoc.scheffe`
- [ ] `general.posthoc.dunnett`
- [ ] `general.posthoc.dunn`
- [ ] `general.posthoc.holm`
- [ ] `general.posthoc.benjamini_hochberg`
- [ ] `general.effect_size.cohens_d`
- [ ] `general.effect_size.hedges_g`
- [ ] `general.effect_size.eta_squared`
- [ ] `general.effect_size.omega_squared`
- [ ] `general.power.sample_size`
- [ ] `general.power.power_analysis`
- [ ] `general.nonpar.mann_whitney`
- [ ] `general.nonpar.wilcoxon`
- [ ] `general.nonpar.kruskal_wallis`
- [ ] `general.nonpar.friedman`
- [ ] `general.nonpar.sign_test`
- [ ] `general.nonpar.mood_median`
- [ ] `general.nonpar.jonckheere_terpstra`
- [ ] `general.nonpar.runs_test`
- [ ] `general.nonpar.ks_two_sample`
- [ ] `general.corr.pearson`
- [ ] `general.corr.spearman`
- [ ] `general.corr.kendall_tau_b`
- [ ] `general.corr.partial`
- [ ] `general.corr.semipartial`
- [ ] `general.corr.polychoric`
- [ ] `general.corr.tetrachoric`
- [ ] `general.corr.point_biserial`
- [ ] `general.corr.icc`
- [ ] `general.corr.bland_altman`
- [ ] `general.reliability.cronbach_alpha`
- [ ] `general.reliability.mcdonald_omega`
- [ ] `general.reliability.split_half`
- [ ] `general.reliability.item_analysis`
- [ ] `general.dimred.efa`
- [ ] `general.dimred.pca`
- [ ] `general.dimred.cca`
- [ ] `general.dimred.correspondence`
- [ ] `general.dimred.mds`
- [ ] `general.cluster.kmeans`
- [ ] `general.cluster.hierarchical`
- [ ] `general.cluster.gmm`
- [ ] `general.cluster.dbscan`
- [ ] `general.discriminant.lda`
- [ ] `general.discriminant.qda`
- [ ] `general.irt.rasch`
- [ ] `general.irt.two_pl`
- [ ] `general.irt.graded_response`
- [ ] `general.lca.latent_class`
- [ ] `general.reg.logit_binary`
- [ ] `general.reg.logit_multinomial`
- [ ] `general.reg.ordinal`
- [ ] `general.reg.probit`
- [ ] `general.reg.cloglog`
- [ ] `general.reg.ridge`
- [ ] `general.reg.lasso`
- [ ] `general.reg.elastic_net`
- [ ] `general.reg.robust_mm`
- [ ] `general.reg.wls`
- [ ] `general.reg.gls_ar1`
- [ ] `general.reg.beta`
- [ ] `general.reg.stepwise`
- [ ] `general.glm.poisson`
- [ ] `general.glm.negbin`
- [ ] `general.glm.zip`
- [ ] `general.glm.zinb`
- [ ] `general.glm.hurdle`
- [ ] `general.glm.gamma`
- [ ] `general.glm.quasi`
- [ ] `general.mixed.lmm`
- [ ] `general.mixed.glmm`
- [ ] `general.mixed.gee`
- [ ] `general.survival.kaplan_meier`
- [ ] `general.survival.cox`
- [ ] `general.survival.log_rank`
- [ ] `general.survival.cox_time_varying`
- [ ] `general.survival.aft_weibull`
- [ ] `general.survival.fine_gray`
- [ ] `general.diag.roc_auc`
- [ ] `general.diag.calibration`
- [ ] `general.diag.hosmer_lemeshow`
- [ ] `general.missing.mice`
- [ ] `general.missing.em`
- [ ] `general.meta.random_effects`
- [ ] `general.meta.meta_regression`
- [ ] `general.meta.publication_bias`
- [ ] `general.resampling.bootstrap_ci`
- [ ] `general.resampling.permutation_test`
- [ ] `general.mediation.process_models`
- [ ] `econ.ts.unitroot_adf`
- [ ] `econ.ts.unitroot_pp`
- [ ] `econ.ts.unitroot_kpss`
- [ ] `econ.ts.unitroot_zivot_andrews`
- [ ] `econ.ts.unitroot_dfgls`
- [ ] `econ.ts.unitroot_lee_strazicich`
- [ ] `econ.ts.filter_hp`
- [ ] `econ.ts.stl`
- [ ] `econ.ts.filter_hamilton`
- [ ] `econ.ts.filter_baxter_king`
- [ ] `econ.ts.filter_christiano_fitzgerald`
- [ ] `econ.ts.lag_selection`
- [ ] `econ.ts.arima`
- [ ] `econ.ts.sarimax`
- [ ] `econ.ts.ets`
- [ ] `econ.ts.holt_winters`
- [ ] `econ.ts.structural_kalman`
- [ ] `econ.ts.ardl_bounds`
- [ ] `econ.ts.nardl`
- [ ] `econ.ts.coint_engle_granger`
- [ ] `econ.ts.coint_johansen`
- [ ] `econ.ts.coint_gregory_hansen`
- [ ] `econ.ts.var`
- [ ] `econ.ts.svar`
- [ ] `econ.ts.vecm`
- [ ] `econ.ts.bvar_minnesota`
- [ ] `econ.ts.granger`
- [ ] `econ.ts.toda_yamamoto`
- [ ] `econ.ts.local_projections`
- [ ] `econ.ts.garch`
- [ ] `econ.ts.egarch`
- [ ] `econ.ts.gjr_garch`
- [ ] `econ.ts.garch_m`
- [ ] `econ.ts.dcc_garch`
- [ ] `econ.ts.markov_switching`
- [ ] `econ.ts.threshold_setar`
- [ ] `econ.ts.forecast_eval`
- [ ] `econ.ts.diebold_mariano`
- [ ] `econ.diag.breusch_godfrey`
- [ ] `econ.diag.arch_lm`
- [ ] `econ.diag.jarque_bera`
- [ ] `econ.diag.chow`
- [ ] `econ.diag.quandt_andrews`
- [ ] `econ.diag.bai_perron`
- [ ] `econ.diag.cusum`
- [ ] `econ.diag.cusumsq`
- [ ] `econ.diag.ramsey_reset`
- [ ] `econ.diag.white_heteroskedasticity`
- [ ] `econ.panel.pooled_ols`
- [ ] `econ.panel.fixed_effects`
- [ ] `econ.panel.random_effects`
- [ ] `econ.panel.first_difference`
- [ ] `econ.panel.specification_tests_chow`
- [ ] `econ.panel.specification_tests_hausman`
- [ ] `econ.panel.specification_tests_bp_lm`
- [ ] `econ.panel.between`
- [ ] `econ.panel.hdfe`
- [ ] `econ.panel.iv_2sls`
- [ ] `econ.panel.gmm_ab_diff`
- [ ] `econ.panel.gmm_ab_sys`
- [ ] `econ.panel.hausman_taylor`
- [ ] `econ.panel.fgls_ar1`
- [ ] `econ.panel.driscoll_kraay`
- [ ] `econ.panel.ppml`
- [ ] `econ.panel.unitroot_llc`
- [ ] `econ.panel.unitroot_ips`
- [ ] `econ.panel.unitroot_fisher`
- [ ] `econ.panel.unitroot_cips`
- [ ] `econ.panel.coint_pedroni`
- [ ] `econ.panel.coint_kao`
- [ ] `econ.panel.coint_westerlund`
- [ ] `econ.panel.pmg_mg`
- [ ] `econ.panel.ccemg`
- [ ] `econ.panel.dumitrescu_hurlin`
- [ ] `econ.micro.margins`
- [ ] `econ.micro.tobit`
- [ ] `econ.micro.heckman_two_step`
- [ ] `econ.micro.quantile_regression`
- [ ] `econ.micro.conditional_logit`
- [ ] `econ.micro.ivprobit`
- [ ] `econ.micro.oaxaca_blinder`
- [ ] `econ.micro.sfa`
- [ ] `econ.micro.dea`
- [ ] `econ.post.wald_test`
- [ ] `econ.post.lincom`
- [ ] `econ.post.nlcom`
- [ ] `econ.spatial.weights_builder`
- [ ] `econ.spatial.moran_i`
- [ ] `econ.spatial.lisa`
- [ ] `econ.spatial.sar`
- [ ] `econ.spatial.sem_error`
- [ ] `econ.spatial.sdm`
- [ ] `econ.spatial.spatial_panel`
- [ ] `econ.regional.location_quotient`
- [ ] `econ.regional.klassen_typology`
- [ ] `econ.regional.williamson_index`
- [ ] `econ.regional.gini_theil_atkinson`
- [ ] `econ.regional.shift_share`
- [ ] `econ.regional.convergence_sigma_beta`
- [ ] `econ.regional.inequality_decomposition`
- [ ] `causal.did.callaway_santanna`
- [ ] `causal.did.sun_abraham`
- [ ] `causal.did.imputation_borusyak`
- [ ] `causal.did.lp_did`
- [ ] `causal.did.honest_did`
- [ ] `causal.did.event_study`
- [ ] `causal.did.continuous_cgs`
- [ ] `causal.did.dechaisemartin_dhaultfoeuille`
- [ ] `causal.did.etwfe_wooldridge`
- [ ] `causal.did.gardner_did2s`
- [ ] `causal.did.bacon_decomposition`
- [ ] `causal.did.triple_diff`
- [ ] `causal.sdid.synthetic_did`
- [ ] `causal.synth.synthetic_control`
- [ ] `causal.synth.augmented_synth`
- [ ] `causal.synth.conformal_synth`
- [ ] `causal.matching.psm`
- [ ] `causal.matching.aipw`
- [ ] `causal.matching.ipw`
- [ ] `causal.matching.cem`
- [ ] `causal.matching.entropy_balancing`
- [ ] `causal.matching.overlap_diagnostics`
- [ ] `causal.rdd.sharp`
- [ ] `causal.rdd.fuzzy`
- [ ] `causal.rdd.density_test`
- [ ] `causal.rdd.kink`
- [ ] `causal.iv.late`
- [ ] `causal.iv.anderson_rubin`
- [ ] `causal.dml.dml`
- [ ] `causal.dml.causal_forest`
- [ ] `causal.sensitivity.oster`
- [ ] `causal.sensitivity.e_value`
- [ ] `causal.sensitivity.cinelli_hazlett`
- [ ] `sem.pls.pls_sem`
- [ ] `sem.pls.plsc`
- [ ] `sem.pls.bootstrap`
- [ ] `sem.pls.mediation`
- [ ] `sem.pls.moderation`
- [ ] `sem.pls.quadratic`
- [ ] `sem.pls.higher_order`
- [ ] `sem.pls.mga`
- [ ] `sem.pls.micom`
- [ ] `sem.pls.fimix`
- [ ] `sem.pls.copula_endogeneity`
- [ ] `sem.pls.plspredict`
- [ ] `sem.pls.cvpat`
- [ ] `sem.pls.ipma`
- [ ] `sem.pls.nca`
- [ ] `sem.pls.pls_pos`
- [ ] `sem.pls.cta_pls`
- [ ] `sem.pls.model_comparison_bic`
- [ ] `sem.eval.htmt`
- [ ] `sem.eval.htmt_htmt2`
- [ ] `sem.eval.htmt_htmt_plus`
- [ ] `sem.eval.fornell_larcker`
- [ ] `sem.eval.blindfolding_q2`
- [ ] `sem.cb.cbsem_ml`
- [ ] `sem.cb.cbsem_mlm`
- [ ] `sem.cb.cfa`
- [ ] `sem.cb.cbsem_wlsmv`
- [ ] `sem.cb.mg_cfa_invariance`
- [ ] `sem.cb.path_analysis`
- [ ] `sem.cb.latent_growth`
- [ ] `script.run.stata`
- [ ] `script.run.spss`
- [ ] `script.run.eviews`
