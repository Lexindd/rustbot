// Estimates how much of the compiled output is TypeScript helper boilerplate.
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..', 'pxpbot', 'resources', 'app', 'dist');
let total = 0;
let prelude = 0;
let metadata = 0;
let files = 0;

function walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!entry.name.startsWith('.yedek')) walk(full);
    } else if (entry.name.endsWith('.js')) {
      const text = fs.readFileSync(full, 'utf8');
      const lines = text.split(/\r?\n/).length;
      total += lines;
      files += 1;
      const marker = text.indexOf('Object.defineProperty(exports, "__esModule"');
      if (marker >= 0) prelude += text.slice(0, marker).split(/\r?\n/).length;
      metadata += (text.match(/__metadata\(/g) || []).length;
    }
  }
}

walk(root);
console.log({ files, total, prelude, metadataCalls: metadata, logicApprox: total - prelude });
