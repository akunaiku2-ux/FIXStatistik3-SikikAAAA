//! `general.descriptives.summary` (C-002).
//!
//! Conventions from `docs/literature/skeleton.md` (search log row 3): sample
//! SD (`n-1`), Fisher G1 skewness and Fisher excess G2 kurtosis with their
//! large-sample standard errors (SPSS-compatible), type-7 quantiles.

use std::sync::atomic::AtomicBool;

use serde_json::{json, Value};

use crate::error::EngineError;
use crate::job::ProgressFn;
use crate::request::Request;
use crate::result::{result_envelope, table_block, Warning};
use stat_data::Dataset;

use super::{check_cancel, numeric_values};

/// Kahan-compensated sum (B.5: stable summation).
fn kahan_sum(values: &[f64]) -> f64 {
    let mut sum = 0.0f64;
    let mut c = 0.0f64;
    for &v in values {
        let y = v - c;
        let t = sum + y;
        c = (t - sum) - y;
        sum = t;
    }
    sum
}

/// Type-7 quantile (R default; linear interpolation between order stats).
fn quantile_type7(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    debug_assert!(n > 0);
    if n == 1 {
        return sorted[0];
    }
    let h = (n as f64 - 1.0) * p;
    let lo = h.floor() as usize;
    let frac = h - lo as f64;
    if lo + 1 >= n {
        sorted[n - 1]
    } else {
        sorted[lo] + frac * (sorted[lo + 1] - sorted[lo])
    }
}

#[derive(Debug, Default)]
struct Stats {
    n: usize,
    n_missing: usize,
    mean: Option<f64>,
    sd: Option<f64>,
    se: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    median: Option<f64>,
    q1: Option<f64>,
    q3: Option<f64>,
    iqr: Option<f64>,
    skewness: Option<f64>,
    skewness_se: Option<f64>,
    kurtosis: Option<f64>,
    kurtosis_se: Option<f64>,
}

fn stats(values: &[f64], n_missing: usize) -> Stats {
    let n = values.len();
    if n == 0 {
        return Stats {
            n: 0,
            n_missing,
            ..Stats::default()
        };
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));

    let mean = kahan_sum(values) / n as f64;
    let min = sorted[0];
    let max = sorted[n - 1];
    let q1 = quantile_type7(&sorted, 0.25);
    let median = quantile_type7(&sorted, 0.5);
    let q3 = quantile_type7(&sorted, 0.75);

    let m2 = kahan_sum(
        &values
            .iter()
            .map(|v| (v - mean) * (v - mean))
            .collect::<Vec<_>>(),
    );
    let sd = if n >= 2 {
        Some((m2 / (n as f64 - 1.0)).sqrt())
    } else {
        None
    };
    let se = sd.map(|s| s / (n as f64).sqrt());

    // Two more passes for the 3rd and 4th central moments (Kahan each).
    let m3 = kahan_sum(
        &values
            .iter()
            .map(|v| {
                let d = v - mean;
                d * d * d
            })
            .collect::<Vec<_>>(),
    );
    let m4 = kahan_sum(
        &values
            .iter()
            .map(|v| {
                let d = v - mean;
                d * d * d * d
            })
            .collect::<Vec<_>>(),
    );

    // Fisher G1 (SPSS skewness): n/((n-1)(n-2)) * sum(((x-M)/s)^3).
    let skewness = if n >= 3 && sd.is_some_and(|s| s > 0.0) {
        let s = sd.unwrap_or(f64::NAN);
        let z3 = kahan_sum(
            &values
                .iter()
                .map(|v| ((v - mean) / s).powi(3))
                .collect::<Vec<_>>(),
        );
        Some(n as f64 / ((n as f64 - 1.0) * (n as f64 - 2.0)) * z3)
    } else {
        None
    };
    let skewness_se = if n >= 3 {
        Some(((6.0 * n as f64 * (n as f64 - 1.0))
            / ((n as f64 - 2.0) * (n as f64 + 1.0) * (n as f64 + 3.0)))
            .sqrt())
    } else {
        None
    };

    // Fisher excess G2 (SPSS kurtosis), direct moment formula.
    let kurtosis = if n >= 4 && sd.is_some_and(|s| s > 0.0) {
        let s4 = sd.unwrap_or(f64::NAN).powi(4);
        let num =
            n as f64 * (n as f64 + 1.0) * m4 - 3.0 * m2 * m2 * (n as f64 - 1.0);
        let den = (n as f64 - 1.0) * (n as f64 - 2.0) * (n as f64 - 3.0) * s4;
        Some(num / den)
    } else {
        None
    };
    let kurtosis_se = if n >= 4 {
        let se_skew = ((6.0 * n as f64 * (n as f64 - 1.0))
            / ((n as f64 - 2.0) * (n as f64 + 1.0) * (n as f64 + 3.0)))
            .sqrt();
        Some(
            ((4.0 * (n as f64 * n as f64 - 1.0)) * se_skew * se_skew
                / ((n as f64 - 3.0) * (n as f64 + 5.0)))
            .sqrt(),
        )
    } else {
        None
    };

    Stats {
        n,
        n_missing,
        mean: Some(mean),
        sd,
        se,
        min: Some(min),
        max: Some(max),
        median: Some(median),
        q1: Some(q1),
        q3: Some(q3),
        iqr: Some(q3 - q1),
        skewness,
        skewness_se,
        kurtosis,
        kurtosis_se,
    }
}

