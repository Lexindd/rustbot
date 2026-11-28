// Characterization inputs for wave (d) part 2. Uses a REAL 16x16 PNG sample
// from the app's node_modules, decoded once by Jimp into raw RGBA.
const fs = require('fs');
const path = require('path');
const Jimp = require('../../pxpbot/resources/app/node_modules/jimp');
const sample = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'node_modules',
  'app-builder-lib', 'templates', 'icons', 'electron-linux', '16x16.png');

(async () => {
  const image = await Jimp.read(sample);
  const bitmap = {
    width: image.bitmap.width,
    height: image.bitmap.height,
    data: Array.from(image.bitmap.data),
  };
  const cases = [];
  const add = (name, ops) => cases.push({ name, ops });
  const small = {
    width: 3, height: 2,
    data: [
      255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255,
      204, 204, 204, 255, 12, 34, 56, 255, 1, 2, 3, 0,
    ],
  };

  add('effects', [
    { op: 'effect', effect: 'NONE', args: [10, 20, 30, 255] },
    { op: 'effect', effect: 'GREYSCALE', args: [255, 0, 0, 255] },
    { op: 'effect', effect: 'GREYSCALE', args: [10, 200, 30, 128] },
    { op: 'effect', effect: 'INVERT', args: [0, 255, 128, 7] },
    { op: 'effect', effect: 'INVERT', args: [255, 255, 255, 0] },
  ]);
  add('closest-colors', [
    { op: 'closestColor', args: [0, 0, 0] },
    { op: 'closestColor', args: [204, 204, 204] },
    { op: 'closestColor', args: [12, 34, 56] },
    { op: 'closestColor', args: [300, -10, 9999] },
  ]);
  for (const mode of ['STANDARD', 'FLOYD_STEINBERG']) {
    for (const effect of ['NONE', 'GREYSCALE', 'INVERT']) {
      add(`filter-${mode}-${effect}`, [
        { op: 'filter', mode, effect, bitmap },
      ]);
    }
  }
  add('filter-small-alpha', [
    { op: 'filter', mode: 'STANDARD', effect: 'NONE', bitmap: small },
    { op: 'filter', mode: 'FLOYD_STEINBERG', effect: 'INVERT', bitmap: small },
  ]);
  add('apply-jimp', [
    { op: 'applyJimp', width: 0, height: 0, mode: 'STANDARD', effect: 'NONE', bitmap },
    { op: 'applyJimp', width: 0, height: 0, mode: 'FLOYD_STEINBERG', effect: 'GREYSCALE', bitmap: small },
  ]);
  add('util-pixels', [
    { op: 'utilPixels', width: 0, height: 0, mode: 'STANDARD', effect: 'INVERT', pixels: [[3, 4], [5, 6]] },
  ]);
  add('util-buffer', [
    { op: 'utilBuffer', width: 0, height: 0, mode: 'STANDARD', effect: 'NONE', bytes: [137, 80, 78, 71], bitmap: small },
  ]);
  add('util-errors', [
    { op: 'utilErrors', cases: [
      { path: 'D:/no/such/image.png' },
      { path: sample.replace(/\.png$/, '.txt') },
      { url: 'not a url' },
      {},
      { bytes: [] },
    ] },
  ]);

  add('error-unknown-effect', [
    { op: 'effect', effect: 'BOGUS', args: [0, 0, 0, 0] },
  ]);

  const out = path.join(__dirname, '..', 'record-harness-draw2', 'inputs.jsonl');
  const lines = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
  fs.writeFileSync(out, lines.join('\n') + '\n');
  fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
  console.log(`${cases.length} input sequences -> ${out} (real PNG ${bitmap.width}x${bitmap.height})`);
})();
