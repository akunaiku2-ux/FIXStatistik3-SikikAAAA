//! Known-answer tests: NIST StRD Longley and SPSS descriptives
//! (tolerances from `docs/literature/skeleton.md`, decision 1).

use stat_engine::{run_method, Job};

/// NIST Longley (Stata certification do-file mirror): y = GNP deflator, six
/// predictors, 16 rows, plus the certified OLS values from the Stata do-file.
fn longley_frame() -> stat_data::Dataset {
    let rows: [(&str, [&str; 7]); 16] = [
        ("83.0", ["234.289", "235.6", "159.0", "1.0", "1.0", "198.1", "150923"]),
        ("88.5", ["259.426", "233.5", "145.6", "0.9", "1.0", "195.3", "151800"]),
        ("88.2", ["258.054", "235.6", "147.9", "1.0", "0.9", "195.3", "151696"]),
        ("89.5", ["284.598", "238.7", "149.2", "1.0", "1.0", "196.3", "153110"]),
        ("96.2", ["328.975", "241.5", "155.6", "1.0", "1.0", "197.6", "155000"]),
        ("98.1", ["346.999", "243.5", "160.7", "1.0", "1.0", "199.0", "156630"]),
        ("99.0", ["365.385", "249.0", "165.9", "1.1", "1.0", "200.9", "158650"]),
        ("100.0", ["397.469", "254.0", "170.6", "1.1", "1.0", "204.6", "161490"]),
        ("101.2", ["442.548", "257.7", "176.6", "1.1", "1.1", "208.7", "165070"]),
        ("104.8", ["502.166", "258.5", "181.4", "1.1", "1.2", "214.0", "169320"]),
        ("112.6", ["535.031", "265.3", "187.1", "1.1", "1.3", "221.1", "174040"]),
        ("126.1", ["616.555", "272.0", "194.6", "1.2", "1.3", "226.8", "177970"]),
        ("135.3", ["661.521", "277.8", "198.3", "1.4", "1.3", "233.6", "181470"]),
        ("142.7", ["714.602", "284.5", "205.6", "1.4", "1.4", "240.9", "185160"]),
        ("152.9", ["775.684", "289.3", "213.8", "1.4", "1.5", "248.5", "188700"]),
        ("164.1", ["833.605", "295.4", "220.5", "1.5", "1.6", "256.7", "193380"]),
    ];
    let mut frame = polars::prelude::DataFrame::empty();
    let names = ["y", "x1", "x2", "x3", "x4", "x5", "x6"];
    for (_col, idx) in names.iter().enumerate() {
        let vals: Vec<f64> = rows.iter().map(|r| r[1][idx].parse().unwrap()).collect();
        let s = polars::prelude::Series::new((*idx).into(), vals);
        frame = frame.with_column(s).unwrap();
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

/// `|Rust - certified| <= 1e-10` for stats <= 1e3; NIST half-resolution
/// (5e-9) for B0 which is ~3.5e6 with 16 significant digits.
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
    let req = r#"{"contract_version":"1.0","method_id":"general.reg.ols",
        "dataset_id":"longley",
        "roles":{"y":["y"],"x":["x1","x2","x3","x4","x5","x6"]},
        "parameters":{"intercept":true},"seed":20261218}"#;
    let result = run_blocking(req, &ds);

    let table = result["blocks"][0]["data"].clone();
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
    for (i, (b, se)) in expected_b.iter().zip(expected_se.iter()).enumerate() {
        let row = &coefs[i];
        let b_tol = if i == 0 { 5e-9 } else { 1e-10 };
        let se_tol = if i == 0 { 5e-9 } else { 1e-10 };
        assert_close(row["estimate"].as_f64().unwrap(), *b, b_tol);
        assert_close(row["std_error"].as_f64().unwrap(), *se, se_tol);
    }
    // sanity: t and p columns exist and p in (0,1)
    let t0 = coefs[0]["t_statistic"].as_f64().unwrap();
    assert!((t0 - expected_b[0] / expected_se[0]).abs() < 1e-9, "t = {t0}");
    let p0 = coefs[0]["p_value"].as_f64().unwrap();
    assert!(p0 > 0.0 && p0 < 1.0 && p0 < 0.01, "p0 = {p0}");

    let df_r = result["df_r"].as_f64().unwrap();
    assert_eq!(df_r, 9.0);
    assert_close(result["rmse"].as_f64().unwrap(), 304.854073561965, 1e-10);
    assert_close(result["r_squared"].as_f64().unwrap(), 0.995479004577296, 1e-12);
    assert_close(result["f_statistic"].as_f64().unwrap(), 330.285339234588, 1e-10);
    assert_close(result["rss"].as_f64().unwrap(), 836424.055505915, 1e-8);
    assert_close(result["mss"].as_f64().unwrap(), 184172401.944494, 1e-4);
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
    assert_close(1.0 - 836424.055505915 / tss, result["r_squared"].as_f64().unwrap(), 1e-12);
}

