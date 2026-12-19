//! Contract tests for dataset loading, windows, profiles, ops, and I/O.

use polars::prelude::*;
use serde_json::json;
use stat_data::{
    list_samples, load_sample, open_dataset, save_dataset, DataError, Dataset,
};

fn temp_path(tag: &str) -> String {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "statforge_{tag}_{}.csv",
        std::process::id()
    ));
    p.to_string_lossy().into_owned()
}

#[test]
fn all_embedded_samples_load_with_fixed_ids() {
    let ids: Vec<&str> = list_samples().iter().map(|s| s.id).collect();
    assert_eq!(
        ids,
        vec![
            "sample.survey_likert_pls",
            "sample.panel_econ_did",
            "sample.timeseries_finance",
            "sample.clinical_experiment",
        ]
    );
    for info in list_samples() {
        let (loaded, frame) = load_sample(info.id).expect("sample loads");
        assert_eq!(loaded.id, info.id);
        assert!(frame.height() >= 16, "{} too small", info.id);
        // The narrowest sample is sample.timeseries_finance (3 columns).
        assert!(frame.width() >= 3, "{} too narrow", info.id);
        assert!(!info.suitable_for.is_empty());
    }
    assert!(matches!(load_sample("sample.missing"), Err(DataError::NotFound)));
}

#[test]
fn rows_window_paginates_and_encodes_nulls() {
    let frame = DataFrame::new_infer_height(vec![
        Series::new("a".into(), &[Some(1.0f64), None, Some(3.0), Some(4.0)]).into(),
        Series::new("b".into(), &["w", "x", "y", "z"]).into(),
    ])
    .expect("frame");
    let ds = Dataset::new("ds-1".into(), "crafted".into(), frame);
    let window = ds.rows_json(1, 2, &[0]).expect("window");
    assert_eq!(window["offset"], 1);
    assert_eq!(window["row_count"], 2);
    assert_eq!(window["columns"][0]["values"], json!([null, 3.0]));
    assert_eq!(window["columns"][0]["name"], "a");
    // Out-of-range column is a contract error, not a panic.
    assert!(matches!(
        ds.rows_json(0, 1, &[9]),
        Err(DataError::InvalidRequest(_))
    ));
}

#[test]
fn column_profile_reports_missing_unique_and_bins() {
    let frame = DataFrame::new_infer_height(vec![Series::new(
        "x".into(),
        &[Some(1.0f64), Some(1.0), None, Some(3.0), Some(4.0), Some(5.0)],
    ).into()])
    .expect("frame");
    let ds = Dataset::new("ds-2".into(), "crafted".into(), frame);
    let p = ds.column_profile_json(0).expect("profile");
    assert_eq!(p["missing_count"], 1);
    assert_eq!(p["n_unique"], 5);
    assert_eq!(p["stats"]["min"], 1.0);
    assert_eq!(p["stats"]["max"], 5.0);
    assert_eq!(p["sparkline_bins"].as_array().map(Vec::len), Some(10));
}

#[test]
fn ops_rename_drop_sort_undo_redo() {
    let frame = DataFrame::new_infer_height(vec![
        Series::new("a".into(), &[3.0f64, 1.0, 2.0]).into(),
        Series::new("b".into(), &[30.0f64, 10.0, 20.0]).into(),
    ])
    .expect("frame");
    let mut ds = Dataset::new("ds-3".into(), "ops".into(), frame);

    let info = ds
        .apply(&json!({"op": "rename_column", "index": 0, "name": "first"}))
        .expect("rename");
    assert_eq!(info["columns"][0]["name"], "first");
    assert_eq!(info["revision"], 1);

    let info = ds.apply(&json!({"op": "sort", "index": 1, "descending": false})).expect("sort");
    assert_eq!(info["revision"], 2);
    let w = ds.rows_json(0, 3, &[1]).expect("rows");
    assert_eq!(w["columns"][0]["values"], json!([10.0, 20.0, 30.0]));

    let info = ds.apply(&json!({"op": "drop_column", "index": 0})).expect("drop");
    assert_eq!(info["n_cols"], 1);

    let info = ds.undo().expect("undo");
    assert_eq!(info["n_cols"], 2);
    let info = ds.redo().expect("redo");
    assert_eq!(info["n_cols"], 1);

    // Unknown operations fail honestly (C-006 extends the dispatch).
    assert!(matches!(
        ds.apply(&json!({"op": "recode_magic"})),
        Err(DataError::InvalidRequest(_))
    ));
}

#[test]
fn csv_and_tsv_roundtrip_and_unsupported_format_is_honest() {
    let frame = DataFrame::new_infer_height(vec![
        Series::new("v".into(), &[1.5f64, 2.5, 3.5]).into(),
        Series::new("g".into(), &["a", "b", "a"]).into(),
    ])
    .expect("frame");

    let path = temp_path("roundtrip");
    let mut frame = frame.clone();
    save_dataset(&mut frame, &path, "csv").expect("save csv");
    let ds = open_dataset("ds-csv".into(), &path, "csv").expect("open csv");
    assert_eq!(ds.frame().height(), 3);
    std::fs::remove_file(&path).ok();

    let tsv = temp_path("roundtrip_tsv");
    save_dataset(&mut frame, &tsv, "tsv").expect("save tsv");
    let ds = open_dataset("ds-tsv".into(), &tsv, "tsv").expect("open tsv");
    assert_eq!(ds.frame().height(), 3);
    std::fs::remove_file(&tsv).ok();

    let err = open_dataset("ds-x".into(), "missing.xlsx", "xlsx").unwrap_err();
    assert_eq!(err.code(), "E_FILE_FORMAT_UNSUPPORTED");
}
