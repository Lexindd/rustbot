// Characterization harness for wave (d) part 1: GeometryDrawer, LineDrawer,
// Font, fonts/TextWriter. Async because the draw methods promise pixel hooks.
const { loadCompiled } = require('./load-compiled');
const { GeometryDrawer } = loadCompiled('util/drawing/GeometryDrawer.js', 'require("../../bot/Bot")');
const { LineDrawer } = loadCompiled('util/drawing/LineDrawer.js', 'require("../../bot/Bot")');
const { Font, cacheText } = require('../../pxpbot/resources/app/dist/util/drawing/fonts/Font.js');
const { TextWriter } = loadCompiled('util/drawing/fonts/TextWriter.js', 'require("../../../bot/Bot")');

function makeBot() {
  const placed = [];
  const protection = [];
  return {
    stats: { lines: { drawing: 0, finished: 0 } },
    placePixel: async (p) => {
      const result = placed.length;
      placed.push([p.x, p.y, p.col]);
      return result;
    },
    protect: (x, y, col, replace) => { protection.push([x, y, col, replace === undefined ? null : replace]); },
    _placed: placed,
    _protection: protection,
  };
}

function fontByName(name) {
  const key = name || 'SMALL_FONT';
  const font = Font[key];
  if (!font) throw new Error('unknown font: ' + key);
  return font;
}

function textDataFrom(op) {
  return Object.assign({
    text: 'A', x: 0, y: 0,
    backgroundColor: -1, textColor: 5, fillColor: -1,
    lineGap: 1, separatorLength: 1, spaceLength: 2,
    font: Font.SMALL_FONT,
  }, op.textData || {}, { font: fontByName((op.textData || {}).fontName) });
}

async function runOne(op, bot) {
  if (!op || typeof op.op !== 'string') throw new Error('invalid op: ' + JSON.stringify(op));
  const a = op.args || [];
  switch (op.op) {
    case 'geoColorFunc': {
      const fn = GeometryDrawer.colorFunc(op.col);
      return [fn(a[0] || 0, a[1] || 0), fn(a[2] || 0, a[3] || 0)];
    }
    case 'geoPlaceSorted': {
      const results = await GeometryDrawer.placeSorted(bot, op.ref || {}, op.pixels || []);
      return { results, placed: bot._placed.slice() };
    }
    case 'geoDrawRect': {
      const results = await GeometryDrawer.drawRect(bot, op.rect || {});
      return { results, protected: bot._protection.slice(), placed: bot._placed.slice() };
    }
    case 'geoCbOutline': {
      const calls = [];
      GeometryDrawer.cbOutline(Object.assign({ borderWidth: 1 }, op.outline || {}), (x, y, col) => calls.push([x, y, col]));
      return calls;
    }
    case 'geoDrawOutline': {
      const results = await GeometryDrawer.drawOutline(bot, op.outline || {});
      return { results, protected: bot._protection.slice(), placed: bot._placed.slice() };
    }
    case 'lineDraw': {
      await LineDrawer.drawLine(bot, op.line || {});
      return { stats: bot.stats.lines, placed: bot._placed.slice() };
    }
    case 'fontCache': {
      const td = textDataFrom(op);
      const reg = cacheText(td);
      return {
        name: td.font.name,
        height: td.font.height,
        characterLength: reg.characterLength,
        length: reg.getTextLength(op.probeText === undefined ? td.text : op.probeText),
        charData: reg.getCharData(td, td.x, td.y),
      };
    }
    case 'textLength': {
      return TextWriter.getTextLength(
        op.text === undefined ? '' : op.text,
        op.spaceLength === undefined ? 1 : op.spaceLength,
        op.separatorLength === undefined ? 1 : op.separatorLength,
        op.lineGap === undefined ? 1 : op.lineGap,
        fontByName(op.fontName),
      );
    }
    case 'textDraw': {
      const end = await TextWriter.drawText(bot, textDataFrom(op));
      return { end: [end[0], end[1]], results: end[2], placed: bot._placed.slice() };
    }
    default:
      throw new Error('unknown op: ' + op.op);
  }
}

async function runOps(ops) {
  if (!Array.isArray(ops)) throw new Error('ops must be an array');
  const bot = makeBot();
  const out = [];
  for (const op of ops) {
    const value = await runOne(op, bot);
    out.push(JSON.parse(JSON.stringify(value)));
  }
  return out;
}

module.exports = { runOps };
