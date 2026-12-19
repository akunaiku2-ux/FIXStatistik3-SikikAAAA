//! Known-answer tests: NIST StRD Longley and SPSS descriptives
//! (tolerances from `docs/literature/skeleton.md`, decision 1).

use polars::prelude::{IntoColumn, NamedFrom};
use stat_engine::{run_method, Job};

/// NIST Longley (Stata certification do-file mirror): 16 rows, y first,
/// then x1..x6. The rows are the exact `input` block of the do-file and the
/// certified OLS values below are the do-file's `assert`s; y itself is never
/// compared. Verified against the certified solution by an independent
/// local run (max rel beta 4.9e-14, rel SE 2.6e-13).
fn longley_frame() -> stat_data::Dataset {
    let rows: [[&str; 7]; 16] = [
        ["60323", "83.0", "234289", "2356", "1590", "107608", "1947"],
        ["61122", "88.5", "259426", "2325", "1456", "108632", "1948"],
        ["60171", "88.2", "258054", "3682", "1616", "109773", "1949"],
        ["61187", "89.5", "284599", "3351", "1650", "110929", "1950"],
        ["63221", "96.2", "328975", "2099", "3099", "112075", "1951"],
        ["63639", "98.1", "346999", "1932", "3594", "113270", "1952"],
        ["64989", "99.0", "365385", "1870", "3547", "115094", "1953"],
        ["63761", "100.0", "363112", "3578", "3350", "116219", "1954"],
        ["66019", "101.2", "397469", "2904", "3048", "117388", "1955"],
        ["67857", "104.6", "419180", "2822", "2857", "118734", "1956"],
        ["68169", "108.4", "442769", "2936", "2798", "120445", "1957"],
        ["66513", "110.8", "444546", "4681", "2637", "121950", "1958"],
        ["68655", "112.6", "482704", "3813", "2552", "123366", "1959"],
        ["69564", "114.2", "502601", "3931", "2514", "125368", "1960"],
        ["69331", "115.7", "518173", "4806", "2572", "127852", "1961"],
        ["70551", "116.9", "554894", "4007", "2827", "130081", "1962"],
    ];
    let names = ["y", "x1", "x2", "x3", "x4", "x5", "x6"];
    let mut frame = polars::prelude::DataFrame::empty();
    for (idx, name) in names.iter().enumerate() {
        let vals: Vec<f64> = rows.iter().map(|r| r[idx].parse().unwrap()).collect();
        let s = polars::prelude::Series::new((*name).into(), vals);
        frame = frame.with_column(s.into_column()).unwrap().clone();
    }
    stat_data::Dataset::new("longley".into(), "NIST Longley".into(), frame)
}

/// Run `request` against `dataset` synchronously and unwrap a succeeded job.
fn run_blocking(request: &str, dataset: &stat_data::Dataset) -> serde_json::Value {
    let job = run_method(request, Some(dataset)).expect("pre-flight ok");
    // The known-answer methods are small; poll until terminal.
    for _ in 0..500 {
        let v = job.poll_json();
        match v["state"].as_str().unwrap() {
            "succeeded" => return v["result"].clone(),
            "failed" | "cancelled" => panic!("job not succeeded: {v}"),
            _ => std::thread::sleep(std::time::Duration::from_millis(10)),
        }
    }
    panic!("job did not finish in 5s");
}

/// Tolerance for a certified scalar: the decision-1 absolute `1e-10` floor
/// (for stats <= 1e3) OR `1e-12 * |expected|` — twelve significant digits —
/// for large parameters. NIST's half-of-last-digit (5e-9 for B0) only bounds
/// how the reference was *printed*: two independent QR solvers differ by
/// `cond * eps * |value|` (b0 differs by 1.6e-8 while agreeing to 14.3
/// significant digits), so the printed resolution would reject a correct
/// solver. See `docs/literature/skeleton.md` decision 1.
fn tol_for(expected: f64) -> f64 {
    (1e-10f64).max(1e-12 * expected.abs())
}

/// `|Rust - certified| <= abs_tol`.
fn assert_close(actual: f64, expected: f64, abs_tol: f64) {
    let diff = (actual - expected).abs();
    assert!(
        diff <= abs_tol,
        "actual={actual:.15e} expected={expected:.15e} diff={diff:.3e} tol={abs_tol:.1e}"
    );
}

