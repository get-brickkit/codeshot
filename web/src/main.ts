import "./style.css";
import { detectLanguage, tidy } from "./plaq/detect";
import { paintDither } from "./plaq/dither";
import { family, FONTS, loadFonts, findFont } from "./plaq/fonts";
import { LANGS, tokenize } from "./plaq/highlight";
import { prepareLook } from "./plaq/looks";
import { hasSecrets, maskSecrets } from "./plaq/mask";
import { toPng, toSvg, SCALE } from "./plaq/raster";
import { canFormat, formatCode } from "./plaq/format";
import { decodeState, encodeState } from "./share";
import "@ui-sdk/web/menu";
import { renderSvg, PADDINGS, type Options, type Rendered, type SizePreset } from "./plaq/render";
import { CUSTOM, findTheme, isDark, modes, themeColor, themeKey, THEMES, type Theme } from "./plaq/theme";
import { mountSelect } from "./select";
import { themeIcon } from "./logos";
import { applyChrome } from "./chrome";
import { customs, entryOf, loadCustoms, newUid, upsert } from "./custom";
import { initEditor, onEditorMode, openEditor } from "./theme-editor";

interface State {
  code: string;
  theme: string;
  dark: boolean;
  padding: number;
  size: SizePreset;
  lang: string; // "auto" or a language id
  font: string; // "theme" or a font id
  lines: boolean | null; // null: the theme's own
  title: string;
  mask: boolean;
  bg: boolean; // the background around the window
  highlight: string; // lines to highlight, such as "2,5-7"
  scale: number; // export pixel ratio: 1, 2 or 4
}
interface Block { lang?: string; title?: string; code: string }

const SAMPLE = `export const ship = orders.action({
  name: "ship",
  input: Schema.Struct({ id: Schema.String }),
  output: Schema.Struct({ status: Schema.String }),
  errors: [AlreadyShipped],
  execute: function* ({ input, ctx }) {
    const [order] = yield* ctx.db.select().from(table)
      .where(eq(table.id, input.id));
    if (order?.status === "shipped")
      return yield* new AlreadyShipped({ message: "Already shipped" });
    return { status: "shipped" };
  },
});`;

const KEY = "plaq:v1";
const DEFAULTS: State = { code: SAMPLE, theme: "brick", dark: true, padding: 64, size: "auto", lang: "auto", font: "theme", lines: null, title: "", mask: true, bg: true, highlight: "", scale: 2 };
/** A saved or shared state, with anything that no longer fits (a removed theme, a bad padding) put back to the default. */
function sanitize(v: Partial<State>): State {
  const s: State = { ...DEFAULTS, ...v };
  const bool = (x: unknown, d: boolean) => (typeof x === "boolean" ? x : d);
  s.code = typeof s.code === "string" ? s.code : DEFAULTS.code;
  s.title = typeof s.title === "string" ? s.title.slice(0, 60) : "";
  if (!findTheme(s.theme)) s.theme = DEFAULTS.theme;
  if (!(PADDINGS as readonly number[]).includes(s.padding)) s.padding = DEFAULTS.padding;
  if (!["auto", "x", "square"].includes(s.size)) s.size = "auto";
  if (s.lang !== "auto" && !(s.lang in LANGS)) s.lang = "auto";
  if (s.font !== "theme" && !(FONTS as readonly string[]).includes(s.font)) s.font = "theme";
  if (![1, 2, 4].includes(s.scale)) s.scale = DEFAULTS.scale;
  s.dark = bool(s.dark, true);
  s.mask = bool(s.mask, true);
  s.bg = bool(s.bg, true);
  s.highlight = typeof s.highlight === "string" ? s.highlight.slice(0, 40) : "";
  s.lines = s.lines === null ? null : bool(s.lines, false);
  return s;
}
loadCustoms();
const state: State = (() => {
  try {
    return sanitize(JSON.parse(localStorage.getItem(KEY) ?? "{}"));
  } catch {
    return { ...DEFAULTS };
  }
})();
let blocks: Block[] = [];

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const el = {
  mode: $("mode"), bg: $<HTMLInputElement>("bg"), hl: $<HTMLInputElement>("hl"), themes: $("themes"), themeSearch: $<HTMLInputElement>("theme-search"), scales: $("scales"), settings: $<HTMLButtonElement>("settings"), scrim: $("sheet-scrim"), inspector: $("inspector"), edit: $<HTMLButtonElement>("edit-theme"), padding: $("padding"), 
  lines: $<HTMLInputElement>("lines"), title: $<HTMLInputElement>("title"),
  mask: $<HTMLButtonElement>("mask"), alt: $<HTMLButtonElement>("alt"), all: $<HTMLButtonElement>("all"), format: $<HTMLButtonElement>("format"), export: $<HTMLButtonElement>("export"), menu: $("menu"), scale: $("scale"),
  stage: $("stage"), fit: $("fit"), sheet: $("sheet"), svg: $("svg"), dither: $<HTMLCanvasElement>("dither"), code: $<HTMLTextAreaElement>("code"),
  toast: $("toast"), kbd: $("kbd"), install: $("install"),
};

