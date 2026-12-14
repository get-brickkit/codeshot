// Port of src/looks.rs: a window's look as data. looks/*.json are read into a Style and shapes.
// Objects merge key by key, arrays replace, null replaces. Colors are a CSS string; "fg";
// "theme:--var"; a name from the look's `colors`; {"dark","light"}; {"alpha":[c,a]}; or an array of
// colors of which the first that resolves wins.
import { parseColor, fill, stroke, type Rgba } from "./color";
import { evaluate, toExpr, type Expr, type Geom } from "./expr";
import { foreground, themeColor, type Theme } from "./theme";

type Json = unknown;
type Obj = Record<string, Json>;

const files = import.meta.glob("../../../looks/*.json", { eager: true, import: "default" }) as Record<string, Obj>;
export const LOOKS: Record<string, Obj> = Object.fromEntries(
  Object.entries(files).map(([p, v]) => [p.replace(/^.*\/(.+)\.json$/, "$1"), v]),
);

const isObj = (v: Json): v is Obj => typeof v === "object" && v !== null && !Array.isArray(v);

export function merge(base: Json, over: Json): Json {
  if (isObj(base) && isObj(over)) {
    const out: Obj = { ...base };
    for (const [k, v] of Object.entries(over)) out[k] = k in out ? merge(out[k], v) : v;
    return out;
  }
  return over;
}

function flatten(name: string, v: Obj, depth: number): Obj {
  const { extends: ext, ...rest } = v;
  if (ext === undefined) return v;
  if (typeof ext !== "string") throw new Error(`${name}: "extends" must be a look id`);
  const src = LOOKS[ext];
  if (!src) throw new Error(`${name}: no built-in look "${ext}"`);
  if (depth > 8) throw new Error(`${name}: "extends" goes round in a circle`);
  return merge(flatten(`looks/${ext}.json`, src, depth + 1), rest) as Obj;
}

export interface Style {
  radius: number; fontSize: number; line: number; bar: number; barCy: number; barRule: Rgba | null;
  dotR: number; dotX: number; dotStep: number; dotColor: Rgba;
  titleMono: boolean; titleSize: number; titleSpacing: number; showTitle: boolean; titleColor: Rgba; titleX: number | null;
  padTop: number; padX: number; padBottom: number;
  window: Rgba; rings: [number, number, Rgba][]; shadows: [number, number, number, Rgba][];
  highlightBg: Rgba; highlightBar: Rgba; lineNumber: Rgba | null; dimOthers: number | null;
  label: { font: string | null; size: number; inset: number; cy: number; color: Rgba } | null;
  shadowsWithoutBackground: boolean;
}
export type Background = "gradient" | "dither" | "none" | { solid: Rgba };
type Shape = { when: Expr | null } & (
  | { rect: { x: Expr; y: Expr; w: Expr; h: Expr; r: Expr | null; fill: Rgba | null; stroke: Rgba | null; strokeWidth: Expr | null } }
  | { circle: { x: Expr; y: Expr; r: Expr; fill: Rgba } }
);
export interface Look { style: Style; background: Background; under: Shape[]; over: Shape[] }

class Ctx {
  constructor(readonly theme: Theme, readonly dark: boolean, readonly names: Obj) {}

  resolve(c: Json, depth = 0): Rgba | null {
    if (depth > 8) throw new Error("a color name refers to itself");
    if (typeof c === "string") {
      if (c.startsWith("theme:")) return themeColor(this.theme, this.dark, c.slice(6));
      if (c === "fg") return foreground(this.theme, this.dark);
      if (c in this.names) return this.resolve(this.names[c], depth + 1);
      const rgba = parseColor(c);
      if (!rgba) throw new Error(`bad color "${c}"`);
      return rgba;
    }
    if (Array.isArray(c)) {
      for (const x of c) {
        const r = this.resolve(x, depth);
        if (r) return r;
      }
      return null;
    }
    if (isObj(c)) {
      if ("dark" in c && "light" in c) return this.resolve(this.dark ? c.dark : c.light, depth);
      if (Array.isArray(c.alpha)) {
        const r = this.resolve(c.alpha[0], depth);
        return r && { ...r, a: Number(c.alpha[1]) };
      }
    }
    throw new Error(`not a color: ${JSON.stringify(c)}`);
  }

  color(c: Json): Rgba {
    const r = this.resolve(c);
    if (!r) throw new Error(`no color resolves from ${JSON.stringify(c)}`);
    return r;
  }

  opt(c: Json): Rgba | null {
    return c == null ? null : this.color(c);
  }
}

const num = (v: Json, what: string) => {
  if (typeof v !== "number") throw new Error(`${what} must be a number`);
  return v;
};
const need = (o: Json, key: string): Obj => {
  const v = isObj(o) ? o[key] : undefined;
  if (!isObj(v)) throw new Error(`missing "${key}"`);
  return v;
};

