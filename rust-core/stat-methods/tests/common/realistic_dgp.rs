//! Deterministic multi-DGP test data for the descriptives methods.
//!
//! The module is the single source of truth for the synthetic datasets
//! stored under `tests/synthetic_data/`: the scenario generators write
//! the CSV files and their `ground_truth.json`, and the tests re-run the
//! same generators to prove the stored files still match (byte-for-byte
//! after the shared `{:.6}` formatting).
//!
//! Design rules (session brief):
//!
//! * deterministic seeded RNG (SplitMix64 + Box-Muller) — no platform
//!   dependent distributions;
//! * realistic shapes: skewed mixtures, heavy tails with gross outliers,
//!   missingness, collinear-free but constant columns, rare categories;
//! * 500–2000 rows per scenario file;
//! * every scenario carries its true parameters in `ground_truth.json`.

#![allow(dead_code)] // each test target uses a subset of the helpers

use std::fs;
use std::io::Write as _;
use std::path::Path;

/// SplitMix64: tiny, fully specified, identical on every platform.
#[derive(Clone)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        SplitMix64 { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform draw in the open interval `(0, 1)` (never exactly 0 or 1),
    /// so `ln` and `asin` downstream stay finite.
    pub fn uniform_open(&mut self) -> f64 {
        let bits = (self.next_u64() >> 11) as f64; // 53 significant bits
        (bits + 0.5) * (1.0 / (1u64 << 53) as f64)
    }

    /// Standard normal draw (Box-Muller; the paired second variate is
    /// discarded so the stream is a plain sequence of uniform pairs).
    pub fn normal(&mut self) -> f64 {
        let u1 = self.uniform_open();
        let u2 = self.uniform_open();
        let radius = (-2.0 * u1.ln()).sqrt();
        let angle = std::f64::consts::TAU * u2;
        radius * angle.cos()
    }

    /// Bernoulli draw with probability `p`.
    pub fn bernoulli(&mut self, p: f64) -> bool {
        self.uniform_open() < p
    }
}

/// Minimal JSON value + parser for `ground_truth.json` (pure std, no
/// dependencies; the tests only ever read their own generated files).
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Obj(pairs) => pairs
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v)
                .unwrap_or(&JSON_NULL),
            _ => &JSON_NULL,
        }
    }

    pub fn as_f64(&self) -> f64 {
        match self {
            Json::Num(v) => *v,
            other => panic!("expected number, got {other:?}"),
        }
    }

    pub fn as_usize(&self) -> usize {
        self.as_f64() as usize
    }

    pub fn as_str(&self) -> &str {
        match self {
            Json::Str(s) => s,
            other => panic!("expected string, got {other:?}"),
        }
    }

    pub fn as_array(&self) -> &[Json] {
        match self {
            Json::Arr(items) => items,
            other => panic!("expected array, got {other:?}"),
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            Json::Bool(b) => *b,
            other => panic!("expected bool, got {other:?}"),
        }
    }
}

static JSON_NULL: Json = Json::Null;

/// Parse a JSON document (subset sufficient for the generated truth
/// files: objects, arrays, numbers, strings, booleans, null).
pub fn parse_json(text: &str) -> Json {
    let bytes: Vec<char> = text.chars().collect();
    let mut pos = 0usize;
    let value = parse_value(&bytes, &mut pos);
    skip_ws(&bytes, &mut pos);
    assert_eq!(pos, bytes.len(), "trailing characters after JSON value");
    value
}

fn skip_ws(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_whitespace() {
        *pos += 1;
    }
}

