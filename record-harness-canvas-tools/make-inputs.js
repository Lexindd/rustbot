// Characterization inputs for rust/util-canvas (wave c). Includes real
// mapdata.bin slices and real disttoocean.zbin-derived (decompressed) probes.
const fs = require('fs');
const path = require('path');
const canvasDir = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', 'util', 'canvas');
const mapData = fs.readFileSync(path.join(canvasDir, 'mapdata.bin'));
const out = path.join(__dirname, '..', 'record-harness-canvas', 'inputs.jsonl');
const cases = [];
const add = (name, ops) => cases.push({ name, ops });
const spec = (extra = {}) => ({ canvas: Object.assign({ width: 4, height: 3, data: [], boardId: 6, template: 0 }, extra) });

add('color-maps', [
  { op: 'getColorIds' },
  { op: 'isValidColor', col: 0 },
  { op: 'isValidColor', col: 63 },
  { op: 'isValidColor', col: 64 },
  { op: 'isValidColor', col: 65535 },
  { op: 'isValidColor', col: '5' },
  { op: 'isValidColor', col: null },
]);
add('color-lookup', [
  { op: 'getColorId', args: [255, 255, 255] },
  { op: 'getColorId', args: [196, 196, 196] },
  { op: 'getColorId', args: [1, 2, 3] },
  { op: 'getColorId', args: [255, 0, 255] },
  { op: 'getClosestColorId', args: [10, 20, 30] },
  { op: 'getClosestColorId', args: [204, 204, 204] },
  { op: 'getClosestColorId', args: [-5, 300, 7] },
]);
add('random-color', [
  { op: 'getRandomColor' },
  { op: 'getRandomColor' },
  { op: 'getRandomColor' },
]);
add('ndarray', [
  { op: 'createNDArray', ...spec(), args: [3, 2] },
  { op: 'createNDArray', ...spec(), args: [1, 1] },
  { op: 'createNDArray', ...spec(), args: [0, 0] },
]);
add('canvas-load', [
  { op: 'loadFromCanvasData', ...spec(), args: [[0, 5, 11, 20, 1, 2, 3, 4, 65535, 7, 8, 9], 4, 3] },
  { op: 'getPixelAt', ...spec(), args: [0, 0] },
  { op: 'getPixelAt', ...spec({ data: [0] }), args: [3, 2] },
  { op: 'isValidPosition', ...spec(), args: [3, 2] },
  { op: 'isValidPosition', ...spec(), args: [4, 0] },
]);
add('canvas-pixels', [
  { op: 'loadFromCanvasData', ...spec(), args: [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], 4, 3] },
  { op: 'setPixelData', ...spec(), args: [1, 1, 255, 0, 0, 255] },
  { op: 'setPixelData', ...spec(), args: [2, 1, 204, 204, 204, 255] },
  { op: 'setPixelData', ...spec(), args: [0, 0, 1, 2, 3, 0] },
  { op: 'loadPixels', ...spec(), args: [[[1, 1, -100], [2, 2, 3], [0, 0, 65535]]] },
  { op: 'getPixelAt', ...spec(), args: [1, 1] },
]);
add('canvas-state', [
  { op: 'setCanvasState', ...spec(), args: [2] },
  { op: 'setCanvasState', ...spec(), args: [1] },
  { op: 'setCanvasState', ...spec(), args: [3] },
  { op: 'resolve', ...spec() },
]);
add('canvas-packet-flow', [
  { op: 'setCanvasState', ...spec(), args: [1] },
  { op: 'loadCanvasData', ...spec(), args: [[[0, 0, 5], [1, 1, 7]]] },
  { op: 'loadPixelData', ...spec(), args: [[[2, 2, 9]]] },
  { op: 'finishCanvas', ...spec() },
]);
add('image', [
  { op: 'createImage', ...spec(), settings: {}, bitmap: { width: 2, height: 2, data: [255, 255, 255, 255, 196, 196, 196, 255, 204, 204, 204, 255, 1, 2, 3, 255] } },
  { op: 'createImage', ...spec(), settings: { transparent: true, position: { startX: 0, startY: 0, endX: 2, endY: 2 } }, bitmap: { width: 2, height: 2, data: [255, 255, 255, 255, 0, 0, 0, 0, 204, 204, 204, 255, 255, 0, 0, 255] } },
]);
add('decode-varint-real', [
  { op: 'decodeVarInt', bytes: Array.from(mapData.slice(0, 32)), args: [0] },
  { op: 'decodeVarInt', bytes: Array.from(mapData.slice(0, 32)), args: [1] },
  { op: 'decodeVarInt', bytes: Array.from(mapData.slice(0, 32)), args: [2] },
  { op: 'decodeVarInt', bytes: Array.from(mapData.slice(0, 32)), args: [3] },
]);
add('region-data-real-slice', [
  { op: 'regionData', bytes: Array.from(mapData.slice(0, 8192)), probes: [[0, 0], [1, 0], [2, 0], [10, 5], [50, 50]] },
]);
add('region-data-real-full', [
  { op: 'regionData', probes: [[0, 0], [1, 1], [100, 100], [1000, 1000], [2499, 2087]] },
]);
add('ocean-data-decompressed', [
  { op: 'oceanData', probes: [0, 1, 100, 1000, 123456] },
]);
add('distance-to-ocean', [
  { op: 'getDistanceToOcean', ...spec(), args: [0, 0] },
  { op: 'getDistanceToOcean', ...spec(), args: [100, 100] },
  { op: 'getDistanceToOcean', ...spec(), args: [-1, 0] },
]);

add('error-get-item', [{ op: 'getItemData', id: '1' }]);
add('error-region', [{ op: 'region', args: [0, 0] }]);

const plain = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
fs.writeFileSync(out, plain.join('\n') + '\n');
fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
console.log(`${cases.length} input sequences -> ${out} (map slice ${Math.min(8192, mapData.length)} B + full real files via shim)`);
