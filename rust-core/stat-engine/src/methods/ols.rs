//! `general.reg.ols` (C-002): ordinary least squares via Householder QR.
//!
//! References: NIST StRD Longley (certified values, see
//! `docs/literature/skeleton.md` decision 1); t distribution via the
//! regularized incomplete beta `p = I_{df/(df+t^2)}(df/2, 1/2)`.

use std::sync::atomic::AtomicBool;

use serde_json::{json, Value};

use crate::error::EngineError;
use crate::job::ProgressFn;
use crate::request::Request;
use crate::result::{result_envelope, table_block, Warning};
use stat_data::Dataset;
use stat_linalg::QrError;

use super::{check_cancel, ensure_numeric};

/// Lanczos log-gamma (coefficients g=7, standard published approximation).
fn log_gamma(x: f64) -> f64 {
    const COEF: [f64; 9] = [
        0.999_999_999_999_809_93,
        676.520_368_121_885_1,
        -1259.139_216_722_402,
        771.323_428_777_653_13,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        // Reflection formula: Γ(x)Γ(1-x) = π / sin(πx).
        let pi = std::f64::consts::PI;
        return (pi / (pi * x).sin()).ln() - log_gamma(1.0 - x);
    }
    let x = x - 1.0;
    let mut a = COEF[0];
    let t = x + 7.5;
    for (i, c) in COEF.iter().enumerate().skip(1) {
        a += c / (x + i as f64);
    }
    0.5 * (2.0 * std::f64::consts::PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}

/// Continued fraction for the incomplete beta (modified Lentz).
fn betacf(a: f64, b: f64, x: f64) -> f64 {
    const TINY: f64 = 1e-30;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < TINY {
        d = TINY;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=500 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < TINY {
            d = TINY;
        }
        c = 1.0 + aa / c;
        if c.abs() < TINY {
            c = TINY;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 1e-14 {
            break;
        }
    }
    h
}

/// Regularized incomplete beta `I_x(a, b)`.
fn regularized_beta(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let front = (log_gamma(a + b) - log_gamma(a) - log_gamma(b) + a * x.ln() + b * (1.0 - x).ln())
        .exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        front * betacf(a, b, x) / a
    } else {
        1.0 - front * betacf(b, a, 1.0 - x) / b
    }
}

/// Two-sided p-value from Student's t.
fn t_two_sided_p(t: f64, df: f64) -> f64 {
    if !t.is_finite() || df <= 0.0 {
        return f64::NAN;
    }
    let x = df / (df + t * t);
    regularized_beta(df / 2.0, 0.5, x)
}

struct Term {
    name: String,
    beta: f64,
    se: f64,
    t: f64,
    p: f64,
}

/// Solve `R X = I` for the upper-triangular `R` (returns rows of `R^{-1}`).
fn invert_upper_tri(r: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let k = r.len();
    let mut inv = vec![vec![0.0; k]; k];
    for i in 0..k {
        // Column i of R^{-1}: R x = e_i.
        let mut x = vec![0.0; k];
        x[i] = 1.0;
        for row in (0..k).rev() {
            let mut sum = x[row];
            for col in (row + 1)..k {
                sum -= r[row][col] * x[col];
            }
            x[row] = sum / r[row][row];
        }
        for row in 0..k {
            inv[row][i] = x[row];
        }
    }
    inv
}

pub(crate) fn run(
    req: &Request,
    ds: &Dataset,
    cancel: &AtomicBool,
    report: ProgressFn<'_>,
) -> Result<Value, EngineError> {
    let y_names = req.roles.get("y").and_then(Value::as_array).cloned();
    let x_names = req.roles.get("x").and_then(Value::as_array).cloned();
    let y_name = y_names
        .as_ref()
        .and_then(|v| v.first())
        .and_then(Value::as_str)
        .filter(|_| y_names.as_ref().map(|v| v.len() == 1).unwrap_or(false))
        .ok_or_else(|| EngineError::invalid_request("slot `y` needs exactly one variable"))?;
    let x_names: Vec<String> = x_names
        .ok_or_else(|| EngineError::invalid_request("slot `x` needs at least one predictor"))?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_string)
                .ok_or_else(|| EngineError::invalid_request("slot entries must be column names"))
        })
        .collect::<Result<_, _>>()?;
    if x_names.is_empty() {
        return Err(EngineError::invalid_request(
            "slot `x` needs at least one predictor",
        ));
    }

    let intercept = req
        .options
        .get("intercept")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    report(5, "reading variables");
    check_cancel(cancel)?;

    ensure_numeric(ds, y_name)?;
    for name in &x_names {
        ensure_numeric(ds, name)?;
    }

    // Listwise deletion over the used columns: nulls arrive as gaps, so align
    // by original row index before dropping incomplete cases.
    let n_total = ds.frame().height();
    let mut y = Vec::with_capacity(n_total);
    let mut xs: Vec<Vec<f64>> = vec![Vec::with_capacity(n_total); x_names.len()];
    let mut n_dropped = 0usize;
    'rows: for row in 0..n_total {
        // numeric_values stripped nulls per column; re-read row-wise to keep
        // alignment honest.
        let yv = ds.frame().column(y_name).ok().and_then(|c| c.get(row).ok());
        let y_ok = matches!(
            yv,
            Some(polars::prelude::AnyValue::Float64(_)) | Some(polars::prelude::AnyValue::Float32(_))
                | Some(polars::prelude::AnyValue::Int64(_)) | Some(polars::prelude::AnyValue::Int32(_))
                | Some(polars::prelude::AnyValue::Int16(_)) | Some(polars::prelude::AnyValue::Int8(_))
                | Some(polars::prelude::AnyValue::UInt64(_)) | Some(polars::prelude::AnyValue::UInt32(_))
                | Some(polars::prelude::AnyValue::UInt16(_)) | Some(polars::prelude::AnyValue::UInt8(_))
        );
        if !y_ok {
            n_dropped += 1;
            continue;
        }
        let mut row_ok = true;
        let mut x_row = Vec::with_capacity(x_names.len());
        for name in &x_names {
            let av = ds.frame().column(name).ok().and_then(|c| c.get(row).ok());
            let v = match av {
                Some(polars::prelude::AnyValue::Float64(v)) => Some(v),
                Some(polars::prelude::AnyValue::Float32(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::Int64(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::Int32(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::Int16(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::Int8(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::UInt64(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::UInt32(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::UInt16(v)) => Some(v as f64),
                Some(polars::prelude::AnyValue::UInt8(v)) => Some(v as f64),
                _ => None,
            };
            match v {
                Some(v) => x_row.push(v),
                None => {
                    row_ok = false;
                    break;
                }
            }
        }
        if !row_ok {
            n_dropped += 1;
            continue 'rows;
        }
        let yv = match yv.expect("checked y_ok") {
            polars::prelude::AnyValue::Float64(v) => v,
            polars::prelude::AnyValue::Float32(v) => v as f64,
            polars::prelude::AnyValue::Int64(v) => v as f64,
            polars::prelude::AnyValue::Int32(v) => v as f64,
            polars::prelude::AnyValue::Int16(v) => v as f64,
            polars::prelude::AnyValue::Int8(v) => v as f64,
            polars::prelude::AnyValue::UInt64(v) => v as f64,
            polars::prelude::AnyValue::UInt32(v) => v as f64,
            polars::prelude::AnyValue::UInt16(v) => v as f64,
            polars::prelude::AnyValue::UInt8(v) => v as f64,
            _ => unreachable!("y_ok checked"),
        };
        y.push(yv);
        for (xi, v) in x_row.into_iter().enumerate() {
            xs[xi].push(v);
        }
    }
    let n = y.len();
    let p = x_names.len();
    let k = p + usize::from(intercept);
    if n <= k {
        return Err(EngineError::not_enough_obs(k + 1, n));
    }

    report(25, "building design matrix");
    check_cancel(cancel)?;

    // Design matrix with optional intercept column.
    let mut design: Vec<Vec<f64>> = Vec::with_capacity(n);
    for row in 0..n {
        let mut d = Vec::with_capacity(k);
        if intercept {
            d.push(1.0);
        }
        for xi in 0..p {
            d.push(xs[xi][row]);
        }
        design.push(d);
    }

    // One Householder factorization drives the solve, the residual sum of
    // squares (orthogonal component, no cancellation), and the covariance
    // step below (never normal equations, B.5).
    let f = stat_linalg::qr_decompose(&design).map_err(|e| {
        EngineError::internal(format!("QR factorization failed: {e}"))
    })?;
    let betas = match f.solve(&y) {
        Ok(b) => b,
        Err(QrError::RankDeficient { rank, .. }) => {
            return Err(EngineError::singular_matrix(format!(
                "numerical rank {rank} < {k} columns"
            )))
        }
        Err(QrError::Underdetermined { rows, cols }) => {
            return Err(EngineError::not_enough_obs(cols + 1, rows))
        }
        Err(e) => return Err(EngineError::invalid_request(e.to_string())),
    };

    report(60, "computing statistics");
    check_cancel(cancel)?;

    // rss from Q^T y: accurate to full precision even when the fit is
    // nearly exact (fitted-value differences would cancel).
    let rss = f.residual_ss(&y).map_err(|e| {
        EngineError::internal(format!("residual computation failed: {e}"))
    })?;

    let centered = intercept;
    let tss: f64 = if centered {
        let mean = y.iter().sum::<f64>() / n as f64;
        y.iter().map(|yi| (yi - mean) * (yi - mean)).sum()
    } else {
        y.iter().map(|yi| yi * yi).sum()
    };

    if tss == 0.0 {
        return Err(EngineError::zero_variance(y_name));
    }

    let df_model = k - 1;
    let df_resid = n - k;
    let r2 = 1.0 - rss / tss;
    let adj_r2 = if centered && df_resid > 0 {
        1.0 - (1.0 - r2) * (n as f64 - 1.0) / df_resid as f64
    } else if df_resid > 0 {
        1.0 - (rss / df_resid as f64) / (tss / n as f64)
    } else {
        f64::NAN
    };
    let sigma = (rss / df_resid as f64).sqrt();
    let f_stat = if df_model > 0 && rss > 0.0 {
        ((tss - rss) / df_model as f64) / (rss / df_resid as f64)
    } else {
        f64::NAN
    };

    // Var-cov: sigma^2 * (R^T R)^{-1} = sigma^2 * R^{-1} R^{-T} from the
    // same factorization (never normal equations, B.5).
    if f.rank() < k {
        return Err(EngineError::singular_matrix(format!(
            "rank {} < {k} during covariance step",
            f.rank()
        )));
    }
    let rinv = invert_upper_tri(&f.r_upper());
    let mut terms = Vec::with_capacity(k);
    let mut term_names = Vec::with_capacity(k);
    if intercept {
        term_names.push("(Intercept)".to_string());
    }
    for name in &x_names {
        term_names.push(name.clone());
    }
    for (j, name) in term_names.iter().enumerate() {
        let var_j: f64 = rinv[j].iter().map(|v| v * v).sum();
        let var_j = sigma * sigma * var_j;
        let se = var_j.max(0.0).sqrt();
        let beta = betas[j];
        let (t, p_val) = if se > 0.0 && se.is_finite() {
            let t = beta / se;
            (t, t_two_sided_p(t, df_resid as f64))
        } else {
            (f64::NAN, f64::NAN)
        };
        terms.push(Term {
            name: name.clone(),
            beta,
            se,
            t,
            p: p_val,
        });
    }

    report(90, "formatting result");
    check_cancel(cancel)?;

    let fin = |v: f64| -> Value {
        if v.is_finite() {
            json!(v)
        } else {
            Value::Null
        }
    };

    let mut warnings = Vec::new();
    if n_dropped > 0 {
        warnings.push(Warning::new(
            "W_LISTWISE_DELETION",
            "warning.listwise_deletion",
            format!("{n_dropped} row(s) dropped because of missing values in used variables."),
        ));
    }

    let coef_rows: Vec<Value> = terms
        .iter()
        .map(|t| json!([t.name, fin(t.beta), fin(t.se), fin(t.t), fin(t.p)]))
        .collect();
    let coef_cols = ["term", "b", "se", "t", "p"]
        .iter()
        .map(|k| json!({ "key": k, "label": k, "align": "r", "format": if *k == "term" { "text" } else { "num" }, "decimals": 6 }))
        .collect::<Vec<_>>();

    let fit_rows = vec![json!([
        n, k, df_model, df_resid, fin(r2), fin(adj_r2), fin(sigma), fin(f_stat),
        fin(rss), fin(tss), n_dropped
    ])];
    let fit_cols = ["n", "k", "df_model", "df_resid", "r2", "adj_r2", "sigma", "f", "rss", "tss", "n_dropped"]
        .iter()
        .map(|k| json!({ "key": k, "label": k, "align": "r", "format": "num", "decimals": 6 }))
        .collect::<Vec<_>>();

    let options_effective = json!({
        "intercept": intercept,
        "missing": "listwise",
        "method": "qr_householder",
    });

    let references = {
        vec![json!({
            "id": "nist_strd_longley",
            "citation_text": "Longley, J. W. (1967). An Appraisal of Least Squares Programs for the Electronic Computer from the Viewpoint of the User. Journal of the American Statistical Association, 62, 819-841; certified values from NIST Statistical Reference Dataset (StRD) Longley.",
            "doi": Value::Null,
            "url": "https://itl.nist.gov/div898/strd/lls/data/Longley.shtml",
            "why_id": "why.nist_certified",
            "why_en": "NIST certified values anchor the numerical correctness of the estimator.",
            "verified": true,
        })]
    };

    Ok(result_envelope(
        &req.method_id,
        &req.profile,
        req.seed,
        options_effective,
        warnings,
        vec![
            table_block(
                "coefficients",
                "Coefficients",
                coef_cols,
                coef_rows,
                vec!["Standard errors from QR factorization.".into()],
            ),
            table_block("model_fit", "Model fit", fit_cols, fit_rows, vec![]),
        ],
        references,
    ))
}
