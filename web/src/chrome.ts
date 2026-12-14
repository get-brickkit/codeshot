// The page wears the selected theme: --bg, --card, --ink, --muted, --border, --accent and --accent-ink are
// derived from the theme's gradient, foreground and a prominent syntax color, then nudged until text passes WCAG AA.
// Brick keeps the page's own tokens.
import { parseColor, type Rgba } from "./plaq/color";
import { foreground, isDark, themeColor, type Theme } from "./plaq/theme";

type Hsl = [number, number, number]; // hue 0..360, saturation and lightness 0..1

function toHsl({ r, g, b }: Rgba): Hsl {
  const [R, G, B] = [r / 255, g / 255, b / 255];
  const max = Math.max(R, G, B), min = Math.min(R, G, B), l = (max + min) / 2, d = max - min;
  if (!d) return [0, 0, l];
  const s = d / (1 - Math.abs(2 * l - 1));
  const h = max === R ? ((G - B) / d) % 6 : max === G ? (B - R) / d + 2 : (R - G) / d + 4;
  return [(h * 60 + 360) % 360, s, l];
}
function fromHsl([h, s, l]: Hsl): Rgba {
  const c = (1 - Math.abs(2 * l - 1)) * s, x = c * (1 - Math.abs(((h / 60) % 2) - 1)), m = l - c / 2;
  const [r, g, b] = ([[c, x, 0], [x, c, 0], [0, c, x], [0, x, c], [x, 0, c], [c, 0, x]][Math.floor(h / 60) % 6] ?? [0, 0, 0]) as number[];
  return { r: Math.round((r! + m) * 255), g: Math.round((g! + m) * 255), b: Math.round((b! + m) * 255), a: 1 };
}
const lin = (v: number) => ((v /= 255) <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
const luminance = (c: Rgba) => 0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b);
export const contrast = (a: Rgba, b: Rgba) => {
  const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p) as [number, number];
  return (x + 0.05) / (y + 0.05);
};
const hex = (c: Rgba) => `#${[c.r, c.g, c.b].map((n) => n.toString(16).padStart(2, "0")).join("")}`;
const mix = (a: Rgba, b: Rgba, t: number): Rgba => ({ r: Math.round(a.r + (b.r - a.r) * t), g: Math.round(a.g + (b.g - a.g) * t), b: Math.round(a.b + (b.b - a.b) * t), a: 1 });

/** Moves `c`'s lightness away from `bg` until it reaches `min` contrast; null when it cannot. */
function readable(c: Rgba, bg: Rgba, min: number): Rgba | null {
  const [h, s, l] = toHsl(c);
  const dir = luminance(bg) > 0.4 ? -1 : 1;
  for (let i = 0; i <= 40; i++) {
    const t = fromHsl([h, s, Math.min(1, Math.max(0, l + dir * i * 0.02))]);
    if (contrast(t, bg) >= min) return t;
  }
  return null;
}

export const TOKENS = ["--bg", "--card", "--ink", "--muted", "--border", "--accent", "--accent-ink"] as const;

/** The page tokens for a theme and mode, or null to keep the page's own (Brick, or a pair that fails contrast). */
export function chromeTokens(theme: Theme, asked?: boolean): Record<(typeof TOKENS)[number], string> | null {
  if (theme.frame === "brick") return null;
  const dark = isDark(theme, asked);
  const from = parseColor(theme.background.from), to = parseColor(theme.background.to);
  if (!from || !to) return null;
  // The page color is the gradient's end that suits the mode, pulled to a quiet lightness and a calm saturation.
  const pick = [from, to].sort((a, b) => luminance(a) - luminance(b))[dark ? 0 : 1]!;
  const [h, s] = toHsl(pick);
  const sat = Math.min(s, 0.3);
  const bg = fromHsl([h, sat, dark ? 0.1 : 0.96]);
  const card = fromHsl([h, sat, dark ? 0.135 : 0.995]);
  const border = fromHsl([h, Math.min(s, 0.2), dark ? 0.24 : 0.84]);
  const ink = readable(foreground(theme, dark), bg, 7);
  const keyword = themeColor(theme, dark, "--ray-token-keyword") ?? themeColor(theme, dark, "--ray-token-function") ?? from;
  const accent = readable(keyword, bg, 4.5);
  if (!ink || !accent) return null;
  const muted = readable(mix(ink, bg, 0.4), bg, 4.5);
  // The primary button's label: whichever of near-black and white reads better on the accent.
  const [dk, lt] = [{ r: 17, g: 17, b: 16, a: 1 }, { r: 255, g: 255, b: 255, a: 1 }];
  const accentInk = contrast(dk, accent) >= contrast(lt, accent) ? dk : lt;
  if (!muted || contrast(accentInk, accent) < 4.5) return null;
  return { "--bg": hex(bg), "--card": hex(card), "--ink": hex(ink), "--muted": hex(muted), "--border": hex(border), "--accent": hex(accent), "--accent-ink": hex(accentInk) };
}

/** Puts the theme's tokens on the page, or takes them off. Returns whether the page is themed. */
export function applyChrome(theme: Theme, asked?: boolean): boolean {
  const root = document.documentElement;
  const t = chromeTokens(theme, asked);
  for (const k of TOKENS) t ? root.style.setProperty(k, t[k]) : root.style.removeProperty(k);
  const dark = isDark(theme, asked);
  root.style.colorScheme = t && !dark ? "light" : "dark";
  root.dataset.mode = t && !dark ? "light" : "dark";
  document.querySelector('meta[name="theme-color"]')?.setAttribute("content", t?.["--bg"] ?? "#161615");
  return !!t;
}
