// Evidence for ADR-024: Modes.of(pixels, hook, hypot) calls the hook with the
// same coordinate sequence that Modes.toSort(pixels) returns, for the bases and
// configs recorded in cases.jsonl. Run with `node verify-of.js`.
const path = require('path');
const root = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', 'util', 'data');
const { BaseModes, ModeConfigs, Modes } = require(path.join(root, 'Modes.js'));

const pixels = {
  width: 6,
  height: 4,
  pixels: Array.from({ length: 6 }, (_, x) => Array.from({ length: 4 }, (_, y) => (x + y) % 3)),
};
const cases = [
  ['ROWS', []],
  ['ROWS', [ModeConfigs.CENTRAL_SORT]],
  ['ROWS', [ModeConfigs.REVERSE]],
  ['COLUMNS', [ModeConfigs.CHECKERED]],
  ['SQUARE_SPIRAL', [ModeConfigs.SNAKE]],
  ['ROWS', [ModeConfigs.CENTRAL_SORT, ModeConfigs.REVERSE]],
];

async function main() {
  let failures = 0;
  for (const [baseName, configs] of cases) {
    const expected = Modes.toSort(BaseModes[baseName], configs)(pixels);
    const hookCoords = [];
    await Modes.of(BaseModes[baseName], configs)(pixels, async (x, y) => {
      hookCoords.push([x, y]);
    }, Math.hypot);
    const same = JSON.stringify(expected) === JSON.stringify(hookCoords);
    console.log(`${baseName} + ${configs.length} configs: ${same ? 'same' : 'DIFFER'}`);
    if (!same) failures += 1;
  }
  process.exitCode = failures ? 1 : 0;
}

main();
