// Characterization harness for dist/bot/connection/PacketHandler.js and
// InternalListeners.js (wave g1). Real compiled modules are loaded; the only
// injected edge is browser/client/ServerClient (deferred to g4) plus the case
// data connection/bot stubs. Engine.IO/PXP frames follow the compiled format.
const path = require('path');
const Module = require('module');

const dist = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist');

// ---- pinned clock / random (mirrors rust-anything's pinned.rs) ----------------
const pinned = process.env.RUST_ANYTHING_NOW_MS === undefined
  ? Date.now()
  : Number(process.env.RUST_ANYTHING_NOW_MS);
let nowMs = pinned;
let seq = 0;
let timers = [];
let intervals = [];
let immediates = [];
let pendingCalls = [];
let fired = 0;
let rndState = (Number(process.env.RUST_ANYTHING_SEED || 1) >>> 0);
let lastCase = process.env.RUST_ANYTHING_CASE || 'local';
const originalDate = globalThis.Date;
const originalSetTimeout = global.setTimeout;
const originalClearTimeout = global.clearTimeout;
const originalSetInterval = global.setInterval;
const originalClearInterval = global.clearInterval;
const originalSetImmediate = global.setImmediate;
const originalExit = process.exit;

// InternalListeners fires pixel handlers without awaiting them; a malformed
// pixel value rejects a detached promise. Record it instead of crashing.
let logsHook = [];
process.on('unhandledRejection', (err) => {
  logsHook.push(['unhandled', String(err && err.message ? err.message : err)]);
});

// Load the compiled modules once with the injected edges replaced in source.
// Runtime Module._load interception alone is not enough: the recorder resolves
// require() strings statically and would scan the userscript chain every case.
const { PacketHandler, ServerClient: FakeServerClient } = require('./load-compiled.js');

function random() {
  rndState = (rndState + 0x6D2B79F5) >>> 0;
  let t = rndState;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}

// The virtual clock and timers are installed ONCE at module load. Re-defining
// a class and four closures on every case made the recorder's coverage pass
// extremely slow; only the mutable state is reset per case below.
class VirtualDate extends originalDate {
  constructor(...args) {
    super(...(args.length === 0 ? [nowMs] : args));
  }
  static now() { return nowMs; }
}
Object.defineProperty(globalThis, 'Date', {
  value: VirtualDate, writable: false, configurable: false,
});
Math.random = random;
global.setTimeout = (fn, ms) => {
  const id = ++seq;
  timers.push({ at: nowMs + (Number(ms) || 0), id, fn });
  return id;
};
global.clearTimeout = (id) => { timers = timers.filter((t) => t.id !== id); };
global.setInterval = (fn, ms) => {
  const id = ++seq;
  const period = Number(ms) || 0;
  intervals.push({ at: nowMs + period, id, fn, period });
  return id;
};
global.clearInterval = (id) => { intervals = intervals.filter((t) => t.id !== id); };
global.setImmediate = (fn) => {
  const id = ++seq;
  immediates.push({ id, fn });
  return id;
};
// process.exit would end the recording process; the injected edge logs it and
// lets the sequence continue so the fatal branches are still characterized.
process.exit = (code) => { logsHook.push(['exit', code]); };

function installClock() {
  const currentCase = process.env.RUST_ANYTHING_CASE || 'local';
  if (currentCase !== lastCase) {
    rndState = (Number(process.env.RUST_ANYTHING_SEED || 1) >>> 0);
    lastCase = currentCase;
  }
  nowMs = pinned;
  seq = 0;
  timers = [];
  intervals = [];
  immediates = [];
  pendingCalls = [];
  fired = 0;
}

function step(limit) {
  let count = 0;
  while (count < limit && (pendingCalls.length > 0 || immediates.length > 0
    || timers.length > 0 || intervals.length > 0)) {
    if (pendingCalls.length > 0) {
      const call = pendingCalls.shift();
      call();
    } else if (immediates.length > 0) {
      immediates.shift().fn();
    } else {
      const due = intervals.concat(timers);
      due.sort((a, b) => a.at - b.at || a.id - b.id);
      const t = due.shift();
      nowMs = Math.max(nowMs, t.at);
      if (t.period !== undefined) {
        t.at = nowMs + t.period;
        intervals.push(t);
      } else {
        timers = timers.filter((x) => x.id !== t.id);
      }
      t.fn();
    }
    count += 1;
    fired += 1;
  }
  return count;
}

async function settle(promise) {
  let done = false;
  promise.then(() => { done = true; }, () => { done = true; });
  let guard = 0;
  while (!done && guard++ < 2000) {
    step(1);
    await new Promise((resolve) => originalSetImmediate(resolve));
  }
  return promise;
}

