// Generates Rust color tables from the compiled Canvas.js via the real Jimp
// integer conversion, so the port never hardcodes recorded values.
const fs = require('fs');
const path = require('path');
const root = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app');
const Jimp = require(path.join(root, 'node_modules', 'jimp'));
const { Canvas } = require(path.join(root, 'dist', 'util', 'canvas', 'Canvas.js'));
const entries = Object.entries(Canvas.rgbToColor);
const lines = [
  '//! Generated from Canvas.rgbToColor by record-harness-canvas-tools/gen-colors.js.',
  '',
  '#[expect(dead_code, reason = "generated palette data")]',
  'pub const RGB_TO_COLOR: &[(&str, u16)] = &[',
  ...entries.map(([rgb, id]) => `    (${JSON.stringify(rgb)}, ${id}),`),
  '];',
  '',
  'pub const COLOR_TO_RGB: &[(&str, [u16; 3])] = &[',
  ...entries.map(([rgb, id]) => {
    const [r, g, b] = rgb.split(',').map(Number);
    return `    (${JSON.stringify(String(id))}, [${r}, ${g}, ${b}]),`;
  }),
  '];',
  '',
  '#[expect(dead_code, reason = "generated palette data")]',
  'pub const COLOR_TO_RGB_INT: &[(&str, u32)] = &[',
  ...entries.map(([rgb, id]) => {
    const [r, g, b] = rgb.split(',').map(Number);
    return `    (${JSON.stringify(String(id))}, ${Jimp.rgbaToInt(r, g, b, 255)}u32),`;
  }),
  '];',
  '',
].join('\n');
fs.writeFileSync(path.join(__dirname, '..', 'draw-filter', 'src', 'colors.rs'), lines);
console.log('wrote colors.rs with', entries.length, 'colors');

