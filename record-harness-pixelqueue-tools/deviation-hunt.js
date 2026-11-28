const shim = require('../record-harness-pixelqueue');
const native = require('../pixel-queue/pixel_queue_rs.node');
const p = (x, y, col, side = 1) => ({ data: { x, y, col, side }, speed: 16, resolve: false });
const probes = [
  ['invalid-add', [{ op: 'add', p: p(-1, 2, 5) }, { op: 'add', p: { data: { x: 1, y: 2, col: 999 } } }]],
  ['dedup-off', [{ op: 'configure', opts: { dedup: false } }, { op: 'add', p: p(1, 1, 5) }, { op: 'add', p: p(1, 1, 9) }]],
  ['front-paused', [{ op: 'pause' }, { op: 'add', p: p(1, 1, 5, 0) }, { op: 'add', p: p(2, 2, 6) }, { op: 'start' }]],
  ['requeue-duplicate', [{ op: 'add', p: p(1, 1, 5) }, { op: 'requeue', qp: p(1, 1, 9) }, { op: 'stats' }]],
  ['speed-rate-minus-one', [{ op: 'speed', value: 12, times: 2, bot: { rate: -1 } }]],
  ['speed-under-rate', [{ op: 'speed', value: 5, times: 1 }]],
  ['penalty-strikes', [{ op: 'penalty', ratelimited: true }, { op: 'penalty', ratelimited: true }, { op: 'penalty', ratelimited: false }]],
  ['burst-many', [{ op: 'record' }, { op: 'record' }, { op: 'record' }, { op: 'burst' }]],
  ['place-same-color', [{ op: 'place', pixel: { async: false, x: 1, y: 1, col: 5 }, bot: { pixels: { '1,1': 5 } } }]],
  ['place-after-add', [{ op: 'add', p: p(1, 1, 5) }, { op: 'place', pixel: { async: false, x: 1, y: 1, col: 5 } }]],
  ['clear-after-pause', [{ op: 'add', p: p(1, 1, 5) }, { op: 'pause' }, { op: 'clear' }, { op: 'start' }]],
  ['stats-after-record', [{ op: 'record' }, { op: 'stats' }]],
];

const norm = (v) => (v && typeof v === 'object' && 'error' in v
  ? 'ERROR'
  : JSON.stringify(v, (key, value) => (typeof value === 'bigint' ? { $bigint: value.toString() } : value)));
(async () => {
  let bad = 0;
  for (const [name, ops] of probes) {
    let a;
    let b;
    try { a = norm(await shim.runOps(JSON.parse(JSON.stringify(ops)))); } catch (e) { a = 'ERROR: ' + e.message; }
    try { b = norm(JSON.parse(await native.runOps(JSON.stringify(ops)))); } catch (e) { b = 'ERROR: ' + e.message; }
    if (a !== b) {
      bad += 1;
      const cut = (x) => (x.length > 800 ? `${x.slice(0, 800)}…` : x);
      console.log(`DIFF ${name}\n  original: ${cut(a)}\n  port    : ${cut(b)}`);
    }
  }
  console.log(`${probes.length - bad}/${probes.length} probes agree`);
})();
