'use strict';

// Workflow commands parse properties separately from their message body.
function escapeData(value) {
    return String(value).replace(/%/g, '%25').replace(/\r/g, '%0D').replace(/\n/g, '%0A');
}

function errorAnnotation(path, message, line) {
    const file = path === null ? '' : ` file=${escapeData(path).replace(/:/g, '%3A').replace(/,/g, '%2C')}`;
    const position = line === undefined ? '' : `,line=${line}`;
    return `::error${file}${position}::${escapeData(message)}`;
}

module.exports = { errorAnnotation };
