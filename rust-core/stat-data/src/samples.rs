//! Embedded sample datasets (A.7.7). Fixed ids, deterministic contents, all
//! synthetic-educational.

use polars::prelude::*;
use serde::Serialize;

use crate::DataError;

/// One row of `list_sample_datasets()` (A.7.1).
#[derive(Debug, Clone, Serialize)]
pub struct SampleInfo {
    pub id: &'static str,
    pub title_id: &'static str,
    pub title_en: &'static str,
    pub description_id: &'static str,
    pub description_en: &'static str,
    pub suitable_for: &'static [&'static str],
}

const SAMPLES: &[SampleInfo] = &[
    SampleInfo {
        id: "sample.survey_likert_pls",
        title_id: "Survei Likert PLS (sintetis)",
        title_en: "Synthetic Likert survey (PLS)",
        description_id: "Data sintetis edukatif: 20 responden, empat butir Likert 1-5 untuk model pengukuran reflektif.",
        description_en: "Synthetic educational data: 20 respondents, four 1-5 Likert indicators for a reflective measurement model.",
        suitable_for: &[
            "general.descriptives.summary",
            "general.corr.pearson",
            "general.reliability.cronbach_alpha",
            "sem.pls.pls_sem",
        ],
    },
    SampleInfo {
        id: "sample.panel_econ_did",
        title_id: "Panel ekonomi difference-in-differences (sintetis)",
        title_en: "Synthetic econometric DiD panel",
        description_id: "Data sintetis edukatif: 6 provinsi x 4 tahun, perlakuan bertahap untuk studi DiD.",
        description_en: "Synthetic educational data: 6 provinces x 4 years with staggered treatment for a DiD study.",
        suitable_for: &[
            "causal.did.callaway_santanna",
            "causal.did.event_study",
            "econ.panel.fixed_effects",
            "econ.panel.pooled_ols",
        ],
    },
    SampleInfo {
        id: "sample.timeseries_finance",
        title_id: "Deret waktu keuangan (sintetis)",
        title_en: "Synthetic financial time series",
        description_id: "Data sintetis edukatif: 30 periode hasil return dan volatilitas untuk uji unit root dan GARCH.",
        description_en: "Synthetic educational data: 30 periods of returns and volatility for unit-root and GARCH exercises.",
        suitable_for: &[
            "econ.ts.unitroot_adf",
            "econ.ts.garch",
            "econ.diag.jarque_bera",
        ],
    },
    SampleInfo {
        id: "sample.clinical_experiment",
        title_id: "Eksperimen klinis dua kelompok (sintetis)",
        title_en: "Synthetic two-arm clinical experiment",
        description_id: "Data sintetis edukatif: 16 pasien, dua kelompok perlakuan dengan pengukuran baseline dan akhir.",
        description_en: "Synthetic educational data: 16 patients in two treatment arms with baseline and outcome measures.",
        suitable_for: &[
            "general.ttest.independent",
            "general.anova.oneway",
            "general.descriptives.summary",
        ],
    },
];

const LIKERT_CSV: &str = include_str!("../data/sample_survey_likert_pls.csv");
const PANEL_CSV: &str = include_str!("../data/sample_panel_econ_did.csv");
const TIMESERIES_CSV: &str = include_str!("../data/sample_timeseries_finance.csv");
const CLINICAL_CSV: &str = include_str!("../data/sample_clinical_experiment.csv");

/// Metadata for every embedded sample, in registration order.
pub fn list_samples() -> &'static [SampleInfo] {
    SAMPLES
}

fn csv_for(sample_id: &str) -> Option<&'static str> {
    match sample_id {
        "sample.survey_likert_pls" => Some(LIKERT_CSV),
        "sample.panel_econ_did" => Some(PANEL_CSV),
        "sample.timeseries_finance" => Some(TIMESERIES_CSV),
        "sample.clinical_experiment" => Some(CLINICAL_CSV),
        _ => None,
    }
}

/// Load an embedded sample by its fixed id.
pub fn load_sample(sample_id: &str) -> Result<(SampleInfo, DataFrame), DataError> {
    let info = SAMPLES
        .iter()
        .find(|s| s.id == sample_id)
        .ok_or(DataError::NotFound)?;
    let text = csv_for(sample_id).ok_or(DataError::NotFound)?;
    let frame = CsvReader::new(std::io::Cursor::new(text.as_bytes()))
        .finish()
        .map_err(|e| DataError::Io(format!("sample {sample_id}: {e}")))?;
    Ok((info.clone(), frame))
}