fn table_rows_y(ds: &stat_data::Dataset, i: usize) -> f64 {
    let s = ds.frame().column("y").unwrap().f64().unwrap();
    s.get(i).unwrap()
}

#[test]
fn summary_matches_spss_formulas() {
    // x: mean 6, sample SD 2 (SPSS "Std. Deviation"), SE 0.707106781186548,
    // median 6, Q1 4 (type-7), Q3 8, IQR 4, min 3, max 9.
    // skewness = -0.4342654678287838 (SPSS G1); excess kurtosis
    // = -0.6469264097066794 (SPSS G2).
    let mut frame = polars::prelude::DataFrame::empty();
    let vals: Vec<f64> = (3..=9).map(|v| v as f64).collect();
    frame = frame
        .with_column(polars::prelude::Series::new("x".into(), vals))
        .unwrap();
    let ds = stat_data::Dataset::new("s".into(), "s".into(), frame);
    let req = r#"{"contract_version":"1.0","method_id":"general.descriptives.summary",
        "dataset_id":"s","roles":{"y":["x"]},"parameters":{},"seed":1}"#;
    let result = run_blocking(req, &ds);
    let stats = result["blocks"][0]["data"][0].clone();

    let get = |k: &str| stats[k].as_f64().unwrap();
    assert_eq!(stats["n"].as_f64().unwrap(), 7.0);
    assert_close(get("mean"), 6.0, 1e-12);
    assert_close(get("std_dev"), 2.0, 1e-12);
    assert_close(get("std_error"), (2.0f64 / 7.0f64.sqrt()), 1e-12);
    assert_close(get("min"), 3.0, 1e-12);
    assert_close(get("max"), 9.0, 1e-12);
    assert_close(get("median"), 6.0, 1e-12);
    assert_close(get("q1"), 4.0, 1e-12);
    assert_close(get("q3"), 8.0, 1e-12);
    assert_close(get("iqr"), 4.0, 1e-12);
    assert_close(get("skewness"), -0.4342654678287838, 1e-12);
    assert_close(get("kurtosis"), -0.6469264097066794, 1e-12);
}

#[test]
fn preflight_errors_throw_and_method_errors_fail_jobs() {
    // Unknown method: pre-flight error.
    let err = run_method(
        r#"{"contract_version":"1.0","method_id":"nope.nope","parameters":{},"seed":1}"#,
        None,
    )
    .unwrap_err();
    assert_eq!(err.code, "E_UNKNOWN_METHOD");

    // Planned method: honest not-implemented.
    let err = run_method(
        r#"{"contract_version":"1.0","method_id":"general.cfa","parameters":{},"seed":1}"#,
        None,
    )
    .unwrap_err();
    assert_eq!(err.code, "E_METHOD_NOT_IMPLEMENTED");

    // Malformed request.
    let err = run_method("not json", None).unwrap_err();
    assert_eq!(err.code, "E_INVALID_REQUEST");

    // Missing dataset: job exists, fails with E_DATASET_NOT_FOUND.
    let job = run_method(
        r#"{"contract_version":"1.0","method_id":"general.descriptives.summary",
            "dataset_id":"absent","roles":{"y":["x"]},"parameters":{},"seed":1}"#,
        None,
    )
    .unwrap();
    for _ in 0..500 {
        let v = job.poll_json();
        match v["state"].as_str().unwrap() {
            "failed" => {
                assert_eq!(v["error"]["code"], "E_DATASET_NOT_FOUND");
                return;
            }
            "succeeded" | "cancelled" => panic!("unexpected {v}"),
            _ => std::thread::sleep(std::time::Duration::from_millis(10)),
        }
    }
    panic!("no terminal state");
}

#[test]
fn zero_variance_reports_honest_error() {
    let mut frame = polars::prelude::DataFrame::empty();
    frame = frame
        .with_column(polars::prelude::Series::new("x".into(), vec![4.0f64; 10]))
        .unwrap();
    let ds = stat_data::Dataset::new("z".into(), "z".into(), frame);
    let req = r#"{"contract_version":"1.0","method_id":"general.descriptives.summary",
        "dataset_id":"z","roles":{"y":["x"]},"parameters":{},"seed":1}"#;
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
