'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { errorAnnotation } = require('./annotation.cjs');

test('escapes untrusted properties and messages in workflow commands', () => {
    const result = errorAnnotation('bad%,file:\n::warning::fake.md', 'error%\r\n::notice::fake', 12);
    assert.equal(result,
        '::error file=bad%25%2Cfile%3A%0A%3A%3Awarning%3A%3Afake.md,line=12' +
        '::error%25%0D%0A::notice::fake');
    assert.equal(result.split('\n').length, 1);
    assert.equal(errorAnnotation('file.json', 'bad JSON'), '::error file=file.json::bad JSON');
    assert.equal(errorAnnotation(null, 'bad\ninput'), '::error::bad%0Ainput');
});