function shape(s: Json, cx: Ctx): Shape {
  if (!isObj(s)) throw new Error("a shape is an object");
  const when = s.when == null ? null : toExpr(s.when);
  if (isObj(s.rect) && !s.circle) {
    const r = s.rect;
    return {
      when,
      rect: {
        x: toExpr(r.x), y: toExpr(r.y), w: toExpr(r.w), h: toExpr(r.h),
        r: r.r == null ? null : toExpr(r.r),
        fill: cx.opt(r.fill), stroke: cx.opt(r.stroke),
        strokeWidth: r.stroke_width == null ? null : toExpr(r.stroke_width),
      },
    };
  }
  if (isObj(s.circle) && !s.rect) {
    const c = s.circle;
    return { when, circle: { x: toExpr(c.x), y: toExpr(c.y), r: toExpr(c.r), fill: cx.color(c.fill) } };
  }
  throw new Error('a shape has one of "rect" or "circle"');
}

/** Builds the look in `v` (a look file's JSON) for a theme and mode. */
export function buildLook(name: string, v: Obj, theme: Theme, dark: boolean): Look {
  try {
    const d = flatten(name, v, 0);
    const cx = new Ctx(theme, dark, (d.colors as Obj) ?? {});
    const w = need(d, "window"), b = need(d, "bar"), t = need(d, "title"), c = need(d, "code");
    const dots = need(b, "dots");
    const pad = c.pad as number[];
    const lab = d.label as Obj | null;
    const style: Style = {
      radius: num(w.radius, "window.radius"), fontSize: num(c.size, "code.size"), line: num(c.line, "code.line"),
      bar: num(b.height, "bar.height"), barCy: num(b.cy, "bar.cy"), barRule: cx.opt(b.rule),
      dotR: num(dots.r, "dots.r"), dotX: num(dots.x, "dots.x"), dotStep: num(dots.step, "dots.step"), dotColor: cx.color(dots.color),
      titleMono: !!t.mono, titleSize: num(t.size, "title.size"), titleSpacing: num(t.spacing, "title.spacing"),
      showTitle: !!t.show, titleColor: cx.color(t.color), titleX: t.x == null ? null : num(t.x, "title.x"),
      padTop: pad[0]!, padX: pad[1]!, padBottom: pad[2]!,
      window: cx.color(w.fill),
      rings: (w.rings as [number, number, Json][]).map(([o, wd, col]) => [o, wd, cx.color(col)]),
      shadows: (w.shadows as [number, number, number, Json][]).map(([dy, bl, sp, col]) => [dy, bl, sp, cx.color(col)]),
      highlightBg: cx.color(c.highlight_bg), highlightBar: cx.color(c.highlight_bar),
      lineNumber: cx.opt(c.line_number), dimOthers: c.dim_others == null ? null : Number(c.dim_others),
      label: lab && { font: (lab.font as string) ?? null, size: Number(lab.size), inset: Number(lab.inset), cy: Number(lab.cy), color: cx.color(lab.color) },
      shadowsWithoutBackground: !!w.shadows_without_background,
    };
    let background: Background;
    if (typeof d.background === "string") {
      if (d.background !== "gradient" && d.background !== "dither" && d.background !== "none") throw new Error(`unknown background "${d.background}"`);
      background = d.background;
    } else {
      background = { solid: cx.color(need(d, "background").solid) };
    }
    const shapes = (l: Json) => (Array.isArray(l) ? l : []).map((s) => shape(s, cx));
    return { style, background, under: shapes(d.under), over: shapes(d.over) };
  } catch (e) {
    throw new Error(`${name}: ${(e as Error).message}`);
  }
}

/** The look id a theme draws with, or null when its frame is not data yet. */
const NEEDS_IMAGES = new Set(["bitmap", "noir", "ice"]);
export function lookId(theme: Theme): string | null {
  const id = theme.frame === "brick" ? "brick" : theme.id;
  if (id in LOOKS) return id;
  return theme.partner || NEEDS_IMAGES.has(theme.id) ? null : "rayso";
}

export function lookFor(theme: Theme, dark: boolean): Look {
  const id = lookId(theme);
  if (!id) throw new Error(`no look for ${theme.id}`);
  return buildLook(`looks/${id}.json`, LOOKS[id]!, theme, dark);
}

/** The SVG of `shapes` in the window `g`. */
export function draw(shapes: Shape[], g: Geom): string {
  let s = "";
  for (const sh of shapes) {
    if (sh.when && evaluate(sh.when, g) === 0) continue;
    if ("rect" in sh) {
      const r = sh.rect;
      s += `<rect x="${evaluate(r.x, g)}" y="${evaluate(r.y, g)}" width="${evaluate(r.w, g)}" height="${evaluate(r.h, g)}"`;
      if (r.r) s += ` rx="${evaluate(r.r, g)}"`;
      s += r.fill ? ` ${fill(r.fill)}` : ' fill="none"';
      if (r.stroke) s += ` ${stroke(r.stroke)}`;
      if (r.strokeWidth) s += ` stroke-width="${evaluate(r.strokeWidth, g)}"`;
      s += "/>";
    } else {
      const c = sh.circle;
      s += `<circle cx="${evaluate(c.x, g)}" cy="${evaluate(c.y, g)}" r="${evaluate(c.r, g)}" ${fill(c.fill)}/>`;
    }
  }
  return s;
}
