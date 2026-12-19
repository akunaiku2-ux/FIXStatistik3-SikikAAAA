//! Table export (A.7.1 `export_table`): `latex_booktabs`, `csv`, `html`.

use serde_json::Value;

use crate::error::EngineError;

fn escape_latex(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' | '%' | '$' | '#' | '_' | '{' | '}' | '~' | '^' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn cell_text(cell: &Value, decimals: usize) -> String {
    match cell {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Number(n) => match n.as_f64() {
            Some(f) => format!("{f:.decimals$}"),
            None => n.to_string(),
        },
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

struct ColumnSpec {
    id: String,
    label: String,
    decimals: usize,
}

struct TableParts {
    columns: Vec<ColumnSpec>,
    rows: Vec<Value>,
}

fn table_parts(table_json: &Value) -> Result<TableParts, EngineError> {
    let cols = table_json["columns"]
        .as_array()
        .ok_or_else(|| EngineError::invalid_request("table.columns missing"))?;
    let rows = table_json["rows"]
        .as_array()
        .ok_or_else(|| EngineError::invalid_request("table.rows missing"))?;
    let columns = cols
        .iter()
        .map(|c| {
            let id = c["id"].as_str().unwrap_or_default().to_string();
            let label = c["label"]
                .as_str()
                .or_else(|| c["label_id"].as_str())
                .unwrap_or(&id)
                .to_string();
            let decimals = c["decimals"].as_u64().unwrap_or(6) as usize;
            ColumnSpec {
                id,
                label,
                decimals,
            }
        })
        .collect();
    Ok(TableParts {
        columns,
        rows: rows.clone(),
    })
}

/// Render a `table` block as `latex_booktabs`, `csv`, or `html`.
pub fn export_table(table_json: &str, format: &str) -> Result<String, EngineError> {
    let table: Value = serde_json::from_str(table_json)
        .map_err(|e| EngineError::invalid_request(format!("table JSON: {e}")))?;
    if table["type"].as_str() != Some("table") {
        return Err(EngineError::invalid_request(
            "export_table expects a table block",
        ));
    }
    let parts = table_parts(&table)?;
    // Rows may be objects keyed by column id (engine result blocks) or plain
    // arrays (positional); both are accepted.
    let cell = |row: &Value, col: usize| -> String {
        let spec = &parts.columns[col];
        let value = if let Some(obj) = row.as_object() {
            obj.get(&spec.id)
        } else {
            row.as_array().and_then(|a| a.get(col))
        };
        value
            .map(|v| cell_text(v, spec.decimals))
            .unwrap_or_default()
    };
    match format {
        "csv" => {
            let mut out = String::new();
            out.push_str(
                &parts
                    .columns
                    .iter()
                    .map(|c| c.label.clone())
                    .collect::<Vec<_>>()
                    .join(","),
            );
            out.push('\n');
            for row in &parts.rows {
                let cells: Vec<String> = (0..parts.columns.len()).map(|j| cell(row, j)).collect();
                out.push_str(&cells.join(","));
                out.push('\n');
            }
            Ok(out)
        }
        "html" => {
            let mut out = String::from("<table>\n<thead>\n<tr>");
            for spec in &parts.columns {
                out.push_str(&format!("<th>{}</th>", escape_html(&spec.label)));
            }
            out.push_str("</tr>\n</thead>\n<tbody>\n");
            for row in &parts.rows {
                out.push_str("<tr>");
                for j in 0..parts.columns.len() {
                    out.push_str(&format!("<td>{}</td>", escape_html(&cell(row, j))));
                }
                out.push_str("</tr>\n");
            }
            out.push_str("</tbody>\n</table>\n");
            Ok(out)
        }
        "latex_booktabs" => {
            let spec: String = "l".repeat(parts.columns.len());
            let mut out = format!("\\begin{{tabular}}{{{spec}}}\n\\toprule\n");
            let labels: Vec<String> = parts
                .columns
                .iter()
                .map(|c| escape_latex(&c.label))
                .collect();
            out.push_str(&labels.join(" & "));
            out.push_str(" \\\\\n\\midrule\n");
            for row in &parts.rows {
                let cells: Vec<String> = (0..parts.columns.len())
                    .map(|j| escape_latex(&cell(row, j)))
                    .collect();
                out.push_str(&cells.join(" & "));
                out.push_str(" \\\\\n");
            }
            out.push_str("\\bottomrule\n\\end{tabular}\n");
            Ok(out)
        }
        other => Err(EngineError {
            code: "E_FILE_FORMAT_UNSUPPORTED",
            message_id: "error.file_format_unsupported",
            message_en: format!("Export format `{other}` is not supported."),
            suggested_actions: vec![crate::error::SuggestedAction {
                action_id: "choose_export_format",
                label_id: "action.choose_export_format",
                label_en: "Choose a supported export format",
                payload: serde_json::json!({ "formats": ["latex_booktabs", "csv", "html"] }),
            }],
            details: serde_json::json!({ "format": other }),
            technical: format!("export format {other}"),
        }),
    }
}
