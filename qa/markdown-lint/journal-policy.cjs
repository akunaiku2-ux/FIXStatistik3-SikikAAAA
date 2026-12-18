'use strict';

const VERBATIM_PROMPT = /^docs\/agents\/(core|app|platform)\/MASTER_PROMPT\.md$/;

function isVerbatimPrompt(path) {
    return VERBATIM_PROMPT.test(path);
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

function newJournalFindings(findings, oldLines) {
    return findings.filter(finding => finding.lineNumber > oldLines);
}

module.exports = { isVerbatimPrompt, journalChange, newJournalFindings };
