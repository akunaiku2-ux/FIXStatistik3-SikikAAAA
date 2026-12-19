//! Method catalog (A.7.4): every registry id from A.8 with honest status.
//!
//! The id list is the frozen contract (A.10: additive changes only).
//! `tests/catalog_completeness.rs` re-parses the A.8 block of the master prompt and asserts
//! set equality with [`REGISTRY`], so the catalog cannot silently drift.

use serde_json::{json, Value};

/// Contract version carried by every envelope (A.7.3).
pub const CONTRACT: &str = "1.0";

/// `(id, is_p2)` for every method id in registry A.8, in registry order.
pub const REGISTRY: &[(&str, bool)] = &[
    ("general.descriptives.summary", false),
    ("general.descriptives.explore", false),
    ("general.descriptives.frequencies", false),
    ("general.crosstabs.association_chi_square", false),
    ("general.crosstabs.association_fisher", false),
    ("general.crosstabs.association_cramers_v", false),
    ("general.crosstabs.association_contingency", false),
    ("general.crosstabs.association_gamma", false),
    ("general.crosstabs.association_somers_d", false),
    ("general.crosstabs.mcnemar", true),
    ("general.crosstabs.cochran_q", true),
    ("general.crosstabs.mantel_haenszel", true),
    ("general.crosstabs.cohens_kappa", true),
    ("general.assumptions.shapiro_wilk", false),
    ("general.assumptions.ks_lilliefors", false),
    ("general.assumptions.levene", false),
    ("general.assumptions.bartlett", false),
    ("general.assumptions.anderson_darling", true),
    ("general.assumptions.brown_forsythe", true),
    ("general.assumptions.mauchly_sphericity", true),
    ("general.assumptions.box_m", true),
    ("general.assumptions.mahalanobis_outliers", true),
    ("general.assumptions.little_mcar", true),
    ("general.ttest.one_sample", false),
    ("general.ttest.independent", false),
    ("general.ttest.paired", false),
    ("general.anova.oneway", false),
    ("general.anova.twoway", false),
    ("general.anova.ancova", false),
    ("general.anova.manova", false),
    ("general.anova.welch_oneway", true),
    ("general.anova.repeated_measures", true),
    ("general.anova.mixed_design", true),
    ("general.posthoc.tukey", false),
    ("general.posthoc.bonferroni", false),
    ("general.posthoc.games_howell", false),
    ("general.posthoc.scheffe", true),
    ("general.posthoc.dunnett", true),
    ("general.posthoc.dunn", true),
    ("general.posthoc.holm", true),
    ("general.posthoc.benjamini_hochberg", true),
    ("general.effect_size.cohens_d", true),
    ("general.effect_size.hedges_g", true),
    ("general.effect_size.eta_squared", true),
    ("general.effect_size.omega_squared", true),
    ("general.power.sample_size", true),
    ("general.power.power_analysis", true),
    ("general.nonpar.mann_whitney", false),
    ("general.nonpar.wilcoxon", false),
    ("general.nonpar.kruskal_wallis", false),
    ("general.nonpar.friedman", false),
    ("general.nonpar.sign_test", true),
    ("general.nonpar.mood_median", true),
    ("general.nonpar.jonckheere_terpstra", true),
    ("general.nonpar.runs_test", true),
    ("general.nonpar.ks_two_sample", true),
    ("general.corr.pearson", false),
    ("general.corr.spearman", false),
    ("general.corr.kendall_tau_b", false),
    ("general.corr.partial", false),
    ("general.corr.semipartial", true),
    ("general.corr.polychoric", true),
    ("general.corr.tetrachoric", true),
    ("general.corr.point_biserial", true),
    ("general.corr.icc", true),
    ("general.corr.bland_altman", true),
    ("general.reliability.cronbach_alpha", false),
    ("general.reliability.mcdonald_omega", false),
    ("general.reliability.split_half", true),
    ("general.reliability.item_analysis", true),
    ("general.dimred.efa", false),
    ("general.dimred.pca", false),
    ("general.dimred.cca", true),
    ("general.dimred.correspondence", true),
    ("general.dimred.mds", true),
    ("general.cluster.kmeans", false),
    ("general.cluster.hierarchical", false),
    ("general.cluster.gmm", true),
    ("general.cluster.dbscan", true),
    ("general.discriminant.lda", false),
    ("general.discriminant.qda", true),
    ("general.irt.rasch", true),
    ("general.irt.two_pl", true),
    ("general.irt.graded_response", true),
    ("general.lca.latent_class", true),
    ("general.reg.ols", false),
    ("general.reg.logit_binary", false),
    ("general.reg.logit_multinomial", false),
    ("general.reg.ordinal", false),
    ("general.reg.probit", true),
    ("general.reg.cloglog", true),
    ("general.reg.ridge", true),
    ("general.reg.lasso", true),
    ("general.reg.elastic_net", true),
    ("general.reg.robust_mm", true),
    ("general.reg.wls", true),
    ("general.reg.gls_ar1", true),
    ("general.reg.beta", true),
    ("general.reg.stepwise", true),
    ("general.glm.poisson", false),
    ("general.glm.negbin", false),
    ("general.glm.zip", true),
    ("general.glm.zinb", true),
    ("general.glm.hurdle", true),
    ("general.glm.gamma", true),
    ("general.glm.quasi", true),
    ("general.mixed.lmm", false),
    ("general.mixed.glmm", true),
    ("general.mixed.gee", true),
    ("general.survival.kaplan_meier", false),
    ("general.survival.cox", false),
    ("general.survival.log_rank", true),
    ("general.survival.cox_time_varying", true),
    ("general.survival.aft_weibull", true),
    ("general.survival.fine_gray", true),
    ("general.diag.roc_auc", false),
    ("general.diag.calibration", true),
    ("general.diag.hosmer_lemeshow", true),
    ("general.missing.mice", true),
    ("general.missing.em", true),
    ("general.meta.random_effects", true),
    ("general.meta.meta_regression", true),
    ("general.meta.publication_bias", true),
    ("general.resampling.bootstrap_ci", true),
    ("general.resampling.permutation_test", true),
    ("general.mediation.process_models", true),
    ("econ.ts.unitroot_adf", false),
    ("econ.ts.unitroot_pp", false),
    ("econ.ts.unitroot_kpss", false),
    ("econ.ts.unitroot_zivot_andrews", false),
    ("econ.ts.unitroot_dfgls", true),
    ("econ.ts.unitroot_lee_strazicich", true),
    ("econ.ts.filter_hp", false),
    ("econ.ts.stl", false),
    ("econ.ts.filter_hamilton", true),
    ("econ.ts.filter_baxter_king", true),
    ("econ.ts.filter_christiano_fitzgerald", true),
    ("econ.ts.lag_selection", false),
    ("econ.ts.arima", false),
    ("econ.ts.sarimax", false),
    ("econ.ts.ets", true),
    ("econ.ts.holt_winters", true),
    ("econ.ts.structural_kalman", true),
    ("econ.ts.ardl_bounds", false),
    ("econ.ts.nardl", true),
    ("econ.ts.coint_engle_granger", false),
    ("econ.ts.coint_johansen", false),
    ("econ.ts.coint_gregory_hansen", true),
    ("econ.ts.var", false),
    ("econ.ts.svar", false),
    ("econ.ts.vecm", false),
    ("econ.ts.bvar_minnesota", true),
    ("econ.ts.granger", false),
    ("econ.ts.toda_yamamoto", true),
    ("econ.ts.local_projections", true),
    ("econ.ts.garch", false),
    ("econ.ts.egarch", false),
    ("econ.ts.gjr_garch", false),
    ("econ.ts.garch_m", true),
    ("econ.ts.dcc_garch", true),
    ("econ.ts.markov_switching", true),
    ("econ.ts.threshold_setar", true),
    ("econ.ts.forecast_eval", false),
    ("econ.ts.diebold_mariano", true),
    ("econ.diag.breusch_godfrey", false),
    ("econ.diag.arch_lm", false),
    ("econ.diag.jarque_bera", false),
    ("econ.diag.chow", false),
    ("econ.diag.quandt_andrews", false),
    ("econ.diag.bai_perron", false),
    ("econ.diag.cusum", false),
    ("econ.diag.cusumsq", false),
    ("econ.diag.ramsey_reset", true),
    ("econ.diag.white_heteroskedasticity", true),
    ("econ.panel.pooled_ols", false),
    ("econ.panel.fixed_effects", false),
    ("econ.panel.random_effects", false),
    ("econ.panel.first_difference", false),
    ("econ.panel.specification_tests_chow", false),
    ("econ.panel.specification_tests_hausman", false),
    ("econ.panel.specification_tests_bp_lm", false),
    ("econ.panel.between", true),
    ("econ.panel.hdfe", false),
    ("econ.panel.iv_2sls", false),
    ("econ.panel.gmm_ab_diff", false),
    ("econ.panel.gmm_ab_sys", false),
    ("econ.panel.hausman_taylor", true),
    ("econ.panel.fgls_ar1", true),
    ("econ.panel.driscoll_kraay", true),
    ("econ.panel.ppml", true),
    ("econ.panel.unitroot_llc", true),
    ("econ.panel.unitroot_ips", true),
    ("econ.panel.unitroot_fisher", true),
    ("econ.panel.unitroot_cips", true),
    ("econ.panel.coint_pedroni", true),
    ("econ.panel.coint_kao", true),
    ("econ.panel.coint_westerlund", true),
    ("econ.panel.pmg_mg", true),
    ("econ.panel.ccemg", true),
    ("econ.panel.dumitrescu_hurlin", true),
    ("econ.micro.margins", false),
    ("econ.micro.tobit", false),
    ("econ.micro.heckman_two_step", false),
    ("econ.micro.quantile_regression", false),
    ("econ.micro.conditional_logit", true),
    ("econ.micro.ivprobit", true),
    ("econ.micro.oaxaca_blinder", true),
    ("econ.micro.sfa", true),
    ("econ.micro.dea", true),
    ("econ.post.wald_test", false),
    ("econ.post.lincom", false),
    ("econ.post.nlcom", false),
    ("econ.spatial.weights_builder", true),
    ("econ.spatial.moran_i", true),
    ("econ.spatial.lisa", true),
    ("econ.spatial.sar", true),
    ("econ.spatial.sem_error", true),
    ("econ.spatial.sdm", true),
    ("econ.spatial.spatial_panel", true),
    ("econ.regional.location_quotient", true),
    ("econ.regional.klassen_typology", true),
    ("econ.regional.williamson_index", true),
    ("econ.regional.gini_theil_atkinson", true),
    ("econ.regional.shift_share", true),
    ("econ.regional.convergence_sigma_beta", true),
    ("econ.regional.inequality_decomposition", true),
    ("causal.did.callaway_santanna", false),
    ("causal.did.sun_abraham", false),
    ("causal.did.imputation_borusyak", false),
    ("causal.did.lp_did", false),
    ("causal.did.honest_did", false),
    ("causal.did.event_study", false),
    ("causal.did.continuous_cgs", true),
    ("causal.did.dechaisemartin_dhaultfoeuille", true),
    ("causal.did.etwfe_wooldridge", true),
    ("causal.did.gardner_did2s", true),
    ("causal.did.bacon_decomposition", true),
    ("causal.did.triple_diff", true),
    ("causal.sdid.synthetic_did", false),
    ("causal.synth.synthetic_control", true),
    ("causal.synth.augmented_synth", true),
    ("causal.synth.conformal_synth", true),
    ("causal.matching.psm", false),
    ("causal.matching.aipw", false),
    ("causal.matching.ipw", true),
    ("causal.matching.cem", true),
    ("causal.matching.entropy_balancing", true),
    ("causal.matching.overlap_diagnostics", true),
    ("causal.rdd.sharp", false),
    ("causal.rdd.fuzzy", false),
    ("causal.rdd.density_test", true),
    ("causal.rdd.kink", true),
    ("causal.iv.late", true),
    ("causal.iv.anderson_rubin", true),
    ("causal.dml.dml", false),
    ("causal.dml.causal_forest", true),
    ("causal.sensitivity.oster", true),
    ("causal.sensitivity.e_value", true),
    ("causal.sensitivity.cinelli_hazlett", true),
    ("sem.pls.pls_sem", false),
    ("sem.pls.plsc", false),
    ("sem.pls.bootstrap", false),
    ("sem.pls.mediation", false),
    ("sem.pls.moderation", false),
    ("sem.pls.quadratic", false),
    ("sem.pls.higher_order", false),
    ("sem.pls.mga", false),
    ("sem.pls.micom", false),
    ("sem.pls.fimix", false),
    ("sem.pls.copula_endogeneity", false),
    ("sem.pls.plspredict", false),
    ("sem.pls.cvpat", false),
    ("sem.pls.ipma", false),
    ("sem.pls.nca", false),
    ("sem.pls.pls_pos", true),
    ("sem.pls.cta_pls", true),
    ("sem.pls.model_comparison_bic", true),
    ("sem.eval.htmt", false),
    ("sem.eval.htmt_htmt2", false),
    ("sem.eval.htmt_htmt_plus", false),
    ("sem.eval.fornell_larcker", false),
    ("sem.eval.blindfolding_q2", false),
    ("sem.cb.cbsem_ml", false),
    ("sem.cb.cbsem_mlm", false),
    ("sem.cb.cfa", true),
    ("sem.cb.cbsem_wlsmv", true),
    ("sem.cb.mg_cfa_invariance", true),
    ("sem.cb.path_analysis", true),
    ("sem.cb.latent_growth", true),
    ("script.run.stata", false),
    ("script.run.spss", false),
    ("script.run.eviews", false),
];

