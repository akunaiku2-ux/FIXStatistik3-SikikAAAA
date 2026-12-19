'use strict';

const fs = require('node:fs');
const { errorAnnotation } = require('./annotation.cjs');
const { execFileSync, spawnSync } = require('node:child_process');
const {
    isVerbatimDocument, journalChange, newJournalFindings, selectCheckpoint,
} = require('./journal-policy.cjs');

const JOURNAL = /^docs\/progress\/(core|app|platform)\/JOURNAL\.md$/;
// The byte-for-byte snapshot before policy adoption, independent of Git ancestry.
const PLATFORM_CHECKPOINT = {
    bytes: 31300,
    sha256: 'e99ecaa2e0515d041c34a0627adae11a151727731832759b2c797be9a0526c95',
};
const PLATFORM_JOURNAL = 'docs/progress/platform/JOURNAL.md';
const CONFIG = { MD013: { line_length: 80, tables: false, code_blocks: false } };

function git(...args) {
    return execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
}

function existsAt(ref, path) {
    return spawnSync('git', ['cat-file', '-e', `${ref}:${path}`]).status === 0;
}

function fileListAt(ref) {
    if (/^0+$/.test(ref)) return [];
    return git('ls-tree', '-r', '--name-only', '-z', ref).split('\0').filter(Boolean);
}

function contentAt(ref, path) {
    return existsAt(ref, path) ? git('show', `${ref}:${path}`) : '';
}

function baseRef(event) {
    if (event.pull_request) {
        const expectedBase = event.pull_request.base.sha;
        const expectedHead = event.pull_request.head.sha;
        const actualBase = git('rev-parse', 'HEAD^1').trim();
        const actualHead = git('rev-parse', 'HEAD^2').trim();
        if (actualBase !== expectedBase || actualHead !== expectedHead) {
            throw new Error('checkout merge does not match pull request base and head');
        }
        return actualBase;
    }
    const base = event.before;
    const head = event.after;
    if (!base || !/^[0-9a-f]{40}$/.test(base) || !/^[0-9a-f]{40}$/.test(head)) {
        throw new Error('push event is missing valid before/after commits');
    }
    if (git('rev-parse', 'HEAD').trim() !== head) {
        throw new Error('checkout does not match pushed commit');
    }
    return base;
}

function lineText(source, lineNumber) {
    return source.split(/\r?\n/)[lineNumber - 1] || '';
}

function findingKey(path, finding, source) {
    return JSON.stringify([
        path,
        finding.ruleNames[0],
        finding.ruleDescription,
        lineText(source, finding.lineNumber),
        finding.errorContext || '',
        finding.errorRange || [],
    ]);
}

function newlyIntroduced(path, currentFindings, baseFindings, current, base) {
    const remaining = new Map();
    for (const finding of baseFindings) {
        const key = findingKey(path, finding, base);
        remaining.set(key, (remaining.get(key) || 0) + 1);
    }
    const added = [];
    for (const finding of currentFindings) {
        const key = findingKey(path, finding, current);
        const prior = remaining.get(key) || 0;
        if (prior > 0) remaining.set(key, prior - 1);
        else added.push(finding);
    }
    return added;
}

async function main() {
    const { lint } = await import('markdownlint/sync');
    const eventPath = process.env.GITHUB_EVENT_PATH;
    if (!eventPath) throw new Error('GITHUB_EVENT_PATH is required');
    const event = JSON.parse(fs.readFileSync(eventPath, 'utf8'));
    const base = baseRef(event);
    const currentFiles = git('ls-files', '-z').split('\0').filter(path => path.endsWith('.md'));
    const baseFiles = fileListAt(base).filter(path => path.endsWith('.md'));
    const baseJournals = baseFiles.filter(path => JOURNAL.test(path));
    const journalFiles = [...new Set([
        ...baseJournals,
        ...currentFiles.filter(path => JOURNAL.test(path)),
    ])];
    const journalLines = new Map();
    const baseSources = {};
    const currentSources = {};
    let failures = 0;

    for (const path of baseFiles) {
        if (!isVerbatimDocument(path)) baseSources[path] = contentAt(base, path);
    }
    for (const path of currentFiles) {
        if (!isVerbatimDocument(path)) {
            currentSources[path] = fs.readFileSync(path, 'utf8');
        }
    }

    for (const path of journalFiles) {
        try {
            let before = contentAt(base, path);
            const current = currentSources[path] || '';
            if (path === PLATFORM_JOURNAL) {
                before = selectCheckpoint(before, current, PLATFORM_CHECKPOINT);
                if (baseSources[path] !== undefined) baseSources[path] = before;
            }
            journalLines.set(path, journalChange(before, current).oldLines);
            if (before && baseSources[path] === undefined) baseSources[path] = before;
        } catch (error) {
            console.error(errorAnnotation(path, error.message));
            failures++;
        }
    }

    const baseResults = lint({ strings: baseSources, config: CONFIG });
    const currentResults = lint({ strings: currentSources, config: CONFIG });
    let historical = 0;
    const counts = new Map();

    for (const [path, findings] of Object.entries(currentResults)) {
        const oldFindings = baseResults[path] || [];
        const added = JOURNAL.test(path) && journalLines.has(path)
            ? newJournalFindings(findings, journalLines.get(path))
            : newlyIntroduced(
                path,
                findings,
                oldFindings,
                currentSources[path],
                baseSources[path] || '',
            );
        historical += findings.length - added.length;
        for (const finding of added) {
            const message = `${finding.ruleNames[0]} ${finding.ruleDescription}`;
            console.error(errorAnnotation(path, message, finding.lineNumber));
            const key = `${path} ${finding.ruleNames[0]}`;
            counts.set(key, (counts.get(key) || 0) + 1);
            failures++;
        }
    }

    if (counts.size) {
        const summary = [...counts.entries()].sort()
            .map(([key, count]) => `${key}: ${count}`).join('\n');
        for (let offset = 0; offset < summary.length; offset += 2800) {
            console.error(errorAnnotation(null, summary.slice(offset, offset + 2800)));
        }
    }
    console.log(`Markdown: ${failures} new failure(s); ${historical} baseline findings retained.`);
    return failures ? 1 : 0;
}

if (require.main === module) {
    main().then(code => { process.exitCode = code; }).catch(error => {
        console.error(errorAnnotation(null, `Markdown policy failed: ${error.message}`));
        process.exitCode = 1;
    });
}

module.exports = { findingKey, newlyIntroduced };
