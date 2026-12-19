'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { newlyIntroduced } = require('./check-markdown.cjs');

function finding(rule, lineNumber, errorContext = '') {
    return {
        ruleNames: [rule],
        ruleDescription: `${rule} finding`,
        lineNumber,
        errorContext,
        errorRange: [],
    };
}

test('baseline findings are retained but do not fail unchanged files', () => {
    const old = finding('MD034', 2, 'bare URL');
    const current = finding('MD034', 8, 'bare URL');
    assert.deepEqual(
        newlyIntroduced('docs/example.md', [current], [old], 'text\n\n\n\n\n\n\nhttps://example.test',
            'title\nhttps://example.test'),
        [],
    );
});

test('new rules and changed finding text are reported', () => {
    const old = finding('MD034', 2, 'old URL');
    const current = [finding('MD013', 3, 'long prose'), finding('MD034', 2, 'new URL')];
    const added = newlyIntroduced('docs/example.md', current, [old],
        'title\nnew text\nlong prose', 'title\nold text');
    assert.deepEqual(added, current);
});

test('duplicate baseline findings are counted rather than broadly suppressed', () => {
    const old = finding('MD034', 2, 'same URL');
    const current = [finding('MD034', 5, 'same URL'), finding('MD034', 8, 'same URL')];
    const added = newlyIntroduced('docs/example.md', current, [old],
        'a\nb\nc\nd\nsame URL\nf\ng\nsame URL', 'a\nsame URL');
    assert.deepEqual(added, [current[1]]);
});