/// Methods with real implementations in this build (C-002: summary + OLS).
pub const IMPLEMENTED: &[&str] = &["general.descriptives.summary", "general.reg.ols"];

pub fn is_implemented(id: &str) -> bool {
    IMPLEMENTED.contains(&id)
}

/// Look up a registry id; `None` means genuinely unknown (A.7.4).
pub fn registry_entry(id: &str) -> Option<(bool,)> {
    REGISTRY.iter().find(|(rid, _)| *rid == id).map(|(_, p2)| (*p2,))
}

fn humanize(id: &str) -> String {
    id.split('.').next_back().unwrap_or(id)
        .replace('_', " ")
        .split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn slot(key: &str, label_en: &str, label_id: &str, dtypes: &[&str], measures: &[&str], min: u32, required: bool) -> Value {
    json!({
        "key": key,
        "label_id": label_id,
        "label_en": label_en,
        "accepts": { "measures": measures, "dtypes": dtypes },
        "min": min,
        "max": null,
        "required": required,
    })
}

fn option(key: &str, kind: &str, default: Value, label_en: &str, label_id: &str) -> Value {
    json!({
        "key": key,
        "type": kind,
        "default": default,
        "advanced": false,
        "label_id": label_id,
        "label_en": label_en,
    })
}

fn implemented_detail(
    id: &str,
) -> Option<(Vec<Value>, Vec<Value>, Vec<Value>, bool, String, String, String, String)> {
    match id {
        "general.descriptives.summary" => {
            let slots = vec![slot(
                "values",
                "Variables",
                "slot.values",
                &["f64", "i64"],
                &["scale", "ordinal", "nominal"],
                1,
                true,
            )];
            Some((
                slots,
                vec![],
                vec![],
                false,
                "Descriptive summary".into(),
                "Ringkasan deskriptif".into(),
                "Count, mean, dispersion, quartiles, and shape statistics for each selected variable.".into(),
                "Hitung, rata-rata, dispersi, kuartil, dan statistik bentuk untuk setiap variabel terpilih.".into(),
            ))
        }
        "general.reg.ols" => {
            let slots = vec![
                slot("y", "Dependent variable", "slot.y", &["f64", "i64"], &["scale", "ordinal"], 1, true),
                slot("x", "Predictors", "slot.x", &["f64", "i64"], &["scale", "ordinal", "nominal"], 1, true),
            ];
            let options = vec![option("intercept", "bool", json!(true), "Include intercept", "option.intercept")];
            let refs = vec![json!({
                "id": "nist_strd_longley",
                "citation_text": "Longley, J. W. (1967). An Appraisal of Least Squares Programs for the Electronic Computer from the Viewpoint of the User. Journal of the American Statistical Association, 62, 819-841; certified values from NIST Statistical Reference Dataset (StRD) Longley.",
                "doi": null,
                "url": "https://itl.nist.gov/div898/strd/lls/data/Longley.shtml",
                "why_id": "why.nist_certified",
                "why_en": "NIST certified values anchor the numerical correctness of the estimator.",
                "verified": true,
            })];
            Some((
                slots,
                options,
                refs,
                false,
                "Linear regression (OLS)".into(),
                "Regresi linier biasa (OLS)".into(),
                "Ordinary least squares with QR factorization, standard errors, t tests, and fit statistics.".into(),
                "Kuadrat biasa dengan faktorisasi QR, galat baku, uji t, dan statistik kecocokan.".into(),
            ))
        }
        _ => None,
    }
}

/// Slot and option definitions for implemented methods (shared with
/// `validate_request`).
pub fn implemented_meta(id: &str) -> Option<(Vec<Value>, Vec<Value>)> {
    implemented_detail(id).map(|(slots, options, ..)| (slots, options))
}

fn entry_json(id: &str, p2: bool) -> Value {
    let tier = id.split('.').next().unwrap_or("");
    let family = id.split('.').nth(1).unwrap_or("");
    let detail = implemented_detail(id);
    let (slots, options, refs, canvas, title_en, title_id, desc_en, desc_id) = match detail {
        Some(d) => d,
        None => {
            let t = humanize(id);
            (
                vec![],
                vec![],
                vec![],
                false,
                t,
                humanize(id),
                "Planned; not implemented yet.".into(),
                "Direncanakan; belum diimplementasikan.".into(),
            )
        }
    };
    let status = if is_implemented(id) { "implemented" } else { "planned" };
    json!({
        "id": id,
        "tier": tier,
        "family": family,
        "priority": if p2 { "P2" } else { "P1" },
        "title_id": title_id,
        "title_en": title_en,
        "description_id": desc_id,
        "description_en": desc_en,
        "status": status,
        "profiles_supported": if is_implemented(id) { json!(["neutral"]) } else { json!([]) },
        "slots": slots,
        "options": options,
        "references": refs,
        "supports_canvas": canvas,
    })
}

/// Full `list_methods()` payload (A.7.4).
pub fn list_methods_json() -> Value {
    let methods: Vec<Value> = REGISTRY.iter().map(|(id, p2)| entry_json(id, *p2)).collect();
    json!({ "contract": CONTRACT, "methods": methods })
}
