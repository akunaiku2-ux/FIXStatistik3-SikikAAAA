# LEDGER AGEN-1 CORE — Antrean Tugas

Sumber tugas: BAGIAN B master prompt (`docs/agents/core/MASTER_PROMPT.md`). Dikerjakan SERIAL, satu tugas `IN_PROGRESS` pada satu waktu. Kriteria baku tugas metode: SOP B.3 + gerbang B.10 hijau di CI + entri katalog `implemented` + dokumentasi literatur.

| ID | Tugas | Kriteria selesai | Status | Bukti |
|---|---|---|---|---|
| C-001 | Audit lingkungan & ADR-0001 | Toolchain Rust/NDK/`cargo-ndk`, kapabilitas CI & `gh`, pilihan linalg/Polars/UniFFI/XLSX terverifikasi (versi, lisensi, kompilasi android), strategi 16 KB. ADR `CORE-0001`. | TODO | |
| C-002 | Walking skeleton | 5 crate; seluruh permukaan A.7.1 berfungsi; katalog memuat semua ID registri (status jujur); `general.descriptives.summary` dan `general.reg.ols` nyata; tes kontrak FFI; Draft PR berjalan di CI. | TODO | |
| C-003 | `stat-linalg` | QR, Cholesky, SVD, eigen, deteksi rank, least-squares stabil; uji residu dan proptest. | TODO | |
| C-004 | I/O tabular | CSV/TSV/Parquet/XLSX (inferensi tipe, missing, encoding, delimiter, tanggal). | TODO | |
| C-005 | I/O statistik | SPSS `.sav/.zsav`, Stata `.dta` (value labels, user-missing, tipe, ekspor). | TODO | |
| C-006 | Manipulasi data | Parser ekspresi, compute/recode/filter/split/weight/measure/labels/missing/sort/dummies/edit_cell, undo/redo, `dataset_rows`, `column_profile`. | TODO | |
| C-007 | Sample, Guard, galat, ekspor | 6 sample dataset, `validate_request`, katalog `E_*` + saran aksi, `export_table` (LaTeX `booktabs`, CSV, HTML). | TODO | |
| C-008 | Deskriptif, asumsi, crosstabs | P1 keluarga `descriptives`, `assumptions`, `crosstabs`. | TODO | |
| C-009 | t-test & nonparametrik | P1 `ttest.*`, `nonpar.*`. | TODO | |
| C-010 | ANOVA & post-hoc | P1 `anova.*`, `posthoc.*`. | TODO | |
| C-011 | Korelasi & reliabilitas | P1 `corr.*`, `reliability.*`. | TODO | |
| C-012 | Reduksi dimensi & cluster | P1 `efa`, `pca`, `cluster.*`, `discriminant.lda`. | TODO | |
| C-013 | OLS lengkap | `reg.ols` + HC0–HC4, VIF, DW, BP, White; profil `spss`/`stata`. | TODO | |
| C-014 | Logit & ordinal | `logit_binary`, `logit_multinomial`, `ordinal`, `diag.roc_auc`. | TODO | |
| C-015 | GLM & mixed | `glm.poisson`, `glm.negbin`, `mixed.lmm` (REML). | TODO | |
| C-016 | Survival | `kaplan_meier`, `cox`. | TODO | |
| C-017 | TS: akar unit, filter, lag | `unitroot_*`, `filter_hp`, `stl`, `lag_selection`. | TODO | |
| C-018 | ARIMA, ARDL | `arima`, `sarimax`, `ardl_bounds` + ECM. | TODO | |
| C-019 | Kointegrasi & VAR | `coint_*`, `var`, `svar`, `vecm`, `granger` + IRF/FEVD. | TODO | |
| C-020 | GARCH | `garch`, `egarch`, `gjr_garch` (Normal/t/GED, profil `eviews`). | TODO | |
| C-021 | Diagnostik & evaluasi | `econ.diag.*` P1, `forecast_eval`. | TODO | |
| C-022 | Panel dasar | `pooled_ols`, `fixed_effects`, `random_effects`, `first_difference`, `specification_tests`. | TODO | |
| C-023 | HDFE | `hdfe` + multi-way cluster SE (profil `stata`). | TODO | |
| C-024 | IV & GMM | `iv_2sls` + uji weak-IV/overid, `gmm_ab_diff`, `gmm_ab_sys`. | TODO | |
| C-025 | Mikro & pasca-estimasi | `margins`, `tobit`, `heckman_two_step`, `quantile_regression`, `wald_test`, `lincom`, `nlcom`. | TODO | |
| C-026 | DiD bertahap | `callaway_santanna`, `sun_abraham`, `imputation_borusyak`, `lp_did`, `event_study`, `honest_did`. | TODO | |
| C-027 | Kausal lain P1 | `sdid`, `psm`, `aipw`, `rdd.sharp/fuzzy`, `dml`. | TODO | |
| C-028 | PLS-SEM inti | algoritma, skema pembobotan, evaluasi pengukuran (loadings, CR, AVE, cross-loadings, FL, HTMT family, VIF, R², f²). | TODO | |
| C-029 | PLSc & bootstrap | `plsc`, `bootstrap` (Percentile/BC/BCa), `mediation`, `moderation`, `quadratic`. | TODO | |
| C-030 | Prediksi & lanjutan PLS | `higher_order`, `blindfolding_q2`, `plspredict`, `cvpat`, `ipma`, `nca`. | TODO | |
| C-031 | Segmentasi & invariansi | `mga`, `micom`, `fimix`, `copula_endogeneity`. | TODO | |
| C-032 | CB-SEM | `cbsem_ml`, `cbsem_mlm` (CFI, TLI, RMSEA, SRMR). | TODO | |
| C-033 | Model & proyek | `model_import (.splsm, .wf1 dasar)`, `project_save/open (.sforge)`. | TODO | |
| C-034 | `stat-lang` | transpiler `.do/.sps/.prg`, `run_script`. | TODO | |
| C-035 | Konsolidasi profil | tes lintas-profil, dokumentasi perbedaan, perbaikan konvensi. | TODO | |
| C-036 | Gerbang P1 | performa 100k×30 & bootstrap 5.000×, fuzz/proptest diperluas, `cargo deny` bersih, rustdoc lengkap, audit literatur; semua metode P1 `implemented`. | TODO | |
| C-037 | P2 regresi umum | `probit`, `cloglog`, `ridge`, `lasso`, `elastic_net`, `robust_mm`, `wls`, `gls_ar1`, `beta`, `stepwise`, `calibration`, `hosmer_lemeshow`. | TODO | |
| C-038 | P2 count, campuran, GEE | `zip`, `zinb`, `hurdle`, `gamma`, `quasi`, `glmm`, `gee`. | TODO | |
| C-039 | P2 multivariat & psikometri | `cca`, `correspondence`, `mds`, `gmm`, `dbscan`, `qda`, `polychoric`, `tetrachoric`, `irt.*`, `lca`, `split_half`, `item_analysis`, `semipartial`, `icc`, `bland_altman`, `point_biserial`. | TODO | |
| C-040 | P2 inferensi umum | ANOVA ext (`welch_oneway`, `repeated_measures`, `mixed_design`), `posthoc` ext, `effect_size.*`, `power.*`, uji asumsi ext, crosstabs ext, nonpar ext, `missing.*`, `meta.*`, `resampling.*`, `mediation.process_models`. | TODO | |
| C-041 | P2 deret waktu | semua `econ.ts.*` bertanda `*`, `econ.diag` ext, `diebold_mariano`. | TODO | |
| C-042 | P2 panel & panel-TS | `hausman_taylor`, `fgls_ar1`, `driscoll_kraay`, `ppml`, `between`, panel unit root & kointegrasi, `pmg_mg`, `ccemg`, `dumitrescu_hurlin`. | TODO | |
| C-043 | P2 spasial | `econ.spatial.*`. | TODO | |
| C-044 | P2 regional & efisiensi | `econ.regional.*`, `sfa`, `dea`, `oaxaca_blinder`, `conditional_logit`, `ivprobit`. | TODO | |
| C-045 | P2 DiD lanjutan | `continuous_cgs`, `dechaisemartin_dhaultfoeuille`, `etwfe_wooldridge`, `gardner_did2s`, `bacon_decomposition`, `triple_diff`. | TODO | |
| C-046 | P2 synthetic control | `synthetic_control`, `augmented_synth`, `conformal_synth`. | TODO | |
| C-047 | P2 kausal lain | `ipw`, `cem`, `entropy_balancing`, `overlap_diagnostics`, `density_test`, `kink`, `iv.*`, `causal_forest`, `sensitivity.*`. | TODO | |
| C-048 | P2 SEM-PLS | `pls_pos`, `cta_pls`, `model_comparison_bic`. | TODO | |
| C-049 | P2 SEM-CB | `cfa`, `cbsem_wlsmv`, `mg_cfa_invariance`, `path_analysis`, `latent_growth`. | TODO | |
| C-050 | P2 survival | `log_rank`, `cox_time_varying`, `aft_weibull`, `fine_gray`. | TODO | |
| C-051 | Pengerasan akhir | performa ulang, regresi kecepatan, ukuran biner, ASan/Miri bila tersedia, dokumentasi literatur final. | TODO | |
| C-052 | Completion Audit putaran 1 | A.3.5 poin 14; temuan menjadi tugas baru serial. | TODO | |
| C-053 | Completion Audit putaran 2 | idem. | TODO | |
| C-054 | `FINAL_REPORT.md` | A.3.5 poin 15; lalu pesan akhir ke manusia. | TODO | |

## Catatan lingkungan

- Arena membatasi sesi ini pada satu branch tetap `arena/f85b605f-fixstatistik3-sikikaaaa` (sistem platform melarang pembuatan/push branch lain). Semua kerja CORE dilakukan di branch itu; alur A.5 (branch `agent-core/<topik>`) tidak dapat dipakai di lingkungan ini. Dicatat agar audit memahami penyimpangan mekanis, bukan substansi.
