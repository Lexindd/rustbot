// Characterization harness for dist/util/canvas/Canvas.js (wave c).
// `runOps(ops)` replays a sequence against the compiled module with synthetic
// network/image inputs. Async ops are awaited; the export is async.
const fs = require('fs');
const path = require('path');
const Jimp = require('../../pxpbot/resources/app/node_modules/jimp');
const pako = require('../../pxpbot/resources/app/node_modules/pako');
const canvasModule = require('../../pxpbot/resources/app/dist/util/canvas/Canvas.js');
const Canvas = canvasModule.Canvas;
const { BoardTemplate } = require('../../pxpbot/resources/app/dist/util/data/Data.js');
const { Color } = require('../../pxpbot/resources/app/dist/util/data/Color.js');

const CANVAS_DIR = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', 'util', 'canvas');

function makeImage(bitmap) {
  const w = bitmap.width;
  const h = bitmap.height;
  const data = bitmap.data;
  return {
    bitmap: { width: w, height: h, data },
    getPixelColor(x, y) {
      const i = (y * w + x) * 4;
      return Jimp.rgbaToInt(data[i], data[i + 1], data[i + 2], data[i + 3]);
    },
    setPixelColor(color, x, y) {
      const rgba = Jimp.intToRGBA(color);
      const i = (y * w + x) * 4;
      data[i] = rgba.r;
      data[i + 1] = rgba.g;
      data[i + 2] = rgba.b;
      data[i + 3] = rgba.a;
    },
    scale() { return this; },
    resize() { return this; },
    async writeAsync() { return undefined; },
  };
}

function makeContext(ops) {
  const spec = (ops.find((o) => o && o.canvas) || {}).canvas || {};
  const w = spec.width === undefined ? 4 : spec.width;
  const h = spec.height === undefined ? 3 : spec.height;
  const data = spec.data === undefined ? [] : spec.data;
  const serverClient = {
    boardID: spec.boardId === undefined ? 6 : spec.boardId,
    canvasData: data,
    width: w,
    height: h,
    template: spec.template === undefined ? 0 : spec.template,
    userID: 42,
    uidManager: {},
    username: 'tester',
  };
  const canvas = canvasModule.createFromClient(serverClient);
  return { canvas, spec, captures: [] };
}

function pixelGrid(canvas, w, h) {
  const out = [];
  for (let y = 0; y < h; y++) {
    const row = [];
    for (let x = 0; x < w; x++) row.push(canvas.getPixelAt(x, y));
    out.push(row);
  }
  return out;
}