const save = () => {
  try {
    localStorage.setItem(KEY, JSON.stringify(state));
  } catch {
    // Storage is full or off: the page works, it just forgets.
  }
};
const theme = (): Theme => findTheme(state.theme) ?? THEMES[0]!;
const language = () => (state.lang === "auto" ? detectLanguage(state.code) : state.lang);

/** "2,5-7" as [[2, 2], [5, 7]]; what does not read is left out. */
function ranges(text: string): [number, number][] {
  return text.split(",").flatMap((p) => {
    const m = /^\s*(\d+)\s*(?:-\s*(\d+))?\s*$/.exec(p);
    return m ? [[+m[1]!, +(m[2] ?? m[1]!)] as [number, number]] : [];
  });
}

/** The render options for the current state; `trim` drops trailing blank lines, as the CLI does. */
async function options(trim: boolean, s = state, lang = language()): Promise<Options> {
  const t = findTheme(s.theme) ?? THEMES[0]!;
  const dark = isDark(t, s.dark);
  let code = trim ? s.code.trimEnd() : s.code;
  if (s.mask) code = maskSecrets(code);
  const font = s.font === "theme" ? undefined : s.font;
  const extra = await prepareLook(t);
  await Promise.all([findFont(font ?? t.font), ...extra].map(loadFonts));
  return {
    code, tokens: await tokenize(code, lang, t, dark), language: LANGS[lang]?.name ?? lang, theme: t, dark: s.dark, title: s.title || undefined,
    padding: s.padding, background: s.bg, highlight: ranges(s.highlight), lineNumbers: s.lines ?? undefined, font, size: s.size,
  };
}

// ---- render -------------------------------------------------------------------------------

let current: Rendered | null = null;
let gen = 0;
let pending = false;
const schedule = () => {
  if (pending) return;
  pending = true;
  requestAnimationFrame(() => {
    pending = false;
    void render();
  });
};

