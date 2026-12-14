// The icon of a theme in the theme select: Brick's mark, a partner's logo from ray.so, or a swatch of the theme's background.
import { LOGO } from "./plaq/render";
import type { Theme } from "./plaq/theme";

const files = import.meta.glob("./logos/*.svg", { eager: true, query: "?raw", import: "default" }) as Record<string, string>;
const raw = Object.fromEntries(Object.entries(files).map(([p, s]) => [p.replace(/^.*\/(.+)\.svg$/, "$1"), s]));

/** Inline SVG text, made safe to sit beside others: ids get a prefix, the prolog goes. */
function inline(id: string, svg: string) {
  const ids = [...svg.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]!);
  let s = svg.replace(/<\?xml[^>]*\?>\s*/, "").replace(/<svg\b/, '<svg aria-hidden="true" focusable="false"');
  for (const x of ids) s = s.split(`"${x}"`).join(`"lg-${id}-${x}"`).split(`#${x})`).join(`#lg-${id}-${x})`).split(`"#${x}"`).join(`"#lg-${id}-${x}"`);
  return s;
}

const brick = `<svg viewBox="0 0 1254 1254" fill="currentColor" aria-hidden="true" focusable="false">${LOGO.map((d) => `<path d="${d}"/>`).join("")}</svg>`;

const esc = (s: string) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

export function themeIcon(t: Theme): string {
  if (t.frame === "brick") return brick;
  const logo = raw[t.id];
  if (logo) return inline(t.id, logo);
  return `<span class="swatch" style="background:linear-gradient(140deg,${esc(t.background.from)},${esc(t.background.to)})"></span>`;
}
