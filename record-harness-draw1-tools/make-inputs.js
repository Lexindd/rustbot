// Characterization inputs for wave (d) part 1.
const fs = require('fs');
const path = require('path');
const out = path.join(__dirname, '..', 'record-harness-draw1', 'inputs.jsonl');
const cases = [];
const add = (name, ops) => cases.push({ name, ops });

add('geo-color-func', [
  { op: 'geoColorFunc', col: 7, args: [0, 0, 2, 3] },
  { op: 'geoColorFunc', col: 65535, args: [1, 1, 0, 0] },
]);
add('geo-place-sorted', [
  { op: 'geoPlaceSorted', ref: {}, pixels: [{ x: 2, y: 1, col: 5 }, { x: 0, y: 0, col: 9 }, { x: 2, y: 0, col: 3 }, { x: 1, y: 1, col: 7 }] },
]);
add('geo-rect', [
  { op: 'geoDrawRect', rect: { x: 1, y: 2, width: 3, height: 2, color: 8 } },
  { op: 'geoDrawRect', rect: { x: 0, y: 0, width: 2, height: 2, color: 4, fullProtect: true, replaceProtection: false } },
]);
add('geo-outline-calls', [
  { op: 'geoCbOutline', outline: { x: 1, y: 2, width: 4, height: 3, color: 6, borderWidth: 1 } },
  { op: 'geoCbOutline', outline: { x: 0, y: 0, width: 3, height: 3, color: 11, borderWidth: 2 } },
]);
add('geo-outline', [
  { op: 'geoDrawOutline', outline: { x: 1, y: 1, width: 4, height: 3, color: 12 } },
  { op: 'geoDrawOutline', outline: { x: 0, y: 0, width: 3, height: 3, color: 13, fullProtect: true } },
]);
// Compiled LineDrawer hangs on purely horizontal/vertical lines with a promise-returning
// placePixel hook (verified with a child process); only diagonal and single-point lines
// terminate, so those are the recorded cases. See ADR-030.
add('line-cases', [
  { op: 'lineDraw', line: { x0: 0, y0: 0, x1: 3, y1: 3, col: 7 } },
  { op: 'lineDraw', line: { x0: 3, y0: 0, x1: 0, y1: 3, col: 8 } },
  { op: 'lineDraw', line: { x0: 0, y0: 3, x1: 3, y1: 0, col: 4, thickness: 0 } },
  { op: 'lineDraw', line: { x0: 2, y0: 2, x1: 2, y1: 2, col: 9 } },
]);
add('line-thickness', [
  { op: 'lineDraw', line: { x0: 0, y0: 0, x1: 3, y1: 3, col: 10, thickness: 2 } },
  { op: 'lineDraw', line: { x0: 5, y0: 5, x1: 2, y1: 2, col: 11, thickness: 3 } },
]);
add('font-cache-small', [
  { op: 'fontCache', textData: { text: 'AB C', x: 2, y: 1 }, probeText: 'AB C' },
  { op: 'fontCache', textData: { text: 'hi\nthere', x: 0, y: 0, lineGap: 2 }, probeText: 'hi' },
]);
add('font-cache-medium', [
  { op: 'fontCache', textData: { text: 'Pixel', fontName: 'MEDIUM_FONT', x: 1, y: 1 }, probeText: 'Pixel' },
]);
add('font-cache-minecraft', [
  { op: 'fontCache', textData: { text: 'Ab9', fontName: 'MINECRAFT_FONT', x: 0, y: 0 }, probeText: 'Ab9' },
]);
add('text-length', [
  { op: 'textLength', text: '' },
  { op: 'textLength', text: 'A' },
  { op: 'textLength', text: 'Hello World', spaceLength: 2, separatorLength: 1 },
  { op: 'textLength', text: 'Hi\nThere', lineGap: 2, fontName: 'MEDIUM_FONT' },
]);
add('text-draw', [
  { op: 'textDraw', textData: { text: 'Hi', x: 1, y: 2 } },
  { op: 'textDraw', textData: { text: 'A B', x: 0, y: 0, textColor: 20, backgroundColor: 0, fillColor: 5, separatorLength: 2, spaceLength: 3 } },
  { op: 'textDraw', textData: { text: 'x\ny', x: 2, y: 3, lineGap: 1 } },
  { op: 'textDraw', textData: { text: '\tA\r', x: 0, y: 0 } },
]);
add('text-unicode', [
  { op: 'textDraw', textData: { text: 'é😀Z', x: 0, y: 0 } },
]);
add('error-string-color', [
  { op: 'geoColorFunc', col: 'red', args: [0, 0] },
]);
add('error-missing-text', [
  { op: 'textDraw', textData: { x: 0, y: 0 } },
]);

const plain = cases.map((c) => JSON.stringify({ fn: 'runOps', args: [c.ops] }));
fs.writeFileSync(out, plain.join('\n') + '\n');
fs.writeFileSync(out + '.names', cases.map((c) => c.name).join('\n') + '\n');
console.log(`${cases.length} input sequences -> ${out}`);
