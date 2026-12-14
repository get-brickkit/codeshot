import "./style.css";
import { detectLanguage, tidy } from "./plaq/detect";
import { ditherCells, paintDither } from "./plaq/dither";
import { family, FONTS, loadFonts, findFont } from "./plaq/fonts";
import { LANGS, tokenize } from "./plaq/highlight";
import { prepareLook } from "./plaq/looks";
import { hasSecrets, maskSecrets } from "./plaq/mask";
import { toPng, toSvg, SCALE } from "./plaq/raster";
import { canFormat, formatCode } from "./plaq/format";
import { decodeState, encodeState } from "./share";
import "@ui-sdk/web/menu";
import { renderSvg, PADDINGS, type Options, type Rendered, type SizePreset } from "./plaq/render";
import { findTheme, isDark, modes, THEMES, type Theme } from "./plaq/theme";
import { parseColor } from "./plaq/color";
import { mountSelect } from "./select";
import { themeIcon } from "./logos";
import { applyChrome } from "./chrome";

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
const DEFAULTS: State = { code: SAMPLE, theme: "brick", dark: true, padding: 64, size: "auto", lang: "auto", font: "theme", lines: null, title: "", mask: true, scale: 2 };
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
  s.lines = s.lines === null ? null : bool(s.lines, false);
  return s;
}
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
  mode: $<HTMLButtonElement>("mode"), padding: $("padding"), 
  lines: $<HTMLInputElement>("lines"), title: $<HTMLInputElement>("title"),
  mask: $<HTMLButtonElement>("mask"), alt: $("alt"), all: $("all"), format: $<HTMLButtonElement>("format"), export: $<HTMLButtonElement>("export"), menu: $("menu"), scale: $("scale"),
  stage: $("stage"), zin: $("zin"), zout: $("zout"), zfit: $("zfit"), sheet: $("sheet"), svg: $("svg"), dither: $<HTMLCanvasElement>("dither"), code: $<HTMLTextAreaElement>("code"),
  toast: $("toast"), kbd: $("kbd"), install: $("install"), field: $<HTMLCanvasElement>("field"),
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
    padding: s.padding, background: true, lineNumbers: s.lines ?? undefined, font, size: s.size,
  };
}

// ---- render -------------------------------------------------------------------------------

let current: Rendered | null = null;
let gen = 0;
let fitKey = "";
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
  const key = [state.theme, state.dark, state.size, state.padding].join();
  if (autoFit || key !== fitKey) fit();
  fitKey = key;
}

// ---- canvas: zoom, pan, fit ----------------------------------------------------------------

const view = { k: 1, x: 0, y: 0 };
let autoFit = true; // refit when the image or the canvas changes, until the user zooms or pans
const K_MIN = 0.1, K_MAX = 4;

function apply() {
  el.sheet.style.transform = `translate(${view.x}px, ${view.y}px) scale(${view.k})`;
  const d = Math.max(8, 24 * view.k);
  el.stage.style.backgroundSize = `${d}px ${d}px`;
  el.stage.style.backgroundPosition = `${view.x}px ${view.y}px`;
  el.zfit.textContent = `${Math.round(view.k * 100)}%`;
}
function fit() {
  if (!current) return;
  autoFit = true;
  const m = 32;
  const k = Math.max(K_MIN, Math.min(1, (el.stage.clientWidth - 2 * m) / current.w, (el.stage.clientHeight - 2 * m) / current.h));
  view.k = k;
  view.x = (el.stage.clientWidth - current.w * k) / 2;
  view.y = (el.stage.clientHeight - current.h * k) / 2;
  apply();
}
/** Zooms to `k`, keeping the canvas point under (cx, cy) in place. */
function zoomAt(k: number, cx = el.stage.clientWidth / 2, cy = el.stage.clientHeight / 2) {
  k = Math.min(K_MAX, Math.max(K_MIN, k));
  view.x = cx - ((cx - view.x) * k) / view.k;
  view.y = cy - ((cy - view.y) * k) / view.k;
  view.k = k;
  autoFit = false;
  apply();
}
const stagePoint = (e: { clientX: number; clientY: number }) => {
  const r = el.stage.getBoundingClientRect();
  return [e.clientX - r.left, e.clientY - r.top] as const;
};
new ResizeObserver(() => autoFit && fit()).observe(el.stage);

