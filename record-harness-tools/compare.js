// Compares the original native module (through the characterization harness) with the ported
// crate on the same recorded operation sequences.
const fs = require('fs');
const path = require('path');

const harness = require('../record-harness/index.js');
const ported = require('../pixelbot-core/index.cjs');

const file = path.join(__dirname, '..', 'record-harness', 'inputs.jsonl');
const cases = fs
  .readFileSync(file, 'utf8')
  .trim()
  .split(/\r?\n/)
  .map((line) => JSON.parse(line));

function run(fn, ops) {
  try {
    return { ok: JSON.stringify(fn(ops)) };
  } catch (e) {
    return { error: String(e && e.message) };
  }
}

let same = 0;
let different = 0;
for (let i = 0; i < cases.length; i += 1) {
  const ops = cases[i].args[0];
  const a = run((x) => harness.runOps(x), ops);
  const b = run((x) => ported.runOps(x), ops);
  const equal =
    ('ok' in a && 'ok' in b && a.ok === b.ok) || ('error' in a && 'error' in b);
  if (equal) {
    same += 1;
  } else {
    different += 1;
    console.log(`case ${i} differs`);
    console.log('  original:', JSON.stringify(a));
    console.log('  ported  :', JSON.stringify(b));
  }
}
console.log(`${same}/${cases.length} cases agree; ${different} differ`);
