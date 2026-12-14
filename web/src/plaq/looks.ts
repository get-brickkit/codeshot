// Port of src/looks.rs: a window's look as data. looks/*.json are read into a Style and shapes.
// Objects merge key by key, arrays replace, null replaces. An object with just "dark" and "light"
// stands for the mode's value, anywhere. Colors are a CSS string; "fg"; "theme:--var"; a name from
// the look's `colors`; {"alpha":[c,a]}; or an array of colors of which the first that resolves wins.
import { parseColor, fill, stop, stroke, type Rgba } from "./color";
import { evaluate, evalTemplate, fmt, parseTemplate, toExpr, type Expr, type Geom, type Template } from "./expr";
import { family, findFont, fontMetrics, type FontId } from "./fonts";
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

/** Replaces each object that has just the keys "dark" and "light" by the one for the mode. */
function select(v: Json, dark: boolean): Json {
  if (Array.isArray(v)) return v.map((x) => select(x, dark));
  if (!isObj(v)) return v;
  if (Object.keys(v).length === 2 && "dark" in v && "light" in v) return select(dark ? v.dark : v.light, dark);
  return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, select(x, dark)]));
}

// ---- assets: loaded when a look needs them, so the page does not carry ~600 KB of images ----

const assetFiles = import.meta.glob("../../../assets/rayso/*", { query: "?url", import: "default" }) as Record<string, () => Promise<string>>;
const assets = new Map<string, string>();
const MIME: Record<string, string> = { png: "image/png", webp: "image/webp", svg: "image/svg+xml" };
const ext = (name: string) => name.slice(name.lastIndexOf(".") + 1);

async function loadAsset(name: string) {
  if (assets.has(name)) return;
  const load = assetFiles[`../../../assets/rayso/${name}`];
  if (!load) throw new Error(`unknown asset "${name}"`);
  const r = await fetch(await load());
  assets.set(
    name,
    MIME[ext(name)] && ext(name) !== "svg"
      ? await new Promise<string>((ok) => {
          const fr = new FileReader();
          fr.onload = () => ok(fr.result as string);
          void r.blob().then((b) => fr.readAsDataURL(b));
        })
      : await r.text(),
  );
}
const asset = (name: string) => {
  const a = assets.get(name);
  if (a === undefined) throw new Error(`asset "${name}" is not loaded`);
  return a;
};
/** An SVG asset as a data URI, for an <image>. */
const svgUri = (svg: string) => `data:image/svg+xml;base64,${btoa(unescape(encodeURIComponent(svg)))}`;

/** The look of `theme` as raw JSON, its `extends` chain merged in. */
function rawLook(theme: Theme): { name: string; raw: Obj } {
  const id = lookId(theme);
  if (isObj(theme.look)) {
    const name = `${theme.id} (look)`;
    return { name, raw: flatten(name, { extends: id, ...theme.look } as Obj, 0) };
  }
  return { name: `looks/${id}.json`, raw: flatten(`looks/${id}.json`, LOOKS[id]!, 0) };
}

/** Loads what the theme's look draws with (images, patterns, ASCII) and returns the fonts it names. */
export async function prepareLook(theme: Theme): Promise<FontId[]> {
  const json = JSON.stringify(rawLook(theme).raw);
  // An asset may be a {dark, light} pair, so every string that names a file counts.
  const names = [...json.matchAll(/"([\w.-]+\.(?:svg|png|webp|txt))"/g)].map((m) => m[1]!);
  await Promise.all(names.map(loadAsset));
  return [...json.matchAll(/"font":\s*"([^"]+)"/g)].map((m) => findFont(m[1]));
}

// ---- the look ----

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

type Stops = [Expr, Rgba][];
type Paint =
  | { t: "solid"; c: Rgba }
  | { t: "linear"; line: { from: [Expr, Expr]; to: [Expr, Expr] } | { angle: Expr; box: Expr[] | null }; stops: Stops; opacity: number | null }
  | { t: "radial"; center: Expr[]; radius: Expr[]; stops: Stops; opacity: number | null }
  | { t: "pattern"; x: Expr; y: Expr; w: Expr; h: Expr; svg: string | null; shapes: Shape[] | null };
