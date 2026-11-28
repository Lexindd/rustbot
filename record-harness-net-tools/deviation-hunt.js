// Pre-gate deviation hunt: run unrecorded branches through the compiled JS
// (via the shim) and the Rust .node, and print every disagreement.
const shim = require('../record-harness-net');
const native = require('../util-net/util_net_rs.node');

const pp = (extra = {}) => Object.assign({
  boardId: 6, premium: true,
  stats: { pixels: { placing: { placed: 0, attempted: 0, failed: 0 }, protection: { protected: 0, repaired: 0, last_repair: -1 } } },
  bounds: { minX: 0, minY: 0, maxX: 3000, maxY: 3000 }, confirmPing: 12,
}, extra);
const reply = (json, ok = true, text = '') => ({ ok, json, text });
const net = (op, extra) => Object.assign({ op, fetch: reply({}) }, extra);
const probes = [
  ['bounds-string-nonnumeric', [{ op: 'bounds', args: [0, 0, 9, 9, 'abc', 4] }]],
  ['bounds-boolean', [{ op: 'bounds', args: [0, 0, 9, 9, true, 4] }]],
  ['confirm-null', [{ op: 'helperConfirm', inst: { x: null }, key: 'x', message: 'null missing' }]],
  ['confirm-zero', [{ op: 'helperConfirm', inst: { x: 0 }, key: 'x', message: 'zero missing' }]],
  ['flags-ref-null-fields', [{ op: 'flagPopulate', flags: { ref: { async: null, brush: null, side: null, extra: 1 } } }]],
  ['flags-ref-chain', [{ op: 'flagPopulate', flags: { ref: { ref: { protect: true, brush: 3 } }, force: true } }]],
  ['flags-fullprotect-string', [{ op: 'flagPopulate', flags: { fullProtect: 'yes', protect: 7 } }]],
  ['uid-register-falsy', [{ op: 'uidRegister', uid: null }, { op: 'uidRegister', uid: false }, { op: 'uidRegister', uid: '' }]],
  ['uid-get-prefix', [{ op: 'uidGetUsername', uid: '12px' }, { op: 'uidGetUsername', uid: ' 7 ' }]],
  ['uid-onusername-overwrite', [{ op: 'uidOnUsername', id: 1, name: 'a' }, { op: 'uidOnUsername', id: 2, name: 'b' }, { op: 'uidOnUsername', id: 1, name: 'c' }]],
  ['uid-notpremium-registered', [{ op: 'uidOnUsername', id: 5, name: 'Eve', pp: pp({ premium: false }) }, { op: 'uidGetUsername', uid: 5, pp: pp({ premium: false }) }]],
  ['net-canvas-string-id', [{ op: 'netCanvasUrl', canvasId: '6' }]],
  ['net-notokay-substring', [{ op: 'netNotOkay', data: 'x Just a moment... y' }]],
  ['net-user-cache-expiry', [net('netGetUserData', { name: 'Case', fetch: reply({ createdAt: 'a' }) }), net('netGetUserData', { name: 'CASE', fetch: reply({ createdAt: 'b' }), reload: true })]],
  ['net-auction-missing-ah', [net('netGetAuctionData', { auctionId: 1, fetch: reply({ time: 1 }) })]],
  ['net-unique-notok', [net('netGetUniquePlayerId', { name: 'X', fetch: reply({}, false, 'bad') })]],
  ['net-painting-zero-id', [net('netGetPaintingData', { canvasId: 0, fetch: reply({ id: 0 }) })]],
  ['prot-ocean-color', [{ op: 'protProtect', args: [1, 1, 65535], pp: pp() }]],
  ['prot-fractional-color', [{ op: 'protProtect', args: [1, 1, 3.5], pp: pp() }]],
  ['prot-outside', [{ op: 'protProtect', args: [3001, 1, 5], pp: pp() }]],
  ['prot-replace-default', [{ op: 'protProtect', args: [1, 1, 5, null], pp: pp() }, { op: 'protGetProtectedColor', args: [1, 1], pp: pp() }]],
  ['prot-detect-no-ping', [{ op: 'protProtect', args: [1, 1, 5], pp: pp({ confirmPing: undefined }) }, { op: 'protDetectPixels', pixels: [[1, 1, 9]], pp: pp({ confirmPing: undefined }) }]],
  ['prot-detect-negative-ping', [{ op: 'protProtect', args: [1, 1, 5], pp: pp({ confirmPing: -3 }) }, { op: 'protDetectPixels', pixels: [[1, 1, 9]], pp: pp({ confirmPing: -3 }) }]],
  ['enum-resp-reverse', [{ op: 'enumResp', enum: 'FightType', value: 1 }, { op: 'enumResp', enum: 'AuctionFrameType', value: 0 }]],
  ['enum-received-numeric-value', [{ op: 'enumRecv', value: 5 }]],
];

const norm = (v) => (v && typeof v === 'object' && 'error' in v ? 'ERROR' : JSON.stringify(v));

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
      console.log(`DIFF ${name}\n  original: ${a}\n  port    : ${b}`);
    }
  }
  console.log(`${probes.length - bad}/${probes.length} probes agree`);
})();
