// The custom theme editor: a side drawer with live preview. It edits a draft in the CLI's theme-file format
// (custom.ts); the page shows the draft through `host` while it is open and keeps it only on Save.
import "@ui-sdk/web/drawer";
import "@ui-sdk/web/color-picker";
import "@ui-sdk/web/popover";
import { parseColor } from "./plaq/color";
import { FONTS } from "./plaq/fonts";
import { LOOKS } from "./plaq/looks";
import { findTheme, isDark, THEMES } from "./plaq/theme";
import { lookId } from "./plaq/looks";
import { BASES, SYNTAX_KEYS, check, customs, entryOf, exportBlob, newUid, parseImport, previewDraft, refresh, remove, resolveFile, upsert, type CustomFile } from "./custom";
import { mountSelect } from "./select";
import { themeIcon } from "./logos";

export interface EditorHost {
  /** The key of the theme the page shows now. */
  key(): string;
  /** Whether the page is in dark mode. */
  dark(): boolean;
  /** Show the theme with this key, and draw it. */
  use(key: string): void;
  /** Draw again, with the draft as it is. */
  redraw(): void;
  /** The saved themes changed: rebuild the theme select. */
  changed(): void;
  toast(msg: string): void;
}

const $ = (id: string) => document.getElementById(id)!;
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const hex = (c: string | undefined) => {
  const p = c ? parseColor(c) : null;
  return p ? `#${[p.r, p.g, p.b].map((n) => n.toString(16).padStart(2, "0")).join("")}` : "#808080";
};
const title = (f: string) => f.split("-").map((w) => w[0]!.toUpperCase() + w.slice(1)).join(" ");
const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));

const drawer = $("editor") as HTMLElement & { open: boolean };
let uid = "";
let draft!: CustomFile;
let isNew = false;
let prevKey = "";
let mode: "dark" | "light" = "dark";
let host: EditorHost;
let saved = false;

export function initEditor(h: EditorHost) {
  host = h;
  $("ed-save").onclick = save;
  $("ed-reset").onclick = reset;
  $("ed-cancel").onclick = () => (drawer.open = false);
  $("ed-delete").onclick = del;
  $("ed-dup").onclick = duplicate;
  $("ed-export").onclick = exportFile;
  $("ed-import-btn").onclick = () => ($("ed-import") as HTMLInputElement).click();
  $("ed-import").onchange = importFile;
  // Closing without Save (Escape, the close button, Cancel) throws the draft away.
  drawer.addEventListener("openchange", (e) => {
    if ((e as CustomEvent<{ open: boolean }>).detail?.open === false && uid) cancel();
  });
}

/** The whole of a built-in theme as an editable file: background, font, syntax colors for each mode and its look. */
function copyOf(id: string): CustomFile | null {
  const t = THEMES.find((x) => x.id === id && x.frame !== "brick");
  if (!t) return null;
  const f: CustomFile = {
    name: `${t.name} (edited)`,
    extends: t.id,
    background: { from: t.background.from, to: t.background.to },
    syntax: clone(t.syntax),
    look: { extends: lookId(t) },
  };
  if (t.font) f.font = t.font;
  return f;
}

/** Opens the editor on a saved theme (by key), on a built-in theme (a custom copy is made, the built-in stays as it is),
 *  or on a new one starting from `base`. */
export function openEditor(key: string | null, base: string) {
  prevKey = host.key();
  saved = false;
  const entry = key ? entryOf(key) : undefined;
  const builtin = !entry && key ? findTheme(key) : undefined;
  isNew = !entry;
  uid = entry?.uid ?? newUid();
  draft = entry ? clone(entry.file) : (builtin && copyOf(builtin.id)) || { name: nextName(), extends: BASES.some((t) => t.id === base) ? base : "vercel" };
  startMode();
  flat = isFlat();
  $("ed-title").textContent = entry ? "Edit theme" : builtin ? `Edit ${builtin.name}` : "New theme";
  $("ed-delete").hidden = $("ed-dup").hidden = isNew;
  render();
  preview();
  host.changed();
  host.use(`custom:${uid}`);
  drawer.open = true;
}

/** The editor's Dark and Light tab starts on the mode the page shows, as far as the theme has it. */
const startMode = () => (mode = isDark(resolveFile(uid, draft), host.dark()) ? "dark" : "light");

