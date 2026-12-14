// Port of src/expr.rs: the numbers in a look file, a number or a string such as "max(1200, win_w + 300)".

/** What an expression may read. title_* are 0 when the window has no title. */
export const VARS = [
  "w", "h", "padding", "wx", "wy", "win_w", "win_h", "dark", "background", "title_x", "title_baseline", "title_w", "title_size",
] as const;
export type Geom = Record<(typeof VARS)[number], number>;

type Op = "+" | "-" | "*" | "/" | ">" | "<" | ">=" | "<=" | "==" | "&&" | "||";
export type Expr =
  | { k: "num"; n: number }
  | { k: "var"; name: keyof Geom }
  | { k: "neg"; e: Expr }
  | { k: "bin"; op: Op; a: Expr; b: Expr }
  | { k: "call"; f: "max" | "min" | "sqrt"; args: Expr[] };

const flag = (b: boolean) => (b ? 1 : 0);

export function evaluate(e: Expr, g: Geom): number {
  switch (e.k) {
    case "num": return e.n;
    case "var": return g[e.name];
    case "neg": return -evaluate(e.e, g);
    case "call": {
      const v = e.args.map((a) => evaluate(a, g));
      return e.f === "max" ? Math.max(...v) : e.f === "min" ? Math.min(...v) : Math.sqrt(v[0] ?? 0);
    }
    case "bin": {
      const a = evaluate(e.a, g);
      const b = evaluate(e.b, g);
      switch (e.op) {
        case "+": return a + b;
        case "-": return a - b;
        case "*": return a * b;
        case "/": return a / b;
        case ">": return flag(a > b);
        case "<": return flag(a < b);
        case ">=": return flag(a >= b);
        case "<=": return flag(a <= b);
        case "==": return flag(a === b);
        case "&&": return flag(a !== 0 && b !== 0);
        case "||": return flag(a !== 0 || b !== 0);
      }
    }
  }
}

/** A look number: a literal, or a string to parse. */
export function toExpr(v: unknown): Expr {
  if (typeof v === "number") return { k: "num", n: v };
  if (typeof v === "string") {
    try {
      return parse(v);
    } catch (e) {
      throw new Error(`expression "${v}": ${(e as Error).message}`);
    }
  }
  throw new Error(`expected a number or an expression, got ${JSON.stringify(v)}`);
}

export function parse(src: string): Expr {
  let i = 0;
  const ws = () => {
    while (i < src.length && /\s/.test(src[i]!)) i++;
  };
  const eat = (t: string) => {
    ws();
    if (src.startsWith(t, i)) {
      i += t.length;
      return true;
    }
    return false;
  };
  const level = (ops: Op[], next: () => Expr) => (): Expr => {
    let left = next();
    for (;;) {
      const op = ops.find((o) => eat(o));
      if (!op) return left;
      left = { k: "bin", op, a: left, b: next() };
    }
  };
  const atom = (): Expr => {
    ws();
    const rest = src.slice(i);
    const c = src[i];
    if (c === undefined) throw new Error("expression ends early");
    if (c === "(") {
      i++;
      const e = or();
      if (!eat(")")) throw new Error(`missing ")" at ${i}`);
      return e;
    }
    const num = /^(\d|\.)[\d.]*/.exec(rest);
    if (num) {
      i += num[0].length;
      const n = Number(num[0]);
      if (Number.isNaN(n)) throw new Error(`bad number "${num[0]}"`);
      return { k: "num", n };
    }
    const id = /^[A-Za-z_][A-Za-z0-9_]*/.exec(rest);
    if (id) {
      i += id[0].length;
      const name = id[0];
      if (eat("(")) {
        if (name !== "max" && name !== "min" && name !== "sqrt") throw new Error(`unknown function "${name}"`);
        const args = [or()];
        while (eat(",")) args.push(or());
        if (name === "sqrt" && args.length !== 1) throw new Error("sqrt takes one argument");
        if (!eat(")")) throw new Error(`missing ")" at ${i}`);
        return { k: "call", f: name, args };
      }
      if (!(VARS as readonly string[]).includes(name)) throw new Error(`unknown variable "${name}"`);
      return { k: "var", name: name as keyof Geom };
    }
    throw new Error(`unexpected "${rest}" at ${i}`);
  };
  const unary = (): Expr => (eat("-") ? { k: "neg", e: unary() } : atom());
  const mul = level(["*", "/"], unary);
  const add = level(["+", "-"], mul);
  const cmp = level([">=", "<=", "==", ">", "<"], add);
  const and = level(["&&"], cmp);
  const or = level(["||"], and);
  const e = or();
  ws();
  if (i < src.length) throw new Error(`unexpected "${src.slice(i)}" at ${i}`);
  return e;
}

/** A number as Rust prints an f32: short, no exponent. */
export const fmt = (v: number) => String(+v.toFixed(5));

/** Text with `{expression}` holes, such as "M{wx} {wy + 40}V0". Even entries are text, odd ones expressions. */
export type Template = (string | Expr)[];
export function parseTemplate(src: string): Template {
  const out: Template = [];
  let rest = src;
  for (let i = rest.indexOf("{"); i >= 0; i = rest.indexOf("{")) {
    const j = rest.indexOf("}", i);
    if (j < 0) throw new Error(`template "${src}": missing "}"`);
    out.push(rest.slice(0, i), toExpr(rest.slice(i + 1, j)));
    rest = rest.slice(j + 1);
  }
  out.push(rest);
  return out;
}
/** Template text goes into an attribute, so a shared look cannot close the quote or open a tag. */
const attr = (s: string) => s.replace(/[&"<>]/g, (c) => `&#${c.charCodeAt(0)};`);
export const evalTemplate = (t: Template, g: Geom) => t.map((p) => (typeof p === "string" ? attr(p) : fmt(evaluate(p, g)))).join("");
