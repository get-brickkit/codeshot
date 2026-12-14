import { Resvg } from "@resvg/resvg-js";
import satori from "satori";
import { codeToTokens } from "shiki";
import { dirname, join } from "node:path";
import { createCssVariablesTheme } from "./rayso-css-variables";
import type { Theme } from "./themes";

export const PADDINGS = [16, 32, 64, 128] as const;
export const FONTS = [
  "jetbrains-mono", "geist-mono", "ibm-plex-mono", "fira-code", "roboto-mono",
  "space-mono", "source-code-pro", "google-sans-code",
] as const;

/** Parses "2,5-7" into the set of 1-based line numbers. */
export function parseRanges(spec: string | undefined): Set<number> | undefined {
  if (!spec) return undefined;
  const lines = new Set<number>();
  for (const part of spec.split(",")) {
    const [a, b = a] = part.split("-").map(Number);
    if (!Number.isInteger(a) || !Number.isInteger(b) || a! < 1 || b! < a!) throw new Error(`bad line range "${part}"`);
    for (let i = a!; i <= b!; i++) lines.add(i);
  }
  return lines;
}

export type Options = {
  code: string;
  lang: string;
  theme: Theme;
  dark?: boolean;
  title?: string;
  padding?: number;
  background?: boolean;
  lineNumbers?: boolean;
  /** 1-based line numbers to highlight. */
  highlight?: Set<number>;
  font?: string;
  scale?: number;
};

// The same css-variables theme ray.so feeds Shiki, so token colors resolve from its theme data.
const shikiTheme = createCssVariablesTheme({ name: "css-variables", variablePrefix: "--ray-", variableDefaults: {}, fontStyle: true });

const fontCache = new Map<string, ArrayBuffer>();
async function fontFile(pkg: string, weight: number) {
  // Resolve through the package so a hoisted install (deps beside codeshot, not inside it) works too.
  const dir = dirname(Bun.resolveSync(`@fontsource/${pkg}/LICENSE`, import.meta.dir));
  const path = join(dir, "files", `${pkg}-latin-${weight}-normal.woff`);
  if (!fontCache.has(path)) fontCache.set(path, await Bun.file(path).arrayBuffer());
  return fontCache.get(path)!;
}

const logoSvg = await Bun.file(join(import.meta.dir, "../assets/logo.svg")).text();
const logo = (color: string) =>
  `data:image/svg+xml;base64,${Buffer.from(logoSvg.replace(/fill="#171716"/, `fill="${color}"`)).toString("base64")}`;

type Node = { type: string; props: Record<string, unknown> };
const h = (type: string, style: object, children?: unknown, extra: object = {}): Node => ({
  type, props: { style, children, ...extra },
});

