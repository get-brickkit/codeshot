// SVG (+ the dither canvas under it) to a PNG, at 2x like the CLI's default, or `scale`.
import { paintDither } from "./dither";
import { embeddedFontCss } from "./fonts";
import { renderSvg, type Options } from "./render";

export const SCALE = 2;

export async function toPng(o: Options, scale = SCALE): Promise<Blob> {
  const first = renderSvg(o);
  // Fonts are inlined: an SVG drawn as an image cannot see the page's @font-face rules.
  const css = (await Promise.all(first.fonts.map(embeddedFontCss))).join("");
  const { svg, w, h, dither } = renderSvg({ ...o, fontCss: css });
  const canvas = document.createElement("canvas");
  canvas.width = Math.ceil(w * scale);
  canvas.height = Math.ceil(h * scale);
  if (dither) paintDither(canvas, dither, scale);
  const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const ctx = canvas.getContext("2d")!;
    // Chrome paints an SVG image's inline fonts only once they have loaded: the first draw primes them.
    const scratch = document.createElement("canvas");
    scratch.width = scratch.height = 8;
    scratch.getContext("2d")!.drawImage(img, 0, 0, 8, 8);
    await new Promise((r) => setTimeout(r, 30));
    ctx.drawImage(img, 0, 0, canvas.width, canvas.height);
  } finally {
    URL.revokeObjectURL(url);
  }
  return new Promise((ok, fail) => canvas.toBlob((b) => (b ? ok(b) : fail(new Error("PNG failed"))), "image/png"));
}
