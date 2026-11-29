const fs = require('fs');
process.env.RUST_ANYTHING_SEED = process.env.RUST_ANYTHING_SEED || '1';
const native = require('../packet-flow/index.cjs');
const shim = require('../record-harness-packetflow');
const lines = fs.readFileSync('../packet-flow/cases.jsonl', 'utf8').trim().split(/\r?\n/).filter(Boolean);
const names = fs.readFileSync('../record-harness-packetflow/inputs.jsonl.names', 'utf8').trim().split(/\r?\n/);
const idxs = process.argv.slice(2).map((x) => Number(x) - 1);
function walk(u, v, path, out) {
  if (typeof u !== typeof v || u === null || v === null) {
    if (JSON.stringify(u) !== JSON.stringify(v)) out.push(`${path}: ${JSON.stringify(u)} != ${JSON.stringify(v)}`);
    return;
  }
  if (typeof u === 'object') {
    for (const k of new Set([...Object.keys(u), ...Object.keys(v)])) walk(u[k], v[k], `${path}.${k}`, out);
    return;
  }
  if (u !== v) out.push(`${path}: ${u} != ${v}`);
}
(async () => {
  let bad = 0;
  for (let idx = 0; idx < lines.length; idx++) {
    if (idxs.length && !idxs.includes(idx)) continue;
    const c = JSON.parse(lines[idx]);
    let expected = c.ok;
    let got;
    try { got = await native.runOps(JSON.parse(JSON.stringify(c.args[0]))); }
    catch (e) { got = { error: e.message }; }
    const diffs = [];
    walk(expected, got, '$', diffs);
    if (diffs.length) {
      bad++;
      console.log(`CASE ${idx + 1} ${names[idx] || ''}`);
      for (const d of diffs.slice(0, 8)) console.log('  ' + d.slice(0, 400));
    }
  }
  console.log(`${lines.length - bad}/${lines.length} match`);
  process.exit(0);
})();

