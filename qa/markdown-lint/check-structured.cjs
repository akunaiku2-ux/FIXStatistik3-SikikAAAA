'use strict';

// Parse tracked YAML and JSON using pinned dependencies, rejecting duplicate YAML keys.
const fs = require('node:fs');
const { errorAnnotation } = require('./annotation.cjs');
const { execFileSync } = require('node:child_process');
const yaml = require('js-yaml');

function validate(path, content) {
    if (path.toLowerCase().endsWith('.json')) {
        JSON.parse(content);
    } else {
        yaml.loadAll(content);
    }
}

function main() {
    const entries = execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8' }).split('\0');
    let failures = 0;
    let checked = 0;
    for (const path of entries.filter(p => /\.(json|ya?ml)$/i.test(p))) {
        try {
            validate(path, fs.readFileSync(path, 'utf8'));
            checked++;
        } catch (error) {
            console.error(errorAnnotation(path, error.message));
            failures++;
        }
    }
    console.log(`Parsed ${checked} YAML/JSON files; ${failures} failure(s).`);
    return failures ? 1 : 0;
}

module.exports = { validate };
if (require.main === module) process.exitCode = main();
