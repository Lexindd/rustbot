// Pre-gate deviation hunt for wave (d) part 3.
const fs = require('fs');
const path = require('path');
const shim = require('../record-harness-draw3');
const native = require('../draw-image/draw_image_rs.node');
const fixtures = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'node_modules', 'gifwrap', 'test', 'fixtures');
const gif = (name) => Array.from(fs.readFileSync(path.join(fixtures, name)));
const pixels = [[5, -5], [null, 8], [20, 7]];
const probes = [
  ['draw-negative-color', [{ op: 'drawImage', image: { x: 2, y: 1, pixels } }]],
  ['draw-protect-off', [{ op: 'drawImage', image: { x: 0, y: 0, pixels, protect: true, fullProtect: false } }]],
  ['draw-empty', [{ op: 'drawImage', image: { x: 0, y: 0, pixels: [] } }]],
  ['gif-two-frame', [{ op: 'gifData', bytes: gif('twoFrameMultiOpaque.gif') }]],
  ['gif-single-trans', [{ op: 'gifData', bytes: gif('singleFrameMultiTrans.gif') }]],
  ['gif-increasing-delay', [{ op: 'gifData', bytes: gif('countIncreasingDelay.gif') }]],
  ['anim-zero-repeat', [{ op: 'animSet', modeKind: 'ROWS', animation: { x: 0, y: 0, frames: [[pixels, 5]], repeat: 0 } }]],
  ['anim-gif-other', [{ op: 'animGif', modeKind: 'ROWS', bytes: gif('twoFrameMultiOpaque.gif'), animation: { x: 0, y: 0, repeat: 1 } }]],
  ['anim-errors', [{ op: 'errors', cases: [{ animation: {} }, { animation: { path: 'x.gif', type: 0 } }] }]],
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