#[test]
fn ols_longley_certified_values() {
    let ds = longley_frame();
    let req = r#"{"contract":"1.0","method_id":"general.reg.ols",
        "dataset_id":"longley",
        "roles":{"y":["y"],"x":["x1","x2","x3","x4","x5","x6"]},
        "options":{"intercept":true},"seed":20261218}"#;
    let result = run_blocking(req, &ds);

    let table = result["blocks"][0]["rows"].clone();
    // coefficients block
    let coefs = table.as_array().expect("coefficients array");
    assert_eq!(coefs.len(), 7);
    // order: intercept first (x1..x6 follow)
    let expected_b = [
        -3482258.63459582,
        15.0618722713733,
        -0.0358191792925910,
        -2.02022980381683,
        -1.03322686717359,
        -0.0511041056535807,
        1829.15146461355,
    ];
    let expected_se = [
        890420.383607373,
        84.9149257747669,
        0.0334910077722432,
        0.488399681651699,
        0.214274163161675,
        0.226073200069370,
        455.478499142212,
    ];
    // Row layout: [term, b, se, t, p].
    for (i, (b, se)) in expected_b.iter().zip(expected_se.iter()).enumerate() {
        let row = &coefs[i];
        let b_tol = tol_for(*b);
        let se_tol = tol_for(*se);
        let expected_term = if i == 0 {
            "(Intercept)".to_string()
        } else {
            format!("x{i}")
        };
        assert_eq!(row[0].as_str(), Some(expected_term.as_str()), "term {i}");
        assert_close(row[1].as_f64().unwrap(), *b, b_tol);
        assert_close(row[2].as_f64().unwrap(), *se, se_tol);
    }
    // sanity: t and p columns exist and p in (0,1)
    let t0 = coefs[0][3].as_f64().unwrap();
    assert!((t0 - expected_b[0] / expected_se[0]).abs() < 1e-9, "t = {t0}");
    let p0 = coefs[0][4].as_f64().unwrap();
    assert!(p0 > 0.0 && p0 < 1.0 && p0 < 0.01, "p0 = {p0}");

    // Model fit row: [n, k, df_model, df_resid, r2, adj_r2, sigma, f, rss, tss, n_dropped].
    let fit = result["blocks"][1]["rows"][0].clone();
    assert_eq!(fit[0].as_f64().unwrap(), 16.0);
    assert_eq!(fit[3].as_f64().unwrap(), 9.0);
    assert_close(fit[6].as_f64().unwrap(), 304.854073561965, 1e-10);
    assert_close(fit[4].as_f64().unwrap(), 0.995479004577296, 1e-12);
    assert_close(fit[7].as_f64().unwrap(), 330.285339234588, 1e-10);
    assert_close(fit[8].as_f64().unwrap(), 836424.055505915, 1e-8);
    assert_close(fit[9].as_f64().unwrap() - fit[8].as_f64().unwrap(), 184172401.944494, 1e-4);
    // reference R^2 = 1 - rss/TSS
    let tss: f64 = {
        let ys: Vec<f64> = (0..16)
            .map(|i| {
                table_rows_y(&ds, i)
            })
            .collect();
        let n = ys.len() as f64;
        let mean = ys.iter().sum::<f64>() / n;
        ys.iter().map(|y| (y - mean).powi(2)).sum()
    };
    assert_close(1.0 - 836424.055505915 / tss, fit[4].as_f64().unwrap(), 1e-12);
}

fn table_rows_y(ds: &stat_data::Dataset, i: usize) -> f64 {
    let s = ds.frame().column("y").unwrap().f64().unwrap();
    s.get(i).unwrap()
}