const nextName = () => {
  let n = 1;
  while (customs.some((c) => c.file.name === `My theme ${n}`)) n++;
  return `My theme ${n}`;
};
function preview() {
  previewDraft(uid, draft);
  host.redraw();
}
function cancel() {
  if (saved) return void (uid = "");
  const wasNew = isNew;
  uid = "";
  refresh();
  host.changed();
  host.use(wasNew ? prevKey : host.key());
}
function save() {
  const err = check(draft);
  if (err) return host.toast(err);
  upsert({ uid, file: clone({ ...draft, name: draft.name.trim() || "My theme" }) });
  saved = true;
  host.changed();
  host.use(`custom:${uid}`);
  drawer.open = false;
  host.toast("Theme saved");
}
function del() {
  remove(uid);
  saved = true;
  host.changed();
  host.use(draft.extends);
  drawer.open = false;
  host.toast("Theme deleted");
}
/** Back to the built-in the theme starts from: every override goes, the name stays. */
function reset() {
  draft = { name: draft.name, extends: draft.extends };
  flat = isFlat();
  render();
  preview();
  host.toast("Back to the original colors, window and font");
}
function duplicate() {
  const copy = { uid: newUid(), file: { ...clone(draft), name: `${draft.name} copy` } };
  upsert(copy);
  saved = true;
  host.changed();
  host.use(`custom:${copy.uid}`);
  drawer.open = false;
  host.toast("Duplicated");
}
function exportFile() {
  const a = Object.assign(document.createElement("a"), {
    href: URL.createObjectURL(exportBlob(clone(draft))),
    download: `${(draft.name || "theme").toLowerCase().replace(/[^\w.-]+/g, "-")}.json`,
  });
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 4000);
}
async function importFile(e: Event) {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  try {
    const f = parseImport(await file.text(), file.name.replace(/\.json$/i, ""));
    // The editor shows the import as a new theme; Save keeps it.
    uid = newUid();
    isNew = true;
    draft = f;
    startMode();
    flat = isFlat();
    $("ed-title").textContent = "Imported theme";
    $("ed-delete").hidden = $("ed-dup").hidden = true;
    render();
    preview();
    host.changed();
    host.use(`custom:${uid}`);
  } catch (err) {
    host.toast(`Cannot import: ${(err as Error).message}`);
  }
}

// ---- the form ----

function colorField(label: string, value: string, set: (hex: string) => void) {
  const f = document.createElement("div");
  f.className = "cf";
  f.innerHTML = `<span class="cf-label">${esc(label)}</span>
<ui-color-picker aria-label="${esc(label)}" format="hex" default-value="${value}">
  <ui-popover>
    <ui-popover-trigger><button type="button" class="cf-sw" aria-label="Pick ${esc(label)}"><ui-color-picker-swatch></ui-color-picker-swatch></button></ui-popover-trigger>
    <ui-popover-content class="cf-pop">
      <ui-color-picker-area><ui-color-picker-area-thumb></ui-color-picker-area-thumb></ui-color-picker-area>
      <ui-color-picker-slider channel="hue"><ui-color-picker-slider-thumb></ui-color-picker-slider-thumb></ui-color-picker-slider>
    </ui-popover-content>
  </ui-popover>
  <ui-color-picker-input><input aria-label="${esc(label)} hex" spellcheck="false" /></ui-color-picker-input>
</ui-color-picker>`;
  f.querySelector("ui-color-picker")!.addEventListener("valuechange", (e) => set(hex((e as CustomEvent<{ value: string }>).detail.value)));
  return f;
}

function setSyntax(m: "dark" | "light", key: string, value: string) {
  const eff = resolveFile(uid, draft);
  const syn = (draft.syntax ??= {});
  // A base with one mode gets the other from a copy of it, so the new mode has every color.
  syn[m] ??= eff.syntax[m] ? {} : { ...(eff.syntax[m === "dark" ? "light" : "dark"] ?? {}) };
  syn[m]![key] = value;
  preview();
}
function setBackground(part: "from" | "to", value: string) {
  const eff = resolveFile(uid, draft);
  draft.background = { ...eff.background, ...draft.background, [part]: value };
  if (flat && part === "to") ($("ed-solid") as HTMLInputElement).checked = flat = false; // a To of its own means a gradient
  if (flat) draft.background.to = draft.background.from;
  preview();
}
/** The Solid box is its own state: from and to can be equal while the user means a gradient, and the reverse. */
let flat = false;
const isFlat = () => {
  const b = resolveFile(uid, draft).background;
  return b.from === b.to;
};

