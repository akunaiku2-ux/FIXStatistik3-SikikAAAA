//! A.8 completeness gate: the in-crate `REGISTRY` must match a fresh
//! expansion of the A.8 block embedded in the master prompt, with additive-
//! only IDs, P1/P2 flags, and exactly the implemented set.

use stat_engine::catalog;

/// Expand the A.8 fenced block into `(id, is_p2)` pairs.
///
/// Format (A.8): tier header lines (`GENERAL`, ...) are skipped; method lines
/// are `base | .variant* | ... ; base2 | ...` where a base is a full
/// `<tier>.<family>.<method>` id, `.variant` reuses the parent prefix of the
/// current base, `(a,b)` after a name expands to `name_a` / `name_b`
/// (skipping an element equal to the name's last segment), `*` marks P2, and
/// a parenthetical containing spaces or characters outside `[a-z0-9_,]` is a
/// comment, not an expansion.
fn expand_a8(block: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    // Assigned from the first base cell before any read (definite assignment);
    // an uninitialized binding keeps clippy's unused_assignments quiet.
    let mut current_prefix: String;
    for raw in block.lines() {
        let mut line = raw.trim().to_string();
        if line.is_empty() || !line.contains('.') {
            continue; // tier headers like `GENERAL`
        }
        // Strip comment parentheticals (they contain spaces or non-slug chars).
        if let Some(open) = line.find('(') {
            if let Some(close) = line[open..].find(')') {
                let group = &line[open..open + close + 1];
                let slug = &group[1..group.len() - 1];
                let is_expansion = !slug.is_empty()
                    && slug
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == ',');
                if !is_expansion {
                    line.replace_range(open..open + close + 1, "");
                }
            }
        }
        // Split continuation groups on ';', then cells on '|'.
        for segment in line.split(';') {
            let segment = segment.trim();
            if segment.is_empty() {
                continue;
            }
            let mut cells = segment.split('|').map(|c| c.trim()).filter(|c| !c.is_empty());
            let Some(first) = cells.next() else { continue };
            // Base cell: `<name>*` with optional `(a,b)` expansion.
            let (base_name, base_p2) = split_star(first);
            let parent = parent_prefix(&base_name);
            for id in expand_name(&base_name) {
                out.push((id, base_p2));
            }
            current_prefix = parent;
            // Continuation cells: `.variant*`.
            for cell in cells {
                let cell = cell.trim_start_matches('.').trim();
                if cell.is_empty() {
                    continue;
                }
                let (variant, v_p2) = split_star(cell);
                let full = format!("{current_prefix}{variant}");
                for id in expand_name(&full) {
                    out.push((id, v_p2));
                }
            }
        }
    }
    out
}

fn split_star(cell: &str) -> (String, bool) {
    if let Some(stripped) = cell.strip_suffix('*') {
        (stripped.trim().to_string(), true)
    } else {
        (cell.trim().to_string(), false)
    }
}

fn parent_prefix(full: &str) -> String {
    match full.rfind('.') {
        Some(i) => format!("{}.", &full[..i]),
        None => String::new(),
    }
}

/// `name` plus `name_<elem>` for every `(a,b,c)` element, skipping an element
/// equal to the stem's last segment (that is the base id itself).
fn expand_name(full: &str) -> Vec<String> {
    let Some(open) = full.find('(') else {
        return vec![full.to_string()];
    };
    let close = full[open..].find(')').map(|c| open + c).unwrap_or(full.len());
    let slug = &full[open + 1..close];
    let stem = &full[..open];
    let stem_last = stem.rsplit('.').next().unwrap_or(stem);
    let mut ids = Vec::new();
    for elem in slug.split(',') {
        let elem = elem.trim();
        if elem.is_empty() {
            continue;
        }
        if elem == stem_last {
            ids.push(stem.to_string());
        } else {
            ids.push(format!("{stem}_{elem}"));
        }
    }
    if ids.is_empty() {
        ids.push(stem.to_string());
    }
    ids
}

fn prompt_a8_block() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/agents/core/MASTER_PROMPT.md");
    let text = std::fs::read_to_string(&path)
        .expect("docs/agents/core/MASTER_PROMPT.md must exist for the A.8 gate");
    let heading = text
        .find("## A.8 REGISTRI ID METODE")
        .expect("A.8 heading present");
    let rest = &text[heading..];
    let open = rest.find("```").expect("A.8 fence opens") + 3;
    let close = rest[open..].find("```").expect("A.8 fence closes") + open;
    rest[open..close].to_string()
}

#[test]
fn registry_matches_a8_expansion_exactly() {
    let block = prompt_a8_block();
    let expected = expand_a8(&block);
    assert!(
        (280..=320).contains(&expected.len()),
        "expansion produced {} ids",
        expected.len()
    );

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

    for (id, p2) in &expected {
        let (actual_p2,) = catalog::registry_entry(id).expect("id present");
        assert_eq!(actual_p2, *p2, "P2 flag mismatch for {id}");
    }
}

#[test]
fn registry_priority_split_is_131_p1_and_161_p2() {
    let p1 = catalog::REGISTRY.iter().filter(|(_, p2)| !*p2).count();
    let p2 = catalog::REGISTRY.iter().filter(|(_, p2)| *p2).count();
    assert_eq!(p1, 131, "P1 count");
    assert_eq!(p2, 161, "P2 count");
    assert_eq!(p1 + p2, catalog::REGISTRY.len());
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
    let payload = catalog::list_methods_json();
    let methods = payload["methods"].as_array().expect("methods array");
    assert_eq!(methods.len(), catalog::REGISTRY.len());
    for entry in methods {
        let id = entry["id"].as_str().expect("id");
        assert!(!id.is_empty() && id.contains('.'), "bad id {id}");
        let title = entry["title_en"].as_str().expect("title_en");
        assert!(!title.is_empty(), "empty title for {id}");
        assert!(!title.contains('*'), "title must not repeat markers: {title}");
        assert!(
            entry["status"] == "implemented" || entry["status"] == "planned",
            "honest status for {id}"
        );
    }
}
