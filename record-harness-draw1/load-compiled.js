// Loads a compiled dist module while replacing only its Bot.js require with a
// lightweight stub. The drawing logic is byte-for-byte the original file;
// only the type-metadata import is skipped so coverage can load once per case.
const fs = require('fs');
const path = require('path');
const Module = require('module');

const stub = path.join(__dirname, 'stub-bot.js');

function loadCompiled(rel, botRequire) {
  const filename = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', rel);
  let code = fs.readFileSync(filename, 'utf8');
  if (!code.includes(botRequire)) {
    throw new Error('Bot require not found in ' + rel);
  }
  code = code.replace(botRequire, JSON.stringify(stub));
  const mod = new Module(filename, module);
  mod.filename = filename;
  mod.paths = Module._nodeModulePaths(path.dirname(filename));
  mod._compile(code, filename);
  return mod.exports;
}

module.exports = { loadCompiled };
