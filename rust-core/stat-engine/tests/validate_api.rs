//! A.7.4 `list_methods` and A.7.5 `validate_request_json` behavior.

use serde_json::Value;
use stat_engine::{parse_request, validate_request_json};

#[test]
fn list_methods_shape_and_counts() {
    let v: Value = serde_json::from_str(&stat_engine::catalog::list_methods_json()).unwrap();
    let methods = v.as_array().unwrap();
    assert_eq!(methods.len(), 291);
    let mut ids: Vec<&str> = methods.iter().map(|m| m["id"].as_str().unwrap()).collect();
    ids.sort_unstable();
    let mut dedup = ids.clone();
    dedup.dedup();
    assert_eq!(ids.len(), dedup.len(), "ids must be unique");
    for m in methods {
        let status = m["status"].as_str().unwrap();
        assert!(status == "implemented" || status == "planned", "{status}");
        if status == "implemented" {
            assert!(matches!(m["id"].as_str().unwrap(), "general.descriptives.summary" | "general.reg.ols"));
        }
    }
    assert_eq!(methods[0]["priority"].as_str().unwrap(), "P1");
}

#[test]
fn validate_request_reports_unknown_and_planned_methods() {
    let unknown = r#"{"contract_version":"1.0","method_id":"bogus.id","parameters":{},"seed":1}"#;
    let v: Value = serde_json::from_str(&validate_request_json(unknown, None)).unwrap();
    assert_eq!(v["ok"], false);
    let issues = v["issues"].as_array().unwrap();
    assert_eq!(issues[0]["code"], "E_UNKNOWN_METHOD");
    assert!(issues[0]["fix"].as_str().unwrap().contains("list_methods"));

    let planned = r#"{"contract_version":"1.0","method_id":"general.cfa","parameters":{},"seed":1}"#;
    let v: Value = serde_json::from_str(&validate_request_json(planned, None)).unwrap();
    assert_eq!(v["ok"], false);
    let issues = v["issues"].as_array().unwrap();
    assert_eq!(issues[0]["code"], "E_METHOD_NOT_IMPLEMENTED");

    let implemented = r#"{"contract_version":"1.0","method_id":"general.descriptives.summary","dataset_id":"d",
        "roles":{"y":["x"]},"parameters":{},"seed":1}"#;
    let v: Value = serde_json::from_str(&validate_request_json(implemented, None)).unwrap();
    assert_eq!(v["ok"], true);
    assert!(v["issues"].as_array().unwrap().is_empty());
}

#[test]
fn parse_request_gates_contract_version() {
    let bad = r#"{"contract_version":"0.9","method_id":"general.descriptives.summary","parameters":{},"seed":1}"#;
    let err = parse_request(bad).unwrap_err();
    assert_eq!(err.code, "E_INVALID_REQUEST");
    let good = r#"{"contract_version":"1.0","method_id":"general.descriptives.summary","parameters":{},"seed":1}"#;
    let req = parse_request(good).unwrap();
    assert_eq!(req.method_id, "general.descriptives.summary");
}

#[test]
fn dataset_missing_issue_when_session_lacks_dataset() {
    // The test has no live Dataset, so validate treats dataset_id as missing.
    let req = r#"{"contract_version":"1.0","method_id":"general.descriptives.summary","dataset_id":"ds-9",
        "roles":{"y":["x"]},"parameters":{},"seed":1}"#;
    let v: Value = serde_json::from_str(&validate_request_json(req, None)).unwrap();
    assert_eq!(v["ok"], false);
    let codes: Vec<&str> = v["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"E_DATASET_NOT_FOUND"), "{codes:?}");
}
