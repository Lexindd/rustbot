// Writes Rust const arrays from the compiled packet enums (source of truth).
const fs = require('fs');
const path = require('path');
const base = path.join(__dirname, '..', '..', 'pxpbot', 'resources', 'app', 'dist', 'util', 'packets');
const { RECEIVED, SENT } = require(path.join(base, 'Packets.js'));
const responses = require(path.join(base, 'PacketResponses.js'));

function pairs(obj) {
  return Object.keys(obj)
    .map((k) => `    (${JSON.stringify(k)}, ${JSON.stringify(String(obj[k]))}),`)
    .join('\n');
}
const out = [
  '//! Generated from the compiled packet enums by `record-harness-net-tools/gen-enums.js`.',
  '//! Order is the compiled object insertion order; reverse lookup uses it too.',
  '',
  'pub const RECEIVED: &[(&str, &str)] = &[',
  pairs(RECEIVED),
  '];',
  '',
  'pub const SENT: &[(&str, &str)] = &[',
  pairs(SENT),
  '];',
  '',
  'pub const AUCTION_FRAME_TYPE: &[(&str, &str)] = &[',
  pairs(responses.AuctionFrameType),
  '];',
  '',
  'pub const FIGHT_TYPE: &[(&str, &str)] = &[',
  pairs(responses.FightType),
  '];',
  '',
  'pub const FIGHT_LOCATION: &[(&str, &str)] = &[',
  pairs(responses.FightLocation),
  '];',
  '',
].join('\n');
fs.writeFileSync(path.join(__dirname, '..', 'util-net', 'src', 'enums.rs'), out);
console.log('wrote enums.rs:', RECEIVED, SENT, Object.keys(responses).length, 'response enums');
