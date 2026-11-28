# dist assessment: size, readability and port difficulty

Scope: `pxpbot/resources/app/dist`, excluding `.yedek-*` backups, logs and images. The full
per-file table is in `dist-inventory.md`.

## 1. Size and readability

- 49 JavaScript files, 655,229 bytes, 12,977 lines.
- The app entry graph (`electron/electron.js` plus relative `require`s) is 34 files, 9,743 lines.
  `electron/preload.js` (1,287 lines) is loaded by `webPreferences.preload`, not by `require`.
- TypeScript helper preludes (`__awaiter`, `__generator`, `__createBinding`, ...) account for
  about 1,327 lines. There are 195 `__metadata(...)` decorator calls. Effective logic is roughly
  11,650 lines.
- **Not minified.** Every file is `tsc` output: `"use strict"`, `Object.defineProperty(exports,
  "__esModule", ...)`, 4-space indentation, original class/function names and comments (including
  Turkish step comments such as `ADIM 101`, `ADIM 172`).
- **Not obfuscated.** No `_0x...` identifiers, no string-array indirection, no control-flow
  flattening. The "obfuscation" column in the inventory only counts long embedded strings and
  regex escapes.
- **One real `eval`**: `ppscript/PPScript.js:60` (`eval(args.string0)`). This is a language
  feature of PPScript, not obfuscation; Rust needs an explicit evaluator.
- **No source maps** and no `.ts` sources. The original TypeScript cannot be recovered exactly,
  but it is not needed: the compiled output is readable.
- `electron/html.js` is the only "minified" file: 18 lines of embedded HTML/CSS strings (max line
  6,769 bytes). It is data, not logic, and is not required by `electron.js`.
- `preload.js` also embeds the whole overlay CSS/HTML as long strings (max line 10,320 bytes) and
  contains the GIF LZW decoder and canvas preview logic.

## 2. Where the logic lives

| Area | Files | Lines | Key surface |
| --- | --- | ---: | --- |
| Electron main | `electron/electron.js` | 495 | `app.whenReady`, `BrowserWindow`, `session`, `ipcMain.on('page-info')` with `init/draw/cancel/pause/start/sort/render-html/close`, offscreen HTML render, burst toggle, stats/mode wiring |
| Preload / overlay UI | `electron/preload.js` | 1,287 | `contextBridge`, `ipcRenderer`, `injectOverlay`, `setupOverlay`, preview canvas, GIF LZW decode, config chips, draw/pause/start buttons |
| Embedded UI markup | `electron/html.js` | 18 | `wrapHTML`, `styleCSS`, `pretty` (legacy copy of the strings now inlined in `preload.js`) |
| Bot facade | `bot/Bot.js` | 326 | `Bot` with `Init`, `Connect`, `Load`, `Close`, stats, debugger, delegates to queue/canvas/drawing |
| Queue / pacing | `bot/PixelQueue.js` | 1,177 | `PixelQueue`: `queueLoop`, `sendPixel`, `placePixel`, `sortQueue`, `_recordSend`, `_burstGuardDelay`, `_rateLimitPenalty`, war packets, speed changes |
| Connection | `bot/connection/Connection.js` | 763 | `Connection`: WebSocket start/close, auth, packet `on/emit/send`, canvas load, war zones, pixel timing |
| Packet handlers | `bot/connection/PacketHandler.js` + `InternalListeners.js` | 560 | packet routing, keepalive, pixel confirm/timeout repair, rate-limit handling |
| Browser client | `browser/client/ServerClient.js`, `RequestHandler.js`, `SocketHook.js`, `SocketData.js` | 631 | userscript/browser client, socket events, menu injection, request handling |
| Canvas | `util/canvas/Canvas.js` | 739 | region decode (`decodeVarInt`, `loadRegionData`), ocean distance, `ndarray`/`pako`/`jimp`, pixel get/set |
| Drawing | `util/drawing/*` + `fonts/*` | 2,051 | image draw/filter/dither, GIF animation, geometry, lines, text, fonts, image effects |
| PPScript | `ppscript/PPScript.js` (+ `PPScript.js` CLI) | 722 | parser (`parse`, `parseArgs`, `parseValue`), command dispatch (`processCmd`, `create`, `login`), `eval`, `run` |
| Data/presets | `util/data/*` | 1,957 | `Modes.js` (1,607 lines of traversals/presets), colors, errors, statistics, data enums |
| Net/util | `util/NetUtil.js`, `Protector.js`, `UIDManager.js`, `packets/*`, `ping/PAlive.js`, `Bounds.js`, `FlagUtil.js`, `Helper.js` | 1,141 | HTTP, packet encode/decode, UID/session, keepalive, bounds/flags |
| Auth | `bot/Auth.js`, `auth/Login.js` | 141 | relog auth-file reader; `auth/Login.js` drives `puppeteer-extra` + stealth (separate login tool) |
| Barrel / CLI | `index.js`, `PPScript.js` | 86 | re-exports; PPScript command-line entry |

### Reachability

From `electron/electron.js`: 34 files. `preload.js` is loaded by path from `webPreferences`.
Not reachable from the Electron entry:

- `auth/Login.js` (separate Puppeteer login tool)
- `bot/Auth.js` (used by the PPScript graph through `index.js`)
- `browser/menu/MenuData.js`, `browser/ServerClient.js` (legacy copies; the active ones are under
  `browser/client/` and `browser/menu/MenuParser.js`)