async function render() {
  const mine = ++gen;
  const editing = document.activeElement === el.code;
  let r: Rendered;
  try {
    r = renderSvg(await options(!editing));
  } catch (e) {
    return toast(`Cannot draw this: ${(e as Error).message}`);
  }
  if (mine !== gen) return;
  current = r;
  el.svg.innerHTML = r.svg;
  el.sheet.style.width = `${r.w}px`;
  el.sheet.style.height = `${r.h}px`;
  if (r.dither) {
    const key = JSON.stringify([r.w, r.h, r.dither]);
    if (el.dither.dataset.key !== key) {
      el.dither.dataset.key = key;
      el.dither.width = Math.ceil(r.w * SCALE);
      el.dither.height = Math.ceil(r.h * SCALE);
      paintDither(el.dither, r.dither, SCALE);
    }
  }
  el.dither.hidden = !r.dither;
  const c = r.code;
  const s = el.code.style;
  s.left = `${c.x}px`;
  s.top = `${c.y}px`;
  s.width = `${c.w + 60}px`;
  s.height = `${c.h}px`;
  s.font = `${c.size}px/${c.line}px ${family(c.font)}`;
  s.letterSpacing = "0.1px";
  s.caretColor = `rgb(${c.color.r} ${c.color.g} ${c.color.b})`;
  s.setProperty("--sel", `rgb(${c.accent.r} ${c.accent.g} ${c.accent.b} / 0.35)`);
  if (el.code.value !== state.code) el.code.value = state.code;
  fit();
}

function fit() {
  if (!current) return;
  const m = 32;
  const k = Math.max(0.05, Math.min(1, (el.stage.clientWidth - 2 * m) / current.w, (el.stage.clientHeight - 2 * m) / current.h));
  el.sheet.style.transform = `scale(${k})`;
  Object.assign(el.fit.style, {
    width: `${current.w * k}px`,
    height: `${current.h * k}px`,
    left: `${(el.stage.clientWidth - current.w * k) / 2}px`,
    top: `${(el.stage.clientHeight - current.h * k) / 2}px`,
  });
}
new ResizeObserver(fit).observe(el.stage);

// ---- controls -----------------------------------------------------------------------------

const title = (f: string) => f.split("-").map((w) => w[0]!.toUpperCase() + w.slice(1)).join(" ");
const select = {
  size: mountSelect($("size"), "Size", [{ items: [{ value: "auto", label: "Auto" }, { value: "x", label: "X post (16:9)" }, { value: "square", label: "Square" }] }],
    (v) => ((state.size = v as SizePreset), change())),
  lang: mountSelect($("lang"), "Language", [{ items: [{ value: "auto", label: "Auto" }] }, { items: Object.entries(LANGS).map(([id, l]) => ({ value: id, label: l.name })) }],
    (v) => ((state.lang = v), change())),
  font: mountSelect($("font"), "Font", [{ items: [{ value: "theme", label: "Theme's" }] }, { items: FONTS.map((f) => ({ value: f, label: title(f) })) }],
    (v) => ((state.font = v), change())),
};
for (const p of PADDINGS) el.padding.append(Object.assign(document.createElement("button"), { type: "button", textContent: String(p), value: String(p) }));

