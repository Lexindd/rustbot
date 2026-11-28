// Pre-gate deviation hunt for wave (d) part 2.
const shim = require('../record-harness-draw2');
const native = require('../draw-filter/draw_filter_rs.node');
const small = {
  width: 3, height: 2,
  data: [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 204, 204, 204, 255, 12, 34, 56, 255, 1, 2, 3, 0],
};
const transparent = { width: 2, height: 2, data: Array(16).fill(0) };
const one = { width: 1, height: 1, data: [255, 255, 0, 255] };
const probes = [
  ['effects-floats', [{ op: 'effect', effect: 'GREYSCALE', args: [12.5, 200.25, 0, 128] }, { op: 'effect', effect: 'INVERT', args: [-5, 300, 7.5, 0] }]],
  ['closest-ties', [{ op: 'closestColor', args: [128, 128, 128] }, { op: 'closestColor', args: [255, 255, 0] }]],
  ['filter-small-all', [{ op: 'filter', mode: 'STANDARD', effect: 'INVERT', bitmap: small }, { op: 'filter', mode: 'FLOYD_STEINBERG', effect: 'GREYSCALE', bitmap: small }]],
  ['filter-transparent', [{ op: 'filter', mode: 'STANDARD', effect: 'NONE', bitmap: transparent }, { op: 'filter', mode: 'FLOYD_STEINBERG', effect: 'NONE', bitmap: transparent }]],
  ['filter-one', [{ op: 'filter', mode: 'STANDARD', effect: 'NONE', bitmap: one }, { op: 'filter', mode: 'FLOYD_STEINBERG', effect: 'INVERT', bitmap: one }]],
  ['apply-jimp-err', [{ op: 'applyJimp', width: 0, height: 0, mode: 'STANDARD', effect: 'NONE', bitmap: small, err: 'boom' }]],
  ['util-pixels-ragged', [{ op: 'utilPixels', pixels: [[1, 2, 3], [], [4]] }]],
  ['util-pixels-empty', [{ op: 'utilPixels', pixels: [] }]],
  ['util-errors-mixed', [{ op: 'utilErrors', cases: [{ path: 'D:/no/such.png' }, { url: 'x' }, { bytes: [] }, {}] }]],
];

const norm = (v) => (v && typeof v === 'object' && 'error' in v ? 'ERROR' : JSON.stringify(v));
(async () => {
  let bad = 0;
  for (const [name, ops] of probes) {
    let a;
    let b;
    try { a = norm(await shim.runOps(JSON.parse(JSON.stringify(ops)))); } catch (e) { a = 'ERROR'; }
    try { b = norm(JSON.parse(await native.runOps(JSON.stringify(ops)))); } catch (e) { b = 'ERROR'; }
    if (a !== b) {
      bad += 1;
      const cut = (x) => (x.length > 900 ? `${x.slice(0, 900)}…` : x);
      console.log(`DIFF ${name}\n  original: ${cut(a)}\n  port    : ${cut(b)}`);
    }
  }
  console.log(`${probes.length - bad}/${probes.length} probes agree`);
})();
