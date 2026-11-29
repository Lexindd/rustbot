const fs = require('fs');
const path = require('path');
const out = path.join(__dirname, '..', 'record-harness-packetflow', 'inputs.jsonl');
const cases = [];
const add = (name, ops) => cases.push({ name, ops });
// Engine.IO frame 42 + JSON array [key, value], exactly as Connection.send builds it.
const pxp = (key, value) => '42' + JSON.stringify([key, value]).replace(/,/g, ',');

const auth = { authKey: 'abc12def34', authToken: 'tok-123', authId: 'uid-9' };
const setup = (extra = {}) => Object.assign({ op: 'setup', auth }, extra);

add('handshake-auth', [
  setup(),
  { op: 'raw', frame: '0' },
  { op: 'raw', frame: '40' },
  { op: 'raw', frame: '2' },
  { op: 'state' },
]);
add('handshake-noauth', [
  setup({ auth: {} }),
  { op: 'raw', frame: '40' },
  { op: 'raw', frame: '0' },
  { op: 'state' },
]);
add('handshake-userscript-invalid', [
  setup({ userscript: true }),
  { op: 'raw', frame: pxp('throw.error', 49) },
  { op: 'state' },
]);
add('verify-timeout', [
  setup({ connection: { connected: false } }),
  { op: 'raw', frame: '40' },
  { op: 'tick', ms: 10000, n: 2 },
  { op: 'state' },
]);
add('error-logged-out', [setup(), { op: 'raw', frame: pxp('throw.error', 0) }, { op: 'state' }]);
add('error-ratelimited', [
  setup(),
  { op: 'raw', frame: pxp('throw.error', 51) },
  { op: 'raw', frame: pxp('throw.error', 51) },
  { op: 'state' },
]);
add('error-misc', [
  setup(),
  { op: 'raw', frame: pxp('throw.error', 3) },
  { op: 'raw', frame: pxp('throw.error', 8) },
  { op: 'raw', frame: pxp('throw.error', 24) },
  { op: 'state' },
]);
add('error-fatal', [setup(), { op: 'raw', frame: pxp('throw.error', 15) }]);
add('rate-change-clamp', [
  setup(),
  { op: 'raw', frame: pxp('rate_change', 11.5) },
  { op: 'raw', frame: pxp('rate_change', 5) },
  { op: 'raw', frame: pxp('rate_change', 200) },
  { op: 'state' },
]);
add('rate-change-warning', [
  setup({ spec: { checkRate: 12, rate: 11 } }),
  { op: 'raw', frame: pxp('rate_change', 9) },
  { op: 'state' },
]);
add('ping-alive', [
  setup({ spec: { userId: 42 } }),
  { op: 'raw', frame: pxp('ping.alive', null) },
  { op: 'state' },
]);
add('server-time', [
  setup(),
  { op: 'raw', frame: pxp('server_time', Math.floor(1700000000000 / 1000) + 5) },
  { op: 'state' },
]);
add('pixel-confirm', [
  setup({
    pixelTime: { '1,2': [[1700000000000, { data: { x: 1, y: 2, col: 5, brush: 1 } }]] },
  }),
  { op: 'raw', frame: pxp('p', [[1, 2, 5, 1]]) },
  { op: 'state' },
]);
add('pixel-no-confirm', [
  setup(),
  { op: 'raw', frame: pxp('p', [[3, 4, 6, 2]]) },
  { op: 'state' },
]);
add('pixel-empty', [setup(), { op: 'raw', frame: pxp('p', []) }, { op: 'state' }]);
add('pixel-duplicate', [
  setup(),
  { op: 'raw', frame: pxp('p', [[1, 2, 5, 1]]) },
  { op: 'raw', frame: pxp('p', [[1, 2, 5, 1]]) },
  { op: 'state' },
]);
add('canvas-and-alert', [
  setup(),
  { op: 'raw', frame: pxp('canvas.alert', 'hello') },
  { op: 'raw', frame: pxp('canvas', { w: 3, h: 4 }) },
  { op: 'state' },
]);
add('areas-war', [
  setup(),
  { op: 'raw', frame: pxp('areas', [{ name: 'west', state: 1 }, { name: 'east', state: 0 }]) },
  { op: 'raw', frame: pxp('area_fight_start', { id: 'west', fightEndAt: 10, nextFightAt: 20, fightType: 2 }) },
  { op: 'raw', frame: pxp('area_fight_zone_change', { xStart: 1, yStart: 2, xEnd: 3, yEnd: 4 }) },
  { op: 'raw', frame: pxp('area_fight_end', { id: 'west', defended: true, ownedBy: 7, ownedByGuild: 9, previousOwner: 1, fightType: 0, points: 3, stats: {}, total: 5, nextFight: 30, canvas: 'z' }) },
  { op: 'state' },
]);
add('username-and-profile', [
  setup(),
  { op: 'raw', frame: pxp('username', 'alice') },
  { op: 'raw', frame: pxp('user.profile', { uid: 7 }) },
  { op: 'state' },
]);
add('chat-history', [
  setup(),
  { op: 'raw', frame: pxp('chat.user.message', { createdAt: 1, username: 'bob', message: 'hi' }) },
  { op: 'raw', frame: pxp('chat.user.message', { createdAt: 1, username: 'bob', message: 'hi' }) },
  { op: 'state' },
]);
add('chat-ratelimit', [
  setup({ spec: { ratelimited: true } }),
  { op: 'raw', frame: pxp('chat.custom.message', 'Time left: 4.5s') },
  { op: 'tick', ms: 7500, n: 2 },
  { op: 'state' },
]);
add('item-missile', [
  setup({ spec: { itemName: 'Pixel Missile' } }),
  { op: 'raw', frame: pxp('item.notification.use', { item: 2, x: 5, y: 6, c: 7 }) },
  { op: 'raw', frame: pxp('p', [[5, 6, 7, 1]]) },
  { op: 'tick', ms: 3000, n: 2 },
  { op: 'state' },
]);
add('listeners-pre-post', [
  setup(),
  { op: 'listen', key: 'p', pre: true },
  { op: 'listen', key: 'p', pre: false },
  { op: 'raw', frame: pxp('p', [[2, 3, 5, 1]]) },
  { op: 'fire', event: 'custom', args: [{ a: 1 }] },
  { op: 'state' },
]);
add('raw-and-all-listeners', [
  setup(),
  { op: 'listen', key: '**', pre: true },
  { op: 'listen', key: '*', pre: true },
  { op: 'listen', key: '*', pre: false },
  { op: 'raw', frame: '42["rate_change",12]' },
  { op: 'state' },
]);
add('malformed-json', [
  setup(),
  { op: 'raw', frame: '42["p",[[1,2]' },
  { op: 'state' },
]);
add('unknown-id', [
  setup(),
  { op: 'raw', frame: '99["p",[]]' },
  { op: 'raw', frame: 'garbage' },
  { op: 'state' },
]);
add('non-array-message', [
  setup(),
  { op: 'raw', frame: '42{}' },
  { op: 'raw', frame: '42[5]' },
  { op: 'state' },
]);
add('missing-value', [
  setup(),
  { op: 'raw', frame: '42["p"]' },
  { op: 'state' },
]);
add('out-of-order', [
  setup(),
  { op: 'raw', frame: pxp('p', [[1, 1, 5, 1]]) },
  { op: 'raw', frame: pxp('canvas', { w: 1 }) },
  { op: 'raw', frame: '2' },
  { op: 'raw', frame: '0' },
  { op: 'state' },
]);
add('timeout-flush-pixels', [
  setup({
    pixelTime: { '8,8': [[1700000000000, { data: { x: 8, y: 8, col: 4, brush: 1 }, speed: 10 }]] },
    confirmPing: 100,
  }),
  { op: 'tick', ms: 250, n: 4 },
  { op: 'state' },
]);
add('duplicate-handshake', [
  setup(),
  { op: 'raw', frame: '0' },
  { op: 'raw', frame: '0' },
  { op: 'raw', frame: '40' },
  { op: 'raw', frame: '40' },
  { op: 'state' },
]);
add('interval-no-pixels', [
  setup(),
  { op: 'tick', ms: 300, n: 4 },
  { op: 'state' },
]);
// The harness rejects an unknown op, so the original's error path is recorded.
add('error-unknown-op', [setup(), { op: 'not.a.real.op' }]);

const lines = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
fs.writeFileSync(out, lines.join('\n') + '\n');
fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
console.log(`${cases.length} input sequences -> ${out}`);
