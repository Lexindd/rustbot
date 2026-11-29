const fs = require('fs');
const wrapper = require('../pixel-queue/index.cjs');
const lines = fs.readFileSync('../pixel-queue/cases.jsonl', 'utf8').trim().split(/\r?\n/).filter(Boolean);
const norm = (v) => {
  if (v === undefined) return { $undefined: true };
  if (typeof v === 'bigint') return { $bigint: String(v) };
  if (Array.isArray(v)) return v.map(norm);
  if (v !== null && typeof v === 'object') {
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]));
  }
  return v;
};
let bad = 0;
(async () => {
  for (let idx = 0; idx < lines.length; idx++) {
    const c = JSON.parse(lines[idx]);
    let got;
    try {
      got = norm(await wrapper.runOps(JSON.parse(JSON.stringify(c.args[0]))));
    } catch (e) {
      console.log(`CASE ${idx + 1} THREW ${String(e.message || e).slice(0, 140)}`);
      bad++;
      continue;
    }
    const walk = (u, v, path, out) => {
      if (out.length > 3) return;
      if (typeof u !== typeof v || u === null || v === null) {
        if (JSON.stringify(u) !== JSON.stringify(v)) out.push(`${path}: ${JSON.stringify(u)} != ${JSON.stringify(v)}`);
        return;
      }
      if (typeof u === 'object') {
        for (const k of new Set([...Object.keys(u), ...Object.keys(v)])) walk(u[k], v[k], `${path}.${k}`, out);
        return;
      }
      if (u !== v) out.push(`${path}: ${u} != ${v}`);
    };
    const diffs = [];
    walk(c.ok || c.error, got, '$', diffs);
    if (diffs.length) {
      bad++;
      console.log(`CASE ${idx + 1}`);
      for (const d of diffs) console.log('  ' + d.slice(0, 300));
    }
  }
  console.log(`${lines.length - bad}/${lines.length} match`);
  process.exit(0);
})();
