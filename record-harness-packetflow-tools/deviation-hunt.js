// Pre-gate deviation hunt for wave g1. Probes are derived from the compiled
// Engine.IO/PXP frame formats, plus deliberately broken/missing/out-of-order
// frames. The clock and random seed are pinned so both runtimes see the same.
process.env.RUST_ANYTHING_NOW_MS = process.env.RUST_ANYTHING_NOW_MS || '1700000000000';
process.env.RUST_ANYTHING_SEED = process.env.RUST_ANYTHING_SEED || '1';
const shim = require('../record-harness-packetflow');
const native = require('../packet-flow/index.cjs');
const auth = { authKey: 'abc12def34', authToken: 'tok-123', authId: 'uid-9' };
const setup = (extra = {}) => Object.assign({ op: 'setup', auth }, extra);
const pxp = (key, value) => '42' + JSON.stringify([key, value]);
const probes = [
  ['handshake-twice', [setup(), { op: 'raw', frame: '0' }, { op: 'raw', frame: '40' }, { op: 'raw', frame: '40' }, { op: 'state' }]],
  ['keepalive-unknown', [setup(), { op: 'raw', frame: '2' }, { op: 'raw', frame: '99' }, { op: 'state' }]],
  ['broken-json-object', [setup(), { op: 'raw', frame: '42{"p":' }, { op: 'state' }]],
  ['broken-json-array', [setup(), { op: 'raw', frame: '42["p",[1,2]' }, { op: 'state' }]],
  ['missing-value', [setup(), { op: 'raw', frame: '42["p"]' }, { op: 'state' }]],
  ['wrong-shape', [setup(), { op: 'raw', frame: '42["p",5]' }, { op: 'state' }]],
  ['unknown-key', [setup(), { op: 'raw', frame: pxp('not.a.packet', { a: 1 }) }, { op: 'state' }]],
  ['out-of-order-pixel', [setup(), { op: 'raw', frame: pxp('p', [[1, 1, 5, 1]]) }, { op: 'raw', frame: pxp('canvas', {}) }, { op: 'state' }]],
  ['duplicate-pixel', [setup(), { op: 'raw', frame: pxp('p', [[2, 2, 6, 1]]) }, { op: 'raw', frame: pxp('p', [[2, 2, 6, 1]]) }, { op: 'state' }]],
  ['error-unknown-code', [setup(), { op: 'raw', frame: pxp('throw.error', 999) }, { op: 'state' }]],
  ['error-no-handling', [setup({ spec: { handleErrors: false } }), { op: 'raw', frame: pxp('throw.error', 0) }, { op: 'state' }]],
  ['rate-non-number', [setup(), { op: 'raw', frame: pxp('rate_change', 'fast') }, { op: 'state' }]],
  ['rate-zero', [setup(), { op: 'raw', frame: pxp('rate_change', 0) }, { op: 'state' }]],
  ['rate-suppressed', [setup({ spec: { suppress: true, checkRate: 5 } }), { op: 'raw', frame: pxp('rate_change', 20) }, { op: 'state' }]],
  ['areas-empty-and-fight', [setup(), { op: 'raw', frame: pxp('areas', []) }, { op: 'raw', frame: pxp('area_fight_end', { id: 'missing' }) }, { op: 'state' }]],
  ['username-nonstring', [setup(), { op: 'raw', frame: pxp('username', 7) }, { op: 'state' }]],
  ['chat-duplicate-three', [setup(), { op: 'raw', frame: pxp('chat.user.message', { createdAt: 1, username: 'x', message: 'm' }) }, { op: 'raw', frame: pxp('chat.user.message', { createdAt: 1, username: 'x', message: 'm' }) }, { op: 'raw', frame: pxp('chat.user.message', { createdAt: 1, username: 'x', message: 'm' }) }, { op: 'state' }]],
  ['interval-timeout', [setup({ pixelTime: { '3,3': [[1700000000000, { data: { x: 3, y: 3, col: 5, brush: 1 }, speed: 4 }]] } }), { op: 'tick', ms: 600, n: 8 }, { op: 'state' }]],
  ['raw-listener-malformed', [setup(), { op: 'listen', key: '**', pre: true }, { op: 'raw', frame: 'broken' }, { op: 'state' }]],
  ['all-listener-order', [setup(), { op: 'listen', key: '*', pre: true }, { op: 'listen', key: '*', pre: false }, { op: 'raw', frame: pxp('rate_change', 12) }, { op: 'state' }]],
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
    try { b = norm(await native.runOps(JSON.parse(JSON.stringify(ops)))); } catch (e) { b = 'ERROR: ' + e.message; }
    if (a !== b) {
      bad++;
      const cut = (x) => (x.length > 700 ? `${x.slice(0, 700)}…` : x);
      console.log(`DIFF ${name}\n  original: ${cut(a)}\n  port    : ${cut(b)}`);
    }
  }
  console.log(`${probes.length - bad}/${probes.length} probes agree`);
  process.exit(0);
})();
