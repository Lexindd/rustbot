// Pre-gate deviation hunt for wave (d) part 1: unrecorded branches compared
// against the compiled JS (via the shim) and the Rust .node.
const shim = require('../record-harness-draw1');
const native = require('../draw-basic/draw_basic_rs.node');
const probes = [
  ['geo-colors', [{ op: 'geoColorFunc', col: 0, args: [0, 0, 5, 5] }, { op: 'geoColorFunc', col: 65535, args: [-1, 2, 3, 4] }]],
  ['geo-overlap', [{ op: 'geoPlaceSorted', pixels: [{ x: 1, y: 0, col: 3 }, { x: 1, y: 0, col: 9 }, { x: 0, y: 2, col: 4 }] }]],
  ['geo-negative-coords', [{ op: 'geoPlaceSorted', pixels: [{ x: -1, y: 0, col: 3 }, { x: 2, y: 1, col: 5 }] }]],
  ['geo-rect-zero', [{ op: 'geoDrawRect', rect: { x: 0, y: 0, width: 0, height: 0, color: 1 } }]],
  ['geo-rect-protect', [{ op: 'geoDrawRect', rect: { x: 2, y: 3, width: 2, height: 3, color: 7, fullProtect: true } }]],
  ['geo-outline-borders', [{ op: 'geoCbOutline', outline: { x: 0, y: 0, width: 2, height: 2, color: 4, borderWidth: 0 } }, { op: 'geoCbOutline', outline: { x: 1, y: 1, width: 3, height: 4, color: 6, borderWidth: 3 } }]],
  ['line-diagonals', [{ op: 'lineDraw', line: { x0: 5, y0: 1, x1: 1, y1: 5, col: 3 } }, { op: 'lineDraw', line: { x0: 0, y0: 4, x1: 4, y1: 0, col: 5, thickness: 0 } }]],
  ['line-thick', [{ op: 'lineDraw', line: { x0: 0, y0: 0, x1: 4, y1: 2, col: 8, thickness: 2 } }, { op: 'lineDraw', line: { x0: 10, y0: 10, x1: 6, y1: 6, col: 9, thickness: 3 } }]],
  ['font-length-missing', [{ op: 'textLength', text: 'AB' }, { op: 'textLength', text: 'a b', spaceLength: 4, separatorLength: 2 }, { op: 'textLength', text: 'a\nb' }]],
  ['font-cache-medium', [{ op: 'fontCache', textData: { text: 'Hello', fontName: 'MEDIUM_FONT', x: 3, y: 2, lineGap: 3 }, probeText: 'He' }]],
  ['font-cache-minecraft', [{ op: 'fontCache', textData: { text: 'a1!\nZ', fontName: 'MINECRAFT_FONT', x: 0, y: 0 }, probeText: 'a1!' }]],
  ['text-medium', [{ op: 'textDraw', textData: { text: 'Go', fontName: 'MEDIUM_FONT', x: 2, y: 1, textColor: 11 } }]],
  ['text-newlines', [{ op: 'textDraw', textData: { text: 'a\n\nb', x: 0, y: 0, lineGap: 2 } }]],
  ['text-colors', [{ op: 'textDraw', textData: { text: 'i', x: 1, y: 1, textColor: 20, backgroundColor: 21, fillColor: 22, separatorLength: 0, spaceLength: 0 } }]],
  ['text-error', [{ op: 'textDraw', textData: {} }]],
];

const norm = (v) => {
  if (v && typeof v === 'object' && 'error' in v) return 'ERROR';
  return JSON.stringify(v, (key, value) =>
    value && typeof value === 'object' && value.$undefined === true ? null : value);
};

(async () => {
  let bad = 0;
  for (const [name, ops] of probes) {
    let a;
    let b;
    try {
      a = norm(await shim.runOps(JSON.parse(JSON.stringify(ops))));
    } catch (e) {
      a = 'ERROR';
    }
    try {
      b = norm(JSON.parse(await native.runOps(JSON.stringify(ops))));
    } catch (e) {
      b = 'ERROR';
    }
    if (a !== b) {
      bad += 1;
      const cut = (s) => (s.length > 900 ? `${s.slice(0, 900)}…` : s);
      console.log(`DIFF ${name}\n  original: ${cut(a)}\n  port    : ${cut(b)}`);
    }
  }
  console.log(`${probes.length - bad}/${probes.length} probes agree`);
})();
