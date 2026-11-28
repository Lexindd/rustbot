// Evidence for ADR-026. Original = compiled dist JS via the shim / direct require;
// port = rust/util-data/util_data_rs.node.
const path = require('path');
const root = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', 'util', 'data');
const { BaseModes } = require(path.join(root, 'Modes.js'));
const shim = require('../record-harness-data');
const native = require('../util-data/util_data_rs.node');

const px6 = { width: 6, height: 4, pixels: [] };
const first = (v) => JSON.stringify(Array.isArray(v) ? v[0] : v);

console.log('--- 2) FIBONACCI.center ---');
console.log('original default      :', first(BaseModes.FIBONACCI(px6)));
BaseModes.FIBONACCI.center(5, 3);
console.log('original center(5,3)  :', first(BaseModes.FIBONACCI(px6)));
BaseModes.FIBONACCI.center(undefined, undefined);
console.log('port with center(5,3) :', first(JSON.parse(native.runOps(JSON.stringify([
  { op: 'base', name: 'FIBONACCI', pixels: px6, opts: { center: [5, 3] } },
])))[0]));

console.log('--- 3) degrees + radians order ---');
const coord = [[0, 0], [2, 0], [0, 2]];
for (const opts of [{ radians: 1, degrees: 45 }, { degrees: 45, radians: 1 }]) {
  const ops = [{ op: 'config', name: 'ROTATE', coords: coord, pixels: { width: 4, height: 4 }, opts }];
  const a = first(shim.runOps(ops));
  const b = first(JSON.parse(native.runOps(JSON.stringify(ops))));
  console.log(JSON.stringify(opts), 'original:', a, 'port:', b);
}

console.log('--- 4) SORT_BY_COLOR with missing row ---');
const ops = [{
  op: 'config', name: 'SORT_BY_COLOR', coords: [[0, 0], [1, 1]],
  pixels: { width: 2, height: 2, pixels: [] },
}];
try {
  console.log('original:', JSON.stringify(shim.runOps(ops)));
} catch (e) {
  console.log('original THREW:', e.message);
}
try {
  native.runOps(JSON.stringify(ops));
  console.log('port    : NO ERROR (unexpected)');
} catch (e) {
  console.log('port THREW:', e.message);
}
