// Highlighting with Shiki, on the CLI's own scope-to-color rules (see shikiTheme), one grammar loaded when first used.
import { createHighlighterCore, type HighlighterCore } from "shiki/core";
import { createJavaScriptRegexEngine } from "shiki/engine/javascript";
import { parseColor } from "./color";
import type { Token } from "./render";
import { shikiTheme, themeKey, type Theme } from "./theme";

type Grammar = () => Promise<{ default: unknown }>;
/** id -> display name and grammar. Add a language by adding a line. */
export const LANGS: Record<string, { name: string; load?: Grammar }> = {
  text: { name: "Plain text" },
  typescript: { name: "TypeScript", load: () => import("shiki/langs/typescript.mjs") },
  tsx: { name: "TSX", load: () => import("shiki/langs/tsx.mjs") },
  javascript: { name: "JavaScript", load: () => import("shiki/langs/javascript.mjs") },
  jsx: { name: "JSX", load: () => import("shiki/langs/jsx.mjs") },
  json: { name: "JSON", load: () => import("shiki/langs/json.mjs") },
  bash: { name: "Bash", load: () => import("shiki/langs/bash.mjs") },
  python: { name: "Python", load: () => import("shiki/langs/python.mjs") },
  rust: { name: "Rust", load: () => import("shiki/langs/rust.mjs") },
  go: { name: "Go", load: () => import("shiki/langs/go.mjs") },
  sql: { name: "SQL", load: () => import("shiki/langs/sql.mjs") },
  yaml: { name: "YAML", load: () => import("shiki/langs/yaml.mjs") },
  toml: { name: "TOML", load: () => import("shiki/langs/toml.mjs") },
  html: { name: "HTML", load: () => import("shiki/langs/html.mjs") },
  css: { name: "CSS", load: () => import("shiki/langs/css.mjs") },
  scss: { name: "SCSS", load: () => import("shiki/langs/scss.mjs") },
  markdown: { name: "Markdown", load: () => import("shiki/langs/markdown.mjs") },
  java: { name: "Java", load: () => import("shiki/langs/java.mjs") },
  c: { name: "C", load: () => import("shiki/langs/c.mjs") },
  cpp: { name: "C++", load: () => import("shiki/langs/cpp.mjs") },
  csharp: { name: "C#", load: () => import("shiki/langs/csharp.mjs") },
  php: { name: "PHP", load: () => import("shiki/langs/php.mjs") },
  ruby: { name: "Ruby", load: () => import("shiki/langs/ruby.mjs") },
  swift: { name: "Swift", load: () => import("shiki/langs/swift.mjs") },
  kotlin: { name: "Kotlin", load: () => import("shiki/langs/kotlin.mjs") },
  dart: { name: "Dart", load: () => import("shiki/langs/dart.mjs") },
  lua: { name: "Lua", load: () => import("shiki/langs/lua.mjs") },
  graphql: { name: "GraphQL", load: () => import("shiki/langs/graphql.mjs") },
  dockerfile: { name: "Dockerfile", load: () => import("shiki/langs/dockerfile.mjs") },
  diff: { name: "Diff", load: () => import("shiki/langs/diff.mjs") },
  xml: { name: "XML", load: () => import("shiki/langs/xml.mjs") },
  vue: { name: "Vue", load: () => import("shiki/langs/vue.mjs") },
  svelte: { name: "Svelte", load: () => import("shiki/langs/svelte.mjs") },
  zig: { name: "Zig", load: () => import("shiki/langs/zig.mjs") },
  elixir: { name: "Elixir", load: () => import("shiki/langs/elixir.mjs") },
  hcl: { name: "HCL", load: () => import("shiki/langs/hcl.mjs") },
  prisma: { name: "Prisma", load: () => import("shiki/langs/prisma.mjs") },
};

let core: Promise<HighlighterCore> | undefined;
const loaded = new Set<string>();
const themes = new Set<string>();

const highlighter = () => (core ??= createHighlighterCore({ themes: [], langs: [], engine: createJavaScriptRegexEngine({ forgiving: true }) }));

export async function tokenize(code: string, lang: string, theme: Theme, dark: boolean): Promise<Token[][]> {
  const grammar = LANGS[lang]?.load;
  if (!grammar) return code.split("\n").map((text) => [{ text, color: null, bold: false }]);
  const hl = await highlighter();
  const name = `${themeKey(theme)}-${theme.rev ?? 0}-${dark ? "dark" : "light"}`;
  if (!themes.has(name)) {
    await hl.loadTheme(shikiTheme(theme, dark, name));
    themes.add(name);
  }
  if (!loaded.has(lang)) {
    await hl.loadLanguage((await grammar()).default as never);
    loaded.add(lang);
  }
  return hl.codeToTokensBase(code, { lang, theme: name }).map((line) =>
    line.map((t) => ({ text: t.content, color: t.color ? parseColor(t.color) : null, bold: ((t.fontStyle ?? 0) & 2) !== 0 })),
  );
}
