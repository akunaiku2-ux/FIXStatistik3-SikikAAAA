//! A.8 completeness gate: the in-crate `REGISTRY` must match a fresh
//! expansion of the A.8 table embedded in the master prompt, with additive-
//! only IDs, P1/P2 flags, and exactly the implemented set.

use stat_engine::catalog;

/// Minimal reference implementation of the A.8 expansion rules (A.8.1–A.8.5).
fn expand_table(table: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    for raw in table.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('|') && line.contains("---") {
            continue;
        }
        if !line.starts_with('|') || line.ends_with("|") == false {
            continue;
        }
        let cells: Vec<&str> = line
            .trim_matches('|')
            .split('|')
            .map(|c| c.trim())
            .collect();
        if cells.len() < 3 || cells[0].eq_ignore_ascii_case("family") {
            continue;
        }
        let family = cells[0];
        let method_variant = cells[1];
        let p2 = method_variant.contains('*');
        let base = method_variant.trim_start_matches('*');
        if base.is_empty() {
            continue;
        }
        let method_base = base.split('.').next().unwrap_or(base);
        let variants: Vec<&str> = if base.contains('.') {
            vec![base]
        } else {
            base.split('+').map(str::trim).collect()
        };
        for v in variants {
            if v.is_empty() {
                continue;
            }
            out.push((format!("{family}.{method_base}.{v}"), p2));
        }
    }
    out
}

fn prompt_a8_table() -> String {
    // The A.8 table is kept verbatim in the master prompt; the test reads the
    // workspace file so prompt edits stay gated by CI (file-relative path).
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/agents/core/MASTER_PROMPT.md");
    let text = std::fs::read_to_string(&path)
        .expect("docs/agents/core/MASTER_PROMPT.md must exist for the A.8 gate");
    let start = text
        .find("| family | method_variant")
        .expect("A.8 table header present");
    let rest = &text[start..];
    let end = rest
        .find("\n## ")
        .or_else(|| rest.find("\n# "))
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn registry_matches_a8_expansion_exactly() {
    let table = prompt_a8_table();
    let expected = expand_table(&table);
    assert!(expected.len() >= 250, "expansion produced only {} rows", expected.len());

    let mut expected_ids: Vec<String> = expected.iter().map(|(id, _)| id.clone()).collect();
    expected_ids.sort();
    expected_ids.dedup();
    assert_eq!(
        expected_ids.len(),
        expected.len(),
        "A.8 expansion produced duplicate IDs"
    );

    let mut actual_ids: Vec<String> = catalog::REGISTRY.iter().map(|(id, _)| (*id).to_string()).collect();
    actual_ids.sort();
    assert_eq!(
        actual_ids, expected_ids,
        "catalog REGISTRY must equal the A.8 expansion (additive-only rule)"
    );

    // P1/P2 flags must match too.
    for (id, p2) in &expected {
        let actual = catalog::registry_entry(id).expect("id present");
        assert_eq!(actual.p2, *p2, "P2 flag mismatch for {id}");
    }
}

#[test]
fn implemented_set_is_summary_and_ols_only() {
    let mut implemented: Vec<&str> = catalog::IMPLEMENTED.to_vec();
    implemented.sort_unstable();
    assert_eq!(
        implemented,
        vec!["general.descriptives.summary", "general.reg.ols"]
    );
}

#[test]
fn every_registry_id_has_a_plausible_title() {
    for (id, _) in catalog::REGISTRY {
        assert!(!id.is_empty() && id.contains('.'), "bad id {id}");
        let json = catalog::entry_json(id).expect("entry");
        assert_eq!(json["id"], id);
        let title = json["title_en"].as_str().unwrap();
        assert!(!title.is_empty(), "empty title for {id}");
        assert!(!title.contains('*'), "title must not repeat markers: {title}");
    }
}