function makeWorld(spec, logs) {
  const bot = {
    params: spec.userscript ? new FakeServerClient() : Object.assign({ authKey: '', authToken: '', authId: '' }, spec.auth || {}),
    sysParams: { handleErrors: spec.handleErrors !== false },
    ratelimited: !!spec.ratelimited,
    ratelimitTime: spec.ratelimitTime === undefined ? 0 : spec.ratelimitTime,
    rate: spec.rate === undefined ? 11 : spec.rate,
    checkRate: spec.checkRate === undefined ? -2 : spec.checkRate,
    suppress: !!spec.suppress,
    premium: !!spec.premium,
    userId: spec.userId === undefined ? 12345 : spec.userId,
    lagAmount: 0,
    stats: {
      pixels: { placing: { placed: 0, attempted: 0, failed: 0 }, protection: { repaired: 0 } },
    },
    uidMan: {
      onPixels: (pixels) => logs.push(['onPixels', pixels]),
      onUsername: (name) => logs.push(['onUsername', name]),
    },
    detectPixels: (pixels) => logs.push(['detectPixels', pixels]),
    setPlacementSpeed: (fn, autoFix, suppress) => {
      logs.push(['setPlacementSpeed', typeof fn === 'function' ? 'function' : fn, !!autoFix, !!suppress]);
      bot.checkRate = typeof fn === 'function' ? -1 : fn;
    },
    pixelQueue: {
      requeueFront: (qp) => logs.push(['requeueFront', qp && qp.data ? qp.data.x : qp && qp.x, qp && qp.speed]),
    },
    getItemData: (item) => ({ name: spec.itemName || (item === 2 ? 'Pixel Missile' : 'Pixel Bomb') }),
    sendWarPackets: () => logs.push(['sendWarPackets']),
  };
  const connection = {
    bot,
    boardId: spec.boardId === undefined ? 6 : spec.boardId,
    connected: false,
    canvas: {
      loadPixelData: (pixels) => logs.push(['loadPixelData', pixels]),
      pixelData: { set: (x, y, col) => logs.push(['pixelSet', x, y, col]) },
      data: [],
    },
    emit: (type, value) => { logs.push(['emit', type, value]); return Promise.resolve({ ok: true }); },
    send: (value) => logs.push(['send', value]),
    sendInit: (key, token, id, board) => logs.push(['sendInit', key, token, id, board]),
    newInit: () => logs.push(['newInit']),
    socket: { close: (code) => logs.push(['close', code]) },
    areas: Object.assign({}, spec.areas || {}),
    getAreaById: (id) => connection.areas[id] || null,
    getAreas: () => connection.areas,
    currentWarZone: null,
    warOccurring: false,
    bombResolves: [],
    chatLoaded: false,
    loadCanvas: (value) => logs.push(['loadCanvas', value]),
  };
  return { bot, connection };
}

const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

function state(handler, bot, connection, logs) {
  const il = handler.internalListeners;
  return clone({
    auth: { key: handler.authKey, token: handler.authToken, id: handler.authId },
    listeners: [...handler.listeners.keys()].sort().map((k) => [k, handler.listeners.get(k).map((l) => l[1])]),
    internalKeys: [...il.map.keys()].sort(),
    bot: {
      rate: bot.rate, checkRate: bot.checkRate, suppress: bot.suppress,
      ratelimited: bot.ratelimited, ratelimitTime: bot.ratelimitTime,
      premium: bot.premium, lagAmount: bot.lagAmount, stats: bot.stats,
    },
    connection: {
      boardId: connection.boardId, connected: connection.connected,
      areas: connection.areas, currentWarZone: connection.currentWarZone,
      warOccurring: connection.warOccurring, chatLoaded: connection.chatLoaded,
    },
    internal: {
      tDelay: il.tDelay, confirmPing: il.confirmPing,
      chatHistory: il.chatHistory, pixelTime: il.pixelTime,
      lastPixelPacket: il.lastPixelPacket,
    },
    logs: logs.slice(),
    now: nowMs,
    fired,
  });
}

async function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  installClock();
  logsHook = [];
  const logs = logsHook;
  const capture = (kind) => (...parts) => logs.push([kind, parts.join(' ')]);
  const originalWarn = console.warn;
  const originalLog = console.log;
  const originalError = console.error;
  console.warn = capture('warn');
  console.log = capture('log');
  console.error = capture('error');
  let handler = null;
  let bot = null;
  let connection = null;
  const out = [];
  const fireLog = [];
  try {
    for (const op of ops) {
      if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
      switch (op.op) {
        case 'setup': {
          const world = makeWorld(op.spec || {}, logs);
          bot = world.bot;
          connection = world.connection;
          handler = new PacketHandler(connection, { authData: op.auth || {} });
          // evaluatePacket fires handlePXPMessage without awaiting it. Catch
          // its rejection here so no promise is left unhandled between cases.
          const dispatch = handler.handlePXPMessage.bind(handler);
          handler.handlePXPMessage = (message) => Promise.resolve(dispatch(message))
            .catch((err) => logsHook.push(['unhandled', String(err && err.message ? err.message : err)]));
          if (op.pixelTime) handler.internalListeners.pixelTime = clone(op.pixelTime);
          if (op.confirmPing !== undefined) handler.internalListeners.confirmPing = op.confirmPing;
          if (op.tDelay !== undefined) handler.internalListeners.tDelay = op.tDelay;
          out.push(state(handler, bot, connection, logs));
          break;
        }
        case 'listen': {
          const key = op.key;
          const pre = !!op.pre;
          const list = handler.listeners.get(key) || [];
          list.push([(args) => fireLog.push({ key, pre, args: clone(args) }), pre]);
          handler.listeners.set(key, list);
          out.push(state(handler, bot, connection, logs));
          break;
        }
        case 'raw': {
          const result = await settle(handler.evaluatePacket(op.frame));
          out.push({ result: result === undefined ? null : result, state: state(handler, bot, connection, logs), fired: fireLog.splice(0) });
          break;
        }
        case 'fire': {
          await settle(handler.fire(op.event, ...(op.args || [])));
          out.push({ state: state(handler, bot, connection, logs), fired: fireLog.splice(0) });
          break;
        }
        case 'tick': {
          nowMs += (Number(op.ms) || 0);
          const count = step(op.n === undefined ? 4 : op.n);
          out.push({ count, now: nowMs, fired, state: state(handler, bot, connection, logs) });
          break;
        }
        case 'state': out.push(state(handler, bot, connection, logs)); break;
        default: throw new Error('unknown op: ' + op.op);
      }
    }
  } finally {
    timers = [];
    intervals = [];
    immediates = [];
    pendingCalls = [];
    console.warn = originalWarn;
    console.log = originalLog;
    console.error = originalError;
  }
  return out;
}

module.exports = { runOps, FakeServerClient };



