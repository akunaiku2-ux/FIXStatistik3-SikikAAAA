"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const Ajv2020 = require("ajv/dist/2020").default;

const repoRoot = path.resolve(__dirname, "../../..");
const schemaDirectory = path.join(repoRoot, "contracts/v1");
const schemaFiles = fs.readdirSync(schemaDirectory)
    .filter((file) => file.endsWith(".schema.json"))
    .sort();
const schemas = schemaFiles.map((file) => ({
    file,
    schema: JSON.parse(fs.readFileSync(path.join(schemaDirectory, file), "utf8")),
}));
const schemaByFile = new Map(schemas.map(({ file, schema }) => [file, schema]));
const ajv = new Ajv2020({ allErrors: true, strict: true, allowUnionTypes: true });

for (const { schema } of schemas) {
    ajv.addSchema(schema);
}
const validators = new Map(schemas.map(({ file, schema }) => [file, ajv.compile(schema)]));

function assertValid(file, value) {
    const validate = validators.get(file);
    assert.ok(validate, `No compiled validator for ${file}`);
    assert.equal(validate(value), true, `${file}: ${ajv.errorsText(validate.errors)}`);
}

function assertInvalid(file, value) {
    const validate = validators.get(file);
    assert.ok(validate, `No compiled validator for ${file}`);
    assert.equal(validate(value), false, `${file} unexpectedly accepted ${JSON.stringify(value)}`);
    assert.ok(validate.errors && validate.errors.length > 0, `${file} did not explain the rejection`);
}

const reference = {
    id: "example-reference",
    citation_text: "Illustrative reference used only as a schema fixture",
    doi: "",
    url: "",
    why_id: "Contoh uji",
    why_en: "Test example",
    verified: false,
};

const validDatasetInfo = {
    dataset_id: "fixture-1",
    name: "Illustrative fixture",
    n_rows: 3,
    n_cols: 1,
    revision: 0,
    can_undo: false,
    can_redo: false,
    filter_active: false,
    weight_col: null,
    split_cols: [],
    columns: [{
        index: 0,
        name: "score",
        label: "Score",
        dtype: "f64",
        measure: "scale",
        value_labels: { "1": "Low" },
        user_missing: [-99],
        n_missing: 1,
    }],
};

const validRowsWindow = {
    dataset_id: "fixture-1",
    revision: 0,
    offset: 0,
    row_count: 3,
    columns: [{
        index: 0,
        name: "score",
        values: [1.5, null, -99],
        user_missing_flags: [false, false, true],
    }],
};

const validRequest = {
    contract: "1.0",
    method_id: "general.reg.ols",
    dataset_id: "fixture-1",
    profile: "neutral",
    roles: { outcome: ["score"], predictors: ["age", "income"] },
    options: { robust: true },
    seed: 42,
    model: {
        constructs: [{
            id: "quality",
            name: "Quality",
            mode: "reflective",
            indicators: ["q1", "q2"],
            higher_order: { lower: ["service", "value"], approach: "two_stage" },
        }],
        paths: [{ from: "quality", to: "satisfaction" }],
        moderations: [{
            moderator: "income",
            path_from: "quality",
            path_to: "satisfaction",
            approach: "product",
        }],
        layout: { quality: { x: 0, y: 1.25 } },
    },
    spatial: { weights: { type: "knn", k: 4 } },
};

const validCatalog = {
    contract: "1.0",
    methods: [{
        id: "general.reg.ols",
        tier: "general",
        family: "regression",
        priority: "P1",
        title_id: "Regresi OLS",
        title_en: "OLS regression",
        description_id: "Deskripsi contoh",
        description_en: "Illustrative description",
        status: "planned",
        profiles_supported: ["neutral", "stata"],
        slots: [{
            key: "outcome",
            label_id: "Variabel terikat",
            label_en: "Outcome",
            accepts: { measures: ["scale"], dtypes: ["f64", "i64"] },
            min: 1,
            max: 1,
            required: true,
        }],
        options: [
            { key: "robust", type: "bool", default: false, advanced: false, label_id: "Robust", label_en: "Robust" },
            { key: "iterations", type: "int", default: 100, min: 1, max: 1000, advanced: true, label_id: "Iterasi", label_en: "Iterations" },
            { key: "tolerance", type: "float", default: 0.0001, min: 0, advanced: true, label_id: "Toleransi", label_en: "Tolerance" },
            { key: "solver", type: "enum", default: "qr", choices: ["qr", "svd"], default_by_profile: { stata: "qr" }, advanced: true, label_id: "Solver", label_en: "Solver" },
            { key: "note", type: "string", default: "", advanced: false, label_id: "Catatan", label_en: "Note" },
        ],
        references: [reference],
        supports_canvas: true,
    }],
};