fn parse_value(chars: &[char], pos: &mut usize) -> Json {
    skip_ws(chars, pos);
    match chars[*pos] {
        '{' => {
            *pos += 1;
            let mut pairs = Vec::new();
            skip_ws(chars, pos);
            if chars[*pos] == '}' {
                *pos += 1;
                return Json::Obj(pairs);
            }
            loop {
                skip_ws(chars, pos);
                let key = parse_string(chars, pos);
                skip_ws(chars, pos);
                assert_eq!(chars[*pos], ':', "expected ':' in object");
                *pos += 1;
                let value = parse_value(chars, pos);
                pairs.push((key, value));
                skip_ws(chars, pos);
                match chars[*pos] {
                    ',' => *pos += 1,
                    '}' => {
                        *pos += 1;
                        break;
                    }
                    other => panic!("unexpected object character {other:?}"),
                }
            }
            Json::Obj(pairs)
        }
        '[' => {
            *pos += 1;
            let mut items = Vec::new();
            skip_ws(chars, pos);
            if chars[*pos] == ']' {
                *pos += 1;
                return Json::Arr(items);
            }
            loop {
                items.push(parse_value(chars, pos));
                skip_ws(chars, pos);
                match chars[*pos] {
                    ',' => *pos += 1,
                    ']' => {
                        *pos += 1;
                        break;
                    }
                    other => panic!("unexpected array character {other:?}"),
                }
            }
            Json::Arr(items)
        }
        '"' => Json::Str(parse_string(chars, pos)),
        't' => {
            assert!(chars[*pos..].starts_with(&['t', 'r', 'u', 'e']));
            *pos += 4;
            Json::Bool(true)
        }
        'f' => {
            assert!(chars[*pos..].starts_with(&['f', 'a', 'l', 's', 'e']));
            *pos += 5;
            Json::Bool(false)
        }
        'n' => {
            assert!(chars[*pos..].starts_with(&['n', 'u', 'l', 'l']));
            *pos += 4;
            Json::Null
        }
        _ => {
            let start = *pos;
            while *pos < chars.len()
                && (chars[*pos].is_ascii_digit()
                    || matches!(chars[*pos], '-' | '+' | '.' | 'e' | 'E'))
            {
                *pos += 1;
            }
            let text: String = chars[start..*pos].iter().collect();
            Json::Num(
                text.parse::<f64>()
                    .unwrap_or_else(|_| panic!("bad number {text:?}")),
            )
        }
    }
}

fn parse_string(chars: &[char], pos: &mut usize) -> String {
    assert_eq!(chars[*pos], '"', "expected string");
    *pos += 1;
    let mut out = String::new();
    while chars[*pos] != '"' {
        if chars[*pos] == '\\' {
            *pos += 1;
            match chars[*pos] {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'u' => {
                    let hex: String = chars[*pos + 1..*pos + 5].iter().collect();
                    let code = u32::from_str_radix(&hex, 16).expect("unicode escape");
                    out.push(char::from_u32(code).expect("unicode scalar"));
                    *pos += 4;
                }
                other => panic!("bad escape {other:?}"),
            }
        } else {
            out.push(chars[*pos]);
        }
        *pos += 1;
    }
    *pos += 1;
    out
}

/// Format a value the way every stored CSV does (`{:.6}`), or an empty
/// cell for missing.
pub fn format_cell(value: Option<f64>) -> String {
    match value {
        None => String::new(),
        Some(v) => format!("{v:.6}"),
    }
}

/// Write one scenario CSV (header row + data rows).
pub fn write_csv(path: &Path, columns: &[(&str, Vec<Option<f64>>)]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create dataset directory");
    }
    let n_rows = columns[0].1.len();
    for (_, col) in columns {
        assert_eq!(col.len(), n_rows, "ragged column {}", path.display());
    }
    let mut out = String::new();
    let header: Vec<&str> = columns.iter().map(|(name, _)| *name).collect();
    out.push_str(&header.join(","));
    out.push('\n');
    for row in 0..n_rows {
        let cells: Vec<String> = columns
            .iter()
            .map(|(_, col)| format_cell(col[row]))
            .collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    let mut file = fs::File::create(path).expect("create csv");
    file.write_all(out.as_bytes()).expect("write csv");
}

/// Read a stored scenario CSV back into `(header, columns)`.
pub fn read_csv(path: &Path) -> (Vec<String>, Vec<Vec<Option<f64>>>) {
    let text = fs::read_to_string(path).expect("read csv");
    let mut lines = text.lines();
    let header: Vec<String> = lines
        .next()
        .expect("csv header")
        .split(',')
        .map(|s| s.to_string())
        .collect();
    let mut columns: Vec<Vec<Option<f64>>> = vec![Vec::new(); header.len()];
    for line in lines {
        // An empty line is an all-missing row, not padding: `lines()`
        // never yields a phantom entry for the final newline.
        for (idx, cell) in line.split(',').enumerate() {
            let value = if cell.is_empty() {
                None
            } else {
                Some(cell.parse::<f64>().expect("csv number"))
            };
            columns[idx].push(value);
        }
    }
    (header, columns)
}

/// Write a `ground_truth.json` document from a pretty-printed string
/// produced by [`truth_json`].
pub fn write_ground_truth(path: &Path, json: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create dataset directory");
    }
    let mut file = fs::File::create(path).expect("create ground truth");
    file.write_all(json.as_bytes()).expect("write ground truth");
}

