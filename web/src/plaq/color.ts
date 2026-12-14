// Port of src/color.rs: the CSS colors ray.so's themes use (hex, rgb(a), hsl(a), oklch).

export interface Rgba {
  r: number;
  g: number;
  b: number;
  a: number;
}

const h2 = (n: number) => n.toString(16).padStart(2, "0");
const hexOf = (c: Rgba) => `#${h2(c.r)}${h2(c.g)}${h2(c.b)}`;

export const fill = (c: Rgba) => (c.a >= 1 ? `fill="${hexOf(c)}"` : `fill="${hexOf(c)}" fill-opacity="${c.a.toFixed(3)}"`);
export const stroke = (c: Rgba) => `stroke="${hexOf(c)}" stroke-opacity="${c.a.toFixed(3)}"`;
export const stop = (c: Rgba) => `stop-color="${hexOf(c)}" stop-opacity="${c.a.toFixed(3)}"`;
/** #rrggbb, with the alpha byte appended when not opaque (what Shiki reads). */
export const hex8 = (c: Rgba) => (c.a >= 1 ? hexOf(c) : hexOf(c) + h2(Math.round(c.a * 255)));

const channel = (v: number) => Math.min(255, Math.max(0, Math.round(v)));
const unit = (v: number) => channel(v * 255);

/** A number, or a percentage of `full`. */
function number(s: string | undefined, full: number): number | null {
  if (s === undefined || s === "") return null;
  const pct = s.endsWith("%");
  const n = Number(pct ? s.slice(0, -1) : s);
  if (Number.isNaN(n)) return null;
  return pct ? (n / 100) * full : n;
}

function parseHex(h: string): Rgba | null {
  if (!/^[0-9a-f]+$/.test(h)) return null;
  const d = (i: number, n: number) => {
    const v = parseInt(h.slice(i, i + n), 16);
    return n === 1 ? v * 17 : v;
  };
  switch (h.length) {
    case 3:
    case 4:
      return { r: d(0, 1), g: d(1, 1), b: d(2, 1), a: h.length === 4 ? d(3, 1) / 255 : 1 };
    case 6:
    case 8:
      return { r: d(0, 2), g: d(2, 2), b: d(4, 2), a: h.length === 8 ? d(6, 2) / 255 : 1 };
    default:
      return null;
  }
}

function hslToRgb(h: number, s: number, l: number): [number, number, number] {
  const c = (1 - Math.abs(2 * l - 1)) * s;
  const hp = (((h % 360) + 360) % 360) / 60;
  const x = c * (1 - Math.abs((hp % 2) - 1));
  const [r, g, b] = ([[c, x, 0], [x, c, 0], [0, c, x], [0, x, c], [x, 0, c], [c, 0, x]][Math.floor(hp)] ?? [c, 0, x]) as [number, number, number];
  const m = l - c / 2;
  return [r + m, g + m, b + m];
}

function oklch(l: number, c: number, h: number): [number, number, number] {
  const a = c * Math.cos((h * Math.PI) / 180);
  const b = c * Math.sin((h * Math.PI) / 180);
  const l_ = (l + 0.39633778 * a + 0.21580376 * b) ** 3;
  const m_ = (l - 0.105561346 * a - 0.06385417 * b) ** 3;
  const s_ = (l - 0.08948418 * a - 1.2914855 * b) ** 3;
  const gamma = (x: number) => (x <= 0.0031308 ? 12.92 * x : 1.055 * Math.pow(x, 1 / 2.4) - 0.055);
  return [
    gamma(4.0767417 * l_ - 3.3077116 * m_ + 0.23096994 * s_),
    gamma(-1.268438 * l_ + 2.6097574 * m_ - 0.34131938 * s_),
    gamma(-0.0041960863 * l_ - 0.7034186 * m_ + 1.7076147 * s_),
  ];
}

export function parseColor(input: string): Rgba | null {
  const s = input.trim().toLowerCase();
  if (s.startsWith("#")) return parseHex(s.slice(1));
  const open = s.indexOf("(");
  if (open < 0 || !s.endsWith(")")) return null;
  const name = s.slice(0, open);
  const args = s.slice(open + 1, -1).split(/[,/ ]/).filter(Boolean);
  const alpha = (i: number) => (args[i] === undefined ? 1 : number(args[i], 1));
  const a = alpha(3);
  if (a === null) return null;
  switch (name) {
    case "rgb":
    case "rgba": {
      const r = number(args[0], 255), g = number(args[1], 255), b = number(args[2], 255);
      return r === null || g === null || b === null ? null : { r: channel(r), g: channel(g), b: channel(b), a };
    }
    case "hsl":
    case "hsla": {
      const h = Number(args[0]?.replace(/deg$/, ""));
      const sat = number(args[1], 1);
      const l = number(args[2], 1);
      if (Number.isNaN(h) || sat === null || l === null) return null;
      const [r, g, b] = hslToRgb(h, sat, l);
      return { r: unit(r), g: unit(g), b: unit(b), a };
    }
    case "oklch": {
      const l = number(args[0], 1);
      const c = Number(args[1]);
      const h = Number(args[2]?.replace(/deg$/, ""));
      if (l === null || Number.isNaN(c) || Number.isNaN(h)) return null;
      const [r, g, b] = oklch(l, c, h);
      return { r: unit(r), g: unit(g), b: unit(b), a };
    }
    default:
      return null;
  }
}
