// Characterization harness for wave (b): packets, NetUtil, UIDManager,
// Protector, Bounds, FlagUtil, Helper. `runOps(ops)` replays a sequence against
// the compiled JS with stubbed fetch/timers and a fake `pp` bot object.
// It is async because NetUtil and UIDManager expose promise-returning methods.
const { RECEIVED, SENT, Packets } = require('../../pxpbot/resources/app/dist/util/packets/Packets.js');
const responses = require('../../pxpbot/resources/app/dist/util/packets/PacketResponses.js');
const { Bounds } = require('../../pxpbot/resources/app/dist/util/Bounds.js');
const Helper = require('../../pxpbot/resources/app/dist/util/Helper.js');
const FlagUtil = require('../../pxpbot/resources/app/dist/util/FlagUtil.js');
const UIDManager = require('../../pxpbot/resources/app/dist/util/UIDManager.js').default;
const { NetUtil } = require('../../pxpbot/resources/app/dist/util/NetUtil.js');
const { Protector } = require('../../pxpbot/resources/app/dist/util/Protector.js');

function defaultStats() {
  return { pixels: { placing: { placed: 0, attempted: 0, failed: 0 }, protection: { protected: 0, repaired: 0, last_repair: -1 } } };
}

function makeContext(ops) {
  const spec = (ops.find((o) => o && o.pp) || {}).pp || {};
  const b = spec.bounds || { minX: 0, minY: 0, maxX: 3000, maxY: 3000 };
  const queue = [];
  const emits = [];
  const pp = {
    boardId: spec.boardId === undefined ? 6 : spec.boardId,
    premium: spec.premium !== false,
    sysParams: spec.sysParams || { warnRuleBreakage: false },
    stats: spec.stats || defaultStats(),
    isValidPosition: (x, y) => x >= b.minX && x <= b.maxX && y >= b.minY && y <= b.maxY,
    getRegionAt: () => ({ canProtect: true, name: 'region' }),
    getConnection: () => ({ getConfirmPing: () => (spec.confirmPing === undefined ? 12 : spec.confirmPing) }),
    emit: (packet, uid) => emits.push([packet, uid]),
    addToSendQueue: (qp) => queue.push(qp),
  };
  Protector.alerted = false;
  NetUtil.extCache = {};
  const headersFunc = (kind, boardId) => (spec.headers === undefined ? { kind, boardId } : spec.headers);
  return {
    pp, queue, emits,
    uid: new UIDManager(pp),
    net: new NetUtil(pp, headersFunc),
    protector: new Protector(pp),
    spec,
    request: null,
    logs: [],
  };
}

function protState(ctx) {
  const p = ctx.protector;
  return {
    protectedPixels: p.protectedPixels,
    stats: ctx.pp.stats.pixels.protection,
    side: p.side,
    lastRepairKeys: Object.keys(p._lastRepairAt),
    queue: ctx.queue,
  };
}

function netState(ctx, result) {
  return { result, request: ctx.request, logs: ctx.logs };
}

