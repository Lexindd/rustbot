// Generates characterization inputs for rust/util-data.
// Output: rust/record-harness-data/inputs.jsonl (one runOps sequence per line).
// No file under rust/util-data/cases.jsonl is written or edited here.
const fs = require('fs');
const path = require('path');

const out = path.join(__dirname, '..', 'record-harness-data', 'inputs.jsonl');
const cases = [];

function add(name, ops) {
  cases.push({ name, ops });
}

function pixels(w, h, colorFn) {
  const grid = [];
  for (let x = 0; x < w; x++) {
    grid[x] = [];
    for (let y = 0; y < h; y++) grid[x][y] = colorFn ? colorFn(x, y) : 0;
  }
  return { width: w, height: h, pixels: grid };
}

function stats(overrides = {}) {
  const s = {
    pixels: {
      placing: { placed: 0, attempted: 0, failed: 0, first_time: -1, per_second: -1, continuous_per_second: -1, last_pos: [-1, -1], ping: -1 },
      protection: { protected: 0, repaired: 0, last_repair: -1 },
      colors: {},
    },
    images: { drawing: 0, finished: 0 },
    text: { drawing: 0, finished: 0 },
    animations: { playing: 0, finished: 0 },
    lines: { drawing: 0, finished: 0 },
    session: { time: -1, errors: 0, beginTime: -1 },
    socket: { sent: 0, received: 0 },
  };
  Object.assign(s.pixels.placing, overrides.placing || {});
  Object.assign(s.pixels.protection, overrides.protection || {});
  Object.assign(s.images, overrides.images || {});
  Object.assign(s.text, overrides.text || {});
  Object.assign(s.animations, overrides.animations || {});
  Object.assign(s.lines, overrides.lines || {});
  Object.assign(s.session, overrides.session || {});
  Object.assign(s.socket, overrides.socket || {});
  return s;
}

function bot(s, extra) {
  return Object.assign({ stats: s || stats({}), lagAmount: 12.5 }, extra || {});
}

function lineOp(statList, s, extra, options, locale) {
  return {
    op: 'statLine',
    bot: bot(s, extra),
    options: Object.assign({ stats: statList }, options || {}),
    locale,
  };
}

// --- enums and error messages ------------------------------------------------
add('color-enum', [
  { op: 'enum', mod: 'Color', key: 'WHITE' },
  { op: 'enum', mod: 'Color', key: 'BLACK' },
  { op: 'enum', mod: 'Color', key: 'OCEAN' },
  { op: 'enum', mod: 'Color', key: 'A_BIT_LIGHT_GRAY' },
  { op: 'enum', mod: 'Color', key: 'WHAT_THE_FUCK_DARKER_PURPLE' },
  { op: 'enumRev', mod: 'Color', value: 0 },
  { op: 'enumRev', mod: 'Color', value: 65535 },
  { op: 'enumRev', mod: 'Color', value: 60 },
  { op: 'enumRev', mod: 'Color', value: 123 },
  { op: 'enumRev', mod: 'Color', value: -1 },
  { op: 'enumKeys', mod: 'Color' },
]);
add('data-enums', [
  { op: 'enum', mod: 'BoardTemplate', key: 'BLANK' },
  { op: 'enum', mod: 'BoardTemplate', key: 'RUSSIA' },
  { op: 'enumRev', mod: 'BoardTemplate', value: 6 },
  { op: 'enum', mod: 'BrushTypes', key: 'FILL' },
  { op: 'enumRev', mod: 'BrushTypes', value: 4 },
  { op: 'enum', mod: 'QueueSide', key: 'FRONT' },
  { op: 'enumRev', mod: 'QueueSide', value: 1 },
  { op: 'enumKeys', mod: 'BoardTemplate' },
  { op: 'enumKeys', mod: 'BrushTypes' },
  { op: 'enumKeys', mod: 'QueueSide' },
]);
add('error-enums', [
  { op: 'enum', mod: 'PPError', key: 'RELOAD_PAGE' },
  { op: 'enum', mod: 'PPError', key: 'INVALID_AUTH' },
  { op: 'enum', mod: 'PPError', key: 'RATELIMITED' },
  { op: 'enumRev', mod: 'PPError', value: 37 },
  { op: 'enumRev', mod: 'PPError', value: 38 },
  { op: 'enumRev', mod: 'PPError', value: 48 },
  { op: 'enumRev', mod: 'PPError', value: 51 },
  { op: 'enumKeys', mod: 'PPError' },
  { op: 'enumKeys', mod: 'StatType' },
]);
add('error-messages', [
  { op: 'errorMessage', code: 0 },
  { op: 'errorMessage', code: 3 },
  { op: 'errorMessage', code: 11 },
  { op: 'errorMessage', code: 37 },
  { op: 'errorMessage', code: 38 },
  { op: 'errorMessage', code: 39 },
  { op: 'errorMessage', code: 40 },
  { op: 'errorMessage', code: 42 },
  { op: 'errorMessage', code: 47 },
  { op: 'errorMessage', code: 48 },
  { op: 'errorMessage', code: 49 },
  { op: 'errorMessage', code: 51 },
  { op: 'errorMessage', code: 52 },
  { op: 'errorMessage', code: -1 },
  { op: 'errorMessageKeys' },
]);

