// Pre-gate deviation hunt for the Canvas port: unrecorded branches compared
// against the compiled JS through the shim vs the Rust .node.
const fs = require('fs');
const path = require('path');
const shim = require('../record-harness-canvas');
const native = require('../util-canvas/canvas_rs.node');
const map = fs.readFileSync(path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', 'util', 'canvas', 'mapdata.bin'));
const spec = (extra = {}) => ({ canvas: Object.assign({ width: 4, height: 3, data: [], boardId: 6, template: 0 }, extra) });
const probes = [
  ['colorMap-rgb', [{ op: 'colorMap', map: 'rgbToColor' }]],
  ['colorMap-rgbInt', [{ op: 'colorMap', map: 'colorToRgbInt' }]],
  ['closest-tie', [{ op: 'getClosestColorId', args: [128, 128, 128] }, { op: 'getColorId', args: [300, -10, 9999] }]],
  ['invalid-colors', [{ op: 'isValidColor', col: 63 }, { op: 'isValidColor', col: 65535 }, { op: 'isValidColor', col: 1.5 }, { op: 'isValidColor', col: undefined }]],
  ['pixel-cache-eviction', (() => {
    const ops = [{ op: 'loadFromCanvasData', ...spec({ width: 40, height: 40, data: [] }), args: [Array(1600).fill(0), 40, 40] }];
    for (let y = 0; y < 30; y++) for (let x = 0; x < 40; x++) ops.push({ op: 'getPixelAt', args: [x, y] });
    return ops;
  })()],
  ['set-headers', [{ op: 'setHeaders', headers: { kind: 'canvas-image', boardId: 6 } }, { op: 'setHeaders', headers: null }]],
  ['varint-real-offsets', [10, 50, 500, 5000].map((off) => ({ op: 'decodeVarInt', bytes: Array.from(map.slice(off, off + 24)), args: [0] }))],
  ['region-slice-1k', [{ op: 'regionData', bytes: Array.from(map.slice(0, 1024)), probes: [[0, 0], [3, 1], [20, 4]] }]],
  ['region-slice-32k', [{ op: 'regionData', bytes: Array.from(map.slice(0, 32768)), probes: [[0, 0], [100, 20], [500, 300]] }]],
  ['ocean-other-probes', [{ op: 'oceanData', probes: [2, 7, 2500, 100000] }]],
  ['ocean-edge', [{ op: 'getDistanceToOcean', ...spec(), args: [2499, 2087] }, { op: 'getDistanceToOcean', ...spec(), args: [2500, 0] }]],
  ['image-transparent-ocean', [{ op: 'createImage', ...spec(), settings: { transparent: true }, bitmap: { width: 3, height: 2, data: Array(24).fill(255) } }]],
  ['image-scale-amount', [{ op: 'createImage', ...spec(), settings: { scale: { amount: 2 } }, bitmap: { width: 2, height: 2, data: Array(16).fill(255) } }]],
  ['image-scale-width', [{ op: 'createImage', ...spec(), settings: { scale: { width: 3, height: 2 } }, bitmap: { width: 2, height: 2, data: Array(16).fill(255) } }]],
  ['get-item-null', [{ op: 'getItemData', id: '1' }]],
  ['state-sequence', [{ op: 'setCanvasState', ...spec(), args: [1] }, { op: 'setCanvasState', ...spec(), args: [2] }, { op: 'setCanvasState', ...spec(), args: [3] }, { op: 'resolve', ...spec() }]],
  ['load-pixels-ocean', [{ op: 'loadFromCanvasData', ...spec(), args: [[65535, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], 4, 3] }, { op: 'loadPixels', args: [[[0, 0, 6]]] }, { op: 'getPixelAt', args: [0, 0] }]],
];

const norm = (v) => {
  if (v && typeof v === 'object' && 'error' in v) return 'ERROR';
  // The bridge turns JS undefined into this marker; raw shim output has the
  // JS value itself, which JSON.stringify renders as null inside arrays.
  return JSON.stringify(v, (key, value) =>
    value && typeof value === 'object' && value.$undefined === true ? null : value);
};
(async () => {
  let bad = 0;
  for (const [name, ops] of probes) {
    let a;
    let b;
    try {
      a = norm(await shim.runOps(JSON.parse(JSON.stringify(ops))));
    } catch (e) {
      a = 'ERROR';
    }
    try {
      b = norm(JSON.parse(await native.runOps(JSON.stringify(ops))));
    } catch (e) {
      b = 'ERROR';
    }
    if (a !== b) {
      bad += 1;
      const cut = (s) => (s.length > 700 ? `${s.slice(0, 700)}…` : s);
      console.log(`DIFF ${name}\n  original: ${cut(a)}\n  port    : ${cut(b)}`);
    }
  }
  console.log(`${probes.length - bad}/${probes.length} probes agree`);
})();
