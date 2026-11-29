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
add('loop-empty', [
  { op: 'loop', start: true },
  { op: 'step', n: 4 },
]);
add('loop-with-pixels', [
  { op: 'add', p: p(1, 1, 5) },
  { op: 'add', p: p(2, 2, 6) },
  { op: 'loop', start: true },
  { op: 'step', n: 8 },
]);
add('through-skip-ahead', [
  { op: 'add', p: p(1, 1, 5) },
  { op: 'add', p: p(2, 2, 6) },
  { op: 'add', p: p(3, 3, 7) },
  { op: 'through' },
  { op: 'step', n: 6 },
  { op: 'bot', bot: { pixels: { '1,1': 5, '2,2': 6, '3,3': 7 } } },
  { op: 'through' },
  { op: 'step', n: 6 },
]);
add('through-lag', [
  { op: 'add', p: p(1, 1, 5) },
  { op: 'bot', bot: { timeSinceConfirm: 5000 } },
  { op: 'tick', ms: 1000 },
  { op: 'through' },
  { op: 'step', n: 3 },
]);
add('war-skip', [
  { op: 'add', p: p(1, 1, 5, 0) },
  { op: 'add', p: p(2, 2, 6, 0) },
  { op: 'bot', bot: { war: true, warZones: { '1,1': true } } },
  { op: 'through' },
  { op: 'step', n: 6 },
  { op: 'sendWar' },
]);
add('null-retry', [
  { op: 'send', qp: { data: { x: 1, y: 1, col: 5, side: 1 }, speed: 0 } },
  { op: 'bot', bot: { nullPixels: true } },
  { op: 'send', qp: { data: { x: 1, y: 1, col: 5, side: 1 }, speed: 0, _nullRetry: 5 } },
]);
add('verify-fail-retry', [
  { op: 'bot', bot: { connected: false, verifyOk: false } },
  { op: 'send', qp: { data: { x: 1, y: 1, col: 5, side: 1 }, speed: 0 } },
  { op: 'step', n: 3 },
]);
add('front-repair', [
  { op: 'add', p: p(1, 1, 5) },
  { op: 'add', p: p(2, 2, 6, 0) },
  { op: 'step', n: 6 },
]);
add('sort-queue', [
  { op: 'add', p: p(3, 3, 5) },
  { op: 'add', p: p(1, 1, 6) },
  { op: 'add', p: p(2, 2, 7) },
  { op: 'sort' },
]);
add('finish-queue', [
  { op: 'finishQueue' },
  { op: 'loop', start: true },
  { op: 'step', n: 4 },
]);
add('speed-apply', [
  { op: 'applySpeed', qp: { data: { x: 1, y: 1, col: 5, side: 1 } } },
  { op: 'bot', bot: { ratelimited: true } },
  { op: 'applySpeed', qp: { data: { x: 2, y: 2, col: 6, side: 1 } } },
]);
add('timeouts', [
  { op: 'timeout', time: 0 },
  { op: 'timeout', time: 30 },
  { op: 'benchmark' },
]);
add('resolve-callback', [
  { op: 'resolvePixel', oldCol: 3, qp: { data: { x: 1, y: 1, col: 5, side: 1 } } },
]);
add('error-emit', [
  { op: 'bot', bot: { emitError: 'emit failed' } },
  { op: 'send', qp: { data: { x: 1, y: 1, col: 5, side: 1 }, speed: 0 } },
]);

add('through-one', [
  { op: 'add', p: p(2, 3, 5) },
  { op: 'through' },
]);
add('through-protect', [
  { op: 'add', p: p(4, 5, 7, 0) },
  { op: 'through' },
]);
add('send-one', [{ op: 'send', qp: { data: { x: 3, y: 4, col: 6, side: 1 }, speed: 0 } }]);
add('send-brush', [{ op: 'send', qp: { data: { x: 3, y: 4, col: 6, brush: 2, protect: true, side: 1 }, speed: 0 } }]);
add('sort-many', [
  { op: 'add', p: p(5, 5, 5) },
  { op: 'add', p: p(2, 2, 6) },
  { op: 'add', p: p(8, 1, 7) },
  { op: 'add', p: p(1, 9, 8) },
  { op: 'sort' },
]);
add('apply-special', [
  { op: 'applySpeed', qp: { data: { x: 1, y: 1, col: 5, side: 1 } }, special: { amount: 20, time: 1000, start: 1700000000000 } },
]);

const lines = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
fs.writeFileSync(out, lines.join('\n') + '\n');
fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
console.log(`${cases.length} input sequences -> ${out}`);


