// Characterization inputs for wave (d) part 3. Real PNG and real GIF bytes
// come from the app's own node_modules; GIF frames are decoded to raw RGBA.
const fs = require('fs');
const path = require('path');
const root = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app');
const Jimp = require(path.join(root, 'node_modules', 'jimp'));
const { Canvas } = require(path.join(root, 'dist', 'util', 'canvas', 'Canvas.js'));

(async () => {
  const png = await Jimp.read(path.join(root, 'node_modules', 'app-builder-lib', 'templates', 'icons', 'electron-linux', '16x16.png'));
  const gridFromPng = (img) => {
    const out = [];
    for (let x = 0; x < img.bitmap.width; x++) {
      out[x] = [];
      for (let y = 0; y < img.bitmap.height; y++) {
        const c = Jimp.intToRGBA(img.getPixelColor(x, y));
        out[x][y] = c.a === 0 ? null : Canvas.getClosestColorId(c.r, c.g, c.b);
      }
    }
    return { width: img.bitmap.width, height: img.bitmap.height, pixels: out };
  };
  const pngPixels = gridFromPng(png);
  const smallPixels = {
    width: 3, height: 2,
    pixels: [[5, 7], [8, 9], [20, -5]],
  };
  const gifBytes = (name) => Array.from(fs.readFileSync(path.join(root, 'node_modules', 'gifwrap', 'test', 'fixtures', name)));
  const gif1 = gifBytes('countConstantDelay1.gif');
  const gif2 = gifBytes('threeFrameMonoTrans.gif');
  const cases = [];
  const add = (name, ops) => cases.push({ name, ops });

  add('draw-real-png', [
    { op: 'drawImage', image: { x: 1, y: 2, pixels: pngPixels.pixels } },
  ]);
  add('draw-small', [
    { op: 'drawImage', image: { x: 0, y: 0, pixels: smallPixels.pixels } },
    { op: 'drawImage', image: { x: 2, y: 3, pixels: smallPixels.pixels, protect: true, fullProtect: true } },
  ]);
  add('gif-data-constant', [{ op: 'gifData', bytes: gif1 }]);
  add('gif-data-trans', [{ op: 'gifData', bytes: gif2 }]);
  add('anim-set', [
    { op: 'animSet', modeKind: 'ROWS', animation: { x: 0, y: 0, frames: [[smallPixels.pixels, 10], [smallPixels.pixels, 20]], repeat: 2 } },
  ]);
  add('anim-set-timings', [
    { op: 'animSet', modeKind: 'ROWS', animation: { x: 1, y: 1, frames: [[smallPixels.pixels, 0], [smallPixels.pixels, 0]], timings: [3, 7], repeat: 1, wipe: true } },
  ]);
  add('anim-gif', [
    { op: 'animGif', modeKind: 'ROWS', bytes: gif1, animation: { x: 0, y: 0, repeat: 1 } },
  ]);
  add('anim-gif-transparent', [
    { op: 'animGif', modeKind: 'ROWS', bytes: gif2, animation: { x: 1, y: 1, repeat: 1, transparent: { r: 255, g: 255, b: 255 } } },
  ]);
  add('errors', [
    { op: 'errors', cases: [{ animation: {} }, { animation: { path: 'D:/no.gif', type: 0 } }] },
  ]);

  const pngRaw = Array.from(png.bitmap.data);
  const pngBitmap = { width: png.bitmap.width, height: png.bitmap.height, data: pngRaw };
  add('error-unknown-op', [{ op: 'notAnOp' }]);
  add('resize-down-8', [{ op: 'resizeImage', bitmap: pngBitmap, width: 8, height: 8 }]);
  add('resize-up-24', [{ op: 'resizeImage', bitmap: pngBitmap, width: 24, height: 24 }]);
  add('resize-width-only', [{ op: 'resizeImage', bitmap: pngBitmap, width: 32, height: 16 }]);
  add('resize-height-only', [{ op: 'resizeImage', bitmap: pngBitmap, width: 16, height: 32 }]);
  add('resize-auto', [{ op: 'resizeImage', bitmap: pngBitmap, width: -1, height: 8 }]);

  const out = path.join(__dirname, '..', 'record-harness-draw3', 'inputs.jsonl');
  const lines = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
  fs.writeFileSync(out, lines.join('\n') + '\n');
  fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
  console.log(`${cases.length} input sequences -> ${out}`);
})();
