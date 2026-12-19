'use strict';

const { createHash } = require('node:crypto');

const VERBATIM_PROMPT = /^docs\/agents\/(core|app|platform)\/MASTER_PROMPT\.md$/;
const VERBATIM_CHARTER = 'docs/CHARTER.md';

function isVerbatimPrompt(path) {
    return VERBATIM_PROMPT.test(path);
}

function isVerbatimDocument(path) {
    return isVerbatimPrompt(path) || path === VERBATIM_CHARTER;
}

function journalChange(base, current) {
    if (!current.startsWith(base)) {
        throw new Error('journal history was edited or deleted; only append is allowed');
    }
    if (current !== base && base && !base.endsWith('\n')) {
        throw new Error('cannot append to an unterminated historical line');
    }
    return { oldLines: base ? base.split('\n').length - Number(base.endsWith('\n')) : 0 };
}

function selectCheckpoint(base, current, checkpoint) {
    journalChange(base, current);
    if (Buffer.byteLength(base, 'utf8') >= checkpoint.bytes) return base;
    const prefixBytes = Buffer.from(current, 'utf8').subarray(0, checkpoint.bytes);
    const digest = createHash('sha256').update(prefixBytes).digest('hex');
    if (prefixBytes.length !== checkpoint.bytes || digest !== checkpoint.sha256) {
        // A trusted base that is already a prefix is sufficient evidence; the
        // snapshot only extends that baseline when its exact bytes are present.
        return base;
    }
    const prefix = prefixBytes.toString('utf8');
    journalChange(base, prefix);
    return prefix;
}

function newJournalFindings(findings, oldLines) {
    return findings.filter(finding => finding.lineNumber > oldLines);
}

module.exports = { isVerbatimDocument, isVerbatimPrompt, journalChange, newJournalFindings, selectCheckpoint };
