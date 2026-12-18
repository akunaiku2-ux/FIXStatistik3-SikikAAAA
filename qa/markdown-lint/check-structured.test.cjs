'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { validate } = require('./check-structured.cjs');

test('accepts valid JSON and YAML', () => {
    assert.doesNotThrow(() => validate('sample.json', '{"key": 1}'));
    assert.doesNotThrow(() => validate('sample.yml', 'key: value\n'));
});

test('rejects malformed JSON, YAML and duplicate YAML keys', () => {
    assert.throws(() => validate('sample.json', '{]'));
    assert.throws(() => validate('sample.JSON', '{key: value}'));
    assert.throws(() => validate('sample.yml', 'key: [\n'));
    assert.throws(() => validate('sample.yaml', 'key: one\nkey: two\n'));
});
