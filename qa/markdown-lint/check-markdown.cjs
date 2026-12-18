'use strict';

const fs = require('node:fs');
const { execFileSync, spawnSync } = require('node:child_process');
const { isVerbatimPrompt, journalChange, newJournalFindings } = require('./journal-policy.cjs');

const JOURNAL = /^docs\/progress\/(core|app|platform)\/JOURNAL\.md$/;
// This is the last PLATFORM journal snapshot before the policy was introduced.
// It is only relevant until the first policy PR is merged into main.
const PLATFORM_CHECKPOINT = '74fa73a56807f94c7285b09fd9c6d6cfdc6293e4';
const PLATFORM_JOURNAL = 'docs/progress/platform/JOURNAL.md';

function git(...args) {
    return execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

function ancestor(older, newer) {
    return spawnSync('git', ['merge-base', '--is-ancestor', older, newer]).status === 0;
}

function existsAt(ref, path) {
    return spawnSync('git', ['cat-file', '-e', `${ref}:${path}`]).status === 0;
}

function baseRef() {
    const event = JSON.parse(fs.readFileSync(process.env.GITHUB_EVENT_PATH, 'utf8'));
    if (event.pull_request) {
        const checkedHead = git('rev-parse', 'HEAD^2').trim();
        if (checkedHead !== event.pull_request.head.sha) {
            throw new Error('checkout merge does not match pull request head');
        }
        return git('rev-parse', 'HEAD^1').trim();
    }
    const base = event.before;
    if (!base || !/^[0-9a-f]{40}$/.test(base)) throw new Error('missing base commit');
    return base;
}

async function main() {
    const { lint } = await import('markdownlint/sync');
    const base = baseRef();
    const files = git('ls-files', '-z').split('\0').filter(p => p.endsWith('.md'));
    const baseJournals = /^0+$/.test(base) ? [] : git('ls-tree', '-r', '--name-only', '-z', base)
        .split('\0').filter(p => JOURNAL.test(p));
    const journals = [...new Set([...baseJournals, ...files.filter(p => JOURNAL.test(p))])];
    const lines = new Map();
    let failures = 0;
    for (const path of journals) {
        try {
            let before = existsAt(base, path) ? git('show', `${base}:${path}`) : '';
            if (path === PLATFORM_JOURNAL && !ancestor(PLATFORM_CHECKPOINT, base) &&
                ancestor(PLATFORM_CHECKPOINT, 'HEAD')) {
                const checkpoint = git('show', `${PLATFORM_CHECKPOINT}:${path}`);
                journalChange(before, checkpoint);
                before = checkpoint;
            }
            const current = fs.existsSync(path) ? fs.readFileSync(path, 'utf8') : '';
            lines.set(path, journalChange(before, current).oldLines);
        } catch (error) {
            console.error(`::error file=${path}::${error.message.replace(/\r?\n/g, ' ')}`);
            failures++;
        }
    }
    const lintFiles = files.filter(path => !isVerbatimPrompt(path));
    const config = { MD013: { line_length: 80, tables: false, code_blocks: false } };
    const results = lint({ files: lintFiles, config });
    let historical = 0;
    const errors = [];
    const counts = new Map();
    for (const [path, findings] of Object.entries(results)) {
        const reported = JOURNAL.test(path) && lines.has(path)
            ? newJournalFindings(findings, lines.get(path)) : findings;
        historical += findings.length - reported.length;
        for (const finding of reported) {
            const message = `${finding.ruleNames[0]} ${finding.ruleDescription}`;
            errors.push(`::error file=${path},line=${finding.lineNumber}::${message}`);
            const group = `${path} ${finding.ruleNames[0]}`;
            counts.set(group, (counts.get(group) || 0) + 1);
            failures++;
        }
    }
    if (counts.size) {
        const summary = [...counts.entries()].sort().map(([key, count]) => `${key}: ${count}`).join('\n');
        for (let offset = 0; offset < summary.length; offset += 2800) {
            const chunk = summary.slice(offset, offset + 2800)
                .replace(/%/g, '%25').replace(/\r/g, '%0D').replace(/\n/g, '%0A');
            console.error(`::error::${chunk}`);
        }
    }
    for (const error of errors) console.error(error);
    console.log(`Markdown: ${failures} failure(s); ${historical} historical journal findings retained.`);
    return failures ? 1 : 0;
}

main().then(code => { process.exitCode = code; }).catch(error => {
    console.error(`::error::Markdown policy failed: ${error.message}`);
    process.exitCode = 1;
});
