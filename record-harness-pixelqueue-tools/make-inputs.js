const fs = require('fs');
const path = require('path');
const out = path.join(__dirname, '..', 'record-harness-pixelqueue', 'inputs.jsonl');
const cases = [];
const add = (name, ops) => cases.push({ name, ops });
const p = (x, y, col, extra = {}) => Object.assign({ data: { x, y, col, side: 1 }, speed: 16, resolve: false }, extra);

add('presets', [{ op: 'presets' }]);
add('add-read-clear', [
  { op: 'add', p: p(1, 2, 5) },
  { op: 'add', p: p(3, 4, 7, { data: { x: 3, y: 4, col: 7, side: 0 } }) },
  { op: 'read' },
  { op: 'clear' },
]);
add('dedup-front', [
  { op: 'add', p: p(2, 2, 5) },
  { op: 'add', p: p(2, 2, 9) },
  { op: 'add', p: p(2, 2, 11, { data: { x: 2, y: 2, col: 11, side: 0 } }) },
  { op: 'read' },
]);
add('pause-start', [
  { op: 'add', p: p(1, 1, 5) },
  { op: 'pause' },
  { op: 'add', p: p(2, 2, 6) },
  { op: 'start' },
]);
add('requeue', [
  { op: 'add', p: p(1, 1, 5) },
  { op: 'requeue', qp: p(0, 0, 8) },
  { op: 'requeue', qp: p(1, 1, 9) },
]);
add('configure', [
  { op: 'configure', opts: { dedup: false, brushCycle: false, rateFloor: false, preclaim: false } },
  { op: 'configure', opts: { dedup: true, preclaim: true } },
]);
add('load-data', [
  { op: 'setLoadData', preset: 'SAFE' },
  { op: 'setLoadData', preset: 'FASTEST' },
]);
add('stats', [
  { op: 'add', p: p(1, 1, 5) },
  { op: 'stats' },
]);
add('speed', [
  { op: 'speed', value: 12, autoFix: true, times: 2 },
  { op: 'speed', value: 20, autoFix: false, suppress: true, times: 2 },
]);
add('penalty', [
  { op: 'penalty', ratelimited: true },
  { op: 'penalty', ratelimited: true },
  { op: 'penalty', ratelimited: false },
]);
add('burst', [
  { op: 'record' }, { op: 'record' }, { op: 'record' },
  { op: 'burst' },
]);
add('record-protect', [
  { op: 'record', protect: true },
  { op: 'record', protect: false },
]);
add('place-valid', [
  { op: 'place', pixel: { async: false, x: 2, y: 3, col: 5 } },
]);
add('place-invalid', [
  { op: 'place', pixel: { async: false, x: -1, y: 3, col: 5 } },
  { op: 'place', pixel: { async: false, x: 2, y: 3, col: 999 } },
]);
add('place-preclaim', [
  { op: 'place', pixel: { async: false, x: 2, y: 3, col: 5, protect: true } },
  { op: 'place', pixel: { async: false, x: 2, y: 3, col: 5 } },
]);
add('place-ocean', [
  { op: 'place', pixel: { async: false, x: 4, y: 5, col: 5 }, bot: { pixels: { '4,5': 65535 } } },
]);
add('error-unknown-op', [{ op: 'notAnOp' }]);

const lines = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
fs.writeFileSync(out, lines.join('\n') + '\n');
fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
console.log(`${cases.length} input sequences -> ${out}`);
