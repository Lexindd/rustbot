// Characterization harness for pixelbot-core.
// Child mode: `node index.js <ops-json>` runs one sequence against a fresh native module.
// Library mode: `require('./index.js').runOps(ops)` spawns a fresh child and returns the results.
const { execFileSync } = require('child_process');
const native = require('../../pxpbot/resources/app/pixelbot-core/pixelbot-core.node');

function runChild(ops) {
  let initArgs = [90, 90, 1000];
  let doInit = true;
  for (const op of ops) {
    if (op && op.op === 'init') {
      initArgs = op.args;
      break;
    }
    if (op && op.op === 'noInit') {
      doInit = false;
      break;
    }
  }

  if (doInit) {
    native.init_core(initArgs[0], initArgs[1], initArgs[2]);
  }
  const handle = doInit ? native.get_instance() : null;

  function asKey(value) {
    if (typeof value === 'bigint') return value;
    if (typeof value === 'string') return BigInt(value);
    if (typeof value === 'number') return BigInt(Math.trunc(value));
    throw new Error('invalid position key: ' + String(value));
  }

  const results = [];
  for (const op of ops) {
    if (!op || typeof op.op !== 'string') {
      throw new Error('invalid op: ' + JSON.stringify(op));
    }
    const args = op.args || [];
    switch (op.op) {
      case 'init':
      case 'noInit':
        results.push(null);
        break;
      case 'getInstance':
        if (handle) {
          results.push({ ok: true });
        } else {
          try {
            native.get_instance();
            results.push({ ok: true });
          } catch (e) {
            results.push({ error: String(e.message) });
          }
        }
        break;
      case 'posKey':
        results.push(handle.posKey(args[0], args[1]).toString());
        break;
      case 'dedupLookup':
        results.push(handle.dedupLookup(asKey(args[0])));
        break;
      case 'dedupInsert':
        results.push(handle.dedupInsert(asKey(args[0]), args[1]));
        break;
      case 'dedupRemove':
        results.push(handle.dedupRemove(asKey(args[0])));
        break;
      case 'burstGuardDelay':
        results.push(handle.burstGuardDelay(args[0], args[1]));
        break;
      case 'recordSend':
        results.push(handle.recordSend(args[0]));
        break;
      case 'skipAheadCheck':
        results.push(handle.skipAheadCheck(args[0], args[1], args[2], Buffer.from(args[3])));
        break;
      case 'queueIndexLen':
        results.push(handle.queueIndexLen());
        break;
      case 'clearQueueIndex':
        results.push(handle.clearQueueIndex());
        break;
      case 'clearSendTimestamps':
        results.push(handle.clearSendTimestamps());
        break;
      case 'getBurstGuardHits':
        results.push(handle.getBurstGuardHits());
        break;
      case 'getPacePps':
        results.push(handle.getPacePps());
        break;
      case 'getNextGap':
        results.push(handle.getNextGap());
        break;
      case 'getPaceOverhead':
        results.push(handle.getPaceOverhead());
        break;
      case 'getTargetPps':
        results.push(handle.getTargetPps());
        break;
      case 'getMaxPps':
        results.push(handle.getMaxPps());
        break;
      case 'getBotRate':
        results.push(handle.getBotRate());
        break;
      case 'setBotRate':
        results.push(handle.setBotRate(args[0]));
        break;
      case 'getMinPps':
        results.push(handle.getMinPps());
        break;
      case 'setMinPps':
        results.push(handle.setMinPps(args[0]));
        break;
      default:
        throw new Error('unknown op: ' + op.op);
    }
  }
  return results;
}

function runOps(ops) {
  if (!Array.isArray(ops)) {
    throw new Error('ops must be an array');
  }
  const out = execFileSync(
    process.execPath,
    [__filename, JSON.stringify(ops)],
    { encoding: 'utf8' },
  );
  return JSON.parse(out);
}

module.exports = { runOps };

if (require.main === module) {
  const ops = JSON.parse(process.argv[2]);
  if (!Array.isArray(ops)) {
    throw new Error('ops must be an array');
  }
  console.log(JSON.stringify(runChild(ops)));
}