const validValidationResponse = {
    ok: false,
    issues: [{
        severity: "warning",
        slot: "outcome",
        column: "score",
        code: "W_SCALE_REVIEW",
        message_id: "Periksa skala",
        message_en: "Review the scale",
        fix: {
            action_id: "change_measure",
            label_id: "Ubah ukuran",
            label_en: "Change measure",
            payload: { column: "score", measure: "scale" },
        },
    }],
};

const validError = {
    code: "E_TYPE_MISMATCH",
    message_id: "Tipe tidak cocok",
    message_en: "Type mismatch",
    suggested_actions: [{
        action_id: "change_measure",
        label_id: "Ubah ukuran",
        label_en: "Change measure",
        payload: { column: "score" },
    }],
    details: { column: "score" },
    technical: "Diagnostic-only fixture detail",
};

const validResult = {
    contract: "1.0",
    method_id: "general.reg.ols",
    profile: "neutral",
    seed: 42,
    engine_version: "fixture-version",
    options_effective: { robust: true },
    warnings: [{ code: "W_EXAMPLE", message_id: "Peringatan", message_en: "Illustrative warning" }],
    blocks: [
        {
            type: "table",
            id: "coefficients",
            title: "Coefficients",
            columns: [{ key: "estimate", label: "Estimate", align: "right", format: "num", decimals: 3 }],
            rows: [[0.25], [null]],
            notes: ["Illustrative fixture only"],
        },
        {
            type: "chart",
            id: "residuals",
            chart_kind: "residuals",
            title: "Residuals",
            x_axis: { label: "Observation", scale: "linear" },
            y_axis: { label: "Residual" },
            series: [{ name: "Residual", kind: "points", x: [1, 2], y: [0.1, null], lo: [null, null], hi: [null, null] }],
            annotations: [],
        },
        { type: "text", id: "summary", markdown: "Illustrative result." },
        {
            type: "model_result",
            id: "sem",
            node_stats: { quality: { r2: 0.61, q2: null } },
            edge_stats: { "quality->satisfaction": { beta: 0.72, p: 0.01 } },
            flags: { converged: true },
        },
        { type: "future_plot", id: "future", payload: { retained: true } },
    ],
    references: [reference],
    additive_result_field: "unknown fields are tolerated",
};

test("all v1 JSON Schemas are valid Draft 2020-12 schemas and compile with local references", () => {
    assert.deepEqual(schemaFiles, [
        "common.schema.json",
        "dataset-info.schema.json",
        "error.schema.json",
        "method-catalog.schema.json",
        "request.schema.json",
        "result.schema.json",
        "rows-window.schema.json",
        "validate-request.schema.json",
    ]);
    const ids = schemas.map(({ schema }) => schema.$id);
    assert.equal(new Set(ids).size, ids.length, "schema $id values must be unique");

    for (const { file, schema } of schemas) {
        assert.equal(schema.$schema, "https://json-schema.org/draft/2020-12/schema", `${file} must declare its dialect`);
        assert.equal(typeof schema.$id, "string", `${file} must declare a stable identifier`);
        assert.equal(ajv.validateSchema(schema), true, `${file}: ${ajv.errorsText(ajv.errors)}`);
        assert.ok(validators.has(file), `${file} must compile with AJV`);
    }
});

test("DatasetInfo captures required metadata and rejects invalid types", () => {
    assertValid("dataset-info.schema.json", validDatasetInfo);
    assertInvalid("dataset-info.schema.json", { ...validDatasetInfo, n_rows: "3" });
    assertInvalid("dataset-info.schema.json", {
        ...validDatasetInfo,
        columns: [{ ...validDatasetInfo.columns[0], dtype: "decimal" }],
    });
});

test("Rows window accepts scalar cells and null system-missing values", () => {
    assertValid("rows-window.schema.json", validRowsWindow);
    assertInvalid("rows-window.schema.json", {
        ...validRowsWindow,
        columns: [{ ...validRowsWindow.columns[0], user_missing_flags: [false, "false", true] }],
    });
    assertInvalid("rows-window.schema.json", {
        ...validRowsWindow,
        columns: [{ ...validRowsWindow.columns[0], values: [1, { value: 2 }, 3] }],
    });
});

