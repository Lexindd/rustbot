# packet-flow (wave g1)

Rust port of `dist/bot/connection/PacketHandler.js` and `InternalListeners.js`
(plus the `PAlive` helpers). The bot, connection, socket and `ServerClient` are
injected case-data edges; g2/g3 implement the real connection, g4 ports the
browser client.

Record / verify:

```
rust-anything record rust\packet-flow --module D:\PxpReborn\rust\record-harness-packetflow\index.js --inputs D:\PxpReborn\rust\record-harness-packetflow\inputs.jsonl --pin-clock --float-tolerance 1e-9 --count 0
rust-anything build rust\packet-flow
rust-anything diff rust\packet-flow
rust-anything fuzz rust\packet-flow --seed 42
rust-anything gate rust\packet-flow
```

The harness loads the compiled modules once through `load-compiled.js`, which
replaces the injected requires in source so the recorder never resolves the
userscript dependency chain. Packet frames follow the compiled Engine.IO/PXP
format (`0`, `40`, `2`, `42["key",value]`).
