// Port of the data side of src/theme.rs: themes, their modes and colors, and the scope-to-color rules.
import brandThemes from "../../../data/brand-themes.json";
import raysoThemes from "../../../data/rayso-themes.json";
import raysoScopes from "../../../data/rayso-scopes.json";
import brickScopes from "../../../data/brick-scopes.json";
import { parseColor, type Rgba } from "./color";

export interface Theme {
  id: string;
  name: string;
  background: { from: string; to: string };
  font?: string;
  partner?: boolean;
  lineNumbers?: boolean;
  syntax: { light?: Record<string, string>; dark?: Record<string, string> };
  prefers?: string;
  watermark?: boolean;
  frame?: string;
  look?: unknown;
  /** What a state, a select and a URL call this theme: a custom theme's own, since its `id` is its base theme's (the look follows it, as on the CLI). */
  key?: string;
  /** Bumped when a custom theme's colors change, so cached highlighting is not reused. */
  rev?: number;
}

export const THEMES = [...(brandThemes as Theme[]), ...(raysoThemes as Theme[])];
/** The themes made in the browser (see custom.ts). */
export const CUSTOM: Theme[] = [];
export const themeKey = (t: Theme) => t.key ?? t.id;
export const findTheme = (id: string) => [...THEMES, ...CUSTOM].find((t) => themeKey(t).toLowerCase() === id.toLowerCase());

export const isDark = (t: Theme, asked?: boolean): boolean => {
  const { dark, light } = t.syntax;
  if (dark && light) return asked ?? t.prefers !== "light";
  return !!dark;
};
export const modes = (t: Theme) => (t.syntax.dark && t.syntax.light ? 2 : 1);

const vars = (t: Theme, dark: boolean) => (dark ? t.syntax.dark ?? t.syntax.light : t.syntax.light ?? t.syntax.dark)!;
export const themeColor = (t: Theme, dark: boolean, v: string): Rgba | null => {
  const c = vars(t, dark)[v];
  return c === undefined ? null : parseColor(c);
};
export const foreground = (t: Theme, dark: boolean): Rgba =>
  themeColor(t, dark, "--ray-foreground") ?? (dark ? { r: 255, g: 255, b: 255, a: 1 } : { r: 0, g: 0, b: 0, a: 1 });

interface TokenColor {
  scope: string[];
  foreground?: string;
  fontStyle?: string;
}

/** What Rust's Theme::syntect builds, as a Shiki theme: the same scopes, colors and bold, nothing else. */
export function shikiTheme(t: Theme, dark: boolean, name: string) {
  const rules = (t.frame === "brick" ? brickScopes : raysoScopes).tokenColors as TokenColor[];
  const fg = foreground(t, dark);
  const hex = (c: Rgba) => `#${[c.r, c.g, c.b].map((n) => n.toString(16).padStart(2, "0")).join("")}${c.a >= 1 ? "" : Math.round(c.a * 255).toString(16).padStart(2, "0")}`;
  const settings = rules.flatMap((r) => {
    if (r.scope.length === 0) return [];
    const c = r.foreground ? themeColor(t, dark, r.foreground) : null;
    const bold = !!r.fontStyle?.includes("bold");
    if (!c && !bold) return [];
    return [{ scope: r.scope, settings: { ...(c ? { foreground: hex(c) } : {}), ...(bold ? { fontStyle: "bold" } : {}) } }];
  });
  return {
    name,
    type: dark ? ("dark" as const) : ("light" as const),
    fg: hex(fg),
    bg: "#00000000",
    settings: [{ settings: { foreground: hex(fg) } }, ...settings],
  };
}
