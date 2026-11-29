// Characterization harness for dist/bot/PixelQueue.js (wave e, full timing).
// A virtual clock replaces setTimeout/setImmediate/hrtime so the perpetual
// queueLoop, accurateTimeout and sendPixel retries are deterministic.
const { Color } = require('../../pxpbot/resources/app/dist/util/data/Color.js');
const validColorIds = new Set(Object.values(Color));

// Optional external pin supplied by rust-anything while recording/diffing.
const pinned = process.env.RUST_ANYTHING_NOW_MS === undefined
  ? Date.now()
  : Number(process.env.RUST_ANYTHING_NOW_MS);

let nowNs = pinned * 1e6;
let seq = 0;
let timers = [];
let immediates = [];
let pendingCalls = [];
let fired = 0;
const originalSetTimeout = global.setTimeout;
const originalSetImmediate = global.setImmediate;
const originalClearTimeout = global.clearTimeout;
const originalHrtime = process.hrtime.bigint;
const originalDate = globalThis.Date;

function installClock() {
  nowNs = pinned * 1e6;
  seq = 0;
  timers = [];
  immediates = [];
  pendingCalls = [];
  fired = 0;
  class VirtualDate extends originalDate {
    constructor(...args) { super(...(args.length === 0 ? [Math.floor(nowNs / 1e6)] : args)); }
    static now() { return Math.floor(nowNs / 1e6); }
  }
  if (!installClock.installed) {
    Object.defineProperty(globalThis, 'Date', {
      value: VirtualDate, writable: false, configurable: false,
    });
    installClock.installed = true;
  }
  global.setTimeout = (fn, ms) => {
    const id = ++seq;
    timers.push({ at: nowNs + (Number(ms) || 0) * 1e6, id, fn });
    return id;
  };
  global.clearTimeout = (id) => { timers = timers.filter((t) => t.id !== id); };
  global.setImmediate = (fn) => {
    const id = ++seq;
    immediates.push({ id, fn });
    return id;
  };
  process.hrtime.bigint = () => BigInt(Math.round(nowNs));
}

function step(limit) {
  let count = 0;
  while (count < limit && (pendingCalls.length > 0 || immediates.length > 0 || timers.length > 0)) {
    if (pendingCalls.length > 0) {
      const call = pendingCalls.shift();
      call();
    } else if (immediates.length > 0) {
      const it = immediates.shift();
      it.fn();
    } else {
      timers.sort((a, b) => a.at - b.at || a.id - b.id);
      const t = timers.shift();
      nowNs = Math.max(nowNs, t.at);
      t.fn();
    }
    count += 1;
    fired += 1;
  }
  return count;
}

function tick(ms) {
  nowNs += (Number(ms) || 0) * 1e6;
}

// Drive the virtual clock while an async JS call is waiting on its own timers.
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

const { PixelQueue, LoadPresets } = require('../../pxpbot/resources/app/dist/bot/PixelQueue.js');

function strip(qp) {
  return qp ? {
    data: qp.data,
    speed: qp.speed === undefined ? null : qp.speed,
    requeued: !!qp._requeued,
    resolve: !!qp.resolve,
  } : null;
}

function state(queue, bot, logs) {
  const keys = [...queue._queueIndex.keys()].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
  return {
    send: queue.sendQueue.map(strip),
    paused: queue.pausedQueue.map(strip),
    resend: queue.resendQueue.map(strip),
    afterWar: queue.sendAfterWarDone.map((d) => d),
    indexKeys: keys.map((k) => k.toString()),
    pausedFlag: queue.paused,
    started: queue.startedQueue,
    processing: queue._processing,
    lastQueueTime: queue.lastQueueTime,
    lastVerification: queue.lastVerification,
    queueOff: queue.queueOff,
    contOff: queue.contOff,
    lastLag: queue.lastLag,
    lagCount: queue.lagCount,
    lastPixel: queue.lastPixel,
    lastProtectAt: queue._lastProtectAt,
    rlStrikes: queue._rlStrikes,
    rlLastHit: queue._rlLastHit,
    burstHits: queue._burstGuardHits,
    drawSent: queue._drawSent,
    protectSent: queue._protectSent,
    preclaimed: queue._preclaimCount,
    benchmark: queue.timeoutBenchmarkNs === null ? null : Number(queue.timeoutBenchmarkNs),
    timestamps: queue._sendTimestamps,
    bot: {
      rate: bot.rate, checkRate: bot.checkRate, suppress: bot.suppress,
      maxPixelWait: bot.maxPixelWait, connected: bot.connected,
      special: bot.specialQueueInfo || null,
    },
    stats: bot.stats,
    logs: logs.slice(),
    emits: bot.emits.slice(),
    connection: bot.connectionLog.slice(),
    fired,
  };
}

