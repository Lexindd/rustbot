// Characterization harness for wave (d) part 2: ImageEffects + ImageUtil.
// Real PNG samples are decoded once in make-inputs.js and supplied as raw RGBA;
// the harness never compares compressed PNG bytes.
const Jimp = require('../../pxpbot/resources/app/node_modules/jimp');
const { FilterMode, EffectMode } = require('../../pxpbot/resources/app/dist/util/drawing/ImageEffects.js');
const { ImageUtil } = require('../../pxpbot/resources/app/dist/util/drawing/ImageUtil.js');
const { Canvas } = require('../../pxpbot/resources/app/dist/util/canvas/Canvas.js');

function makeImage(bitmap) {
  const w = bitmap.width;
  const h = bitmap.height;
  const data = bitmap.data.slice();
  return {
    bitmap: { width: w, height: h, data },
    getPixelColor(x, y) {
      const at = (y * w + x) * 4;
      return Jimp.rgbaToInt(data[at], data[at + 1], data[at + 2], data[at + 3]);
    },
    resize(nw, nh) {
      if (nw === Jimp.AUTO) nw = Math.round(w * nh / h);
      if (nh === Jimp.AUTO) nh = Math.round(h * nw / w);
      const out = new Array(nw * nh * 4).fill(255);
      for (let y = 0; y < nh; y++) {
        for (let x = 0; x < nw; x++) {
          const sx = Math.min(w - 1, Math.floor(x * w / nw));
          const sy = Math.min(h - 1, Math.floor(y * h / nh));
          const from = (sy * w + sx) * 4;
          const to = (y * nw + x) * 4;
          for (let c = 0; c < 4; c++) out[to + c] = data[from + c];
        }
      }
      return makeImage({ width: nw, height: nh, data: out });
    },
  };
}

function effectByName(name) {
  const fn = EffectMode[name || 'NONE'];
  if (!fn) throw new Error('unknown effect: ' + name);
  return fn;
}

function filterByName(name) {
  const fn = FilterMode[name || 'STANDARD'];
  if (!fn) throw new Error('unknown filter: ' + name);
  return fn;
}

async function runOne(op) {
  if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
  const a = op.args || [];
  const img = op.bitmap ? makeImage(op.bitmap) : null;
  switch (op.op) {
    case 'effect': {
      const out = effectByName(op.effect)({ r: a[0], g: a[1], b: a[2], a: a[3] });
      return [out.r, out.g, out.b, out.a];
    }
    case 'filter': {
      const fn = filterByName(op.mode);
      const result = fn(img, effectByName(op.effect));
      return result;
    }
    case 'closestColor':
      return Canvas.getClosestColorId(a[0], a[1], a[2]);
    case 'applyJimp': {
      const data = { width: op.width, height: op.height, pixels: [] };
      const dims = ImageUtil.applyJimp(
        op.width, op.height, filterByName(op.mode), effectByName(op.effect),
        data, op.err || null, img,
      );
      return { dims, data };
    }
    case 'utilPixels': {
      const data = await ImageUtil.getPixelData(
        op.width || 0, op.height || 0, filterByName(op.mode), effectByName(op.effect),
        op.headers || (() => ({})), op.boardId || 6, null, null, op.pixels || null, null,
      );
      return data;
    }
    case 'utilBuffer': {
      const buffer = Buffer.from(op.bytes || []);
      const originalRead = Jimp.read;
      Jimp.read = async () => makeImage(op.bitmap);
      try {
        return await ImageUtil.getPixelData(
          op.width || 0, op.height || 0, filterByName(op.mode), effectByName(op.effect),
          op.headers || (() => ({})), op.boardId || 6, null, null, null, buffer,
        );
      } finally {
        Jimp.read = originalRead;
      }
    }
    case 'utilErrors': {
      const out = [];
      const cases = op.cases || [];
      for (const c of cases) {
        try {
          const data = await ImageUtil.getPixelData(
            c.width || 0, c.height || 0, filterByName(c.mode), effectByName(c.effect),
            c.headers || (() => ({})), c.boardId || 6, c.path || null, c.url || null,
            c.pixels || null, c.bytes ? Buffer.from(c.bytes) : null,
          );
          out.push({ ok: data });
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
  const out = [];
  for (const op of ops) out.push(await runOne(op));
  return out;
}

module.exports = { runOps };