// --- statistics --------------------------------------------------------------
add('default-statistics', [{ op: 'defaultStatistics' }]);
add('stat-resolvers', [
  lineOp([0, 1, 2, 3, 6, 10, 11, 12, 13, 14, 15, 16, 17], stats({ session: { time: 4321, errors: 3 } }), {
    pixelQueue: { _drawCurrentBarrier: 1, _protectCurrentBarrier: 2, _drawSustainingLoad: 7, _protectSustainingLoad: 8 },
    loadData: { barriers: [10, 20, 30], reset: 99, increases: [100, 200, 300] },
  }),
]);
add('stat-time-locale', [
  lineOp([0], stats({ session: { time: 0 } }), {}, {}, 'tr-TR'),
  lineOp([0], stats({ session: { time: 999 } }), {}, {}, 'tr-TR'),
  lineOp([0], stats({ session: { time: 1000 } }), {}, {}, 'tr-TR'),
  lineOp([0], stats({ session: { time: 1234567 } }), {}, {}, 'tr-TR'),
  lineOp([0], stats({ session: { time: 1234567 } }), {}, {}, 'en-US'),
  lineOp([0], stats({ session: { time: -1 } }), {}, {}, null),
]);
add('stat-numbers', [
  lineOp([4, 5, 6], stats({ placing: { per_second: 1.234, continuous_per_second: 2.5, ping: 0.005 } })),
  lineOp([4, 5, 6], stats({ placing: { per_second: -1, continuous_per_second: 0, ping: 1e21 } })),
  lineOp([7], stats({}), { lagAmount: -3.5 }),
  lineOp([8], stats({}), {
    pixelQueue: { _drawCurrentBarrier: 0, _protectCurrentBarrier: 0, _drawSustainingLoad: 1, _protectSustainingLoad: 2 },
    loadData: { barriers: [], reset: 40, increases: [5] },
  }),
  lineOp([9], stats({}), {
    pixelQueue: { _drawCurrentBarrier: 0, _protectCurrentBarrier: 0 },
    loadData: { increases: [5, 6] },
  }),
]);
add('stat-options', [
  lineOp([1, 2], stats({ placing: { placed: 5, attempted: 7 } }), {}, { delimiter: ' + ', mode: 'log' }),
  lineOp([1], stats({ placing: { placed: 5 } }), {}, { interval: 0 }),
]);
add('stat-error', [{ op: 'statLine', bot: bot(stats()), options: { stats: [99] } }]);

// --- base modes --------------------------------------------------------------
const gridA = pixels(4, 3, (x, y) => (x + 2 * y) % 4);
const small = pixels(1, 1, () => 7);
const empty = pixels(0, 0, () => 0);
const tall = pixels(2, 5, (x, y) => x + y);
// HAMILTONIAN_SNAKE loops forever on 0x0 and throws on odd dimensions;
// it gets its own even-size cases below instead of the grouped sequences.
const bases = [
  'ROWS', 'COLUMNS', 'DIAGONAL_TL', 'DIAGONAL_TR', 'SQUARE_SPIRAL',
  'CIRCLE_SPIRAL', 'SQUARE_RINGS', 'HILBERT',
  'HUMAN', 'FIBONACCI', 'SPARSE_GRID', 'DOODLE', 'HUMAN_DOODLE',
  'MANDELBROT', 'SIERPINSKI_TRIANGLE', 'KALEIDOSCOPE', 'MULTIRAY',
  'STRAIGHT_RAYS', 'GG_TEXT', 'RANDOM',
];
add('base-empty', bases.map((name) => ({ op: 'base', name, pixels: empty })));
add('base-small', bases.map((name) => ({ op: 'base', name, pixels: small })));
add('base-grid-a', bases.map((name) => ({ op: 'base', name, pixels: gridA })));
add('hamiltonian', [
  { op: 'base', name: 'HAMILTONIAN_SNAKE', pixels: pixels(2, 2) },
  { op: 'base', name: 'HAMILTONIAN_SNAKE', pixels: pixels(4, 2) },
]);
add('hamiltonian-odd-error', [
  { op: 'base', name: 'HAMILTONIAN_SNAKE', pixels: pixels(3, 2) },
]);
add('base-tall', ['ROWS', 'COLUMNS', 'DIAGONAL_TL', 'DIAGONAL_TR', 'SQUARE_SPIRAL', 'SQUARE_RINGS', 'HILBERT', 'RANDOM'].map((name) => ({ op: 'base', name, pixels: tall })));
add('mode-constants', [{ op: 'modeConstants' }]);