async function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  installClock();
  const spec = (ops.find((o) => o && o.bot) || {}).bot || {};
  const logs = [];
  const pixels = {};
  for (const [key, value] of Object.entries(spec.pixels || {})) pixels[key] = value;
  const bot = {
    rate: spec.rate === undefined ? 11 : spec.rate,
    maxPixelWait: spec.maxPixelWait === undefined ? 100 : spec.maxPixelWait,
    ratelimited: !!spec.ratelimited,
    suppress: false,
    checkRate: -2,
    boardId: spec.boardId === undefined ? 6 : spec.boardId,
    premium: !!spec.premium,
    connected: spec.connected !== false,
    specialQueueInfo: spec.specialQueueInfo || null,
    sysParams: { warnRuleBreakage: !!spec.warnRuleBreakage },
    stats: { pixels: { placing: { placed: 0, attempted: 0, failed: 0, first_time: -1, per_second: -1, continuous_per_second: -1, last_pos: [-1, -1], ping: -1 }, protection: { protected: 0, repaired: 0, last_repair: -1 }, colors: {} }, images: { drawing: 0, finished: 0 }, text: { drawing: 0, finished: 0 }, animations: { playing: 0, finished: 0 }, lines: { drawing: 0, finished: 0 }, session: { time: -1, errors: 0, beginTime: -1 }, socket: { sent: 0, received: 0 } },
    emits: [],
    connectionLog: [],
    verifyOk: spec.verifyOk !== false,
    emitError: spec.emitError || null,
    isValidPosition: (x, y) => x >= 0 && y >= 0 && x < 10000 && y < 10000,
    isValidColor: (col) => typeof col === 'number' && (validColorIds.has(col) || col === 65535),
    getPixelAt: (x, y) => {
      const key = `${x},${y}`;
      if (spec.nullPixels && !(key in pixels)) return undefined;
      return pixels[key] === undefined ? -1 : pixels[key];
    },
    isConnected: () => bot.connected,
    getRegionAt: () => ({ canBot: spec.canBot !== false, name: spec.regionName || 'region' }),
    isWarOccurring: () => !!spec.war,
    warZones: spec.warZones || {},
    isPixelInWarZone: (_zone, x, y) => !!bot.war && !!bot.warZones[`${x},${y}`],
    getCurrentWarZone: () => spec.warZone || null,
    updateProtection: (protect, x, y, col) => { logs.push(['protect', protect, x, y, col]); },
    emit: async (packet, data) => {
      bot.emits.push([packet, data]);
      if (bot.emitError) throw bot.emitError;
      return { ok: true };
    },
  };
  bot.getConnection = () => ({
    verify: async () => {
      bot.connectionLog.push(['verify']);
      if (!bot.verifyOk) throw new Error('verify failed');
    },
    timePixel: (qp) => { bot.connectionLog.push(['timePixel', qp.data && qp.data.x, qp.data && qp.data.y]); },
    timeSinceConfirm: () => spec.timeSinceConfirm === undefined ? 0 : spec.timeSinceConfirm,
  });
  const queue = new PixelQueue(bot);
  // Prevent the perpetual loop from running implicitly on add/start; every
  // loop step is driven explicitly by an op below.
  queue.queueLoop = () => {};
  // The raw hrtime benchmark is CPU-dependent; pin it so the scheduling
  // decision (not the measured ns) is what gets recorded. `accurateTimeout`
  // advances the virtual clock by its requested delay and calls immediately.
  queue.benchmarkTimeout = async () => { queue.timeoutBenchmarkNs = 1000000n; };
  queue.accurateTimeout = async (call, time) => {
    const t = Number.isFinite(time) && time > 0 ? time : 0;
    tick(t);
    pendingCalls.push(call);
    return Promise.resolve();
  };
  const originalWarn = console.warn;
  const originalLog = console.log;
  const originalError = console.error;
  console.warn = (...parts) => logs.push(['warn', parts.join(' ')]);
  console.log = (...parts) => logs.push(['log', parts.join(' ')]);
  console.error = (...parts) => logs.push(['error', parts.join(' ')]);
  const out = [];
  const resolveLog = [];
  try {
    for (const op of ops) {
      if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
      if (op.bot) {
        for (const key of ['connected', 'ratelimited', 'nullPixels', 'war', 'verifyOk', 'emitError', 'timeSinceConfirm']) {
          if (key in op.bot) bot[key] = op.bot[key];
        }
        if (op.bot.pixels) Object.assign(pixels, op.bot.pixels);
        if (op.bot.warZones) bot.warZones = op.bot.warZones;
        if (op.bot.specialQueueInfo) bot.specialQueueInfo = op.bot.specialQueueInfo;
        bot.getConnection = () => ({
          verify: async () => {
            bot.connectionLog.push(['verify']);
            if (!bot.verifyOk) throw new Error('verify failed');
          },
          timePixel: (qp) => { bot.connectionLog.push(['timePixel', qp.data && qp.data.x, qp.data && qp.data.y]); },
          timeSinceConfirm: () => spec.timeSinceConfirm === undefined ? 0 : spec.timeSinceConfirm,
        });
      }
      switch (op.op) {
        case 'bot': out.push(state(queue, bot, logs)); break;
        case 'add': {
          const raw = JSON.parse(JSON.stringify(op.p || {}));
          if (raw.resolve) raw.resolve = (r) => resolveLog.push(r);
          queue.addToSendQueue(raw);
          out.push(state(queue, bot, logs));
          break;
        }
        case 'read': out.push(queue.readQueue().map((qp) => ({ data: qp.data, speed: qp.speed }))); break;
        case 'pause': queue.pause(); out.push(state(queue, bot, logs)); break;
        case 'start': queue.start(); out.push(state(queue, bot, logs)); break;
        case 'clear': queue.clearQueue(); out.push(state(queue, bot, logs)); break;
        case 'requeue': {
          const raw = JSON.parse(JSON.stringify(op.qp || {}));
          queue.requeueFront(raw);
          out.push(state(queue, bot, logs));
          break;
        }
        case 'configure': queue.configureQueue(op.opts || {}); out.push(state(queue, bot, logs)); break;
        case 'setLoadData': queue.setLoadData(LoadPresets[op.preset] || op.preset || LoadPresets.FAST); out.push({ preset: op.preset || 'FAST', state: state(queue, bot, logs) }); break;
        case 'stats': out.push(queue.getQueueStats()); break;
        case 'speed': {
          queue.setPlacementSpeed(op.value, op.autoFix !== false, !!op.suppress);
          const speeds = [];
          for (let k = 0; k < (op.times || 2); k++) speeds.push(queue.getPlacementSpeed());
          out.push({ speeds, state: state(queue, bot, logs) });
          break;
        }
        case 'penalty': bot.ratelimited = !!op.ratelimited; out.push({ value: queue._rateLimitPenalty(), state: state(queue, bot, logs) }); break;
        case 'burst': out.push({ value: queue._burstGuardDelay(), state: state(queue, bot, logs) }); break;
        case 'record': queue._lastWasProtect = !!op.protect; queue._recordSend(); out.push(state(queue, bot, logs)); break;
        case 'place': {
          const raw = JSON.parse(JSON.stringify(op.pixel || {}));
          if (raw.resolve) raw.resolve = (r) => resolveLog.push(r);
          const result = await settle(queue.placePixel(raw));
          out.push({ result, state: state(queue, bot, logs), resolves: resolveLog.slice() });
          break;
        }
        case 'loop': PixelQueue.prototype.queueLoop.call(queue, !!op.start); out.push(state(queue, bot, logs)); break;
        case 'through': PixelQueue.prototype.goThroughPixels.call(queue); step(1); out.push(state(queue, bot, logs)); break;
        case 'send': {
          const qp = JSON.parse(JSON.stringify(op.qp || {}));
          if (qp.resolve) qp.resolve = (r) => resolveLog.push(r);
          await settle(PixelQueue.prototype.sendPixel.call(queue, qp));
          step(1);
          out.push(state(queue, bot, logs));
          break;
        }
        case 'finishQueue': {
          const cb = () => resolveLog.push('finished');
          queue.finishQueue().then(cb);
          await Promise.resolve();
          out.push({ state: state(queue, bot, logs), resolves: resolveLog.slice() });
          break;
        }
        case 'sort': {
          // A caller-supplied drawing mode: the contract is only
          // mode(pixelSet, hook, hypot). Kept inline so no unrelated module
          // enters the coverage denominator.
          const modeFn = async (pixels, draw, hypot) => {
            for (let x = 0; x < pixels.width; x++) {
              for (let y = 0; y < pixels.height; y++) await draw(x, y);
            }
            return hypot;
          };
          await settle(queue.sortQueue(modeFn));
          out.push(state(queue, bot, logs));
          break;
        }
        case 'applySpeed': {
          if (op.special) bot.specialQueueInfo = op.special;
          const qp = JSON.parse(JSON.stringify(op.qp || { data: { x: 1, y: 1, col: 5 } }));
          if (qp.data.side === undefined) qp.data.side = 1;
          queue.sendQueue = [qp];
          const value = queue.applySpeedChanges(qp);
          out.push({ value: Number.isFinite(value) ? value : 'Infinity', state: state(queue, bot, logs) });
          queue.sendQueue = [];
          break;
        }
        case 'timeout': {
          const result = await settle(queue.accurateTimeout(() => { logs.push(['timeout-called']); }, op.time === undefined ? 0 : op.time));
          out.push({ result: result === undefined ? null : result, state: state(queue, bot, logs) });
          break;
        }
        case 'benchmark': await settle(queue.benchmarkTimeout()); out.push(state(queue, bot, logs)); break;
        case 'resolvePixel': {
          const qp = JSON.parse(JSON.stringify(op.qp || { data: { x: 1, y: 1, col: 5 } }));
          if (qp.resolve) qp.resolve = (r) => resolveLog.push(r);
          await queue.resolvePixel(op.oldCol === undefined ? -1 : op.oldCol, qp);
          out.push({ state: state(queue, bot, logs), resolves: resolveLog.slice() });
          break;
        }
        case 'sendWar': queue.sendWarPackets(); out.push(state(queue, bot, logs)); break;
        case 'tree': await queue.placeTree(op.x || 0, op.y || 0, op.col1 || 5, op.col2 || 6); out.push(state(queue, bot, logs)); break;
        case 'presets': out.push(LoadPresets); break;
        case 'tick': tick(op.ms || 0); out.push({ now: Math.floor(nowNs / 1e6), fired }); break;
        case 'step': {
          const count = step(op.n === undefined ? 20 : op.n);
          out.push({ count, now: Math.floor(nowNs / 1e6), fired, state: state(queue, bot, logs), resolves: resolveLog.slice() });
          break;
        }
        default: throw new Error('unknown op: ' + op.op);
      }
    }
  } finally {
    timers = [];
    immediates = [];
    global.setTimeout = originalSetTimeout;
    global.setImmediate = originalSetImmediate;
    global.clearTimeout = originalClearTimeout;
    // Date stays non-writable for the process lifetime.
    process.hrtime.bigint = originalHrtime;
    console.warn = originalWarn;
    console.log = originalLog;
    console.error = originalError;
  }
  return out;
}

module.exports = { runOps };
