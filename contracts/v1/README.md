# Bridge Contract v1 schemas

These JSON Schemas are a machine-checkable projection of the frozen Charter in
`docs/agents/platform/MASTER_PROMPT.md`, sections A.7.3–A.7.6. The Charter is
normative if a schema and the Charter ever disagree. The documents use JSON
Schema Draft 2020-12.

## Schema map

- `dataset-info.schema.json` — `DatasetInfo` metadata and column definitions.
- `rows-window.schema.json` — paged row values and user-missing flags.
- `request.schema.json` — method request, optional SEM model, and spatial weights.
- `result.schema.json` — result envelope and table/chart/text/model-result blocks.
- `method-catalog.schema.json` — `list_methods()` catalog, slots, and options.
- `validate-request.schema.json` — `validate_request()` response and nullable fixes.
- `error.schema.json` — human-readable `error_json`, including diagnostic-only
  `technical` data and additive `E_` error codes.
- `common.schema.json` — shared definitions referenced by the other schemas.

Each schema has a stable `urn:statforge:contract:v1:*` `$id`. These URNs identify
local schema resources; validators should load the files in this directory and
must not try to retrieve the URNs over the network.

## Compatibility and validation limits

Objects remain open to unknown properties for additive evolution. The result
schema also accepts blocks with a new string `type`, so a v1 consumer can ignore
an unknown block and use the Charter's generic fallback. The schema does not
claim that a method exists in a live catalog, is implemented by CORE, or is
supported by the current engine.

Some semantic relationships cannot be expressed by the schemas alone, including
`n_cols == columns.length`, row/flag array lengths, table row widths, chart-series
array lengths, and model graph references. Runtime contract checks must validate
those relationships. The schema records the exact unsigned 64-bit seed bound;
implementations using binary64-only JSON numbers must preserve integer precision
when handling seeds above the safe-integer range.

The test payloads under `qa/contract-tests/` are illustrative fixtures, not
product data or a canonical method-catalog export. They validate the schema
definitions, local references, and representative positive/negative payloads.
No live CORE output is available yet, so these tests do not claim end-to-end
validation against engine output.

Run the local schema suite with:

```sh
npm ci --ignore-scripts --no-audit --no-fund --prefix qa/contract-tests
npm test --prefix qa/contract-tests
```
