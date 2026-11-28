const fs = require('fs');
const path = require('path');
const Module = require('module');
const stub = path.join(__dirname, 'stub-bot.js');

function loadCompiled(rel, botRequire) {
  const filename = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', rel);
  let code = fs.readFileSync(filename, 'utf8');
  code = code.replace(botRequire, JSON.stringify(stub));
  const mod = new Module(filename, module);
  mod.filename = filename;
  mod.paths = Module._nodeModulePaths(path.dirname(filename));
  mod._compile(code, filename);
  return mod.exports;
}
module.exports = { loadCompiled };
