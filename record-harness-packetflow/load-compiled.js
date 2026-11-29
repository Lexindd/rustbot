// Loads the compiled g1 modules with the injected edges replaced in SOURCE.
// The copies live under the harness root and use absolute paths for the small
// dist helpers, so the recorder sees the real source text (for coverage and
// literal checks) but never resolves the userscript chain (ws, Bot,
// RequestHandler, MenuParser) on every case.
const fs = require('fs');
const path = require('path');

const dist = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist');
// Relative to the harness root, so the recorder maps these to the same dist
// files it would see from a normal `require` in the original module.
const abs = (rel) => JSON.stringify('../../pxpbot/resources/app/dist/' + rel);
class FakeServerClient {}
const replacements = [
  ['require("../../browser/client/ServerClient")', '{ ServerClient: globalThis.__G1_SERVER_CLIENT__ }'],
  ['require("ts-delegate")', '{ DelegateField: () => () => {}, DelegateMethod: () => () => {}, delegate: () => {} }'],
  ['require("../../util/Helper")', `require(${abs('util/Helper.js')})`],
  ['require("../../util/packets/Packets")', `require(${abs('util/packets/Packets.js')})`],
  ['require("../../util/data/Errors")', `require(${abs('util/data/Errors.js')})`],
  ['require("../../util/ping/PAlive")', `require(${abs('util/ping/PAlive.js')})`],
];

function compile(rel, target, extra) {
  let code = fs.readFileSync(path.join(dist, rel), 'utf8');
  for (const [from, to] of [...replacements, ...extra]) {
    if (code.includes(from)) {
      code = code.replace(from, to);
    }
  }
  fs.writeFileSync(path.join(__dirname, target), code);
}

globalThis.__G1_SERVER_CLIENT__ = FakeServerClient;
compile('bot/connection/InternalListeners.js', 'compiled-InternalListeners.js', []);
globalThis.__G1_INTERNAL_LISTENERS__ = require('./compiled-InternalListeners.js');
compile('bot/connection/PacketHandler.js', 'compiled-PacketHandler.js', [
  ['require("./InternalListeners")', 'globalThis.__G1_INTERNAL_LISTENERS__'],
]);
const handlerModule = require('./compiled-PacketHandler.js');

module.exports = {
  PacketHandler: handlerModule.PacketHandler,
  InternalListeners: globalThis.__G1_INTERNAL_LISTENERS__.InternalListeners,
  ServerClient: FakeServerClient,
};