async function runOne(op, ctx) {
  if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
  const name = op.op;
  const a = op.args || [];
  switch (name) {
    case 'enumRecv':
      return op.value === undefined ? RECEIVED[op.key] ?? null : Object.keys(RECEIVED).find((k) => RECEIVED[k] === op.value) ?? null;
    case 'enumSent':
      return op.value === undefined ? SENT[op.key] ?? null : Object.keys(SENT).find((k) => SENT[k] === op.value) ?? null;
    case 'enumResp': {
      const e = responses[op.enum];
      if (!e) return null;
      return op.value === undefined ? e[op.key] ?? null : Object.keys(e).find((k) => e[k] === op.value) ?? null;
    }
    case 'enumKeys':
      return Object.keys({ RECEIVED, SENT, ...responses }[op.enum] || {});
    case 'packetsStatic':
      return [Packets.RECEIVED === RECEIVED ? 1 : 0, Packets.SENT === SENT ? 1 : 0];
    case 'bounds':
      return Bounds.isInBounds(a[0], a[1], a[2], a[3], a[4], a[5]);
    case 'helperConstant': {
      const inst = op.inst || {};
      Helper.constant(inst, op.key, op.value);
      const d = Object.getOwnPropertyDescriptor(inst, op.key);
      return { inst, writable: d.writable, enumerable: d.enumerable, configurable: d.configurable };
    }
    case 'helperConfirm':
      return Helper.confirm(op.inst || {}, op.key, op.message);
    case 'flagPopulate':
      return FlagUtil.populate(op.flags || {});
    case 'uidRegister':
      ctx.uid.register(op.uid);
      return { map: [...ctx.uid.uidMap], emits: ctx.emits };
    case 'uidOnPixels':
      ctx.uid.onPixels(op.pixels || []);
      return { map: [...ctx.uid.uidMap], emits: ctx.emits };
    case 'uidOnUsername':
      ctx.uid.onUsername({ id: op.id, name: op.name });
      return { map: [...ctx.uid.uidMap], emits: ctx.emits };
    case 'uidGetUsername': {
      const result = await ctx.uid.getUsername(op.uid);
      return { result, map: [...ctx.uid.uidMap], emits: ctx.emits, logs: ctx.logs };
    }
    case 'netCanvasUrl':
      return NetUtil.getCanvasUrl(op.canvasId);
    case 'netNotOkay': {
      const data = op.data === null ? null : { text: async () => op.data === undefined ? '' : op.data };
      const result = await ctx.net.notOkay(data);
      return { result, logs: ctx.logs };
    }
    case 'netGetPaintingData':
    case 'netGetUserData':
    case 'netGetCoinIsland':
    case 'netGetAuctionData':
    case 'netGetUniquePlayerId': {
      const reply = op.fetch || { ok: true, json: {}, text: '' };
      const originalFetch = global.fetch;
      global.fetch = async (url, init) => {
        ctx.request = { url, headers: init.headers, method: init.method, body: init.body };
        return {
          ok: reply.ok,
          json: async () => reply.json,
          text: async () => reply.text === undefined ? '' : reply.text,
        };
      };
      try {
        let result;
        if (name === 'netGetPaintingData') result = await ctx.net.getPaintingData(op.canvasId, op.reload || false, op.connected !== false);
        else if (name === 'netGetUserData') result = await ctx.net.getUserData(op.name, op.reload || false);
        else if (name === 'netGetCoinIsland') result = await ctx.net.getCoinIsland(op.island);
        else if (name === 'netGetAuctionData') result = await ctx.net.getAuctionData(op.auctionId);
        else result = await ctx.net.getUniquePlayerId(op.name);
        return netState(ctx, result);
      } finally {
        global.fetch = originalFetch;
      }
    }
    case 'protProtect':
      ctx.protector.protect(a[0], a[1], a[2], op.replaceProtection === undefined ? undefined : op.replaceProtection);
      return protState(ctx);
    case 'protUnprotect':
      ctx.protector.unprotect(a[0], a[1]);
      return protState(ctx);
    case 'protUpdateProtection':
      ctx.protector.updateProtection(op.protect, a[0], a[1], a[2]);
      return protState(ctx);
    case 'protGetProtectedColor':
      return ctx.protector.getProtectedColor(a[0], a[1]) ?? null;
    case 'protIsProtected':
      return ctx.protector.isProtected(a[0], a[1]);
    case 'protUnprotectAll':
      ctx.protector.unprotectAll();
      return protState(ctx);
    case 'protSetSide':
      ctx.protector.setProtectSide(op.side);
      return protState(ctx);
    case 'protDetectPixels':
      ctx.protector.detectPixels(op.pixels || []);
      return protState(ctx);
    default:
      throw new Error('unknown op: ' + name);
  }
}

async function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  const ctx = makeContext(ops);
  const originalTimeout = global.setTimeout;
  const originalError = console.error;
  const originalWarn = console.warn;
  global.setTimeout = (fn) => { fn(); return 0; };
  console.error = (...parts) => ctx.logs.push(parts.join(' '));
  console.warn = (...parts) => ctx.logs.push(parts.join(' '));
  try {
    const out = [];
    for (const op of ops) out.push(await runOne(op, ctx));
    return out;
  } finally {
    global.setTimeout = originalTimeout;
    console.error = originalError;
    console.warn = originalWarn;
  }
}

module.exports = { runOps };