// Theme tiles: the theme's background as a swatch, with a partner's logo or Brick's mark on it.
const tile = (t: Theme) => {
  const fg = themeColor(t, true, "--ray-foreground");
  const color = fg ? `rgb(${fg.r} ${fg.g} ${fg.b})` : "#fff";
  const icon = t.frame === "brick" || t.partner ? themeIcon(t) : "";
  return `<button type="button" class="tile" data-key="${themeKey(t)}" data-name="${t.name.toLowerCase()}" aria-pressed="false" title="${t.name}"><span class="tile-art" style="background:linear-gradient(140deg,${t.background.from},${t.background.to});color:${color}">${icon}</span><span class="tile-name">${t.name}</span></button>`;
};
const NEW_TILE = `<button type="button" class="tile tile-new" data-new title="Make your own theme"><span class="tile-art"><svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg></span><span class="tile-name">New</span></button>`;
function renderThemes() {
  const groups: [string, Theme[]][] = [
    ["Yours", CUSTOM],
    ["Brick", THEMES.filter((t) => t.frame === "brick")],
    ["Partners", THEMES.filter((t) => t.partner)],
    ["ray.so", THEMES.filter((t) => t.frame !== "brick" && !t.partner)],
  ];
  el.themes.innerHTML =
    groups.filter(([, ts]) => ts.length).map(([name, ts], i) => `<div class="tile-group"><h3>${name}</h3><div class="tiles">${ts.map(tile).join("")}${i === 0 && name === "Yours" ? NEW_TILE : ""}</div></div>`).join("") +
    (CUSTOM.length ? "" : `<div class="tile-group"><div class="tiles">${NEW_TILE}</div></div>`);
  el.themeSearch.placeholder = `Search ${THEMES.length + CUSTOM.length} themes`;
  filterThemes();
}
function filterThemes() {
  const q = el.themeSearch.value.trim().toLowerCase();
  for (const g of el.themes.querySelectorAll<HTMLElement>(".tile-group")) {
    let any = false;
    for (const t of g.querySelectorAll<HTMLElement>(".tile")) {
      const show = t.hasAttribute("data-new") ? !q : !q || (t.dataset.name ?? "").includes(q);
      t.hidden = !show;
      any ||= show;
    }
    g.hidden = !any;
  }
}
el.themeSearch.oninput = filterThemes;
el.themeSearch.onkeydown = (e) => {
  if (e.key === "Enter") el.themes.querySelector<HTMLElement>(".tile:not([hidden]):not([data-new])")?.click();
  else if (e.key === "Escape") ((el.themeSearch.value = ""), filterThemes());
};
el.themes.onclick = (e) => {
  const t = (e.target as Element).closest<HTMLElement>(".tile");
  if (!t) return;
  if (t.hasAttribute("data-new")) return openEditor(null, theme().id);
  state.theme = t.dataset.key!;
  change();
};

let worn = "";
function sync() {
  const t = theme();
  if (!findTheme(state.theme)) state.theme = "brick";
  const dark = isDark(theme(), state.dark);
  for (const b of el.themes.querySelectorAll<HTMLElement>(".tile[data-key]")) b.setAttribute("aria-pressed", String(b.dataset.key === state.theme));
  for (const b of el.mode.children as HTMLCollectionOf<HTMLButtonElement>) b.setAttribute("aria-pressed", String((b.value === "dark") === dark));
  (el.mode.children[0] as HTMLButtonElement).disabled = (el.mode.children[1] as HTMLButtonElement).disabled = modes(theme()) < 2;
  for (const b of el.padding.children as HTMLCollectionOf<HTMLButtonElement>) b.setAttribute("aria-pressed", String(+b.value === state.padding));
  select.size.value = state.size;
  select.lang.value = state.lang;
  select.font.value = state.font;
  el.edit.hidden = !state.theme.startsWith("custom:");
  el.lines.checked = state.lines ?? !!theme().lineNumbers;
  el.bg.checked = state.bg;
  if (document.activeElement !== el.title) el.title.value = state.title;
  if (document.activeElement !== el.hl) el.hl.value = state.highlight;
  const secrets = hasSecrets(state.code);
  el.mask.hidden = !secrets;
  el.mask.setAttribute("aria-pressed", String(state.mask));
  el.mask.textContent = state.mask ? "Secrets masked" : "Mask secrets";
  el.all.hidden = blocks.length < 2;
  el.all.textContent = `Download ${blocks.length} images`;
  for (const b of el.scales.children as HTMLCollectionOf<HTMLButtonElement>) b.setAttribute("aria-pressed", String(+b.value === state.scale));
  if ((el.scale as unknown as { value: string }).value !== String(state.scale)) (el.scale as unknown as { value: string }).value = String(state.scale);
  el.format.disabled = !canFormat(language());
  document.documentElement.dataset.lang = language();
  const wear = `${state.theme}/${t.rev ?? 0}/${dark}`;
  if (wear !== worn) {
    worn = wear;
    applyChrome(theme(), state.dark);
  }
}
function change() {
  save();
  sync();
  schedule();
}