// Satori shapes each text node with the font's ligatures on; ray.so turns them off.
// Splitting symbol runs into one node per character keeps `===` as three glyphs.
const LIGATURE_RUN = /([=<>!&|+\-*/:.?~^%#@$\\]{2,})/;
function textNodes(content: string, style: object): Node[] {
  return content.split(LIGATURE_RUN).flatMap((part, i) =>
    i % 2 ? [...part].map((c) => h("span", style, c)) : part ? [h("span", style, part)] : [],
  );
}

const resolve = (color: string | undefined, vars: Record<string, string>, fallback: string) =>
  color?.replace(/var\((--[\w-]+)(?:,\s*([^)]+))?\)/g, (_, v, d) => vars[v] ?? d ?? fallback) ?? fallback;

export async function render(o: Options): Promise<Buffer> {
  const { theme } = o;
  const dark = theme.syntax.dark && theme.syntax.light ? (o.dark ?? theme.prefers !== "light") : !!theme.syntax.dark;
  const vars = (dark ? theme.syntax.dark : theme.syntax.light) ?? theme.syntax.light ?? theme.syntax.dark ?? {};
  const fg = vars["--ray-foreground"] ?? (dark ? "#fff" : "#000");
  const padding = o.padding ?? 64;
  const background = o.background ?? true;
  // Themes may name a font we don't ship (Söhne Mono is commercial; Commit Mono's woff fails in Satori's parser).
  const wanted = o.font ?? theme.font;
  const fontName = FONTS.includes(wanted as never) ? wanted! : "jetbrains-mono";
  const lineNumbers = o.lineNumbers ?? theme.lineNumbers ?? false;
  const FONT_SIZE = 15, LINE = 22.5;

  const code = o.code.replace(/\t/g, "  ").replace(/\s+$/, "");
  const { tokens } = await codeToTokens(code, { lang: o.lang as never, theme: shikiTheme });

  const gutter = lineNumbers ? String(tokens.length).length * 9 + 20 : 0;
  const lines = tokens.map((line, i) => {
    const hl = o.highlight?.has(i + 1);
    const children = [
      lineNumbers ? h("span", { display: "flex", width: gutter, flexShrink: 0, paddingRight: 20, justifyContent: "flex-end", color: fg, opacity: 0.35 }, String(i + 1)) : null,
      ...line.flatMap((t) => textNodes(t.content, { color: resolve(t.color, vars, fg), fontWeight: t.fontStyle && t.fontStyle & 2 ? 700 : 400 })),
      line.length ? null : h("span", {}, " "),
    ].filter(Boolean);
    return h("div", {
      display: "flex", height: LINE, alignItems: "center", whiteSpace: "pre",
      padding: "0 16px 0 14px", margin: "0 -16px", borderLeft: "2px solid transparent",
      ...(hl && { backgroundColor: vars["--ray-highlight"] ?? (dark ? "rgba(255,255,255,0.08)" : "rgba(0,0,0,0.05)"), borderLeft: `2px solid ${vars["--ray-highlight-border"] ?? fg}` }),
    }, children);
  });

  // ray.so globals.css frame colors.
  const frame = dark
    ? { bg: "rgba(0,0,0,0.75)", control: "rgba(255,255,255,0.2)", title: "rgba(255,255,255,0.6)", shadowBorder: "rgba(0,0,0,0.8)", highlightBorder: "rgba(255,255,255,0.3)" }
    : { bg: "rgba(255,255,255,0.75)", control: "rgba(0,0,0,0.2)", title: "rgba(0,0,0,0.6)", shadowBorder: "rgba(0,0,0,0.1)", highlightBorder: "rgba(255,255,255,0.75)" };

  const control = h("div", { width: 14, height: 14, borderRadius: 7, backgroundColor: frame.control, marginRight: 9 });
  const header = h("div", { display: "flex", alignItems: "center", height: 24, padding: "0 16px", position: "relative" }, [
    control, control, control,
    o.title ? h("div", { position: "absolute", left: 92, right: 92, display: "flex", justifyContent: "center", fontFamily: "Inter", fontSize: 12, letterSpacing: 0.32, color: frame.title }, o.title) : null,
  ].filter(Boolean));

  const shadows = [`0 0 0 1px ${frame.highlightBorder}`, `0 0 0 1.5px ${frame.shadowBorder}`];
  if (background) shadows.push("0 12px 10px rgba(0,0,0,0.06)", "0 41px 33px rgba(0,0,0,0.086)", "0 100px 80px rgba(0,0,0,0.12)");
  const win = h("div", {
    display: "flex", flexDirection: "column", paddingTop: 10, borderRadius: 18, backgroundColor: frame.bg,
    boxShadow: shadows.join(", "), color: fg, fontFamily: fontName, fontSize: FONT_SIZE, letterSpacing: 0.1,
  }, [header, h("div", { display: "flex", flexDirection: "column", padding: "16px 16px 21px 16px" }, lines)]);

  const watermark = background && theme.watermark && padding >= 32;
  const mark = dark || theme.prefers !== "light" ? "#FFFFFF" : "#171716";
  const markSize = Math.min(22, padding * 0.4);
  const root = h("div", {
    display: "flex", position: "relative", padding,
    ...(background && { backgroundImage: `linear-gradient(140deg, ${theme.background.from}, ${theme.background.to})` }),
  }, [
    win,
    watermark ? h("div", { position: "absolute", right: padding, bottom: (padding - markSize) / 2, display: "flex", alignItems: "center", opacity: 0.85 }, [
      h("img", { width: markSize, height: markSize, marginRight: 8 }, undefined, { src: logo(mark), width: markSize, height: markSize }),
      h("span", { fontFamily: "Inter", fontSize: markSize * 0.62, color: mark }, "brickkit.dev"),
    ]) : null,
  ].filter(Boolean));

  const cols = Math.max(...code.split("\n").map((l) => l.length), (o.title?.length ?? 0) + 24, 28);
  const width = Math.ceil(cols * FONT_SIZE * 0.62) + gutter + 34 + 2 * padding;
  const svg = await satori(root as never, {
    width,
    fonts: [
      { name: fontName, data: await fontFile(fontName, 400), weight: 400 },
      { name: fontName, data: await fontFile(fontName, 700).catch(() => fontFile(fontName, 400)), weight: 700 },
      { name: "Inter", data: await fontFile("inter", 500), weight: 400 },
    ],
  });
  return new Resvg(svg, { fitTo: { mode: "zoom", value: o.scale ?? 2 }, font: { loadSystemFonts: false } }).render().asPng();
}
