// Characterization harness for dist/bot/PixelQueue.js (wave e).
// The perpetual queueLoop is stubbed so the deterministic public state can be
// recorded; timing-sensitive send/pacing helpers use the pinned clock.
// Optional external pin so the shim and the Rust port see the same Date.now()
// during deviation hunts (rust-anything supplies this while recording).
if (process.env.RUST_ANYTHING_NOW_MS) {
  const pinned = Number(process.env.RUST_ANYTHING_NOW_MS);
  Date.now = () => pinned;
}
const { PixelQueue, LoadPresets } = require('../../pxpbot/resources/app/dist/bot/PixelQueue.js');
const { Canvas } = require('../../pxpbot/resources/app/dist/util/canvas/Canvas.js');

function state(queue, bot, logs) {
  const strip = (qp) => (qp ? {
    data: qp.data,
    speed: qp.speed === undefined ? null : qp.speed,
    requeued: !!qp._requeued,
    resolve: !!qp.resolve,
  } : null);
  return {
    send: queue.sendQueue.map(strip),
    paused: queue.pausedQueue.map(strip),
    resend: queue.resendQueue.map(strip),
    indexKeys: [...queue._queueIndex.keys()].sort(),
    pausedFlag: queue.paused,
    started: queue.startedQueue,
    prevPlaceValue: queue.prevPlaceValue,
    counters: {
      rlStrikes: queue._rlStrikes, rlLastHit: queue._rlLastHit,
      burstHits: queue._burstGuardHits, drawSent: queue._drawSent,
      protectSent: queue._protectSent, preclaimed: queue._preclaimCount,
    },
    timestamps: queue._sendTimestamps,
    bot: { rate: bot.rate, checkRate: bot.checkRate, suppress: bot.suppress, maxPixelWait: bot.maxPixelWait },
    logs: logs.slice(),
  };
}

async function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  const spec = (ops.find((o) => o && o.bot) || {}).bot || {};
  const logs = [];
  const emits = [];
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
    sysParams: { warnRuleBreakage: !!spec.warnRuleBreakage },
    isValidPosition: (x, y) => x >= 0 && y >= 0 && x < 10000 && y < 10000,
    isValidColor: (col) => Canvas.isValidColor(col),
    getPixelAt: (x, y) => (pixels[`${x},${y}`] === undefined ? -1 : pixels[`${x},${y}`]),
    getRegionAt: () => ({ canBot: true, name: 'region' }),
    updateProtection: (protect, x, y, col) => { logs.push(['protect', protect, x, y, col]); },
    emit: (packet, data) => { emits.push([packet, data]); },
  };
  const queue = new PixelQueue(bot);
  queue.queueLoop = () => {}; // deterministic state only
  const originalWarn = console.warn;
  const originalLog = console.log;
  console.warn = (...parts) => logs.push(['warn', parts.join(' ')]);
  console.log = (...parts) => logs.push(['log', parts.join(' ')]);
  const out = [];
  try {
    for (const op of ops) {
      if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
      switch (op.op) {
        case 'add': {
          const p = Object.assign({}, op.p || {});
          if (p.resolve) p.resolve = () => {};
          queue.addToSendQueue(p);
          out.push(state(queue, bot, logs));
          break;
        }
        case 'read':
          out.push(queue.readQueue().map((qp) => ({ data: qp.data, speed: qp.speed })));
          break;
        case 'pause':
          queue.pause();
          out.push(state(queue, bot, logs));
          break;
        case 'start':
          queue.start();
          out.push(state(queue, bot, logs));
          break;
        case 'clear':
          queue.clearQueue();
          out.push(state(queue, bot, logs));
          break;
        case 'requeue': {
          const qp = Object.assign({}, op.qp || {});
          queue.requeueFront(qp);
          out.push(state(queue, bot, logs));
          break;
        }
        case 'configure':
          queue.configureQueue(op.opts || {});
          out.push(state(queue, bot, logs));
          break;
        case 'setLoadData':
          queue.setLoadData(LoadPresets[op.preset] || op.preset || LoadPresets.FAST);
          out.push({ preset: op.preset || 'FAST', state: state(queue, bot, logs) });
          break;
        case 'stats':
          out.push(queue.getQueueStats());
          break;
        case 'speed': {
          const arg = op.value;
          queue.setPlacementSpeed(arg, op.autoFix !== false, !!op.suppress);
          const speeds = [];
          for (let i = 0; i < (op.times || 2); i++) speeds.push(queue.getPlacementSpeed());
          out.push({ speeds, state: state(queue, bot, logs) });
          break;
        }
        case 'penalty':
          bot.ratelimited = !!op.ratelimited;
          out.push({ value: queue._rateLimitPenalty(), state: state(queue, bot, logs) });
          break;
        case 'burst':
          out.push({ value: queue._burstGuardDelay(), state: state(queue, bot, logs) });
          break;
        case 'record':
          queue._lastWasProtect = !!op.protect;
          queue._recordSend();
          out.push(state(queue, bot, logs));
          break;
        case 'place': {
          const result = await queue.placePixel(op.pixel || {});
          out.push({ result, state: state(queue, bot, logs), emits });
          break;
        }
        case 'presets':
          out.push(LoadPresets);
          break;
        default:
          throw new Error('unknown op: ' + op.op);
      }
    }
  } finally {
    console.warn = originalWarn;
    console.log = originalLog;
  }
  return out;
}

module.exports = { runOps };