el.mode.onclick = (e) => {
  const v = (e.target as HTMLButtonElement).value;
  if (v) ((state.dark = v === "dark"), change());
};
el.padding.onclick = (e) => {
  const v = (e.target as HTMLButtonElement).value;
  if (v) ((state.padding = +v), change());
};
el.scales.onclick = (e) => {
  const v = (e.target as HTMLButtonElement).value;
  if (v) ((state.scale = +v), change());
};
el.bg.onchange = () => ((state.bg = el.bg.checked), change());
el.hl.oninput = () => ((state.highlight = el.hl.value), change());
el.lines.onchange = () => ((state.lines = el.lines.checked), change());
el.title.oninput = () => ((state.title = el.title.value), change());
el.mask.onclick = () => ((state.mask = !state.mask), change());
el.alt.onclick = () => void copyAlt();
el.all.onclick = () => void downloadAll();
el.code.oninput = () => ((state.code = el.code.value), blocks = [], change());
el.code.onblur = () => schedule();
el.code.onfocus = () => schedule();
el.code.onkeydown = (e) => {
  if (e.key !== "Tab" || e.shiftKey) return;
  e.preventDefault();
  document.execCommand("insertText", false, "  ");
};

// The inspector is a bottom sheet on a narrow screen.
const sheet = (open: boolean) => {
  el.inspector.toggleAttribute("data-open", open);
  el.scrim.hidden = !open;
  el.settings.setAttribute("aria-expanded", String(open));
};
el.settings.onclick = () => sheet(!el.inspector.hasAttribute("data-open"));
el.scrim.onclick = () => sheet(false);

const rebuildThemes = () => renderThemes();
el.edit.onclick = () => openEditor(state.theme, theme().id);
initEditor({
  key: () => state.theme,
  use: (key) => ((state.theme = key), change()),
  redraw: () => change(),
  changed: () => (rebuildThemes(), sync()),
  toast: (m) => toast(m),
});
onEditorMode((dark) => ((state.dark = dark), change()));

// ---- paste, copy, download ----------------------------------------------------------------

/** Fenced blocks of a markdown text: ```lang title=x ... ``` */
function fenced(md: string): Block[] {
  const out: Block[] = [];
  const re = /^(`{3,})[ \t]*([^\n`]*)\n([\s\S]*?)\n\1[ \t]*$/gm;
  for (let m; (m = re.exec(md)); ) {
    const info = (m[2] ?? "").trim().split(/\s+/);
    const lang = info[0] && !info[0].includes("=") ? info[0].toLowerCase() : undefined;
    const title = /title=("([^"]*)"|(\S+))/.exec(m[2] ?? "");
    out.push({ lang, title: title?.[2] ?? title?.[3], code: m[3] ?? "" });
  }
  return out;
}
const ALIAS: Record<string, string> = { ts: "typescript", js: "javascript", sh: "bash", shell: "bash", zsh: "bash", py: "python", rs: "rust", yml: "yaml", md: "markdown", "c++": "cpp", "c#": "csharp", cs: "csharp", rb: "ruby", kt: "kotlin", tf: "hcl", terraform: "hcl", docker: "dockerfile", jsonc: "json", json5: "json" };
const langId = (l?: string) => (l && (ALIAS[l] ?? l) in LANGS ? ALIAS[l] ?? l : undefined);

function load(text: string) {
  blocks = fenced(text);
  const first = blocks[0];
  state.code = tidy(first ? first.code : text);
  if (first) {
    state.lang = langId(first.lang) ?? "auto";
    state.title = first.title ?? "";
  } else if (state.lang !== "auto") state.lang = "auto";
  change();
  toast(blocks.length > 1 ? `${blocks.length} code blocks found` : `Rendered, ${LANGS[language()]?.name}`);
}

document.addEventListener("paste", (e) => {
  const text = e.clipboardData?.getData("text/plain");
  if (!text?.trim()) return;
  // Inside the editor a paste is an edit, unless it replaces everything.
  const t = e.target;
  if (t === el.code && !(el.code.selectionStart === 0 && el.code.selectionEnd === el.code.value.length)) return;
  if (t instanceof HTMLInputElement || (t instanceof Element && t.closest("ui-select, ui-select-content"))) return;
  e.preventDefault();
  el.code.blur();
  load(text);
});