el.stage.addEventListener("wheel", (e) => {
  if (!e.ctrlKey && !e.metaKey) return; // a plain scroll still scrolls the page; a pinch arrives as ctrl + wheel
  e.preventDefault();
  zoomAt(view.k * Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.01)), ...stagePoint(e));
}, { passive: false });
el.zin.onclick = () => zoomAt(view.k * 1.25);
el.zout.onclick = () => zoomAt(view.k / 1.25);
el.zfit.onclick = fit;
el.stage.addEventListener("dblclick", (e) => {
  if (!(e.target as Element).closest("#sheet, .zoom")) fit();
});

let space = false;
document.addEventListener("keydown", (e) => {
  if (e.code === "Space" && !(e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement || e.target instanceof HTMLButtonElement)) {
    space = true;
    el.stage.style.cursor = "grab";
    e.preventDefault();
  }
});
document.addEventListener("keyup", (e) => {
  if (e.code === "Space") {
    space = false;
    el.stage.style.cursor = "";
  }
});
const touches = new Map<number, { x: number; y: number }>();
let pinch = 0;
el.stage.addEventListener("pointerdown", (e) => {
  const t = e.target as Element;
  if (t.closest(".zoom") || (t.closest("#sheet") && !space)) return;
  el.stage.setPointerCapture(e.pointerId);
  touches.set(e.pointerId, { x: e.clientX, y: e.clientY });
  const [a, b] = [...touches.values()];
  pinch = a && b ? Math.hypot(a.x - b.x, a.y - b.y) : 0;
  el.stage.dataset.panning = "";
  e.preventDefault();
});
el.stage.addEventListener("pointermove", (e) => {
  const p = touches.get(e.pointerId);
  if (!p) return;
  if (touches.size === 2) {
    touches.set(e.pointerId, { x: e.clientX, y: e.clientY });
    const [a, b] = [...touches.values()] as [{ x: number; y: number }, { x: number; y: number }];
    const d = Math.hypot(a.x - b.x, a.y - b.y);
    if (pinch) zoomAt(view.k * (d / pinch), ...stagePoint({ clientX: (a.x + b.x) / 2, clientY: (a.y + b.y) / 2 }));
    pinch = d;
    return;
  }
  view.x += e.clientX - p.x;
  view.y += e.clientY - p.y;
  touches.set(e.pointerId, { x: e.clientX, y: e.clientY });
  autoFit = false;
  apply();
});
const release = (e: PointerEvent) => {
  touches.delete(e.pointerId);
  pinch = 0;
  if (!touches.size) delete el.stage.dataset.panning;
};
el.stage.addEventListener("pointerup", release);
el.stage.addEventListener("pointercancel", release);

// ---- controls -----------------------------------------------------------------------------

const items = (ts: Theme[]) => ts.map((t) => ({ value: t.id, label: t.name, icon: themeIcon(t) }));
const title = (f: string) => f.split("-").map((w) => w[0]!.toUpperCase() + w.slice(1)).join(" ");
const select = {
  theme: mountSelect($("theme"), "Theme", [
    { label: "Brick", items: items(THEMES.filter((t) => t.frame === "brick")) },
    { label: "Partners", items: items(THEMES.filter((t) => t.partner)) },
    { label: "ray.so", items: items(THEMES.filter((t) => t.frame !== "brick" && !t.partner)) },
  ].filter((g) => g.items.length), (v) => ((state.theme = v), change())),
  size: mountSelect($("size"), "Size", [{ items: [{ value: "auto", label: "Auto" }, { value: "x", label: "X post (16:9)" }, { value: "square", label: "Square" }] }],
    (v) => ((state.size = v as SizePreset), change())),
  lang: mountSelect($("lang"), "Language", [{ items: [{ value: "auto", label: "Auto" }] }, { items: Object.entries(LANGS).map(([id, l]) => ({ value: id, label: l.name })) }],
    (v) => ((state.lang = v), change())),
  font: mountSelect($("font"), "Font", [{ items: [{ value: "theme", label: "Theme's" }] }, { items: FONTS.map((f) => ({ value: f, label: title(f) })) }],
    (v) => ((state.font = v), change())),
};
for (const p of PADDINGS) el.padding.append(Object.assign(document.createElement("button"), { type: "button", textContent: String(p), value: String(p) }));

