// "Format code": Prettier, fetched on the first click and only with the parser the language needs.
type Plugins = () => Promise<unknown[]>;
const ts: Plugins = async () => [await import("prettier/plugins/typescript"), await import("prettier/plugins/estree")];
const babel: Plugins = async () => [await import("prettier/plugins/babel"), await import("prettier/plugins/estree")];
const css: Plugins = async () => [await import("prettier/plugins/postcss")];

const PARSERS: Record<string, { parser: string; plugins: Plugins }> = {
  typescript: { parser: "typescript", plugins: ts },
  tsx: { parser: "typescript", plugins: ts },
  javascript: { parser: "babel", plugins: babel },
  jsx: { parser: "babel", plugins: babel },
  json: { parser: "json", plugins: babel },
  css: { parser: "css", plugins: css },
  scss: { parser: "scss", plugins: css },
  html: { parser: "html", plugins: async () => [await import("prettier/plugins/html")] },
  markdown: { parser: "markdown", plugins: async () => [await import("prettier/plugins/markdown")] },
  yaml: { parser: "yaml", plugins: async () => [await import("prettier/plugins/yaml")] },
};

export const canFormat = (lang: string) => lang in PARSERS;

export async function formatCode(code: string, lang: string): Promise<string> {
  const p = PARSERS[lang];
  if (!p) throw new Error("no formatter for this language");
  const [{ format }, plugins] = await Promise.all([import("prettier/standalone"), p.plugins()]);
  return (await format(code, { parser: p.parser, plugins: plugins as never[] })).replace(/\n+$/, "");
}