fn num_or_null(v: Option<f64>) -> Value {
    match v {
        Some(x) if x.is_finite() => json!(x),
        _ => Value::Null,
    }
}

pub(crate) fn run(
    req: &Request,
    ds: &Dataset,
    cancel: &AtomicBool,
    report: ProgressFn<'_>,
) -> Result<Value, EngineError> {
    let cols = req.roles.get("values").and_then(Value::as_array).cloned();
    let cols = cols.filter(|c| !c.is_empty()).ok_or_else(|| {
        EngineError::invalid_request("slot `values` must list at least one variable")
    })?;
    let total = cols.len();

    let mut rows: Vec<Value> = Vec::with_capacity(total);
    let mut warnings: Vec<Warning> = Vec::new();
    for (i, col) in cols.iter().enumerate() {
        check_cancel(cancel)?;
        let name = col
            .as_str()
            .ok_or_else(|| EngineError::invalid_request("slot entries must be column names"))?;
        let (values, n_missing) = numeric_values(ds, name)?;
        let s = stats(&values, n_missing);
        if s.n >= 2 && s.sd == Some(0.0) {
            return Err(EngineError::zero_variance(name));
        }
        if s.n < 3 {
            warnings.push(Warning::new(
                "W_FEW_OBS",
                "warning.few_obs",
                format!("`{name}` has fewer than 3 valid observations; shape statistics are undefined."),
            ));
        }
        rows.push(json!([
            name,
            s.n,
            s.n_missing,
            num_or_null(s.mean),
            num_or_null(s.sd),
            num_or_null(s.se),
            num_or_null(s.min),
            num_or_null(s.max),
            num_or_null(s.median),
            num_or_null(s.q1),
            num_or_null(s.q3),
            num_or_null(s.iqr),
            num_or_null(s.skewness),
            num_or_null(s.skewness_se),
            num_or_null(s.kurtosis),
            num_or_null(s.kurtosis_se),
        ]));
        report(
            ((i + 1) * 80 / total).min(95) as u8,
            "summarizing variables",
        );
    }

    let columns = [
        ("variable", "text", 0),
        ("n", "int", 0),
        ("n_missing", "int", 0),
        ("mean", "num", 4),
        ("sd", "num", 4),
        ("se", "num", 4),
        ("min", "num", 4),
        ("max", "num", 4),
        ("median", "num", 4),
        ("q1", "num", 4),
        ("q3", "num", 4),
        ("iqr", "num", 4),
        ("skewness", "num", 4),
        ("skewness_se", "num", 4),
        ("kurtosis", "num", 4),
        ("kurtosis_se", "num", 4),
    ]
    .iter()
    .map(|(key, fmt, dec)| {
        json!({ "key": key, "label": key, "align": "r", "format": fmt, "decimals": dec })
    })
    .collect::<Vec<_>>();

    let block = table_block("summary", "Descriptive summary", columns, rows, vec![]);
    Ok(result_envelope(
        &req.method_id,
        &req.profile,
        req.seed,
        json!({ "quantiles": "type7", "sd": "sample" }),
        warnings,
        vec![block],
        vec![],
    ))
}
