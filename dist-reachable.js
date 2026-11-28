const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..', 'pxpbot', 'resources', 'app', 'dist');

function resolve(from, spec) {
  if (!spec.startsWith('.')) return null;
  const base = path.resolve(path.dirname(from), spec);
  for (const candidate of [base, base + '.js', path.join(base, 'index.js')]) {
    if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) return candidate;
  }
  return null;
}

function walk(file, seen) {
  if (seen.has(file)) return;
  seen.add(file);
  const text = fs.readFileSync(file, 'utf8');
  for (const m of text.matchAll(/require\(["']([^"']+)["']\)/g)) {
    const next = resolve(file, m[1]);
    if (next) walk(next, seen);
  }
}

for (const entry of ['electron/electron.js', 'PPScript.js']) {
  const seen = new Set();
  walk(path.join(root, entry), seen);
  let lines = 0;
  let bytes = 0;
  for (const file of seen) {
    const text = fs.readFileSync(file, 'utf8');
    lines += text.split(/\r?\n/).length;
    bytes += Buffer.byteLength(text);
  }
  console.log(entry, { files: seen.size, lines, bytes });
}