let toastTimer = 0;
function toast(msg: string) {
  el.toast.textContent = msg;
  el.toast.dataset.show = "";
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => delete el.toast.dataset.show, 2200);
}

async function copyImage() {
  try {
    const png = options(true).then((o) => toPng(o, state.scale));
    await navigator.clipboard.write([new ClipboardItem({ "image/png": png })]);
    toast("Image copied");
  } catch (e) {
    toast(`Could not copy: ${(e as Error).message}`);
  }
}
const stamp = () => (state.title || "code").replace(/[^\w.-]+/g, "-").replace(/\.[a-z0-9]+$/i, "");
function save_(blob: Blob, name: string) {
  const a = Object.assign(document.createElement("a"), { href: URL.createObjectURL(blob), download: name });
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 4000);
}
async function download(kind: "png" | "svg") {
  try {
    const o = await options(true);
    save_(kind === "png" ? await toPng(o, state.scale) : await toSvg(o, state.scale), `${stamp()}.${kind}`);
    toast(`Saved ${kind.toUpperCase()}`);
  } catch (e) {
    toast(`Could not export: ${(e as Error).message}`);
  }
}
async function downloadAll() {
  for (const [i, b] of blocks.entries()) {
    const s = { ...state, code: tidy(b.code), title: b.title ?? "" };
    const lang = langId(b.lang) ?? detectLanguage(s.code);
    save_(await toPng(await options(true, s, lang), state.scale), `${String(i + 1).padStart(2, "0")}-${(b.title ?? "code").replace(/[^\w.-]+/g, "-")}.png`);
    await new Promise((r) => setTimeout(r, 250));
  }
  toast(`Downloaded ${blocks.length} images`);
}
async function copyAlt() {
  const code = (state.mask ? maskSecrets(state.code) : state.code).trim();
  const alt = code.length > 1000 ? `${code.slice(0, 999)}…` : code;
  try {
    await navigator.clipboard.writeText(alt);
    toast(code.length > 1000 ? "Alt text copied, cut to 1000 characters" : "Alt text copied");
  } catch (e) {
    toast(`Could not copy: ${(e as Error).message}`);
  }
}
async function copyUrl() {
  try {
    await navigator.clipboard.writeText(location.origin + location.pathname + (await encodeState({ ...state, custom: entryOf(state.theme) })));
    toast("URL copied");
  } catch (e) {
    toast(`Could not copy: ${(e as Error).message}`);
  }
}
/** Share on X: the image goes to the clipboard, and X's post box opens with the share link. X cannot take an image by URL. */
async function shareOnX() {
  // The window opens in the click's own turn, before the awaits, or the browser blocks it.
  const win = window.open("about:blank", "_blank");
  let copied = true;
  try {
    const png = options(true).then((o) => toPng(o, state.scale));
    await navigator.clipboard.write([new ClipboardItem({ "image/png": png })]);
  } catch {
    copied = false;
  }
  const link = location.origin + location.pathname + (await encodeState({ ...state, custom: entryOf(state.theme) }));
  const href = `https://x.com/intent/post?text=${encodeURIComponent("Made with plaq")}&url=${encodeURIComponent(link)}`;
  if (win) win.location.href = href;
  else window.open(href, "_blank");
  toast(copied ? `Image copied, paste it into your post with ${mac ? "⌘" : "Ctrl"}V` : "Download the image and attach it");
}
async function format() {
  el.format.disabled = true;
  el.format.textContent = "Formatting…";
  try {
    state.code = await formatCode(state.code, language());
    blocks = [];
    change();
    toast("Formatted");
  } catch (e) {
    toast(`Cannot format: ${(e as Error).message.split("\n")[0]}`);
  } finally {
    el.format.textContent = "Format code";
    sync();
  }
}

