//! Export contract (A.7.1 `export_table`): latex_booktabs | csv | html.

use serde_json::json;
use stat_engine::export_table;

fn table() -> serde_json::Value {
    json!({
        "type": "table",
        "table_id": "t1",
        "title_id": "table.regression",
        "caption_id": "caption.regression",
        "columns": [
            {"id": "coef", "label_id": "label.coef", "dtype": "number", "unit": null},
            {"id": "p", "label_id": "label.p", "dtype": "number", "unit": null}
        ],
        "rows": [
            {"coef": 1.5, "p": 0.042},
            {"coef": -2.25, "p": 0.5}
        ],
        "metadata": {}
    })
}

#[test]
fn latex_uses_booktabs_and_keeps_precision() {
    let out = export_table(&table().to_string(), "latex_booktabs").unwrap();
    assert!(out.contains("\\toprule"));
    assert!(out.contains("\\bottomrule"));
    assert!(!out.contains("\\hline"));
    assert!(out.contains("1.5"));
    assert!(out.contains("-2.25"));
    assert!(out.contains("0.042"));
}

#[test]
fn csv_and_html_roundtrip_shape() {
    let csv = export_table(&table().to_string(), "csv").unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 3);
    assert!(lines[0].contains("coef"));
    assert!(lines[1].starts_with("1.5"));

    let html = export_table(&table().to_string(), "html").unwrap();
    assert!(html.contains("<table"));
    assert!(html.contains("<th"));
    assert!(html.contains("</table>"));
}

#[test]
fn unsupported_format_is_honest_error() {
    let err = export_table(&table().to_string(), "xlsx").unwrap_err();
    assert_eq!(err.code, "E_FILE_FORMAT_UNSUPPORTED");
    let json = err.to_json();
    assert!(!json["suggested_actions"].as_array().unwrap().is_empty());
}

#[test]
fn malformed_table_json_is_invalid_request() {
    let err = export_table("not json", "csv").unwrap_err();
    assert_eq!(err.code, "E_INVALID_REQUEST");
    let err = export_table(r#"{"type":"matrix"}"#, "csv").unwrap_err();
    assert_eq!(err.code, "E_INVALID_REQUEST");
}
