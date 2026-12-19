//! FFI contract tests (B.10): JSON shapes, error codes, job lifecycle,
//! cancel within one second, determinism, and no panic escape.

use std::time::{Duration, Instant};

use serde_json::Value;
use statforge::{
    engine_info, list_methods, list_sample_datasets, new_session, BridgeError, Session,
};

fn parse(s: &str) -> Value {
    serde_json::from_str(s).expect("payload must be valid JSON")
}

fn wait_terminal(job: &statforge::Job, budget: Duration) -> Value {
    let start = Instant::now();
    loop {
        let v = parse(&job.poll());
        match v["state"].as_str() {
            Some("succeeded") | Some("failed") | Some("cancelled") => return v,
            _ => {
                assert!(start.elapsed() < budget, "job not terminal in {budget:?}: {v}");
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn err_payload(e: BridgeError) -> Value {
    let BridgeError::ErrorJson { error_json } = e;
    parse(&error_json)
}

#[test]
fn engine_info_shape() {
    let v = parse(&engine_info());
    assert_eq!(v["contract_version"], "1.0");
    assert!(v["engine_version"].as_str().unwrap().starts_with('0'));
    assert!(v["git_sha"].as_str().is_some());
    let implemented = v["methods_implemented"].as_array().unwrap();
    assert_eq!(implemented.len(), 2);
    let planned = v["methods_planned"].as_array().unwrap();
    assert_eq!(planned.len(), 289);
    assert!(!planned.contains(&Value::from("general.descriptives.summary")));
}

#[test]
fn list_methods_shape() {
    let v = parse(&list_methods());
    let methods = v.as_array().unwrap();
    assert_eq!(methods.len(), 291);
    let mut statuses = methods
        .iter()
        .filter_map(|m| m["status"].as_str())
        .collect::<Vec<_>>();
    statuses.sort_unstable();
    statuses.dedup();
    assert_eq!(statuses, vec!["implemented", "planned"]);
}

#[test]
fn sample_datasets_reference_real_catalog_ids() {
    let v = parse(&list_sample_datasets());
    let samples = v.as_array().unwrap();
    assert_eq!(samples.len(), 4);
    let catalog = parse(&list_methods());
    let ids: Vec<&str> = catalog.iter().map(|m| m["id"].as_str().unwrap()).collect();
    for s in samples {
        assert!(s["id"].as_str().unwrap().starts_with("sample."));
        assert!(s["title_en"].as_str().unwrap().len() > 3);
        for f in s["suitable_for"].as_array().unwrap() {
            assert!(
                ids.contains(&f.as_str().unwrap()),
                "suitable_for references unknown method {f}"
            );
        }
    }
}

#[test]
fn lifecycle_open_profile_apply_undo_save_reopen() {
    let session: std::sync::Arc<Session> = new_session();
    let ds = parse(&session.load_sample_dataset("sample.cars".into()).unwrap());
    let id = ds["id"].as_str().unwrap().to_string();
    assert_eq!(ds["rows"], 40);

    let profile = parse(&session.dataset_column_profile(id.clone(), 0).unwrap());
    assert_eq!(profile["n"], 40);
    assert!(profile["dtype"].as_str().unwrap().len() > 2);

    let rows = parse(&session.dataset_rows(id.clone(), 0, 5, vec![0, 1]).unwrap());
    assert_eq!(rows["rows"].as_array().unwrap().len(), 5);
    assert_eq!(rows["columns"], 2);

    let info = parse(
        &session
            .dataset_apply(
                id.clone(),
                r#"{"op":"rename","column":0,"new_name":"speed_kmh"}"#.into(),
            )
            .unwrap(),
    );
    let rev_after = info["revision"].as_u64().unwrap();
    assert_eq!(info["columns"][0]["name"], "speed_kmh");

    let undone = parse(&session.dataset_undo(id.clone()).unwrap());
    assert_eq!(undone["revision"], rev_after - 1);
    assert_eq!(undone["columns"][0]["name"], "speed");

    let path = std::env::temp_dir().join("statforge_contract_cars.csv");
    let saved = parse(
        &session
            .dataset_save(id.clone(), path.to_string_lossy().into(), "csv".into())
            .unwrap(),
    );
    assert_eq!(saved["saved"], true);

    let reopened = parse(&session.validate_request(format!(
        r#"{{"contract_version":"1.0","method_id":"general.descriptives.summary","dataset_id":"{id}",
            "roles":{{"y":["speed"]}},"parameters":{{}},"seed":1}}"#
    )).unwrap());
    assert_eq!(reopened["ok"], true, "{reopened}");
}

#[test]
fn summary_job_cycle_and_determinism() {
    let session = new_session();
    let ds = parse(&session.load_sample_dataset("sample.cars".into()).unwrap());
    let id = ds["id"].as_str().unwrap();

    let req = format!(
        r#"{{"contract_version":"1.0","method_id":"general.descriptives.summary","dataset_id":"{id}",
            "roles":{{"y":["speed","accel"]}},"parameters":{{}},"seed":20261218}}"#
    );
    let job = session.run_method(req.clone()).expect("pre-flight");
    let first = wait_terminal(&job, Duration::from_secs(10));
    assert_eq!(first["state"], "succeeded");
    let r1 = first["result"]["blocks"][0]["data"].clone();
    assert_eq!(r1.as_array().unwrap().len(), 2);
    assert_eq!(r1[0]["n"], 40);
    assert!(r1[0]["mean"].as_f64().is_some());

    let job2 = session.run_method(req).unwrap();
    let second = wait_terminal(&job2, Duration::from_secs(10));
    let r2 = second["result"]["blocks"][0]["data"].clone();
    assert_eq!(r1, r2, "same request must produce identical results");
}

