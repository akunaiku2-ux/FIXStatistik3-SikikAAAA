'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { createHash } = require('node:crypto');
const {
    isVerbatimDocument, isVerbatimPrompt, journalChange, newJournalFindings, selectCheckpoint,
} = require('./journal-policy.cjs');

test('recognizes only the three verbatim agent prompts', () => {
    assert.equal(isVerbatimPrompt('docs/agents/core/MASTER_PROMPT.md'), true);
    assert.equal(isVerbatimPrompt('docs/agents/app/MASTER_PROMPT.md'), true);
    assert.equal(isVerbatimPrompt('docs/agents/platform/MASTER_PROMPT.md'), true);
    assert.equal(isVerbatimPrompt('docs/agents/platform/other.md'), false);
});

test('exempts only the byte-verified shared Charter from style lint', () => {
    assert.equal(isVerbatimDocument('docs/CHARTER.md'), true);
    assert.equal(isVerbatimDocument('docs/CHARTER-copy.md'), false);
    assert.equal(isVerbatimDocument('docs/agents/platform/MASTER_PROMPT.md'), true);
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


test('checks the pre-policy checkpoint on PR and squash-merge push', () => {
    const historical = '# Jurnal\n\nTeks lama é\n';
    const digest = createHash('sha256').update(historical).digest('hex');
    const checkpoint = { bytes: Buffer.byteLength(historical), sha256: digest };
    assert.equal(selectCheckpoint('# Jurnal\n', historical + 'Baru\n', checkpoint), historical);
    assert.equal(selectCheckpoint(historical + 'Baru\n', historical + 'Baru\nLanjut\n', checkpoint),
        historical + 'Baru\n');
    assert.equal(selectCheckpoint('# Jurnal\n', '# Jurnal\nEntri baru\n', checkpoint),
        '# Jurnal\n');
    assert.throws(() => selectCheckpoint('# Lain\n', historical + 'Baru\n', checkpoint));
});