test("Request validates core fields, optional SEM/spatial shapes, and unsigned integer seeds", () => {
    assertValid("request.schema.json", validRequest);
    const { model: _model, spatial: _spatial, ...coreOnlyRequest } = validRequest;
    assertValid("request.schema.json", coreOnlyRequest);
    assertInvalid("request.schema.json", { ...validRequest, profile: "unknown-profile" });
    assertInvalid("request.schema.json", { ...validRequest, seed: -1 });
    assertInvalid("request.schema.json", { ...validRequest, seed: 1.5 });
    assertInvalid("request.schema.json", {
        ...validRequest,
        spatial: { weights: { type: "unsupported" } },
    });
    assert.match(
        fs.readFileSync(path.join(schemaDirectory, "common.schema.json"), "utf8"),
        /"maximum": 18446744073709551615\s*,/,
        "the schema must retain the exact unsigned 64-bit upper bound",
    );
});

test("method catalog accepts planned methods and validates slots/options", () => {
    assertValid("method-catalog.schema.json", validCatalog);
    assertInvalid("method-catalog.schema.json", {
        ...validCatalog,
        methods: [{ ...validCatalog.methods[0], status: "coming_soon" }],
    });
    assertInvalid("method-catalog.schema.json", {
        ...validCatalog,
        methods: [{
            ...validCatalog.methods[0],
            options: [{ ...validCatalog.methods[0].options[0], default: "true" }],
        }],
    });
    assertInvalid("method-catalog.schema.json", {
        ...validCatalog,
        methods: [{ ...validCatalog.methods[0], slots: [{ ...validCatalog.methods[0].slots[0], accepts: {} }] }],
    });
});

test("validate_request response accepts nullable fix and action payloads", () => {
    assertValid("validate-request.schema.json", validValidationResponse);
    assertValid("validate-request.schema.json", { ok: true, issues: [] });
    assertValid("validate-request.schema.json", {
        ok: true,
        issues: [{ severity: "info", slot: null, column: null, code: "I_VALID", message_id: "Siap", message_en: "Ready", fix: null }],
    });
    assertInvalid("validate-request.schema.json", {
        ok: true,
        issues: [{ ...validValidationResponse.issues[0], severity: "fatal" }],
    });
    assertInvalid("validate-request.schema.json", {
        ok: true,
        issues: [{ ...validValidationResponse.issues[0], fix: { action_id: "change_measure" } }],
    });
});

test("Result validates known block variants and accepts unknown additive block types", () => {
    assertValid("result.schema.json", validResult);
    assertInvalid("result.schema.json", { ...validResult, profile: "legacy" });
    assertInvalid("result.schema.json", {
        ...validResult,
        blocks: [{ ...validResult.blocks[0], columns: [{ key: "x", label: "X", align: "right", format: "currency", decimals: 2 }] }],
    });
    assertInvalid("result.schema.json", {
        ...validResult,
        blocks: [{ id: "future", payload: {} }],
    });
});

test("error contract preserves standard codes and allows additive E_ codes", () => {
    assertValid("error.schema.json", validError);
    const standardCodes = schemaByFile.get("common.schema.json").$defs.standardErrorCodes.enum;
    assert.deepEqual(standardCodes, [
        "E_INVALID_REQUEST",
        "E_UNKNOWN_METHOD",
        "E_METHOD_NOT_IMPLEMENTED",
        "E_DATASET_NOT_FOUND",
        "E_FILE_FORMAT_UNSUPPORTED",
        "E_FILE_IO",
        "E_TYPE_MISMATCH",
        "E_ZERO_VARIANCE",
        "E_SINGULAR_MATRIX",
        "E_NOT_ENOUGH_OBS",
        "E_NO_CONVERGENCE",
        "E_CANCELLED",
        "E_INTERNAL",
    ]);
    for (const code of standardCodes) {
        assertValid("error.schema.json", { ...validError, code });
    }
    assertValid("error.schema.json", { ...validError, code: "E_NEW_ADDITIVE_CODE" });
    assertInvalid("error.schema.json", { ...validError, code: "e_type_mismatch" });
    assertInvalid("error.schema.json", { ...validError, technical: 23 });
});
