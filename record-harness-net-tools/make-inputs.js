// Generates characterization inputs for rust/util-net (wave b).
// Output: rust/record-harness-net/inputs.jsonl, one runOps sequence per line.
const fs = require('fs');
const path = require('path');
const out = path.join(__dirname, '..', 'record-harness-net', 'inputs.jsonl');
const cases = [];
const add = (name, ops) => cases.push({ name, ops });
const stats = () => ({ pixels: { placing: { placed: 0, attempted: 0, failed: 0 }, protection: { protected: 0, repaired: 0, last_repair: -1 } } });
const pp = (extra = {}) => Object.assign({ boardId: 6, premium: true, stats: stats(), bounds: { minX: 0, minY: 0, maxX: 3000, maxY: 3000 }, confirmPing: 12 }, extra);
const reply = (json, ok = true, text = '') => ({ ok, json, text });
const netOp = (op, extra) => Object.assign({ op, fetch: reply({}) }, extra);

// --- packet enums ------------------------------------------------------------
add('packets-received', [
  { op: 'enumRecv', key: 'PIXEL' },
  { op: 'enumRecv', key: 'LIB_ALL' },
  { op: 'enumRecv', key: 'LIB_RAW' },
  { op: 'enumRecv', key: 'LIB_SENT' },
  { op: 'enumRecv', key: 'LIB_SOCKET_CLOSE' },
  { op: 'enumRecv', key: 'ERROR' },
  { op: 'enumRecv', key: 'NOPE' },
  { op: 'enumRecv', value: 'p' },
  { op: 'enumRecv', value: '*' },
  { op: 'enumRecv', value: 'lib_invalid_auth' },
]);
add('packets-sent', [
  { op: 'enumSent', key: 'INIT' },
  { op: 'enumSent', key: 'PIXEL' },
  { op: 'enumSent', key: 'USERNAME' },
  { op: 'enumSent', key: 'HB' },
  { op: 'enumSent', key: 'NOPE' },
  { op: 'enumSent', value: 'p' },
  { op: 'enumSent', value: 'snowball' },
]);
add('packets-responses', [
  { op: 'enumResp', enum: 'AuctionFrameType', key: 'UNKNOWN' },
  { op: 'enumResp', enum: 'FightType', key: 'ATTACK' },
  { op: 'enumResp', enum: 'FightLocation', key: 'NONE' },
  { op: 'enumResp', enum: 'AuctionFrameType', value: 0 },
  { op: 'enumKeys', enum: 'RECEIVED' },
  { op: 'enumKeys', enum: 'SENT' },
  { op: 'enumKeys', enum: 'FightType' },
  { op: 'packetsStatic' },
]);

// --- Bounds, Helper, FlagUtil -------------------------------------------------
add('bounds', [
  { op: 'bounds', args: [0, 0, 9, 9, 0, 0] },
  { op: 'bounds', args: [0, 0, 9, 9, 9, 9] },
  { op: 'bounds', args: [0, 0, 9, 9, 10, 5] },
  { op: 'bounds', args: [5, 5, 0, 0, 3, 3] },
  { op: 'bounds', args: [-5, -5, 5, 5, -5, 5] },
  { op: 'bounds', args: [0, 0, 9, 9, 4.5, 4.5] },
  { op: 'bounds', args: [0, 0, 9, 9, '4', 4] },
  { op: 'bounds', args: [0, 0, 9, 9, null, 4] },
]);
add('helper', [
  { op: 'helperConstant', inst: { a: 1 }, key: 'x', value: 42 },
  { op: 'helperConfirm', inst: { x: 1 }, key: 'x', message: 'missing x' },
]);
add('helper-error', [
  { op: 'helperConfirm', inst: { y: 1 }, key: 'x', message: 'missing x' },
]);
add('flags', [
  { op: 'flagPopulate', flags: {} },
  { op: 'flagPopulate', flags: { async: false, brush: 4, protect: true, extra: 'kept' } },
  { op: 'flagPopulate', flags: { ref: { protect: true, side: 0, brush: 2 } } },
  { op: 'flagPopulate', flags: { ref: { protect: true }, force: false } },
  { op: 'flagPopulate', flags: { fullProtect: true, protect: false } },
  { op: 'flagPopulate', flags: { fullProtect: false, protect: true } },
]);

// --- UIDManager ---------------------------------------------------------------
add('uid-register', [
  { op: 'uidRegister', uid: 42 },
  { op: 'uidRegister', uid: 42 },
  { op: 'uidRegister', uid: '42' },
  { op: 'uidRegister', uid: 0 },
  { op: 'uidOnPixels', pixels: [[0, 0, 1, 5, 11], [1, 1, 1, 5, 0], [2, 2, 1, 5, undefined], [3, 3, 1, 5, 7]] },
  { op: 'uidOnUsername', id: 42, name: 'Alice' },
  { op: 'uidGetUsername', uid: 42 },
]);
add('uid-get-username', [
  { op: 'uidGetUsername', uid: 7 },
  { op: 'uidOnUsername', id: 7, name: 'Bob' },
  { op: 'uidGetUsername', uid: 7 },
  { op: 'uidGetUsername', uid: '7' },
  { op: 'uidRegister', uid: 8 },
  { op: 'uidGetUsername', uid: 8 },
  { op: 'uidOnUsername', id: 8, name: '-' },
  { op: 'uidGetUsername', uid: 8 },
]);
add('uid-not-premium', [
  { op: 'uidGetUsername', uid: 7, pp: pp({ premium: false }) },
]);

