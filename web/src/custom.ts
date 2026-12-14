// Themes made in the browser. A custom theme is a file in the CLI's theme-file format (README, "Your own theme"):
// `extends` a built-in theme and override its background, font, syntax colors and `look`. It is saved in localStorage,
// exported and imported as that same JSON, and resolved to a Theme that goes through the renderer like a built-in.
import { merge } from "./plaq/looks";
import { parseColor } from "./plaq/color";
import { FONTS } from "./plaq/fonts";
import { CUSTOM, THEMES, type Theme } from "./plaq/theme";

type Colors = Record<string, string>;
export interface CustomFile {
  name: string;
  extends: string;
  background?: { from?: string; to?: string };
  font?: string;
  syntax?: { dark?: Colors; light?: Colors };
  look?: Record<string, unknown>;
}
export interface CustomEntry { uid: string; file: CustomFile }

const KEY = "plaq:themes:v1";
export const customs: CustomEntry[] = [];
/** The theme select's value for its "New theme" entry. */
export const CUSTOM_NEW = "__new__";

/** The colors the editor offers, as the --ray-* variables the renderer's scope rules read. */
export const SYNTAX_KEYS: [string, string][] = [
  ["Foreground", "--ray-foreground"], ["Keyword", "--ray-token-keyword"], ["String", "--ray-token-string"], ["Function", "--ray-token-function"],
  ["Constant", "--ray-token-constant"], ["Number", "--ray-token-number"], ["Property", "--ray-token-property"],
  ["Parameter", "--ray-token-parameter"], ["Comment", "--ray-token-comment"], ["Punctuation", "--ray-token-punctuation"],
];
/** Themes a custom one can start from: Brick's own scopes use other variables. */
export const BASES = THEMES.filter((t) => t.frame !== "brick");

export const newUid = () => Math.random().toString(36).slice(2, 8);
let rev = 0;

export function resolveFile(uid: string, file: CustomFile): Theme {
  const base = BASES.find((t) => t.id === file.extends) ?? BASES[0]!;
  const { extends: _e, name, ...rest } = file;
  const theme = merge(base, rest) as Theme;
  return { ...theme, id: base.id, name: name || base.name, key: `custom:${uid}`, rev: ++rev };
}

function save() {
  try {
    localStorage.setItem(KEY, JSON.stringify(customs));
  } catch {
    // Storage is full or off: the themes last until the tab closes.
  }
}
export function refresh() {
  CUSTOM.splice(0, CUSTOM.length, ...customs.map((c) => resolveFile(c.uid, c.file)));
}
export function loadCustoms() {
  try {
    const list = JSON.parse(localStorage.getItem(KEY) ?? "[]") as CustomEntry[];
    for (const c of list) if (c && typeof c.uid === "string" && check(c.file) === null) customs.push(c);
  } catch {
    // A broken list is an empty one.
  }
  refresh();
}
export function upsert(entry: CustomEntry) {
  const i = customs.findIndex((c) => c.uid === entry.uid);
  if (i < 0) customs.push(entry);
  else customs[i] = entry;
  save();
  refresh();
}
export function remove(uid: string) {
  const i = customs.findIndex((c) => c.uid === uid);
  if (i >= 0) customs.splice(i, 1);
  save();
  refresh();
}
export const isCustom = (key: string) => key.startsWith("custom:");
export const entryOf = (key: string) => customs.find((c) => `custom:${c.uid}` === key);

/** A message about what is wrong with a theme file, or null. */
export function check(f: unknown): string | null {
  if (typeof f !== "object" || f === null || Array.isArray(f)) return "a theme file is a JSON object";
  const o = f as Record<string, unknown>;
  if (typeof o.extends !== "string" || !BASES.some((t) => t.id === o.extends)) return `"extends" must name a built-in theme such as "candy"`;
  if (o.font !== undefined && !(FONTS as readonly string[]).includes(o.font as string)) return `unknown font "${String(o.font)}"`;
  const isObject = (v: unknown) => typeof v === "object" && v !== null && !Array.isArray(v);
  if (o.name !== undefined && typeof o.name !== "string") return '"name" must be a string';
  if (o.look !== undefined && !isObject(o.look)) return '"look" must be an object';
  if (o.background !== undefined && !isObject(o.background)) return '"background" must be an object with "from" and "to"';
  if (o.syntax !== undefined && !isObject(o.syntax)) return '"syntax" must be an object with "dark" and "light"';
  for (const m of ["dark", "light"] as const) {
    const mode = (o.syntax as Record<string, unknown> | undefined)?.[m];
    if (mode !== undefined && !isObject(mode)) return `"syntax.${m}" must be an object of colors`;
  }
  const colors: unknown[] = [];
  const bg = o.background as Record<string, unknown> | undefined;
  if (bg) colors.push(bg.from, bg.to);
  const syn = o.syntax as Record<string, Colors | undefined> | undefined;
  for (const m of [syn?.dark, syn?.light]) if (m) colors.push(...Object.values(m));
  for (const c of colors) if (c !== undefined && (typeof c !== "string" || !parseColor(c))) return `bad color "${String(c)}"`;
  return null;
}

/** A theme file the user picked, as an entry-to-be. `fallbackName` is the file's name. */
export function parseImport(text: string, fallbackName: string): CustomFile {
  const f = JSON.parse(text) as CustomFile;
  const err = check(f);
  if (err) throw new Error(err);
  return { ...f, name: typeof f.name === "string" && f.name ? f.name : fallbackName };
}

/** The file as `plaq --theme my.json` reads it. */
export const exportBlob = (f: CustomFile) => new Blob([`${JSON.stringify(f, null, 2)}\n`], { type: "application/json" });

/** Shows an unsaved draft in place of the saved theme with the same uid (or as a new one), for the live preview. */
export function previewDraft(uid: string, file: CustomFile) {
  const t = resolveFile(uid, file);
  const i = CUSTOM.findIndex((c) => c.key === t.key);
  if (i < 0) CUSTOM.push(t);
  else CUSTOM[i] = t;
}
