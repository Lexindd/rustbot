// Characterization harness for `pxpbot/resources/app/dist/util/data`.
// One `runOps(ops)` call replays a sequence against the five compiled modules.
// Stateful ModeConfigs (ROTATE, OFFSET, SPLICE, MIRROR, STEP, ...) are reset
// before each op so sequences stay independent, like a fresh module process.
const color = require('../../pxpbot/resources/app/dist/util/data/Color.js');
const data = require('../../pxpbot/resources/app/dist/util/data/Data.js');
const errors = require('../../pxpbot/resources/app/dist/util/data/Errors.js');
const statistics = require('../../pxpbot/resources/app/dist/util/data/Statistics.js');
const modes = require('../../pxpbot/resources/app/dist/util/data/Modes.js');

const ENUMS = {
  Color: color.Color,
  BoardTemplate: data.BoardTemplate,
  BrushTypes: data.BrushTypes,
  QueueSide: data.QueueSide,
  PPError: errors.PPError,
  StatType: statistics.StatType,
};

function pixelsOf(spec) {
  const s = spec || {};
  return { width: s.width || 0, height: s.height || 0, pixels: s.pixels || [] };
}

function resetConfig(name) {
  const fn = modes.ModeConfigs[name];
  if (!fn) throw new Error('unknown config: ' + name);
  switch (name) {
    case 'ROTATE':
      fn.cx = undefined;
      fn.cy = undefined;
      fn.angle = Math.PI / 2;
      break;
    case 'CENTRAL_SORT':
    case 'DIAMOND_SORT':
      fn.cx = undefined;
      fn.cy = undefined;
      break;
    case 'OFFSET':
      fn.offset = 0;
      fn.offpercent = 0;
      break;
    case 'SPLICE':
      fn.startIndex = 0;
      fn.endIndex = -1;
      fn.removeAmount = 0;
      fn.removeFlag = true;
      break;
    case 'MIRROR':
      fn.horizontal = true;
      fn.vertical = false;
      break;
    case 'STEP':
      fn.everyStep = 1;
      fn.removeFlag = true;
      break;
    default:
      break;
  }
}

function configure(name, opts) {
  const fn = modes.ModeConfigs[name];
  for (const [key, value] of Object.entries(opts || {})) {
    switch (key) {
      case 'center':
        if (typeof fn.center === 'function') fn.center(value[0], value[1]);
        break;
      case 'degrees':
        if (typeof fn.degrees === 'function') fn.degrees(value);
        break;
      case 'radians':
        if (typeof fn.radians === 'function') fn.radians(value);
        break;
      case 'percent':
        if (typeof fn.percent === 'function') fn.percent(value);
        break;
      case 'amount':
        if (typeof fn.amount === 'function') fn.amount(value);
        break;
      case 'start':
        if (typeof fn.start === 'function') fn.start(value);
        break;
      case 'end':
        if (typeof fn.end === 'function') fn.end(value);
        break;
      case 'remove':
        if (typeof fn.remove === 'function') fn.remove(value);
        break;
      case 'every':
        if (typeof fn.every === 'function') fn.every(value);
        break;
      case 'horizontalMirror':
        if (typeof fn.horizontalMirror === 'function') fn.horizontalMirror();
        break;
      case 'verticalMirror':
        if (typeof fn.verticalMirror === 'function') fn.verticalMirror();
        break;
      default:
        throw new Error('unknown config option: ' + key);
    }
  }
}

function configsOf(specs) {
  return (specs || []).map((spec) => {
    const name = typeof spec === 'string' ? spec : spec.name;
    resetConfig(name);
    configure(name, typeof spec === 'string' ? {} : spec.opts);
    return modes.ModeConfigs[name];
  });
}

function withLocale(locale, fn) {
  if (locale === undefined || locale === null) return fn();
  const original = Number.prototype.toLocaleString;
  Number.prototype.toLocaleString = function () {
    return original.call(this, locale);
  };
  try {
    return fn();
  } finally {
    Number.prototype.toLocaleString = original;
  }
}