/// Read and parse a stored `ground_truth.json`.
pub fn read_ground_truth(path: &Path) -> Json {
    let text = fs::read_to_string(path).expect("read ground truth");
    parse_json(&text)
}

/// Deterministic column: `n` normal draws with the given mean and sd,
/// with `missing_rate` of the entries replaced by `None` (positions drawn
/// from the same stream, recorded in the truth file by the caller).
pub fn normal_column(
    rng: &mut SplitMix64,
    n: usize,
    mu: f64,
    sigma: f64,
    missing_rate: f64,
) -> Vec<Option<f64>> {
    (0..n)
        .map(|_| {
            if missing_rate > 0.0 && rng.bernoulli(missing_rate) {
                None
            } else {
                Some(mu + sigma * rng.normal())
            }
        })
        .collect()
}

/// Draw `n` categorical values from `proportions` (ascending code order
/// starting at `first_code`).
pub fn categorical_column(
    rng: &mut SplitMix64,
    n: usize,
    first_code: f64,
    proportions: &[f64],
) -> Vec<Option<f64>> {
    (0..n)
        .map(|_| {
            let u = rng.uniform_open();
            let mut acc = 0.0;
            let mut chosen = proportions.len() - 1;
            for (idx, &p) in proportions.iter().enumerate() {
                acc += p;
                if u < acc {
                    chosen = idx;
                    break;
                }
            }
            Some(first_code + chosen as f64)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Scenario catalogue
// ---------------------------------------------------------------------------

/// Seeds are fixed constants: every scenario is reproducible forever.
pub mod seeds {
    pub const EXPLORE_BASELINE: u64 = 0x1001;
    pub const EXPLORE_MIXTURE: u64 = 0x1002;
    pub const EXPLORE_HEAVY: u64 = 0x1003;
    pub const EXPLORE_EDGE: u64 = 0x1004;
    pub const FREQ_UNIFORM: u64 = 0x2001;
    pub const FREQ_ORDINAL: u64 = 0x2002;
    pub const FREQ_RARE: u64 = 0x2003;
    pub const FREQ_EDGE: u64 = 0x2004;
}

/// Generate every stored dataset under `base` (the
/// `tests/synthetic_data` directory).
pub fn write_all(base: &Path) {
    write_explore_scenarios(&base.join("general/descriptives/explore"));
    write_frequencies_scenarios(&base.join("general/descriptives/frequencies"));
}

fn write_explore_scenarios(dir: &Path) {
    // Scenario 1 — baseline: ideal Gaussian, no missing values.
    {
        let mut rng = SplitMix64::new(seeds::EXPLORE_BASELINE);
        let y = normal_column(&mut rng, 800, 50.0, 10.0, 0.0);
        write_csv(&dir.join("scenario1_baseline_normal.csv"), &[("y", y)]);
        write_ground_truth(
            &dir.join("scenario1_baseline_normal_ground_truth.json"),
            r#"{
  "method": "general.descriptives.explore",
  "scenario": "scenario1_baseline_normal",
  "seed": 4097,
  "n_rows": 800,
  "truth": {
    "y": { "distribution": "normal", "mu": 50.0, "sigma": 10.0, "n_missing": 0, "n_valid": 800 }
  }
}
"#,
        );
    }

    // Scenario 2 — heterogeneous/non-linear: 70% N(0,1) mixed with 30%
    // N(3, 1.5): right-skewed, non-normal, two latent groups.
    {
        let mut rng = SplitMix64::new(seeds::EXPLORE_MIXTURE);
        let y: Vec<Option<f64>> = (0..600)
            .map(|_| {
                if rng.bernoulli(0.7) {
                    Some(rng.normal())
                } else {
                    Some(3.0 + 1.5 * rng.normal())
                }
            })
            .collect();
        write_csv(&dir.join("scenario2_mixture_skewed.csv"), &[("y", y)]);
        write_ground_truth(
            &dir.join("scenario2_mixture_skewed_ground_truth.json"),
            r#"{
  "method": "general.descriptives.explore",
  "scenario": "scenario2_mixture_skewed",
  "seed": 4098,
  "n_rows": 600,
  "truth": {
    "y": { "distribution": "gaussian_mixture", "p_component_a": 0.7, "mu_a": 0.0, "sigma_a": 1.0, "mu_b": 3.0, "sigma_b": 1.5, "mean": 0.9, "variance": 3.265, "n_missing": 0, "n_valid": 600 }
  }
}
"#,
        );
    }

    // Scenario 3 — heavy noise: Student t with 3 degrees of freedom
    // rescaled to sd 10, plus 2% gross outliers at +/-80.
    {
        let mut rng = SplitMix64::new(seeds::EXPLORE_HEAVY);
        let scale = 10.0 / 3.0_f64.sqrt(); // var(t3) = 3 -> sd 10
        let mut y: Vec<Option<f64>> = Vec::with_capacity(500);
        let mut outliers = 0usize;
        for _ in 0..500 {
            let z = rng.normal();
            let chi2 = (0..3).map(|_| {
                let g = rng.normal();
                g * g
            })
            .sum::<f64>();
            let t = z / (chi2 / 3.0).sqrt();
            let mut value = scale * t;
            if rng.bernoulli(0.02) {
                outliers += 1;
                let sign = if rng.bernoulli(0.5) { 1.0 } else { -1.0 };
                value += sign * 80.0;
            }
            y.push(Some(value));
        }
        write_csv(&dir.join("scenario3_heavy_tail_outliers.csv"), &[("y", y)]);
        write_ground_truth(
            &dir.join("scenario3_heavy_tail_outliers_ground_truth.json"),
            &format!(
                r#"{{
  "method": "general.descriptives.explore",
  "scenario": "scenario3_heavy_tail_outliers",
  "seed": 4099,
  "n_rows": 500,
  "truth": {{
    "y": {{ "distribution": "student_t_outliers", "df": 3, "scale": {scale:.6}, "location": 0.0, "outlier_rate": 0.02, "outlier_shift": 80.0, "outlier_count": {outliers}, "n_missing": 0, "n_valid": 500 }}
  }}
}}
"#,
                scale = scale,
                outliers = outliers,
            ),
        );
    }

    // Scenario 4 — edge cases: small sample with missing values, a
    // constant column, and a tiny n = 8 column.
    {
        let mut rng = SplitMix64::new(seeds::EXPLORE_EDGE);
        let mut y_small: Vec<Option<f64>> = Vec::with_capacity(60);
        let mut missing = 0usize;
        for _ in 0..60 {
            if rng.bernoulli(0.1) {
                missing += 1;
                y_small.push(None);
            } else {
                y_small.push(Some(10.0 + 2.0 * rng.normal()));
            }
        }
        let y_constant: Vec<Option<f64>> = vec![Some(7.0); 60];
        let y_tiny = normal_column(&mut rng, 8, 0.0, 1.0, 0.0);
        // One file per column: the edge columns have different lengths.
        write_csv(&dir.join("scenario4a_small_n_missing.csv"), &[("y", y_small)]);
        write_csv(&dir.join("scenario4b_constant.csv"), &[("y", y_constant)]);
        write_csv(&dir.join("scenario4c_tiny.csv"), &[("y", y_tiny)]);
        write_ground_truth(
            &dir.join("scenario4_edge_cases_ground_truth.json"),
            &format!(
                r#"{{
  "method": "general.descriptives.explore",
  "scenario": "scenario4_edge_cases",
  "seed": 4100,
  "n_rows": 60,
  "truth": {{
    "y_small_n_missing": {{ "distribution": "normal", "mu": 10.0, "sigma": 2.0, "n_missing": {missing}, "n_valid": {valid} }},
    "y_constant": {{ "distribution": "constant", "value": 7.0, "n_missing": 0, "n_valid": 60 }},
    "y_tiny": {{ "distribution": "normal", "mu": 0.0, "sigma": 1.0, "n_missing": 0, "n_valid": 8 }}
  }}
}}
"#,
                missing = missing,
                valid = 60 - missing
            ),
        );
    }
}

