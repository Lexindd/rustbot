// Generates compact Rust font tables from the compiled Font.Font object.
// Each font is one string in the same `name||height||a111... b111...` shape the
// original parser uses, instead of one Rust line per glyph (keeps gate size sane).
const fs = require('fs');
const path = require('path');
const fonts = require('../../pxpbot/resources/app/dist/util/drawing/fonts/Font.js').Font;
const names = Object.keys(fonts);
const lines = [
  '//! Generated from the compiled Font.Font by record-harness-draw1-tools/gen-fonts.js.',
  '',
  'pub struct FontDef {',
  '    pub key: &\'static str,',
  '    pub name: &\'static str,',
  '    pub height: usize,',
  '    pub ignore_case: bool,',
  '    pub data: &\'static str,',
  '}',
  '',
];
for (const name of names) {
  const f = fonts[name];
  const glyphs = Object.keys(f.characters)
    .map((ch) => `${ch}${f.characters[ch].join('')}`)
    .join(' ');
  const data = `${f.name}||${f.height}||${glyphs}`;
  lines.push(`pub const ${name}: FontDef = FontDef {`);
  lines.push(`    key: ${JSON.stringify(name)},`);
  lines.push(`    name: ${JSON.stringify(f.name)}, height: ${f.height}, ignore_case: ${Boolean(f.ignoreCase)},`);
  lines.push(`    data: ${JSON.stringify(data)},`);
  lines.push('};');
  lines.push('');
}
lines.push(`pub const ALL: &[&FontDef] = &[${names.map((n) => `&${n}`).join(', ')}];`);
lines.push('');
fs.writeFileSync(path.join(__dirname, '..', 'draw-basic', 'src', 'fonts_data.rs'), lines.join('\n'));
console.log('wrote fonts_data.rs:', names.join(', '));