function statLine(op) {
  const writes = [];
  const originalSetInterval = global.setInterval;
  const originalWrite = process.stdout.write;
  const originalClear = process.stdout.clearLine;
  const originalCursor = process.stdout.cursorTo;
  const originalLog = console.log;
  let tick = null;
  global.setInterval = (fn) => {
    tick = fn;
    return 0;
  };
  process.stdout.write = (text) => {
    writes.push(String(text));
    return true;
  };
  process.stdout.clearLine = () => {};
  process.stdout.cursorTo = () => {};
  console.log = (text) => {
    writes.push(String(text));
  };
  try {
    const b = op.bot || {};
    const bot = {
      getStatistics: () => b.stats || statistics.defaultStatistics(),
      lagAmount: b.lagAmount,
      pixelQueue: b.pixelQueue,
      loadData: b.loadData,
    };
    const result = withLocale(op.locale, () => {
      statistics.startStatPrinter(bot, op.options || {});
      if (!tick) throw new Error('startStatPrinter registered no interval');
      tick();
      return { line: writes.join(''), ticks: 1 };
    });
    return result;
  } finally {
    global.setInterval = originalSetInterval;
    process.stdout.write = originalWrite;
    process.stdout.clearLine = originalClear;
    process.stdout.cursorTo = originalCursor;
    console.log = originalLog;
  }
}

function runOne(op) {
  if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
  const a = op.args || [];
  const name = op.op;
  const pixels = pixelsOf(op.pixels || a[1]);
  switch (name) {
    case 'enum':
      return ENUMS[op.mod] === undefined ? null : ENUMS[op.mod][op.key] ?? null;
    case 'enumRev':
      return ENUMS[op.mod] === undefined ? null : ENUMS[op.mod][op.value] ?? null;
    case 'enumKeys':
      return Object.keys(ENUMS[op.mod] || {});
    case 'errorMessage':
      return errors.ErrorMessages[op.code] ?? null;
    case 'errorMessageKeys':
      return Object.keys(errors.ErrorMessages);
    case 'defaultStatistics':
      return statistics.defaultStatistics();
    case 'statLine':
      return statLine(op);
    case 'base': {
      const fn = modes.BaseModes[op.name];
      if (!fn) throw new Error('unknown base mode: ' + op.name);
      if (op.name === 'FIBONACCI') {
        // Static setter on the compiled function; reset after the op so
        // sequences stay independent (ADR-027).
        const c = op.opts && op.opts.center;
        fn.center(c ? c[0] : undefined, c ? c[1] : undefined);
        try {
          return fn(pixels);
        } finally {
          fn.center(undefined, undefined);
        }
      }
      return fn(pixels);
    }
    case 'sort':
    case 'of': {
      // `Modes.of` awaits a hook per coordinate; `Modes.toSort` returns the
      // same coordinate sequence synchronously. verify-of.js checks that
      // equivalence before these cases are recorded (ADR-024).
      const base = modes.BaseModes[op.base];
      if (!base) throw new Error('unknown base mode: ' + op.base);
      return modes.Modes.toSort(base, configsOf(op.configs))(pixels);
    }
    case 'config': {
      const fn = modes.ModeConfigs[op.name];
      if (!fn) throw new Error('unknown config: ' + op.name);
      resetConfig(op.name);
      configure(op.name, op.opts);
      return fn(op.coords || [], pixels, op.hypot === 'hypot' ? Math.hypot : undefined, modes.BaseModes[op.base]);
    }
    case 'modeConstants':
      // The two public composed modes: FROM_CENTER, TO_CENTER.
      return [modes.Modes.FROM_CENTER ? 1 : 0, modes.Modes.TO_CENTER ? 1 : 0];
    default:
      throw new Error('unknown op: ' + name);
  }
}

function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  // HAMILTONIAN_SNAKE times itself with console.time; keep harness stdout clean.
  const time = console.time;
  const timeEnd = console.timeEnd;
  console.time = () => {};
  console.timeEnd = () => {};
  try {
    return ops.map(runOne);
  } finally {
    console.time = time;
    console.timeEnd = timeEnd;
  }
}

module.exports = { runOps };
