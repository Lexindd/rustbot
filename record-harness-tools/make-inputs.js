const fs = require('fs');
const path = require('path');

const cases = [];
function add(ops) {
  cases.push({ fn: 'runOps', args: [ops] });
}
function op(name, args) {
  return args === undefined ? { op: name } : { op: name, args };
}

// 1. Position keys, dedup and queue index.
add([
  op('init', [90, 90, 1000]),
  op('posKey', [0, 0]),
  op('posKey', [1, 2]),
  op('posKey', [4294967295, 4294967295]),
  op('dedupLookup', ['0']),
  op('dedupInsert', ['0', 7]),
  op('dedupLookup', ['0']),
  op('queueIndexLen'),
  op('dedupRemove', ['0']),
  op('dedupLookup', ['0']),
  op('queueIndexLen'),
  op('dedupInsert', ['4294967295', 1]),
  op('dedupInsert', ['0', 2]),
  op('queueIndexLen'),
  op('clearQueueIndex'),
  op('queueIndexLen'),
]);

// 2. Getters and clamped setters.
add([
  op('init', [90, 90, 1000]),
  op('getTargetPps'),
  op('getMaxPps'),
  op('getMinPps'),
  op('getBotRate'),
  op('getPacePps'),
  op('getPaceOverhead'),
  op('getNextGap'),
  op('getBurstGuardHits'),
  op('setBotRate', [5]),
  op('getBotRate'),
  op('setBotRate', [150]),
  op('getBotRate'),
  op('setMinPps', [0]),
  op('getMinPps'),
  op('setMinPps', [120]),
  op('getMinPps'),
]);

// 3. Burst guard after a full window of sends.
const burst = [op('init', [90, 90, 1000])];
for (let i = 0; i < 95; i += 1) {
  burst.push(op('recordSend', [1000 + i * 11]));
}
burst.push(op('burstGuardDelay', [1000 + 95 * 11, 90]));
burst.push(op('getBurstGuardHits'));
burst.push(op('getPacePps'));
burst.push(op('getNextGap'));
add(burst);

// 4. Pace over a steady stream.
add([
  op('init', [90, 90, 1000]),
  op('recordSend', [1000]),
  op('recordSend', [1011]),
  op('recordSend', [1022]),
  op('recordSend', [1033]),
  op('recordSend', [1044]),
  op('recordSend', [1100]),
  op('getNextGap'),
  op('getPacePps'),
  op('getPaceOverhead'),
]);

// 5. Zero target/max/min: division by zero paths.
add([
  op('init', [0, 0, 1000]),
  op('recordSend', [1000]),
  op('getNextGap'),
  op('getPacePps'),
  op('getPaceOverhead'),
  op('getMinPps'),
]);

// 6. Tiny rates.
add([
  op('init', [1, 1, 1000]),
  op('recordSend', [1000]),
  op('recordSend', [1001]),
  op('recordSend', [1002]),
  op('getNextGap'),
  op('getPacePps'),
  op('getPaceOverhead'),
]);

// 7. Large but safe timestamps.
add([
  op('init', [90, 90, 1000]),
  op('recordSend', [9007199254740991]),
  op('recordSend', [9007199254741002]),
  op('recordSend', [9007199254741013]),
  op('getNextGap'),
  op('getPacePps'),
]);

// 8. Negative timestamp (NAPI i64 -> u64 cast in the original).
add([
  op('init', [90, 90, 1000]),
  op('recordSend', [-1]),
  op('recordSend', [-2]),
  op('getNextGap'),
  op('getPacePps'),
  op('burstGuardDelay', [-1, 90]),
]);

// 9. skipAheadCheck inside the canvas.
add([
  op('init', [90, 90, 1000]),
  op('skipAheadCheck', [0, 0, 5, [5, 0]]),
  op('skipAheadCheck', [0, 0, 5, [6, 0]]),
  op('skipAheadCheck', [1, 0, 5, [0, 0, 5, 0]]),
  op('skipAheadCheck', [0, 0, 5, [5]]),
  op('skipAheadCheck', [2999, 0, 5, [0, 0, 5, 0]]),
  op('skipAheadCheck', [0, 1, 5, [0, 0, 0, 0, 0, 0, 5, 0]]),
  op('skipAheadCheck', [0, 0, 255, [255, 0]]),
  op('skipAheadCheck', [0, 0, 0, []]),
]);

// 10. Canvas boundary: idx + 1 == len.
const boundary = new Array(6000).fill(0);
boundary[5998] = 5;
boundary[5999] = 0;
add([
  op('init', [90, 90, 1000]),
  op('skipAheadCheck', [2999, 0, 5, boundary]),
  op('skipAheadCheck', [2999, 0, 5, boundary.slice(0, 5999)]),
]);

// 11. Clearing send timestamps.
add([
  op('init', [90, 90, 1000]),
  op('recordSend', [1000]),
  op('recordSend', [1011]),
  op('recordSend', [1022]),
  op('getPacePps'),
  op('clearSendTimestamps'),
  op('getPacePps'),
  op('burstGuardDelay', [1033, 90]),
  op('getBurstGuardHits'),
]);

// 12. Uninitialized get_instance.
add([op('noInit'), op('getInstance')]);

// 13. Different init values (safe: target <= 95 keeps the original clamp valid).
add([
  op('init', [90, 90, 500]),
  op('getTargetPps'),
  op('getMaxPps'),
  op('getMinPps'),
  op('getBotRate'),
  op('recordSend', [1000]),
  op('recordSend', [1010]),
  op('getNextGap'),
  op('getPacePps'),
  op('burstGuardDelay', [2000, 10]),
]);

// 13b. Target at the safe upper edge.
add([
  op('init', [95, 95, 500]),
  op('recordSend', [1000]),
  op('recordSend', [1011]),
  op('getNextGap'),
  op('getPacePps'),
  op('getPaceOverhead'),
]);

// 14. Burst guard with a low bot rate.
const lowRate = [op('init', [90, 90, 1000])];
for (let i = 0; i < 95; i += 1) {
  lowRate.push(op('recordSend', [1000 + i * 20]));
}
lowRate.push(op('burstGuardDelay', [3000, 5]));
lowRate.push(op('getBurstGuardHits'));
add(lowRate);

// 15. Empty ops.
add([]);

// 16. Non-array inputs (the harness rejects them).
cases.push({ fn: 'runOps', args: [{ not: 'an array' }] });
cases.push({ fn: 'runOps', args: [null] });

// 17. Input shapes that reach the harness success paths.
add([op('init', [90, 90, 1000]), op('getInstance')]);
add([op('init', [90, 90, 1000]), op('dedupLookup', [123])]);

const out = path.join(__dirname, '..', 'record-harness', 'inputs.jsonl');
fs.writeFileSync(out, cases.map((c) => JSON.stringify(c)).join('\n') + '\n');
console.log('wrote', cases.length, 'cases to', out);