- `electron/html.js` (strings are inlined in `preload.js`)
- `index.js` (barrel, used by `ppscript/PPScript.js`)
- `ppscript/PPScript.js`, `PPScript.js` (separate CLI graph, 39 files)
- `util/Canvas.js`, `util/drawing/TextWriter.js` (legacy copies; the active ones are
  `util/canvas/Canvas.js` and `util/drawing/fonts/TextWriter.js`)
- `util/Constant.js`, `util/drawing/ImageFilter.js`, `util/packets/PacketResponses.js`,
  `util/packets/PacketSends.js` (not required by the Electron graph)

## 3. Port difficulty

Assumption: one experienced Rust developer, web UI kept as web assets, no source reconstruction,
domain knowledge available from the running app. Estimates are engineer-days, not calendar time.

| Area | Difficulty | Estimate | Why |
| --- | --- | ---: | --- |
| Packets, NetUtil, UIDManager, Protector, ping, Bounds, FlagUtil | Medium | 5-8 | binary protocol, HTTP, session/UID state; mostly mechanical |
| Connection + PacketHandler + InternalListeners | High | 8-12 | async WebSocket state machine, reconnect/auth, packet ordering, war/area state, pixel timing |
| Bot + PixelQueue | High | 10-15 | timing-sensitive queue, rate changes, war packets, sorting; core pacing is already Rust |
| Canvas | High | 8-12 | binary region decode, ocean distance, `ndarray`/`pako`/`jimp` replacements |
| Drawing + fonts | High | 15-20 | image decode/filter/dither, GIF frames, font rasters, geometry/line/text parity |
| PPScript | High | 8-12 | parser + command interpreter + `eval`; needs an explicit evaluator and sandbox |
| Electron shell (main + IPC) | Medium-High | 10-15 | Electron APIs do not exist in Rust; Tauri/wry rewrite, IPC, offscreen HTML render, settings |
| Preload/overlay UI | High (or keep JS) | 10-15 | DOM, canvas previews, GIF LZW, contextBridge; cheapest to keep as web UI |
| Data/Modes presets | Low-Medium | 3-5 | mostly data and traversal algorithms; can be data files + a few functions |
| Browser client/socket server | Medium | 5-8 | WebSocket server, userscript menu, request routing; only if kept |
| Auth/Login | Low | 2-4 | Puppeteer is a browser automation dependency; keep external or replace |

Rough total for main-process + bot + connection + canvas + drawing + PPScript, UI kept:
**75-110 engineer-days** (about 4-6 months for one developer, 2-3 months with two), with high
uncertainty around drawing parity and the WebSocket protocol. The core is already done and
removes the hardest pacing work from `PixelQueue`.

Main non-obvious blockers:

- `ts-delegate` mixins: the code delegates methods from `NetUtil`, `PixelQueue`, `Protector`,
  `Canvas`, drawing classes onto `Bot`. Rust needs explicit traits/composition, not a 1:1 copy.
- EventEmitter-style packet routing and `waitForPacket` promises: needs an async bus.
- `__awaiter`/`__generator` state machines in the compiled output: readable, but every `async`
  function is an explicit state machine. Do not port the state machine literally; rewrite as
  `async` Rust after understanding the original.
- `jimp`, `ndarray`, `pako`, `gifuct-js`, `ws`, `puppeteer-extra`: crate replacements or
  scope decisions (ADR-003 already drops most of them from the core).
- `eval` in PPScript: no Rust equivalent; design an evaluator with an explicit value/command
  model.

## 4. Is source reconstruction needed?

**No.** The output is plain `tsc` JavaScript, not minified or obfuscated. Names, comments and
structure survive. Port from `dist/` directly.

Optional readability work, on a copy only:

- Run `prettier` if a file is inconsistent (most are already 4-space formatted).
- Convert ES5 classes and `__awaiter`/`__generator` back to `class`/`async` with a tool such as
  `lebab` for reading complex functions (`Connection.Connect`, `PixelQueue.queueLoop`,
  `PPScript.processCmd`). Treat the output as documentation, never as the port source of truth;
  the recorded behavior is the compiled file.
- `html.js` needs no reconstruction: it is HTML/CSS data.

Do not attempt to recover the original TypeScript or to deobfuscate: there is nothing obfuscated,
and the original `.ts` is not present.

## 5. Front door and wire for `pixelbot-core`

`rust-anything app lift` is an app-level command: it needs `rust/app` (the front door), a 100%
`app replay`, and a fallback rate of 0. `app wire` is what lowers the fallback rate and writes the
unit's shadow; for an app unit, wire is mandatory before lift.

`pixelbot-core` is different: `dist/` never imports it, so it has no call site, no fallback and no
shadow to write. Wiring it would add a module to `rust/app` and a shadow with no original import
to redirect. For this unit:

- **Skip front-door/wire.** They add ceremony, not coverage.
- **Do a crate-level lift instead:** remove napi/cdylib/bindings, keep `port.rs` as the library,
  re-export the core types, and turn the 40 recorded cases into Rust tests (lift removes the
  bindings, so the cases must run in Rust).
- If the Electron main-process is later ported to a pure Rust shell (Tauri), the napi wire is
  irrelevant: the front door is the Tauri app and the core is a plain dependency.
- If the shell stays Electron and calls Rust through napi, wire becomes relevant for those units,
  not for the core.

Recommended waves when the app milestone starts:

1. packets/NetUtil/UIDManager/Protector/ping
2. Connection/PacketHandler/InternalListeners
3. Bot/PixelQueue (reuse the Rust core)
4. Canvas
5. Drawing/fonts
6. PPScript
7. Electron shell (Tauri) + keep the web UI
8. Data/Modes presets, auth, browser client (scope decision)
