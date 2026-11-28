// Lists the public surface and imports of each compiled dist file.
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..', 'pxpbot', 'resources', 'app', 'dist');
const only = process.argv[2];

function walk(dir, out = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name.startsWith('.yedek')) continue;
      walk(full, out);
    } else if (entry.name.endsWith('.js') && !entry.name.includes('.yedek')) {
      out.push(full);
    }
  }
  return out;
}

for (const file of walk(root)) {
  const rel = path.relative(root, file).replace(/\\/g, '/');
  if (only && !rel.includes(only)) continue;
  const text = fs.readFileSync(file, 'utf8');
  const lines = text.split(/\r?\n/);
  const classes = [...text.matchAll(/^\s*(?:export\s+)?class\s+([A-Za-z0-9_$]+)/gm)].map((m) => m[1]);
  const funcs = [...text.matchAll(/^\s*(?:export\s+)?(?:async\s+)?function\s+([A-Za-z0-9_$]+)/gm)].map((m) => m[1]);
  const exports = [...text.matchAll(/exports\.([A-Za-z0-9_$]+)\s*=/g)].map((m) => m[1]);
  const requires = [...text.matchAll(/require\(["']([^"']+)["']\)/g)].map((m) => m[1]);
  const comments = lines
    .filter((l) => /^\s*(\/\/|\*|\/\*)/.test(l))
    .map((l) => l.trim())
    .slice(0, 6);
  console.log(`\n### ${rel}`);
  if (comments.length) console.log('comments:', comments.join(' | '));
  if (classes.length) console.log('classes:', [...new Set(classes)].join(', '));
  if (funcs.length) console.log('functions:', [...new Set(funcs)].join(', '));
  if (exports.length) console.log('exports:', [...new Set(exports)].join(', '));
  if (requires.length) console.log('requires:', [...new Set(requires)].join(', '));
}