interface Ink { fill: Paint | null; stroke: Paint | null; strokeWidth: Expr | null; dash: Expr[] | null }
type Kind =
  | { k: "rect"; x: Expr; y: Expr; w: Expr; h: Expr; r: Expr | null; ink: Ink }
  | { k: "circle"; x: Expr; y: Expr; r: Expr; ink: Ink }
  | { k: "path"; d: Template; evenodd: boolean; ink: Ink }
  | { k: "image"; uri: string; x: Expr; y: Expr; w: Expr; h: Expr; fit: string }
  | { k: "text"; lines: string[]; font: FontId; x: Expr; y: Expr; w: Expr | null; size: Expr; center: boolean; fill: Paint }
  | { k: "group"; children: Shape[]; transform: Template | null; opacity: Expr | null; blur: Expr | null; blurRegion: Expr[] | null; clip: Shape | null; mask: Shape | null };
export type Shape = { when: Expr | null } & Kind;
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
    if (isObj(c) && Array.isArray(c.alpha)) {
      const r = this.resolve(c.alpha[0], depth);
      return r && { ...r, a: Number(c.alpha[1]) };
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

  stops(list: Json): Stops {
    if (!Array.isArray(list)) throw new Error("gradient stops are a list");
    return list.map(([at, c]) => [toExpr(at), this.color(c)]);
  }

  exprs(v: Json, n: number, what: string): Expr[] {
    if (!Array.isArray(v) || v.length !== n) throw new Error(`${what} is a list of ${n}`);
    return v.map(toExpr);
  }

  paint(p: Json): Paint {
    if (isObj(p) && isObj(p.linear)) {
      const l = p.linear;
      const opacity = l.opacity == null ? null : Number(l.opacity);
      const stops = this.stops(l.stops);
      if (l.from && l.to && l.angle == null) {
        return { t: "linear", line: { from: this.exprs(l.from, 2, "from") as [Expr, Expr], to: this.exprs(l.to, 2, "to") as [Expr, Expr] }, stops, opacity };
      }
      if (!l.from && !l.to && l.angle != null) {
        return { t: "linear", line: { angle: toExpr(l.angle), box: l.box == null ? null : this.exprs(l.box, 4, "box") }, stops, opacity };
      }
      throw new Error('a linear gradient has "from" and "to", or "angle"');
    }
    if (isObj(p) && isObj(p.radial)) {
      const r = p.radial;
      return { t: "radial", center: this.exprs(r.center, 2, "center"), radius: this.exprs(r.radius, 2, "radius"), stops: this.stops(r.stops), opacity: r.opacity == null ? null : Number(r.opacity) };
    }
    if (isObj(p) && isObj(p.pattern)) {
      const q = p.pattern;
      let svg: string | null = null;
      let shapes: Shape[] | null = null;
      if (typeof q.asset === "string" && q.shapes === undefined) {
        // The root's children are the tile: what lies between the first ">" and the last "</svg>".
        const src = asset(q.asset);
        const open = src.indexOf(">");
        const close = src.lastIndexOf("</svg>");
        svg = open >= 0 && close > open ? src.slice(open + 1, close) : "";
      } else if (Array.isArray(q.shapes) && q.asset === undefined) shapes = this.shapes(q.shapes);
      else throw new Error('a pattern has "asset" or "shapes"');
      return { t: "pattern", x: toExpr(q.x), y: toExpr(q.y), w: toExpr(q.w), h: toExpr(q.h), svg, shapes };
    }
    return { t: "solid", c: this.color(p) };
  }

  ink(o: Obj): Ink {
    return {
      fill: o.fill == null ? null : this.paint(o.fill),
      stroke: o.stroke == null ? null : this.paint(o.stroke),
      strokeWidth: o.stroke_width == null ? null : toExpr(o.stroke_width),
      dash: o.dash == null ? null : this.exprs(o.dash, 2, "dash"),
    };
  }

  shapes(list: Json): Shape[] {
    return (Array.isArray(list) ? list : []).map((s) => this.shape(s));
  }

  shape(s: Json): Shape {
    if (!isObj(s)) throw new Error("a shape is an object");
    const when = s.when == null ? null : toExpr(s.when);
    const kinds = ["rect", "circle", "path", "image", "text", "group"].filter((k) => s[k] != null);
    const kind = kinds[0];
    const o = kind ? s[kind] : null;
    if (kinds.length !== 1 || !isObj(o)) throw new Error('a shape has one of "rect", "circle", "path", "image", "text" or "group"');
    switch (kind) {
      case "rect":
        return { when, k: "rect", x: toExpr(o.x), y: toExpr(o.y), w: toExpr(o.w), h: toExpr(o.h), r: o.r == null ? null : toExpr(o.r), ink: this.ink(o) };
      case "circle":
        return { when, k: "circle", x: toExpr(o.x), y: toExpr(o.y), r: toExpr(o.r), ink: this.ink(o) };
      case "path":
        return { when, k: "path", d: parseTemplate(String(o.d)), evenodd: !!o.evenodd, ink: this.ink(o) };
      case "image": {
        const name = String(o.asset);
        const mime = MIME[ext(name)];
        if (!mime) throw new Error(`"${name}" is not an image`);
        const fit = o.fit == null || o.fit === "contain" ? "" : o.fit === "fill" ? 'preserveAspectRatio="none"' : o.fit === "cover" ? 'preserveAspectRatio="xMidYMid slice"' : null;
        if (fit === null) throw new Error(`image fit "${o.fit}" is not contain, fill or cover`);
        const a = asset(name);
        return { when, k: "image", uri: mime === "image/svg+xml" ? svgUri(a) : a, x: toExpr(o.x), y: toExpr(o.y), w: toExpr(o.w), h: toExpr(o.h), fit };
      }
      case "text": {
        if ((o.asset == null) === (o.text == null)) throw new Error('text has "asset" or "text"');
        const src = o.asset != null ? asset(String(o.asset)) : String(o.text);
        const center = o.align === "center";
        if (o.align != null && o.align !== "start" && !center) throw new Error(`text align "${o.align}" is not start or center`);
        if (center && o.w == null) throw new Error('centered text needs "w"');
        return {
          when, k: "text", lines: src.replace(/\r?\n$/, "").split(/\r?\n/), font: findFont(o.font as string | undefined),
          x: toExpr(o.x), y: toExpr(o.y), w: o.w == null ? null : toExpr(o.w), size: toExpr(o.size), center, fill: this.paint(o.fill),
        };
      }
      default: {
        const mask = o.mask == null ? null : this.shape(o.mask);
        if (mask && mask.k !== "rect") throw new Error("a group's mask is a rect");
        return {
          when, k: "group", children: this.shapes(o.children), transform: o.transform == null ? null : parseTemplate(String(o.transform)),
          opacity: o.opacity == null ? null : toExpr(o.opacity), blur: o.blur == null ? null : toExpr(o.blur),
          blurRegion: o.blur_region == null ? null : this.exprs(o.blur_region, 4, "blur_region"),
          clip: o.clip == null ? null : this.shape(o.clip), mask,
        };
      }
    }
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

/** Builds the look in `v` (a look file's JSON) for a theme and mode. */
export function buildLook(name: string, v: Obj, theme: Theme, dark: boolean): Look {
  try {
    const d = select(flatten(name, v, 0), dark) as Obj;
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
    return { style, background, under: cx.shapes(d.under), over: cx.shapes(d.over) };
  } catch (e) {
    throw new Error(`${name}: ${(e as Error).message}`);
  }
}

/** The look id a theme draws with: its own, or ray.so's default window. */
export function lookId(theme: Theme): string {
  const id = theme.frame === "brick" ? "brick" : theme.id;
  return id in LOOKS ? id : "rayso";
}

export function lookFor(theme: Theme, dark: boolean): Look {
  const { name, raw } = rawLook(theme);
  return buildLook(name, raw, theme, dark);
}

// ---- SVG ----

class Painter {
  n = 0;
  out = "";
  constructor(readonly g: Geom, readonly prefix: string) {}

  id() {
    return `${this.prefix}${++this.n}`;
  }
  ev(e: Expr) {
    return fmt(evaluate(e, this.g));
  }

  shapes(list: Shape[]) {
    for (const sh of list) if (!sh.when || evaluate(sh.when, this.g) !== 0) this.shape(sh);
  }

  stops(stops: Stops) {
    for (const [at, c] of stops) this.out += `<stop offset="${this.ev(at)}" ${stop(c)}/>`;
  }

  /** The `fill="..."` or `stroke="..."` of a paint, after writing what it needs. */
  paint(p: Paint, attr: "fill" | "stroke"): string {
    const g = this.g;
    const opacity = (o: number | null) => (o === null ? "" : ` ${attr}-opacity="${o}"`);
    switch (p.t) {
      case "solid":
        return attr === "fill" ? fill(p.c) : stroke(p.c);
      case "linear": {
        const id = this.id();
        let x1, y1, x2, y2;
        if ("from" in p.line) {
          [x1, y1, x2, y2] = [evaluate(p.line.from[0], g), evaluate(p.line.from[1], g), evaluate(p.line.to[0], g), evaluate(p.line.to[1], g)];
        } else {
          const [x, y, w, h] = p.line.box ? p.line.box.map((e) => evaluate(e, g)) as [number, number, number, number] : [0, 0, g.w, g.h];
          // CSS linear-gradient: the line runs at the angle from "to top", long enough to reach the corners.
          const rad = (evaluate(p.line.angle, g) * Math.PI) / 180;
          const [sin, cos] = [Math.sin(rad), Math.cos(rad)];
          const half = (w * Math.abs(sin) + h * Math.abs(cos)) / 2;
          const [cx, cy, dx, dy] = [x + w / 2, y + h / 2, sin * half, -cos * half];
          [x1, y1, x2, y2] = [cx - dx, cy - dy, cx + dx, cy + dy];
        }
        this.out += `<defs><linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${fmt(x1)}" y1="${fmt(y1)}" x2="${fmt(x2)}" y2="${fmt(y2)}">`;
        this.stops(p.stops);
        this.out += "</linearGradient></defs>";
        return `${attr}="url(#${id})"${opacity(p.opacity)}`;
      }
      case "radial": {
        const id = this.id();
        this.out += `<defs><radialGradient id="${id}" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate(${this.ev(p.center[0]!)} ${this.ev(p.center[1]!)}) scale(${this.ev(p.radius[0]!)} ${this.ev(p.radius[1]!)})">`;
        this.stops(p.stops);
        this.out += "</radialGradient></defs>";
        return `${attr}="url(#${id})"${opacity(p.opacity)}`;
      }
      case "pattern": {
        const id = this.id();
        this.out += `<defs><pattern id="${id}" patternUnits="userSpaceOnUse" x="${this.ev(p.x)}" y="${this.ev(p.y)}" width="${this.ev(p.w)}" height="${this.ev(p.h)}">`;
        if (p.svg !== null) this.out += p.svg;
        else this.shapes(p.shapes!);
        this.out += "</pattern></defs>";
        return `${attr}="url(#${id})"`;
      }
    }
  }

  /** The fill, stroke and dashes of an element; no fill draws none. */
  ink(ink: Ink): string {
    let a = ink.fill ? this.paint(ink.fill, "fill") : 'fill="none"';
    if (ink.stroke) a += ` ${this.paint(ink.stroke, "stroke")}`;
    if (ink.strokeWidth) a += ` stroke-width="${this.ev(ink.strokeWidth)}"`;
    if (ink.dash) a += ` stroke-dasharray="${this.ev(ink.dash[0]!)} ${this.ev(ink.dash[1]!)}"`;
    return a;
  }

  shape(sh: Shape) {
    const g = this.g;
    switch (sh.k) {
      case "rect": {
        const a = this.ink(sh.ink);
        const rx = sh.r ? ` rx="${this.ev(sh.r)}"` : "";
        this.out += `<rect x="${this.ev(sh.x)}" y="${this.ev(sh.y)}" width="${this.ev(sh.w)}" height="${this.ev(sh.h)}"${rx} ${a}/>`;
        break;
      }
      case "circle": {
        const a = this.ink(sh.ink);
        this.out += `<circle cx="${this.ev(sh.x)}" cy="${this.ev(sh.y)}" r="${this.ev(sh.r)}" ${a}/>`;
        break;
      }
      case "path": {
        const a = this.ink(sh.ink);
        const rule = sh.evenodd ? ' fill-rule="evenodd" clip-rule="evenodd"' : "";
        this.out += `<path d="${evalTemplate(sh.d, g)}"${rule} ${a}/>`;
        break;
      }
      case "image":
        this.out += `<image x="${this.ev(sh.x)}" y="${this.ev(sh.y)}" width="${this.ev(sh.w)}" height="${this.ev(sh.h)}" href="${sh.uri}" ${sh.fit}/>`;
        break;
      case "text": {
        const a = this.paint(sh.fill, "fill");
        const size = evaluate(sh.size, g);
        const x = evaluate(sh.x, g);
        const y = evaluate(sh.y, g);
        const m = fontMetrics(sh.font, size);
        let t = `<g font-family="${family(sh.font)}" font-size="${fmt(size)}" ${a} style="white-space:pre;font-kerning:none;font-variant-ligatures:none">`;
        sh.lines.forEach((line, i) => {
          const left = sh.center && sh.w ? x + (evaluate(sh.w, g) - Array.from(line).length * m.adv0) / 2 : x;
          const baseline = y + (i + 0.5) * size + (m.ascent + m.descent) / 2;
          if (line.trim()) t += `<text x="${fmt(left)}" y="${fmt(baseline)}" xml:space="preserve">${line.replace(/&/g, "&amp;").replace(/</g, "&lt;")}</text>`;
        });
        this.out += `${t}</g>`;
        break;
      }
      case "group": {
        let a = "";
        if (sh.clip) {
          const id = this.id();
          this.out += `<defs><clipPath id="${id}">`;
          this.shape(sh.clip);
          this.out += "</clipPath></defs>";
          a += ` clip-path="url(#${id})"`;
        }
        if (sh.mask && sh.mask.k === "rect") {
          const id = this.id();
          this.out += `<defs><mask id="${id}" maskUnits="userSpaceOnUse" x="${this.ev(sh.mask.x)}" y="${this.ev(sh.mask.y)}" width="${this.ev(sh.mask.w)}" height="${this.ev(sh.mask.h)}">`;
          this.shape(sh.mask);
          this.out += "</mask></defs>";
          a += ` mask="url(#${id})"`;
        }
        if (sh.blur) {
          const id = this.id();
          const [x, y, w, h] = sh.blurRegion ? sh.blurRegion.map((e) => evaluate(e, g)) : [-g.w, -g.h, 3 * g.w, 3 * g.h];
          this.out += `<defs><filter id="${id}" filterUnits="userSpaceOnUse" x="${fmt(x!)}" y="${fmt(y!)}" width="${fmt(w!)}" height="${fmt(h!)}"><feGaussianBlur stdDeviation="${this.ev(sh.blur)}"/></filter></defs>`;
          a += ` filter="url(#${id})"`;
        }
        if (sh.opacity) a += ` opacity="${this.ev(sh.opacity)}"`;
        if (sh.transform) a += ` transform="${evalTemplate(sh.transform, g)}"`;
        this.out += `<g${a}>`;
        this.shapes(sh.children);
        this.out += "</g>";
        break;
      }
    }
  }
}

/** The SVG of `shapes` in the window `g`. `prefix` starts the ids of what they define, to keep two lists apart. */
export function draw(shapes: Shape[], g: Geom, prefix: string): string {
  const p = new Painter(g, prefix);
  p.shapes(shapes);
  return p.out;
}
