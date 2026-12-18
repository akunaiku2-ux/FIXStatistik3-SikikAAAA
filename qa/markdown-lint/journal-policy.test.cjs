'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { isVerbatimPrompt, journalChange, newJournalFindings } = require('./journal-policy.cjs');

test('recognizes only the three verbatim agent prompts', () => {
    assert.equal(isVerbatimPrompt('docs/agents/core/MASTER_PROMPT.md'), true);
    assert.equal(isVerbatimPrompt('docs/agents/app/MASTER_PROMPT.md'), true);
    assert.equal(isVerbatimPrompt('docs/agents/platform/MASTER_PROMPT.md'), true);
    assert.equal(isVerbatimPrompt('docs/agents/platform/other.md'), false);
});

test('accepts an append while protecting historical bytes', () => {
    const base = '# Journal\n\nOld entry\n';
    assert.deepEqual(journalChange(base, base + '\nNew entry\n'), { oldLines: 3 });
    assert.throws(() => journalChange(base, '# Journal\n\nChanged entry\n'));
    assert.throws(() => journalChange(base, '# Journal\n'));
    assert.throws(() => journalChange('# Journal', '# Journal extra\n'));
});

test('reports findings on new lines but not immutable history', () => {
    const findings = [{ lineNumber: 2 }, { lineNumber: 4 }, { lineNumber: 5 }];
    assert.deepEqual(newJournalFindings(findings, 3), findings.slice(1));
    assert.deepEqual(newJournalFindings(findings, 0), findings);
});
