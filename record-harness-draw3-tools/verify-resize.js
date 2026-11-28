// Direct parity report: real PNG resized by Jimp bilinear vs the Rust port.
const fs = require('fs');
const path = require('path');
const Jimp = require('../../pxpbot/resources/app/node_modules/jimp');
const shim = require('../record-harness-draw3');
const native = require('../draw-image/draw_image_rs.node');

(async () => {
  const img = await Jimp.read(path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'node_modules', 'app-builder-lib', 'templates', 'icons', 'electron-linux', '16x16.png'));
  const bitmap = { width: img.bitmap.width, height: img.bitmap.height, data: Array.from(img.bitmap.data) };
  const scales = [[8, 8], [24, 24], [32, 16], [16, 32], [-1, 8]];
  for (const [w, h] of scales) {
    const ops = [{ op: 'resizeImage', bitmap, width: w, height: h }];
    const a = (await shim.runOps(ops))[0];
    const b = JSON.parse(await native.runOps(JSON.stringify(ops)))[0];
    let bytes = 0;
    let pixels = 0;
    let max = 0;
    for (let i = 0; i < a.data.length; i += 4) {
      let bad = false;
      for (let c = 0; c < 4; c++) {
        const d = Math.abs(a.data[i + c] - b.data[i + c]);
        if (d !== 0) { bytes++; bad = true; max = Math.max(max, d); }
      }
      if (bad) pixels++;
    }
    console.log(`${w}x${h} -> ${a.width}x${a.height}: differing pixels ${pixels}/${a.width * a.height}, channels ${bytes}, max abs diff ${max}`);
  }
})();