// --- configs -----------------------------------------------------------------
function cfg(name, opts) {
  return { name, opts: opts || {} };
}
const configCases = [
  ['REVERSE', {}],
  ['CHECKERED', {}],
  ['CHECKERED_3PX', {}],
  ['SNAKE', {}],
  ['ANGLE_CW', {}],
  ['ANGLE_CCW', {}],
  ['CENTRAL_SORT', {}, 'hypot'],
  ['CENTRAL_SORT', { center: [1, 1] }, 'hypot'],
  ['DIAMOND_SORT', {}],
  ['DIAMOND_SORT', { center: [3, 2] }],
  ['REVERSE_ROWS', {}],
  ['OFFSET', {}],
  ['OFFSET', { amount: 2 }],
  ['OFFSET', { amount: -5 }],
  ['OFFSET', { percent: 50 }],
  ['SPLICE', {}],
  ['SPLICE', { start: 1, amount: 2, remove: true }],
  ['SPLICE', { start: 1, end: 5, remove: false }],
  ['SHUFFLE_ROWS', {}],
  ['SHUFFLE_COLUMNS', {}],
  ['MIRROR', {}],
  ['MIRROR', { verticalMirror: true }],
  ['STEP', {}],
  ['STEP', { every: 3 }],
  ['STEP', { every: 2, remove: false }],
  ['SORT_BY_COLOR', {}],
  ['ROTATE', {}],
  ['ROTATE', { degrees: 45 }],
  ['ROTATE', { radians: 1, center: [2, 1] }],
];
for (const [name, opts, hypot] of configCases) {
  add(`config-${name}-${JSON.stringify(opts)}`, [
    { op: 'config', name, coords: [[0, 0], [1, 0], [2, 0], [0, 1], [1, 1], [2, 1], [0, 2], [1, 2], [2, 2]], pixels: pixels(3, 3, (x, y) => (x * 3 + y) % 5), opts, hypot },
  ]);
}
add('config-error', [
  { op: 'config', name: 'OFFSET', coords: [[0, 0], [1, 0]], pixels: pixels(2, 1), opts: { percent: 101 } },
]);

// --- composed sorts ----------------------------------------------------------
add('sort-basic', [
  { op: 'sort', base: 'ROWS', configs: [cfg('REVERSE')], pixels: gridA },
  { op: 'sort', base: 'ROWS', configs: [cfg('CHECKERED')], pixels: gridA },
  { op: 'sort', base: 'ROWS', configs: [cfg('SNAKE')], pixels: gridA },
  { op: 'sort', base: 'ROWS', configs: [cfg('CENTRAL_SORT')], pixels: gridA },
  { op: 'of', base: 'ROWS', configs: [cfg('CENTRAL_SORT'), cfg('REVERSE')], pixels: gridA },
]);
add('sort-random', [
  { op: 'sort', base: 'RANDOM', configs: [], pixels: gridA },
  { op: 'sort', base: 'RANDOM', configs: [cfg('CENTRAL_SORT')], pixels: gridA },
  { op: 'sort', base: 'ROWS', configs: [cfg('SHUFFLE_ROWS')], pixels: gridA },
  { op: 'sort', base: 'ROWS', configs: [cfg('SHUFFLE_COLUMNS')], pixels: gridA },
]);
add('sort-chain-rotate-error', [{ op: 'sort', base: 'COLUMNS', configs: [cfg('ROTATE', { degrees: 90 }), cfg('REVERSE_ROWS')], pixels: gridA }]);
add('sort-chain-hilbert', [{ op: 'sort', base: 'HILBERT', configs: [cfg('SORT_BY_COLOR')], pixels: gridA }]);
add('sort-chain-step', [{ op: 'sort', base: 'ROWS', configs: [cfg('STEP', { every: 2 }), cfg('MIRROR', { verticalMirror: true }), cfg('SPLICE', { start: 1, end: 3, remove: false })], pixels: gridA }]);
add('op-errors', [
  { op: 'base', name: 'NO_SUCH_MODE', pixels: gridA },
]);
add('unknown-op', [{ op: 'notAnOp' }]);

// --- ADR-027 cases: the three ADR-026 deviations that had a recorded outcome.
const px6 = pixels(6, 4, () => 0);
add('fibonacci-center', [
  { op: 'base', name: 'FIBONACCI', pixels: px6 },
  { op: 'base', name: 'FIBONACCI', pixels: px6, opts: { center: [5, 3] } },
  { op: 'base', name: 'FIBONACCI', pixels: px6 },
]);
add('rotate-key-order', [
  { op: 'config', name: 'ROTATE', coords: [[0, 0], [2, 0], [0, 2]], pixels: { width: 4, height: 4 }, opts: { radians: 1, degrees: 45 } },
  { op: 'config', name: 'ROTATE', coords: [[0, 0], [2, 0], [0, 2]], pixels: { width: 4, height: 4 }, opts: { degrees: 45, radians: 1 } },
]);
add('sort-by-color-missing-row', [
  { op: 'config', name: 'SORT_BY_COLOR', coords: [[0, 0], [1, 1]], pixels: { width: 2, height: 2, pixels: [] } },
]);

const lines = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops], name: c.name }));
// `record --inputs` expects {"fn","args"}; the name is kept in a sidecar file.
const plain = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
fs.writeFileSync(out, plain.join('\n') + '\n');
fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
console.log(`${cases.length} input sequences -> ${out}`);