async function runOne(op, ctx) {
  if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
  const a = op.args || [];
  const c = ctx.canvas;
  switch (op.op) {
    case 'colorMap':
      return op.map === 'colorToRgbInt' ? Canvas.colorToRgbInt : Canvas[op.map] || {};
    case 'getColorId':
      return Canvas.getColorId(a[0], a[1], a[2]);
    case 'getClosestColorId':
      return Canvas.getClosestColorId(a[0], a[1], a[2], a[3]);
    case 'isValidColor':
      return Canvas.isValidColor(op.col);
    case 'getRandomColor':
      return Canvas.getRandomColor();
    case 'getColors':
      return Canvas.getColors();
    case 'getColorIds':
      return c.getColorIds();
    case 'createNDArray': {
      const arr = c.createNDArray(a[0], a[1]);
      const out = [];
      for (let y = 0; y < Math.min(a[1], 8); y++) {
        const row = [];
        for (let x = 0; x < Math.min(a[0], 8); x++) row.push(arr.get(x, y));
        out.push(row);
      }
      return { width: a[0], height: a[1], sample: out };
    }
    case 'loadFromCanvasData':
      c.loadFromCanvasData(a[0], a[1], a[2]);
      return { state: c.canvasState, width: c.canvasWidth, height: c.canvasHeight, grid: pixelGrid(c, a[1], a[2]) };
    case 'loadCanvasData':
      c.loadCanvasData(a[0]);
      return { state: c.canvasState, packetData: c.canvasPacketData };
    case 'loadPixelData':
      c.loadPixelData(a[0]);
      return { state: c.canvasState, delayed: c.delayedPixelPacketData };
    case 'loadPixels':
      c.loadPixels(a[0]);
      return { grid: pixelGrid(c, ctx.spec.width || 4, ctx.spec.height || 3) };
    case 'finishCanvas':
      c.finishCanvas();
      return { state: c.canvasState, grid: pixelGrid(c, ctx.spec.width || 4, ctx.spec.height || 3) };
    case 'setCanvasState':
      c.setCanvasState(a[0]);
      return c.canvasState;
    case 'resolve': {
      let called = 0;
      c.resolve(() => { called += 1; });
      return called;
    }
    case 'setPixelData':
      c.setPixelData(a[0], a[1], a[2], a[3], a[4], a[5]);
      return { grid: pixelGrid(c, ctx.spec.width || 4, ctx.spec.height || 3) };
    case 'getPixelAt':
      return c.getPixelAt(a[0], a[1]);
    case 'isValidPosition':
      return c.isValidPosition(a[0], a[1]);
    case 'setHeaders':
      c.setHeaders(op.headers);
      return c.headers || null;
    case 'region':
      return c.getRegionAt(a[0], a[1]);
    case 'decodeVarInt': {
      const buf = Buffer.from(op.bytes || []);
      const v = c.decodeVarInt(buf, a[0] || 0);
      return v;
    }
    case 'regionData': {
      // Feed real mapdata.bin bytes (or a supplied real slice) through the
      // original decoder by temporarily stubbing fs.readFileSync.
      const bytes = op.bytes === undefined
        ? fs.readFileSync(path.join(CANVAS_DIR, 'mapdata.bin'))
        : Buffer.from(op.bytes);
      const original = fs.readFileSync;
      fs.readFileSync = (p) => {
        if (String(p).endsWith('mapdata.bin')) return bytes;
        return original(p);
      };
      try {
        const probe = canvasModule.createFromClient({
          ...(ctx.spec.canvas || {}),
          boardID: 6,
          template: BoardTemplate.PIXEL_WORLD_WAR,
          canvasData: [], width: 2, height: 2,
        });
        const rd = probe.regionData;
        const samples = [];
        for (const [x, y] of op.probes || [[0, 0], [1, 1], [10, 10], [100, 100]]) {
          samples.push(rd[x] && rd[x][y] !== undefined ? rd[x][y] : null);
        }
        let checksum = 2166136261;
        for (let x = 0; x < rd.length; x++) {
          const row = rd[x] || [];
          for (let y = 0; y < row.length; y++) {
            checksum = Math.imul(checksum ^ row[y], 16777619) >>> 0;
          }
        }
        return { rows: rd.length, cols: rd[0] ? rd[0].length : 0, samples, checksum };
      } finally {
        fs.readFileSync = original;
      }
    }
    case 'oceanData': {
      // Compare DECOMPRESSED values, never compressed bytes.
      const compressed = fs.readFileSync(path.join(CANVAS_DIR, 'disttoocean.zbin'));
      const buffer = Buffer.from(pako.inflate(compressed));
      const width = buffer.readUInt32LE(0);
      const height = buffer.readUInt32LE(4);
      const count = width * height;
      const samples = (op.probes || [0, 1, 100, 1000]).map((idx) =>
        idx < count ? buffer.readUInt16LE(8 + idx * 2) : null);
      let checksum = 2166136261;
      for (let i = 0; i < count; i++) {
        checksum = Math.imul(checksum ^ buffer.readUInt16LE(8 + i * 2), 16777619) >>> 0;
      }
      return { width, height, samples, checksum, scale: c.distToOceanScale };
    }
    case 'getDistanceToOcean': {
      // Use a real decompressed buffer through the original method.
      const compressed = fs.readFileSync(path.join(CANVAS_DIR, 'disttoocean.zbin'));
      const buffer = Buffer.from(pako.inflate(compressed));
      c.distToOceanWidth = buffer.readUInt32LE(0);
      c.distToOceanHeight = buffer.readUInt32LE(4);
      const count = c.distToOceanWidth * c.distToOceanHeight;
      c.distToOceanData = new Uint16Array(count);
      for (let i = 0; i < count; i++) c.distToOceanData[i] = buffer.readUInt16LE(8 + i * 2);
      try {
        return c.getDistanceToOcean(a[0], a[1]);
      } catch (e) {
        return { error: e.message };
      }
    }
    case 'createImage': {
      // Stub Jimp.read/write with raw RGBA so no PNG bytes enter the cases.
      const bitmap = op.bitmap || { width: 2, height: 2, data: [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 204, 204, 204, 255] };
      const originalRead = Jimp.read;
      Jimp.read = async () => makeImage({ ...bitmap, data: bitmap.data.slice() });
      try {
        c.canvasWidth = bitmap.width;
        c.canvasHeight = bitmap.height;
        const image = await c.createImage(op.settings || {});
        const d = image.bitmap.data;
        return { width: image.bitmap.width, height: image.bitmap.height, data: Array.from(d) };
      } finally {
        Jimp.read = originalRead;
      }
    }
    case 'getItemData':
      return c.getItemData(op.id);
    default:
      throw new Error('unknown op: ' + op.op);
  }
}

async function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  const ctx = makeContext(ops);
  const out = [];
  for (const op of ops) out.push(await runOne(op, ctx));
  return out;
}

module.exports = { runOps };
