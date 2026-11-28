// Characterization harness for wave (d) part 3: ImageDrawer + AnimationDrawer.
// GIF frames are compared as decoded RGBA canvases (delays + disposal), never
// as compressed bytes. Bot.js is stubbed only for tsc metadata.
const fs = require('fs');
const gifuct = require('../../pxpbot/resources/app/node_modules/gifuct-js');
const Jimp = require('../../pxpbot/resources/app/node_modules/jimp');
const { loadCompiled } = require('./load-compiled');
const { Canvas } = require('../../pxpbot/resources/app/dist/util/canvas/Canvas.js');
const { ImageDrawer } = loadCompiled('util/drawing/ImageDrawer.js', 'require("../../bot/Bot")');
const { AnimationDrawer } = loadCompiled('util/drawing/AnimationDrawer.js', 'require("../../bot/Bot")');
const { Modes, BaseModes } = require('../../pxpbot/resources/app/dist/util/data/Modes.js');

function makeBot(delays) {
  const placed = [];
  const protection = [];
  const draws = [];
  const bot = {
    stats: { images: { drawing: 0, finished: 0 }, animations: { playing: 0, finished: 0 } },
    boardId: 6,
    getPixelAt: () => -1,
    getClosestColorId: (r, g, b) => Canvas.getClosestColorId(r, g, b),
    headers: (type) => ({ type, boardId: 6 }),
    placePixel: async (p) => {
      const idx = placed.length;
      placed.push([p.x, p.y, p.col]);
      return idx;
    },
    protect: (x, y, col, replace) => { protection.push([x, y, col, replace === undefined ? null : replace]); },
    drawImage: async (image) => {
      const result = await ImageDrawer.drawImage(bot, image);
      draws.push({
        x: image.x, y: image.y,
        pixels: image.pixels || null,
        replace: (image.replace || []).length,
        results: result,
      });
      return result;
    },
    _placed: placed,
    _protection: protection,
    _draws: draws,
    _delays: delays,
  };
  return bot;
}

function gifFrames(bytes) {
  const gif = gifuct.parseGIF(Buffer.from(bytes));
  const frames = gifuct.decompressFrames(gif, true);
  const width = gif.lsd.width;
  const height = gif.lsd.height;
  let canvas = new Uint8Array(width * height * 4);
  let restore = null;
  let previous = null;
  const out = [];
  for (const frame of frames) {
    if (restore) {
      canvas = restore;
      restore = null;
    } else if (previous && previous.disposalType === 2) {
      for (let y = previous.dims.top; y < previous.dims.top + previous.dims.height; y++) {
        for (let x = previous.dims.left; x < previous.dims.left + previous.dims.width; x++) {
          if (x < 0 || y < 0 || x >= width || y >= height) continue;
          const at = (y * width + x) * 4;
          canvas[at] = canvas[at + 1] = canvas[at + 2] = canvas[at + 3] = 0;
        }
      }
    }
    if (frame.disposalType === 3) restore = canvas.slice();
    const dims = frame.dims;
    const patch = frame.patch;
    for (let y = 0; y < dims.height; y++) {
      for (let x = 0; x < dims.width; x++) {
        const dx = dims.left + x;
        const dy = dims.top + y;
        if (dx < 0 || dy < 0 || dx >= width || dy >= height) continue;
        const from = (y * dims.width + x) * 4;
        if (patch[from + 3] === 0) continue;
        const to = (dy * width + dx) * 4;
        for (let c = 0; c < 4; c++) canvas[to + c] = patch[from + c];
      }
    }
    out.push({
      rgba: Array.from(canvas),
      delay: frame.delay,
      disposalType: frame.disposalType,
      dims: { left: dims.left, top: dims.top, width: dims.width, height: dims.height },
    });
    previous = frame;
  }
  return { width, height, frames: out };
}

async function runOne(op, bot) {
  if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
  switch (op.op) {
    case 'drawImage': {
      const result = await ImageDrawer.drawImage(bot, op.image || {});
      return {
        results: result,
        placed: bot._placed.slice(),
        protection: bot._protection.slice(),
        stats: bot.stats.images,
      };
    }
    case 'resizeImage': {
      const bitmap = op.bitmap;
      const img = new Jimp(bitmap.width, bitmap.height);
      img.bitmap.data = Buffer.from(bitmap.data);
      const out = img.resize(op.width, op.height, Jimp.RESIZE_BILINEAR);
      return { width: out.bitmap.width, height: out.bitmap.height, data: Array.from(out.bitmap.data) };
    }
    case 'gifData':
      return gifFrames(op.bytes || []);
    case 'animSet': {
      const animation = Object.assign({}, op.animation || {});
      if (op.modeKind === 'ROWS') animation.mode = () => Modes.of(BaseModes.ROWS);
      await AnimationDrawer.playAnimation(bot, animation);
      return {
        draws: bot._draws.slice(),
        placed: bot._placed.slice(),
        delays: bot._delays.slice(),
        stats: bot.stats.animations,
      };
    }
    case 'animGif': {
      const bytes = Buffer.from(op.bytes || []);
      const originalExists = fs.existsSync;
      const originalRead = fs.readFileSync;
      fs.existsSync = (p) => String(p).endsWith('.gif') ? true : originalExists(p);
      fs.readFileSync = (p) => String(p).endsWith('.gif') ? bytes : originalRead(p);
      try {
        const animation = Object.assign({ path: 'fake.gif', type: 0 }, op.animation || {});
        if (op.modeKind === 'ROWS') animation.mode = () => Modes.of(BaseModes.ROWS);
        await AnimationDrawer.playAnimation(bot, animation);
      } finally {
        fs.existsSync = originalExists;
        fs.readFileSync = originalRead;
      }
      return {
        draws: bot._draws.map((d) => ({ x: d.x, y: d.y, replace: d.replace, results: d.results })),
        placed: bot._placed.slice(),
        delays: bot._delays.slice(),
        stats: bot.stats.animations,
      };
    }
    case 'errors': {
      const out = [];
      for (const c of op.cases || []) {
        try {
          await AnimationDrawer.playAnimation(bot, c.animation || {});
          out.push({ ok: true });
        } catch (e) {
          out.push({ error: e.message });
        }
      }
      return out;
    }
    default:
      throw new Error('unknown op: ' + op.op);
  }
}

async function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  const delays = [];
  const originalTimeout = global.setTimeout;
  global.setTimeout = (fn, ms) => { delays.push(ms === undefined ? 0 : ms); fn(); return 0; };
  try {
    const bot = makeBot(delays);
    const out = [];
    for (const op of ops) out.push(await runOne(op, bot));
    return out;
  } finally {
    global.setTimeout = originalTimeout;
  }
}

module.exports = { runOps };