function render() {
  const eff = resolveFile(uid, draft);
  const body = $("ed-body");
  body.innerHTML = `
<label class="ed-row"><span class="cf-label">Name</span><input id="ed-name" type="text" maxlength="60" value="${esc(draft.name)}" /></label>
<div class="ed-row"><span class="cf-label">Start from</span><span id="ed-base"></span></div>
<div class="ed-row"><span class="cf-label">Window</span><span id="ed-look"></span></div>
<div class="ed-row"><span class="cf-label">Font</span><span id="ed-font"></span></div>
<div class="ed-group"><span class="ed-h">Background</span><label class="check"><input id="ed-solid" type="checkbox" ${flat ? "checked" : ""} /> Solid</label></div>
<div id="ed-bg" class="ed-colors"></div>
<div class="ed-group"><span class="ed-h">Syntax</span><div class="seg" id="ed-mode" role="group" aria-label="Mode"><button type="button" value="dark" aria-pressed="${mode === "dark"}">Dark</button><button type="button" value="light" aria-pressed="${mode === "light"}">Light</button></div></div>
<div id="ed-syntax" class="ed-colors"></div>`;
  ($("ed-name") as HTMLInputElement).oninput = (e) => {
    draft.name = (e.target as HTMLInputElement).value;
    host.changed();
  };
  const entries = BASES.map((t) => ({ value: t.id, label: t.name, icon: themeIcon(t) }));
  mountSelect($("ed-base"), "Start from", [{ items: entries }], (v) => {
    if (v === draft.extends) return;
    // A new base brings its own colors: the overrides are dropped, the window and font kept.
    draft = { name: draft.name, extends: v, ...(draft.look ? { look: draft.look } : {}), ...(draft.font ? { font: draft.font } : {}) };
    flat = isFlat();
    render();
    preview();
  }).value = draft.extends;
  const lookOf = typeof draft.look?.extends === "string" ? draft.look.extends : "";
  mountSelect($("ed-look"), "Window", [{ items: [{ value: "", label: "Theme's own" }, ...Object.keys(LOOKS).map((id) => ({ value: id, label: title(id) }))] }], (v) => {
    if (v === (typeof draft.look?.extends === "string" ? draft.look.extends : "")) return;
    if (v) draft.look = { ...draft.look, extends: v };
    else if (draft.look) {
      delete draft.look.extends;
      if (!Object.keys(draft.look).length) delete draft.look;
    }
    preview();
  }).value = lookOf;
  mountSelect($("ed-font"), "Font", [{ items: [{ value: "", label: "Theme's" }, ...FONTS.map((f) => ({ value: f, label: title(f) }))] }], (v) => {
    if (v === (draft.font ?? "")) return;
    if (v) draft.font = v;
    else delete draft.font;
    preview();
  }).value = draft.font ?? "";
  const bg = $("ed-bg");
  bg.append(
    colorField("From", hex(eff.background.from), (v) => setBackground("from", v)),
    colorField("To", hex(eff.background.to), (v) => setBackground("to", v)),
  );
  ($("ed-solid") as HTMLInputElement).onchange = (e) => {
    flat = (e.target as HTMLInputElement).checked;
    if (flat) {
      draft.background = { ...eff.background, ...draft.background, to: (draft.background?.from ?? eff.background.from) };
      preview();
    }
    render();
  };
  const syn = $("ed-syntax");
  for (const [label, key] of SYNTAX_KEYS) {
    const m = mode;
    syn.append(colorField(label, hex(eff.syntax[m]?.[key] ?? eff.syntax[m === "dark" ? "light" : "dark"]?.[key]), (v) => setSyntax(m, key, v)));
  }
  $("ed-mode").onclick = (e) => {
    const v = (e.target as HTMLButtonElement).value as "dark" | "light" | "";
    if (!v || v === mode) return;
    mode = v;
    host.use(host.key());
    render();
    modeChanged?.(v === "dark");
  };
}

let modeChanged: ((dark: boolean) => void) | undefined;
/** The page follows the editor's Dark and Light tab, so the colors being edited are the ones drawn. */
export const onEditorMode = (f: (dark: boolean) => void) => (modeChanged = f);
