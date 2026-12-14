// Port of src/fonts.rs, on the web: the same font files, their metrics read at build time
// (scripts/metrics.mjs), @font-face rules in style.css, and base64 copies for the PNG.
import metrics from "./metrics.json";

/** ray.so's font list, minus Soehne Mono, which is commercial. Same order as the CLI. */
export const FONTS = [
  "jetbrains-mono", "geist-mono", "ibm-plex-mono", "fira-code", "roboto-mono",
  "commit-mono", "space-mono", "source-code-pro", "google-sans-code",
] as const;
export type FontId = (typeof FONTS)[number];
export const findFont = (id?: string | null): FontId => (FONTS as readonly string[]).includes(id ?? "") ? (id as FontId) : FONTS[0];

type M = { upem: number; ascent: number; descent: number; cap: number; adv0: number; advances?: number[]; notdef?: number };
const table = metrics as Record<string, M>;

const urls = import.meta.glob("../../../fonts/*.ttf", { eager: true, query: "?url", import: "default" }) as Record<string, string>;
const urlOf = (file: string) => urls[`../../../fonts/${file}.ttf`]!;

export const family = (id: string) => `plaq-${id}`;
const file = (id: FontId, bold: boolean) => `${id}-${bold ? 700 : 400}`;

/** Metrics scaled to a pixel size: ascent (positive), descent (negative), cap height and the advance of "0". */
export function fontMetrics(id: FontId, size: number) {
  const m = table[file(id, false)]!;
  const k = size / m.upem;
  return { ascent: m.ascent * k, descent: m.descent * k, cap: m.cap * k, adv0: m.adv0 * k };
}

const inter = table["inter-500"]!;
export function interMetrics(size: number) {
  const k = size / inter.upem;
  return { cap: inter.cap * k };
}
/** Width of `text` in Inter, glyph by glyph with `spacing` after each (no kerning, as the CLI). */
export function interWidth(text: string, size: number, spacing: number) {
  let w = 0;
  for (const ch of text) {
    const c = ch.codePointAt(0)!;
    const a = (c >= 0x20 && c < 0x250 ? inter.advances![c - 0x20] : inter.notdef)! ;
    w += (a * size) / inter.upem + spacing;
  }
  return w;
}

/** Resolves once the faces a render draws with are ready. */
export async function loadFonts(id: FontId) {
  await Promise.all([`400 15px ${family(id)}`, `700 15px ${family(id)}`, `500 15px ${family("inter")}`].map((f) => document.fonts.load(f)));
}

const b64: Record<string, Promise<string>> = {};
function dataUrl(f: string): Promise<string> {
  return (b64[f] ??= fetch(urlOf(f))
    .then((r) => r.blob())
    .then(
      (b) =>
        new Promise<string>((ok) => {
          const fr = new FileReader();
          fr.onload = () => ok(fr.result as string);
          fr.readAsDataURL(b);
        }),
    ));
}

/** @font-face rules with the font files inline, for an SVG that is drawn as an image. */
export async function embeddedFontCss(id: FontId): Promise<string> {
  const rule = async (fam: string, f: string, weight: number) =>
    `@font-face{font-family:"${fam}";font-weight:${weight};src:url(${await dataUrl(f)}) format("truetype")}`;
  return (
    await Promise.all([
      rule(family(id), file(id, false), 400),
      rule(family(id), file(id, true), 700),
      rule(family("inter"), "inter-500", 500),
    ])
  ).join("");
}
