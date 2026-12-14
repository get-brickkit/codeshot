#!/usr/bin/env bun
import { basename, extname, join } from "node:path";
import { mkdir } from "node:fs/promises";
import { parseArgs } from "node:util";
import { FONTS, PADDINGS, parseRanges as ranges, render, type Options } from "./render";
import { THEMES, findTheme } from "./themes";

const HELP = `codeshot: render code to a PNG, in Brick's brand style or any ray.so theme

  codeshot <file | -> [options]        one image (- reads stdin)
  codeshot --md <file.md> [options]    one image per fenced code block

Options
  -o, --out <path>        output file, or folder with --md   (code.png / .)
  -t, --title <text>      window title                       (file name)
  -l, --lang <lang>       Shiki language                     (from extension, else ts)
      --theme <id>        see --themes                       (brick)
      --dark | --light    color mode, when the theme has both
  -p, --padding <px>      16 | 32 | 64 | 128                 (64)
      --no-bg             transparent background
  -n, --line-numbers      show line numbers
      --highlight <ranges> highlight lines, e.g. 2,5-7
      --font <name>       ${FONTS.join(" | ")}
      --scale <n>         pixel ratio                        (2)
      --themes            list themes
      --fonts             list fonts

In --md mode a block may set its own title and highlight:
  \`\`\`ts title=orders.ts highlight=3-4`;

const { values: v, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    out: { type: "string", short: "o" },
    title: { type: "string", short: "t" },
    lang: { type: "string", short: "l" },
    theme: { type: "string", default: "brick" },
    dark: { type: "boolean" },
    light: { type: "boolean" },
    padding: { type: "string", short: "p", default: "64" },
    "no-bg": { type: "boolean" },
    "line-numbers": { type: "boolean", short: "n" },
    highlight: { type: "string" },
    font: { type: "string" },
    scale: { type: "string", default: "2" },
    md: { type: "string" },
    themes: { type: "boolean" },
    fonts: { type: "boolean" },
    help: { type: "boolean", short: "h" },
  },
});

const fail = (msg: string): never => {
  console.error(`codeshot: ${msg}`);
  process.exit(1);
};

if (v.themes) {
  for (const t of THEMES) {
    const modes = [t.syntax.dark && "dark", t.syntax.light && "light"].filter(Boolean).join("/");
    console.log(`${t.id.padEnd(14)} ${t.name.padEnd(14)} ${modes.padEnd(10)} ${t.watermark ? "brand" : t.partner ? "ray.so partner" : "ray.so"}`);
  }
  process.exit(0);
}
if (v.fonts) {
  console.log(FONTS.join("\n"));
  process.exit(0);
}
if (v.help || (!v.md && !positionals[0] && process.stdin.isTTY)) {
  console.log(HELP);
  process.exit(0);
}

const theme = findTheme(v.theme!) ?? fail(`unknown theme "${v.theme}", run codeshot --themes`);
const padding = Number(v.padding);
if (!PADDINGS.includes(padding as never)) fail(`padding must be one of ${PADDINGS.join(", ")}`);
if (v.font && !FONTS.includes(v.font as never)) fail(`unknown font "${v.font}", run codeshot --fonts`);
const scale = Number(v.scale);
if (!(scale > 0 && scale <= 4)) fail("scale must be between 0 and 4");


const parseRanges = (spec?: string) => {
  try {
    return ranges(spec);
  } catch (e) {
    return fail((e as Error).message);
  }
};

const base: Omit<Options, "code" | "lang"> = {
  theme,
  dark: v.dark ? true : v.light ? false : undefined,
  padding,
  background: !v["no-bg"],
  lineNumbers: v["line-numbers"],
  font: v.font,
  scale,
};

const EXT_LANG: Record<string, string> = {
  ".ts": "ts", ".tsx": "tsx", ".js": "js", ".jsx": "jsx", ".mjs": "js", ".sh": "bash", ".json": "json",
  ".sql": "sql", ".go": "go", ".rs": "rust", ".py": "python", ".css": "css", ".html": "html", ".yml": "yaml", ".yaml": "yaml", ".md": "md",
};

async function write(path: string, o: Options) {
  await Bun.write(path, await render(o));
  console.log(path);
}

if (v.md) {
  const src = await Bun.file(v.md).text().catch(() => fail(`cannot read ${v.md}`));
  const dir = v.out ?? ".";
  await mkdir(dir, { recursive: true });
  let n = 0;
  for (const m of src.matchAll(/^```(\w+)?([^\n]*)\n([\s\S]*?)^```/gm)) {
    const attrs = Object.fromEntries([...m[2]!.matchAll(/(\w+)=(\S+)/g)].map((a) => [a[1], a[2]]));
    await write(join(dir, `${String(++n).padStart(2, "0")}.png`), {
      ...base, code: m[3]!, lang: m[1] ?? "ts", title: attrs.title, highlight: parseRanges(attrs.highlight),
    });
  }
  if (!n) fail(`no fenced code blocks in ${v.md}`);
} else {
  const file = positionals[0]!;
  const stdin = file === "-" || !file;
  const code = stdin ? await Bun.stdin.text() : await Bun.file(file).text().catch(() => fail(`cannot read ${file}`));
  await write(v.out ?? "code.png", {
    ...base,
    code,
    lang: v.lang ?? EXT_LANG[extname(stdin ? "" : file)] ?? "ts",
    title: v.title ?? (stdin ? undefined : basename(file)),
    highlight: parseRanges(v.highlight),
  });
}