// --- NetUtil ------------------------------------------------------------------
add('net-canvas-url', [
  { op: 'netCanvasUrl', canvasId: 0 },
  { op: 'netCanvasUrl', canvasId: 6 },
  { op: 'netCanvasUrl', canvasId: -1 },
]);
add('net-not-okay', [
  { op: 'netNotOkay', data: null },
  { op: 'netNotOkay', data: 'Just a moment...' },
  { op: 'netNotOkay', data: 'invalid payload' },
]);
add('net-painting', [
  netOp('netGetPaintingData', { canvasId: 6, fetch: reply({ id: 6, w: 100 }) }),
  netOp('netGetPaintingData', { canvasId: 6, fetch: reply({ id: 6, w: 999 }), reload: false }),
  netOp('netGetPaintingData', { canvasId: 6, fetch: reply({ id: 6, w: 999 }), reload: true, connected: false }),
  netOp('netGetPaintingData', { canvasId: 7, fetch: reply({ id: 7 }), connected: false }),
]);
add('net-user', [
  netOp('netGetUserData', { name: 'Alice', fetch: reply({ createdAt: '2020-01-01', name: 'alice' }) }),
  netOp('netGetUserData', { name: 'ALICE', fetch: reply({ createdAt: 'BAD' }) }),
  netOp('netGetUserData', { name: 'Bob', fetch: reply({ createdAt: 'b' }), reload: true }),
]);
add('net-not-ok-responses', [
  netOp('netGetPaintingData', { canvasId: 9, fetch: reply({ bad: true }, false, 'Cloudflare') }),
  netOp('netGetUserData', { name: 'X', fetch: reply({}, false, 'nope') }),
]);
add('net-coin-auction', [
  netOp('netGetCoinIsland', { island: 0, fetch: reply({ owner: 'a' }) }),
  netOp('netGetCoinIsland', { island: -1, fetch: reply({}, false, 'bad') }),
  netOp('netGetAuctionData', { auctionId: 12, fetch: reply({ ah: [{ id: 1 }], time: 5 }) }),
]);
add('net-unique-id-error', [
  netOp('netGetUniquePlayerId', { name: 'Alice', fetch: reply({ createdAt: '2020-01-01' }) }),
]);

// --- Protector ----------------------------------------------------------------
const prot = () => ({ pp: pp() });
add('protector-basic', [
  { op: 'protProtect', args: [1, 2, 5], pp: pp() },
  { op: 'protGetProtectedColor', args: [1, 2], pp: pp() },
  { op: 'protIsProtected', args: [1, 2], pp: pp() },
  { op: 'protProtect', args: [1, 2, 6, false], pp: pp() },
  { op: 'protProtect', args: [1, 2, 6, true], pp: pp() },
  { op: 'protGetProtectedColor', args: [1, 2], pp: pp() },
  { op: 'protUnprotect', args: [1, 2], pp: pp() },
  { op: 'protIsProtected', args: [1, 2], pp: pp() },
]);
add('protector-invalid', [
  { op: 'protProtect', args: [1, 2, 64], pp: pp() },
  { op: 'protProtect', args: [1, 2, '5'], pp: pp() },
  { op: 'protProtect', args: [-1, 2, 5], pp: pp() },
  { op: 'protGetProtectedColor', args: [4000, 2], pp: pp() },
]);
add('protector-side-update', [
  { op: 'protSetSide', side: 0, pp: pp() },
  { op: 'protUpdateProtection', protect: true, args: [3, 4, 7], pp: pp() },
  { op: 'protUpdateProtection', protect: false, args: [3, 4], pp: pp() },
  { op: 'protUnprotectAll', pp: pp() },
]);
add('protector-detect', [
  { op: 'protProtect', args: [2, 3, 5], pp: pp() },
  { op: 'protDetectPixels', pixels: [[2, 3, 9]], pp: pp() },
  { op: 'protDetectPixels', pixels: [[2, 3, 9]], pp: pp() },
  { op: 'protDetectPixels', pixels: [[0, 0, 9], [2, 3, 9]], pp: pp() },
]);
add('protector-detect-ping', [
  { op: 'protProtect', args: [2, 3, 5], pp: pp({ confirmPing: 30 }) },
  { op: 'protDetectPixels', pixels: [[2, 3, 9]], pp: pp({ confirmPing: 30 }) },
  { op: 'protDetectPixels', pixels: [[2, 3, 9]], pp: pp({ confirmPing: 30 }) },
]);

const plain = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
fs.writeFileSync(out, plain.join('\n') + '\n');
fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
console.log(`${cases.length} input sequences -> ${out}`);
