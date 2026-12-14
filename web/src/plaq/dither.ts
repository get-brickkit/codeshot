// The brickkit.dev hero background (www/src/components/pixel-field.tsx and heroField in
// www/src/routes/index.tsx), as src/render.rs dither(): a 4x4 Bayer dither of a glow, in 3px
// cells, from the page color toward the brick accent.
import type { Rgba } from "./color";

const CELL = 3;
const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
const STEPS = [0, 0.14, 0.28, 0.46, 0.68];

export type Field = (x: number, y: number) => number;
export const heroField: Field = (x, y) => Math.exp(-(((y - 0.5) / 0.26) ** 2)) * (0.25 + 0.75 * x ** 1.4);

const noise = (x: number, y: number) => ((Math.imul(x, 0x165667b1) ^ Math.imul(y, 0x27d4eb2f)) >>> 0) % 1024;

/** One pixel per cell: `cols` x `rows`, to be drawn scaled up without smoothing. */
export function ditherCells(cols: number, rows: number, bg: Rgba, accent: Rgba, field: Field = heroField): ImageData {
  const mix = (a: number, b: number, t: number) => Math.round(a + (b - a) * t);
  const palette = STEPS.map((t) => [mix(bg.r, accent.r, t), mix(bg.g, accent.g, t), mix(bg.b, accent.b, t)]);
  const levels = STEPS.length - 1;
  const img = new ImageData(cols, rows);
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < cols; x++) {
      const jitter = (noise(x, y) / 1024 - 0.5) * 0.06;
      const v = Math.min(1, Math.max(0, field(x / cols, y / rows) + jitter)) * levels;
      const base = Math.floor(v);
      const step = v - base > (BAYER[(y & 3) * 4 + (x & 3)]! + 0.5) / 16 ? Math.min(levels, base + 1) : base;
      const [r, g, b] = palette[step]!;
      const o = (y * cols + x) * 4;
      img.data[o] = r!;
      img.data[o + 1] = g!;
      img.data[o + 2] = b!;
      img.data[o + 3] = 255;
    }
  }
  return img;
}

/** Paints the dither over a canvas `scale` times the window's size, with cells of 3 * scale pixels. */
export function paintDither(canvas: HTMLCanvasElement, d: { bg: Rgba; accent: Rgba }, scale: number) {
  const ctx = canvas.getContext("2d")!;
  const cell = CELL * scale;
  const cols = Math.ceil(canvas.width / cell);
  const rows = Math.ceil(canvas.height / cell);
  const small = document.createElement("canvas");
  small.width = cols;
  small.height = rows;
  small.getContext("2d")!.putImageData(ditherCells(cols, rows, d.bg, d.accent), 0, 0);
  ctx.imageSmoothingEnabled = false;
  ctx.drawImage(small, 0, 0, cols * cell, rows * cell);
}