const ACTIONS: Record<string, () => unknown> = { png: () => download("png"), svg: () => download("svg"), copy: copyImage, url: copyUrl, x: shareOnX };
el.export.onclick = copyImage;
el.format.onclick = format;
el.menu.addEventListener("action", (e) => void ACTIONS[(e as CustomEvent<{ value: string }>).detail.value]?.());
el.scale.addEventListener("valuechange", (e) => {
  const v = Number((e as CustomEvent<{ value: string }>).detail.value);
  if (v !== state.scale) ((state.scale = v), save());
});
el.install.onclick = () => navigator.clipboard.writeText("cargo install --git https://github.com/get-brickkit/plaq").then(() => toast("Install line copied"));

// ⌘ on a Mac, Ctrl elsewhere. Typing in a field keeps its own keys, except save.
const mac = /Mac|iPhone|iPad/.test(navigator.platform);
for (const item of el.menu.querySelectorAll("ui-menu-item[shortcut]")) {
  const keys = item.getAttribute("shortcut")!.split("+").map((k) => (k === "mod" ? (mac ? "⌘" : "Ctrl") : k === "shift" ? (mac ? "⇧" : "Shift") : k.toUpperCase()));
  item.removeAttribute("shortcut");
  item.setAttribute("aria-keyshortcuts", keys.join("+"));
  item.insertAdjacentHTML("beforeend", `<span class="keys" aria-hidden="true">${keys.map((k) => `<kbd>${k}</kbd>`).join("")}</span>`);
}
el.kbd.textContent = mac ? "⌘ C" : "Ctrl C";
document.addEventListener("keydown", (e) => {
  if (!(mac ? e.metaKey : e.ctrlKey) || e.altKey) return;
  const k = e.key.toLowerCase();
  const a = document.activeElement;
  const typing = a instanceof HTMLTextAreaElement || (a instanceof HTMLInputElement && a.type === "text");
  if (k === "s") {
    e.preventDefault();
    void download(e.shiftKey ? "svg" : "png");
  } else if (k === "c" && !typing) {
    if (!e.shiftKey && window.getSelection()?.toString()) return;
    e.preventDefault();
    void (e.shiftKey ? copyUrl() : copyImage());
  } else if (k === "c" && !e.shiftKey && typing && a.selectionStart === a.selectionEnd) {
    e.preventDefault();
    void copyImage();
  }
});

// Colors glide between themes, but the first paint does not.
requestAnimationFrame(() => requestAnimationFrame(() => (document.documentElement.dataset.ready = "")));

/** A shared URL wins over what is stored; the hash is cleared so a later reload keeps the user's edits. */
async function fromHash() {
  const shared = await decodeState(location.hash);
  if (shared === null) return;
  // A custom theme in the URL joins the user's own; one that clashes with a different local theme gets a new id.
  const { custom, ...rest } = shared as Partial<State> & { custom?: { uid: string; file: Parameters<typeof upsert>[0]["file"] } };
  if (custom && typeof custom.uid === "string") {
    const mine = customs.find((c) => c.uid === custom.uid);
    if (mine && JSON.stringify(mine.file) !== JSON.stringify(custom.file)) {
      const uid = newUid();
      upsert({ uid, file: { ...custom.file, name: `${custom.file.name} (shared)` } });
      if (rest.theme === `custom:${custom.uid}`) rest.theme = `custom:${uid}`;
    } else if (!mine) upsert(custom);
    rebuildThemes();
  }
  Object.assign(state, sanitize(rest));
  history.replaceState(null, "", location.pathname + location.search);
  blocks = [];
  change();
}
window.addEventListener("hashchange", () => void fromHash());
void fromHash().finally(() => {
  renderThemes();
  sync();
  void render();
});
document.fonts.ready.then(fit);