let worn = "";
function sync() {
  const t = theme();
  if (!THEMES.includes(t)) state.theme = "brick";
  select.theme.value = state.theme;
  const dark = isDark(theme(), state.dark);
  el.mode.textContent = dark ? "Dark" : "Light";
  el.mode.setAttribute("aria-pressed", String(dark));
  el.mode.disabled = modes(theme()) < 2;
  for (const b of el.padding.children as HTMLCollectionOf<HTMLButtonElement>) b.setAttribute("aria-pressed", String(+b.value === state.padding));
  select.size.value = state.size;
  select.lang.value = state.lang;
  select.font.value = state.font;
  el.lines.checked = state.lines ?? !!theme().lineNumbers;
  el.title.value = state.title;
  const secrets = hasSecrets(state.code);
  el.mask.hidden = !secrets;
  el.mask.setAttribute("aria-pressed", String(state.mask));
  el.mask.textContent = state.mask ? "Secrets masked" : "Mask secrets";
  if (blocks.length < 2) el.all.remove();
  else if (!el.all.isConnected) el.alt.after(el.all);
  el.all.textContent = `Download ${blocks.length} images`;
  if ((el.scale as unknown as { value: string }).value !== String(state.scale)) (el.scale as unknown as { value: string }).value = String(state.scale);
  el.format.disabled = !canFormat(language());
  document.documentElement.dataset.lang = language();
  const wear = `${state.theme}/${dark}`;
  if (wear !== worn) {
    worn = wear;
    applyChrome(theme(), state.dark);
    paintField();
  }
}
function change() {
  save();
  sync();
  schedule();
}

el.mode.onclick = () => ((state.dark = !isDark(theme(), state.dark)), change());
el.padding.onclick = (e) => {
  const v = (e.target as HTMLButtonElement).value;
  if (v) ((state.padding = +v), change());
};
el.lines.onchange = () => ((state.lines = el.lines.checked), change());
el.title.oninput = () => ((state.title = el.title.value), change());
el.mask.onclick = () => ((state.mask = !state.mask), change());
el.code.oninput = () => ((state.code = el.code.value), blocks = [], change());
el.code.onblur = () => schedule();
el.code.onfocus = () => schedule();
el.code.onkeydown = (e) => {
  if (e.key !== "Tab" || e.shiftKey) return;
  e.preventDefault();
  document.execCommand("insertText", false, "  ");
};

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
    await navigator.clipboard.writeText(location.origin + location.pathname + (await encodeState(state)));
    toast("URL copied");
  } catch (e) {
    toast(`Could not copy: ${(e as Error).message}`);
  }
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

const ACTIONS: Record<string, () => unknown> = { png: () => download("png"), svg: () => download("svg"), copy: copyImage, url: copyUrl, alt: copyAlt, all: downloadAll };
el.export.onclick = copyImage;
el.format.onclick = format;
el.menu.addEventListener("action", (e) => void ACTIONS[(e as CustomEvent<{ value: string }>).detail.value]?.());
el.scale.addEventListener("valuechange", (e) => {
  const v = Number((e as CustomEvent<{ value: string }>).detail.value);
  if (v !== state.scale) ((state.scale = v), save());
});
el.install.onclick = () =>
  navigator.clipboard.writeText("cargo install --git https://github.com/get-brickkit/plaq").then(() => {
    toast("Install line copied");
    el.install.textContent = "Copied";
    setTimeout(() => (el.install.textContent = "Copy"), 1600);
  });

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

// ---- the page's own dither ----------------------------------------------------------------

function paintField() {
  const parent = el.field.parentElement!;
  const cols = Math.ceil(parent.clientWidth / 3);
  const rows = Math.ceil(parent.clientHeight / 3);
  const css = getComputedStyle(document.documentElement);
  const bg = parseColor(css.getPropertyValue("--bg"))!;
  const accent = parseColor(css.getPropertyValue("--accent"))!;
  el.field.width = cols;
  el.field.height = rows;
  // Fade out toward the bottom so the tool sits on flat paper.
  el.field.getContext("2d")!.putImageData(ditherCells(cols, rows, bg, accent, (x, y) => Math.exp(-(((y - 0.15) / 0.3) ** 2)) * (0.15 + 0.85 * x ** 1.4)), 0, 0);
}
new ResizeObserver(paintField).observe(el.field.parentElement!);
// Colors glide between themes, but the first paint does not.
requestAnimationFrame(() => requestAnimationFrame(() => (document.documentElement.dataset.ready = "")));

/** A shared URL wins over what is stored; the hash is cleared so a later reload keeps the user's edits. */
async function fromHash() {
  const shared = await decodeState(location.hash);
  if (shared === null) return;
  Object.assign(state, sanitize(shared as Partial<State>));
  history.replaceState(null, "", location.pathname + location.search);
  blocks = [];
  change();
}
window.addEventListener("hashchange", () => void fromHash());
void fromHash().finally(() => {
  sync();
  void render();
});
document.fonts.ready.then(() => autoFit && fit());