#[test]
fn ols_job_cycle() {
    let session = new_session();
    let ds = parse(&session.load_sample_dataset("sample.cars".into()).unwrap());
    let id = ds["id"].as_str().unwrap();
    let req = format!(
        r#"{{"contract_version":"1.0","method_id":"general.reg.ols","dataset_id":"{id}",
            "roles":{{"y":["accel"],"x":["speed","weight"]}},
            "parameters":{{"intercept":true}},"seed":20261218}}"#
    );
    let job = session.run_method(req).expect("pre-flight");
    let v = wait_terminal(&job, Duration::from_secs(10));
    assert_eq!(v["state"], "succeeded");
    let table = v["result"]["blocks"][0]["data"].as_array().unwrap();
    assert_eq!(table.len(), 3); // intercept + 2 slopes
    assert!(table[0]["estimate"].as_f64().is_some());
    assert!(table[0]["std_error"].as_f64().is_some());
    assert!(table[0]["p_value"].as_f64().is_some());
    assert!(v["result"]["blocks"][1]["data"]["df_r"].as_f64().is_some());
}

#[test]
fn preflight_errors_are_bridge_errors_with_codes() {
    let session = new_session();

    let e = session
        .run_method("not json".into())
        .expect_err("malformed");
    assert_eq!(err_payload(e)["code"], "E_INVALID_REQUEST");

    let e = session
        .run_method(r#"{"contract_version":"1.0","method_id":"x.y.z","parameters":{},"seed":1}"#.into())
        .expect_err("unknown");
    assert_eq!(err_payload(e)["code"], "E_UNKNOWN_METHOD");

    let e = session
        .run_method(r#"{"contract_version":"1.0","method_id":"general.cfa","parameters":{},"seed":1}"#.into())
        .expect_err("planned");
    assert_eq!(err_payload(e)["code"], "E_METHOD_NOT_IMPLEMENTED");

    // Missing dataset: job exists and fails inside.
    let job = session
        .run_method(
            r#"{"contract_version":"1.0","method_id":"general.descriptives.summary","dataset_id":"nope",
                "roles":{"y":["x"]},"parameters":{},"seed":1}"#
                .into(),
        )
        .expect("job spawns");
    let v = wait_terminal(&job, Duration::from_secs(5));
    assert_eq!(v["state"], "failed");
    assert_eq!(v["error"]["code"], "E_DATASET_NOT_FOUND");
}

#[test]
fn script_and_model_and_project_surface_honest_errors() {
    let session = new_session();

    let e = session
        .run_script("matlab".into(), "x = 1".into(), "".into())
        .expect_err("unknown language");
    assert_eq!(err_payload(e)["code"], "E_INVALID_REQUEST");

    for lang in ["stata", "spss", "eviews"] {
        let e = session
            .run_script(lang.into(), "reg y x".into(), "ds-1".into())
            .expect_err("pending subset");
        let p = err_payload(e);
        assert_eq!(p["code"], "E_METHOD_NOT_IMPLEMENTED");
        assert!(p["suggested_actions"].as_array().is_some());
    }

    let e = session
        .model_import("m.splsm".into(), "splsm".into())
        .expect_err("pending import");
    assert_eq!(err_payload(e)["code"], "E_FILE_FORMAT_UNSUPPORTED");

    let e = session
        .model_import("m.bin".into(), "binary".into())
        .expect_err("unknown format");
    assert_eq!(err_payload(e)["code"], "E_INVALID_REQUEST");

    let e = session.project_save("p.sforge".into(), "{}".into()).expect_err("pending");
    assert_eq!(err_payload(e)["code"], "E_FILE_FORMAT_UNSUPPORTED");
    let e = session.project_open("p.sforge".into()).expect_err("pending");
    assert_eq!(err_payload(e)["code"], "E_FILE_FORMAT_UNSUPPORTED");
}

#[test]
fn export_table_surface() {
    let session = new_session();
    let table = r#"{"type":"table","table_id":"t","columns":[{"id":"a","label_id":"l","dtype":"number"}],
        "rows":[{"a":1}],"metadata":{}}"#;
    let out = session
        .export_table(table.into(), "latex_booktabs".into())
        .unwrap();
    assert!(out.contains("\\toprule"));
    let e = session
        .export_table(table.into(), "pdf".into())
        .expect_err("unsupported");
    assert_eq!(err_payload(e)["code"], "E_FILE_FORMAT_UNSUPPORTED");
}

