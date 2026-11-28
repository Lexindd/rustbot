// Inventory of the compiled app under pxpbot/resources/app/dist.
// Reports size, line counts and readability/minification signals per file.
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..', 'pxpbot', 'resources', 'app', 'dist');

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

const rows = [];
for (const file of walk(root)) {
  const text = fs.readFileSync(file, 'utf8');
  const lines = text.split(/\r?\n/);
  const nonEmpty = lines.filter((l) => l.trim().length > 0);
  const lengths = nonEmpty.map((l) => l.length);
  const maxLine = lengths.length ? Math.max(...lengths) : 0;
  const avgLine = lengths.length ? Math.round(lengths.reduce((a, b) => a + b, 0) / lengths.length) : 0;
  const comments = lines.filter((l) => /^\s*(\/\/|\/\*|\*)/.test(l)).length;
  const indented = lines.filter((l) => /^\s{2,}/.test(l)).length;
  const obfuscation = (text.match(/_0x[0-9a-f]+/gi) || []).length;
  const hexEscapes = (text.match(/\\x[0-9a-f]{2}/gi) || []).length;
  const stringArray = (text.match(/\[\s*["'][^"']{4,}["']\s*,\s*["']/g) || []).length;
  rows.push({
    file: path.relative(root, file).replace(/\\/g, '/'),
    bytes: Buffer.byteLength(text),
    lines: lines.length,
    nonEmpty: nonEmpty.length,
    avgLine,
    maxLine,
    comments,
    indented,
    obfuscation,
    hexEscapes,
    stringArray,
    minified: avgLine > 200 || (lines.length < 5 && text.length > 2000),
  });
}

rows.sort((a, b) => a.file.localeCompare(b.file));
const total = rows.reduce(
  (acc, r) => {
    acc.bytes += r.bytes;
    acc.lines += r.lines;
    return acc;
  },
  { bytes: 0, lines: 0 },
);

const out = [];
out.push('# dist inventory');
out.push('');
out.push('Compiled JavaScript under `pxpbot/resources/app/dist`, excluding `.yedek-*` backups, logs and images.');
out.push('');
out.push('| File | Bytes | Lines | Avg line | Max line | Comments | Obfuscation | Minified |');
out.push('| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |');
for (const r of rows) {
  out.push(
    `| \`${r.file}\` | ${r.bytes} | ${r.lines} | ${r.avgLine} | ${r.maxLine} | ${r.comments} | ${r.obfuscation + r.hexEscapes + r.stringArray} | ${r.minified ? 'yes' : 'no'} |`,
  );
}
out.push(`| **total** | ${total.bytes} | ${total.lines} | | | | | |`);

const folders = new Map();
for (const r of rows) {
  const dir = r.file.includes('/') ? r.file.slice(0, r.file.lastIndexOf('/')) : '.';
  const acc = folders.get(dir) || { bytes: 0, lines: 0, files: 0 };
  acc.bytes += r.bytes;
  acc.lines += r.lines;
  acc.files += 1;
  folders.set(dir, acc);
}
out.push('');
out.push('## By folder');
out.push('');
out.push('| Folder | Files | Bytes | Lines |');
out.push('| --- | ---: | ---: | ---: |');
for (const [dir, acc] of [...folders.entries()].sort((a, b) => b[1].bytes - a[1].bytes)) {
  out.push(`| \`${dir}\` | ${acc.files} | ${acc.bytes} | ${acc.lines} |`);
}
out.push('');

fs.writeFileSync(path.join(__dirname, 'dist-inventory.md'), out.join('\n'));
console.log(out.join('\n'));

