// Reachability from the Electron entry points through relative `require` calls.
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

function walk(file, seen, order) {
  if (seen.has(file)) return;
  seen.add(file);
  order.push(file);
  const text = fs.readFileSync(file, 'utf8');
  for (const m of text.matchAll(/require\(["']([^"']+)["']\)/g)) {
    const next = resolve(file, m[1]);
    if (next) walk(next, seen, order);
  }
}

for (const entry of ['electron/electron.js', 'electron/preload.js', 'PPScript.js']) {
  const seen = new Set();
  const order = [];
  walk(path.join(root, entry), seen, order);
  console.log(`\n## ${entry}: ${seen.size} files`);
  for (const f of order) console.log(path.relative(root, f).replace(/\\/g, '/'));
}

const all = [];
(function walkAll(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!entry.name.startsWith('.yedek')) walkAll(full);
    } else if (entry.name.endsWith('.js') && !entry.name.includes('.yedek')) {
      all.push(full);
    }
  }
})(root);
const seen = new Set();
const order = [];
walk(path.join(root, 'electron/electron.js'), seen, order);
console.log('\n## Not reachable from electron.js');
for (const f of all) {
  if (!seen.has(f)) console.log(path.relative(root, f).replace(/\\/g, '/'));
}