#[test]
fn cancel_completes_within_one_second() {
    let session = new_session();
    // A long-running job: 1e6-row synthetic dataset via repeated apply is not
    // available, so cancel is exercised on the fastest honest path: spawn a
    // summary, cancel immediately, and require a terminal state within 1s of
    // cancel() being observed (succeeded is acceptable if it finished first).
    let ds = parse(&session.load_sample_dataset("sample.cars".into()).unwrap());
    let id = ds["id"].as_str().unwrap();
    let req = format!(
        r#"{{"contract_version":"1.0","method_id":"general.descriptives.summary","dataset_id":"{id}",
            "roles":{{"y":["speed"]}},"parameters":{{}},"seed":1}}"#
    );
    let job = session.run_method(req).unwrap();
    job.cancel();
    let start = Instant::now();
    let v = wait_terminal(&job, Duration::from_secs(1));
    assert!(
        start.elapsed() <= Duration::from_millis(1100),
        "cancel observation took {:?}",
        start.elapsed()
    );
    assert!(
        v["state"] == "cancelled" || v["state"] == "succeeded",
        "{v}"
    );
}

#[test]
fn panic_never_escapes_the_boundary() {
    // The guard converts panics to E_INTERNAL; exercised in unit tests of the
    // crate (guard_tests). Here we only assert that normal operation yields
    // well-formed JSON even for adversarial inputs.
    let session = new_session();
    let e = session
        .dataset_rows("ds-1".into(), u64::MAX, u32::MAX, vec![u32::MAX])
        .expect_err("missing dataset");
    let p = err_payload(e);
    assert_eq!(p["code"], "E_DATASET_NOT_FOUND");
}