#[test]
fn summary_matches_spss_formulas() {
    // x = 3..9 (n=7, symmetric about 6): mean 6; sample SD (SPSS "Std.
    // Deviation", n-1) = sqrt(28/6) = 2.160246899469287; SE = SD/sqrt(7)
    // = 0.816496580927726; median 6, min 3, max 9. Quartiles use type-7
    // linear interpolation (skeleton decision 2; SPSS Explore's Tukey
    // hinges would give 4/8 — not this contract): Q1 = 4.5, Q3 = 7.5,
    // IQR = 3. Skewness: Fisher G1 of a symmetric vector is exactly 0
    // (the sum of cubed standardised deviations cancels; fp residue
    // ~1e-16).
    // Excess kurtosis: Fisher G2 = -6/5 = -1.2 for this vector (the SPSS
    // moment formula reduces to the rational value; derived independently
    // in docs/literature/skeleton.md search row 3 formulas).
    let mut frame = polars::prelude::DataFrame::empty();
    let vals: Vec<f64> = (3..=9).map(|v| v as f64).collect();
    frame
        .with_column(polars::prelude::Series::new("x".into(), vals).into_column())
        .unwrap();
    let ds = stat_data::Dataset::new("s".into(), "s".into(), frame);
    let req = r#"{"contract":"1.0","method_id":"general.descriptives.summary",
        "dataset_id":"s","roles":{"values":["x"]},"options":{},"seed":1}"#;
    let result = run_blocking(req, &ds);
    let stats = result["blocks"][0]["rows"][0].clone();

    // Row layout: [variable, n, n_missing, mean, sd, se, min, max, median,
    // q1, q3, iqr, skewness, skewness_se, kurtosis, kurtosis_se].
    let get = |i: usize| stats[i].as_f64().unwrap();
    assert_eq!(get(1), 7.0);
    assert_eq!(get(2), 0.0);
    assert_close(get(3), 6.0, 1e-12);
    assert_close(get(4), 2.160246899469287, 1e-12);
    assert_close(get(5), 0.816496580927726, 1e-12);
    assert_close(get(6), 3.0, 1e-12);
    assert_close(get(7), 9.0, 1e-12);
    assert_close(get(8), 6.0, 1e-12);
    assert_close(get(9), 4.5, 1e-12);
    assert_close(get(10), 7.5, 1e-12);
    assert_close(get(11), 3.0, 1e-12);
    assert_close(get(12), 0.0, 1e-12);
    assert_close(get(14), -1.2, 1e-12);
}

#[test]
fn preflight_errors_throw_and_method_errors_fail_jobs() {
    // Unknown method: pre-flight error.
    let err = run_method(
        r#"{"contract":"1.0","method_id":"nope.nope","options":{},"seed":1}"#,
        None,
    )
    .unwrap_err();
    assert_eq!(err.code, "E_UNKNOWN_METHOD");

    // Planned method: honest not-implemented.
    let err = run_method(
        r#"{"contract":"1.0","method_id":"sem.cb.cfa","options":{},"seed":1}"#,
        None,
    )
    .unwrap_err();
    assert_eq!(err.code, "E_METHOD_NOT_IMPLEMENTED");

    // Malformed request.
    let err = run_method("not json", None).unwrap_err();
    assert_eq!(err.code, "E_INVALID_REQUEST");

    // Missing dataset: pre-flight throw (A.7.1 design: no job is created).
    let err = run_method(
        r#"{"contract":"1.0","method_id":"general.descriptives.summary",
            "dataset_id":"absent","roles":{"values":["x"]},"options":{},"seed":1}"#,
        None,
    )
    .unwrap_err();
    assert_eq!(err.code, "E_DATASET_NOT_FOUND");
}

#[test]
fn zero_variance_reports_honest_error() {
    let mut frame = polars::prelude::DataFrame::empty();
    frame
        .with_column(
            polars::prelude::Series::new("x".into(), vec![4.0f64; 10]).into_column(),
        )
        .unwrap();
    let ds = stat_data::Dataset::new("z".into(), "z".into(), frame);
    let req = r#"{"contract":"1.0","method_id":"general.descriptives.summary",
        "dataset_id":"z","roles":{"values":["x"]},"options":{},"seed":1}"#;
    let job = run_method(req, Some(&ds)).unwrap();
    for _ in 0..500 {
        let v = job.poll_json();
        match v["state"].as_str().unwrap() {
            "failed" => {
                assert_eq!(v["error"]["code"], "E_ZERO_VARIANCE");
                return;
            }
            "succeeded" => panic!("expected failure"),
            _ => std::thread::sleep(std::time::Duration::from_millis(10)),
        }
    }
    panic!("no terminal state");
}

#[test]
fn job_cancel_is_observed_within_one_second() {
    use std::sync::atomic::Ordering;
    // Deterministic cancellable job: a worker that only stops on cancel.
    let job = Job::spawn(|cancel, _report| {
        while !cancel.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Err(stat_engine::EngineError::cancelled())
    });
    job.cancel();
    let start = std::time::Instant::now();
    let mut last = serde_json::Value::Null;
    while start.elapsed() < std::time::Duration::from_secs(1) {
        last = job.poll_json();
        match last["state"].as_str() {
            Some("cancelled") | Some("failed") => return,
            _ => std::thread::sleep(std::time::Duration::from_millis(5)),
        }
    }
    panic!("not cancelled within 1s: {last}");
}
