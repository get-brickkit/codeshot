// Reads ../fonts/*.ttf into src/plaq/metrics.json: font-unit metrics as skrifa reports them.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import opentype from "opentype.js";

const dir = new URL("../../fonts/", import.meta.url);
const out = {};
for (const file of readdirSync(dir).filter((f) => f.endsWith(".ttf"))) {
  const b = readFileSync(new URL(file, dir));
  const font = opentype.parse(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
  const os2 = font.tables.os2;
  const typo = (os2.fsSelection & (1 << 7)) !== 0 && (os2.sTypoAscender || os2.sTypoDescender);
  const ascent = typo ? os2.sTypoAscender : font.tables.hhea.ascender;
  const descent = typo ? os2.sTypoDescender : font.tables.hhea.descender;
  const m = { upem: font.unitsPerEm, ascent, descent, cap: os2.sCapHeight || ascent * 0.7, adv0: font.charToGlyph("0").advanceWidth };
  if (file.startsWith("inter")) {
    m.advances = [];
    for (let c = 0x20; c < 0x250; c++) m.advances.push(font.charToGlyph(String.fromCodePoint(c)).advanceWidth);
    m.notdef = font.glyphs.get(0).advanceWidth;
  }
  out[file.replace(".ttf", "")] = m;
}
writeFileSync(new URL("../src/plaq/metrics.json", import.meta.url), JSON.stringify(out));