fn write_frequencies_scenarios(dir: &Path) {
    // Scenario 1 — baseline: five equally likely nominal categories.
    {
        let mut rng = SplitMix64::new(seeds::FREQ_UNIFORM);
        let y = categorical_column(&mut rng, 900, 1.0, &[0.2, 0.2, 0.2, 0.2, 0.2]);
        write_csv(&dir.join("scenario1_baseline_uniform.csv"), &[("y", y)]);
        write_ground_truth(
            &dir.join("scenario1_baseline_uniform_ground_truth.json"),
            r#"{
  "method": "general.descriptives.frequencies",
  "scenario": "scenario1_baseline_uniform",
  "seed": 8193,
  "n_rows": 900,
  "truth": {
    "y": { "distribution": "multinomial", "codes": [1.0, 2.0, 3.0, 4.0, 5.0], "proportions": [0.2, 0.2, 0.2, 0.2, 0.2], "n_missing": 0, "n_valid": 900 }
  }
}
"#,
        );
    }

    // Scenario 2 — heterogeneous/non-linear: ordinal codes with a skewed
    // population distribution (cumulative .05 .15 .35 .65 1.0).
    {
        let mut rng = SplitMix64::new(seeds::FREQ_ORDINAL);
        let y = categorical_column(
            &mut rng,
            700,
            1.0,
            &[0.05, 0.10, 0.20, 0.30, 0.35],
        );
        write_csv(&dir.join("scenario2_ordinal_skewed.csv"), &[("y", y)]);
        write_ground_truth(
            &dir.join("scenario2_ordinal_skewed_ground_truth.json"),
            r#"{
  "method": "general.descriptives.frequencies",
  "scenario": "scenario2_ordinal_skewed",
  "seed": 8194,
  "n_rows": 700,
  "truth": {
    "y": { "distribution": "multinomial", "codes": [1.0, 2.0, 3.0, 4.0, 5.0], "proportions": [0.05, 0.1, 0.2, 0.3, 0.35], "cumulative": [0.05, 0.15, 0.35, 0.65, 1.0], "n_missing": 0, "n_valid": 700 }
  }
}
"#,
        );
    }

    // Scenario 3 — high noise / rare categories: one dominant class and
    // five rare ones with expected counts below 5 (Cochran violation).
    {
        let mut rng = SplitMix64::new(seeds::FREQ_RARE);
        let y = categorical_column(
            &mut rng,
            600,
            1.0,
            &[0.96, 0.005, 0.005, 0.005, 0.01, 0.015],
        );
        write_csv(&dir.join("scenario3_rare_imbalance.csv"), &[("y", y)]);
        write_ground_truth(
            &dir.join("scenario3_rare_imbalance_ground_truth.json"),
            r#"{
  "method": "general.descriptives.frequencies",
  "scenario": "scenario3_rare_imbalance",
  "seed": 8195,
  "n_rows": 600,
  "truth": {
    "y": { "distribution": "multinomial", "codes": [1.0, 2.0, 3.0, 4.0, 5.0, 6.0], "proportions": [0.96, 0.005, 0.005, 0.005, 0.01, 0.015], "n_missing": 0, "n_valid": 600 }
  }
}
"#,
        );
    }

    // Scenario 4 — edge cases: missing values, a single-category column
    // (df = 0), and an all-missing column (hard error).
    {
        let mut rng = SplitMix64::new(seeds::FREQ_EDGE);
        let mut y_missing: Vec<Option<f64>> = Vec::with_capacity(300);
        let mut missing = 0usize;
        for _ in 0..300 {
            if rng.bernoulli(40.0 / 300.0) {
                missing += 1;
                y_missing.push(None);
            } else {
                y_missing.push(categorical_column(&mut rng, 1, 1.0, &[0.4, 0.35, 0.25])[0]);
            }
        }
        let y_single: Vec<Option<f64>> = vec![Some(1.0); 100];
        let y_all_missing: Vec<Option<f64>> = vec![None; 50];
        // One file per column: the edge columns have different lengths.
        write_csv(&dir.join("scenario4a_missing.csv"), &[("y", y_missing)]);
        write_csv(&dir.join("scenario4b_single.csv"), &[("y", y_single)]);
        write_csv(&dir.join("scenario4c_all_missing.csv"), &[("y", y_all_missing)]);
        write_ground_truth(
            &dir.join("scenario4_edge_cases_ground_truth.json"),
            &format!(
                r#"{{
  "method": "general.descriptives.frequencies",
  "scenario": "scenario4_edge_cases",
  "seed": 8196,
  "n_rows": 300,
  "truth": {{
    "y_missing": {{ "distribution": "multinomial", "codes": [1.0, 2.0, 3.0], "proportions": [0.4, 0.35, 0.25], "n_missing": {missing}, "n_valid": {valid} }},
    "y_single": {{ "distribution": "constant", "value": 1.0, "n_missing": 0, "n_valid": 100 }},
    "y_all_missing": {{ "distribution": "all_missing", "n_missing": 50, "n_valid": 0 }}
  }}
}}
"#,
                missing = missing,
                valid = 300 - missing
            ),
        );
    }
}
