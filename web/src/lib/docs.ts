// What the docs pages need at build time: page metadata, and the tables made from the real CLI output and data files.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export interface DocPage { slug: string; title: string; mode: string; description: string }

/** The docs, in sidebar order. Each page has one Diátaxis mode. */
export const PAGES: DocPage[] = [
	{ slug: "how-to", title: "How-to guides", mode: "How-to", description: "Install plaq, render a file or a markdown file, make your own theme, and set defaults with a config file." },
	{ slug: "cli-reference", title: "CLI reference", mode: "Reference", description: "Every plaq option, theme, font, theme file field and config file field, with defaults and examples." },
	{ slug: "web-app", title: "Web app reference", mode: "Reference", description: "Keyboard shortcuts, the export menu and every setting of the plaq web app." },
	{ slug: "look-format", title: "Look format", mode: "Reference", description: "The JSON format that describes a plaq window: fields, colors, expressions, shapes, paints and assets." },
	{ slug: "why-looks-are-data", title: "Why looks are data", mode: "Explanation", description: "Why the CLI and the web app share one JSON format for window designs, and what that costs." },
	{ slug: "contributing", title: "Contributing", mode: "How-to", description: "Set up the repo, add a theme or a look, keep the Rust and TypeScript renderers in sync, and open a pull request." },
];

const web = process.cwd();
const repo = resolve(web, "..");
const read = (p: string) => readFileSync(p, "utf8");
const esc = (s: string) => s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

const EXAMPLES: Record<string, string> = {
	"--md": "plaq --md thread.md -o out/",
	"--out": "plaq orders.ts -o ship.png",
	"--title": 'plaq - -t "orders.ts"',
	"--lang": "pbpaste | plaq - -l rust",
	"--theme": "plaq orders.ts --theme candy",
	"--dark": "plaq orders.ts --theme vercel --dark",
	"--light": "plaq orders.ts --theme vercel --light",
	"--padding": "plaq orders.ts -p 32",
	"--no-bg": "plaq orders.ts --no-bg",
	"--line-numbers": "plaq orders.ts -n",
	"--no-line-numbers": "plaq orders.ts --theme clerk --no-line-numbers",
	"--highlight": "plaq orders.ts --highlight 2,5-7",
	"--font": "plaq orders.ts --font fira-code",
	"--scale": "plaq orders.ts --scale 4",
	"--themes": "plaq --themes",
	"--fonts": "plaq --fonts",
};

function optionsTable() {
	const rows: string[] = [];
	let inOptions = false;
	for (const line of read(resolve(web, "content/cli-help.txt")).split("\n")) {
		if (line.startsWith("Options:")) inOptions = true;
		else if (inOptions && /^\S/.test(line)) break;
		const m = /^\s{2}(?:(-\w), )?\s*(--[\w-]+)(?: <(\w+)>)?\s{2,}(.*)$/.exec(line);
		if (!inOptions || !m || ["--help", "--version"].includes(m[2]!)) continue;
		const [, short, long, value, rest] = m as unknown as [string, string | undefined, string, string | undefined, string];
		const def = /\s*\[default: ([^\]]+)\]$/.exec(rest);
		const text = def ? rest.slice(0, def.index) : rest;
		rows.push(
			`<tr><td><code>${short ? `${short}, ` : ""}${long}${value ? ` &lt;${value.toLowerCase()}&gt;` : ""}</code></td><td>${esc(text)}</td><td>${def ? `<code>${esc(def[1]!)}</code>` : "none"}</td><td><code>${esc(EXAMPLES[long] ?? "")}</code></td></tr>`,
		);
	}
	return `<div class="table-wrap"><table><thead><tr><th>Flag</th><th>What it does</th><th>Default</th><th>Example</th></tr></thead><tbody>${rows.join("")}</tbody></table></div>`;
}

interface ThemeData { id: string; name: string; background: { from: string; to: string }; partner?: boolean; frame?: string; syntax: { dark?: Record<string, string>; light?: Record<string, string> } }
const logo = (id: string) => {
	try {
		return read(resolve(web, `src/logos/${id}.svg`));
	} catch {
		return "";
	}
};
/** A partner's logo, safe beside others: the prolog goes and ids get a prefix. */
function inlineLogo(id: string) {
	const svg = logo(id);
	if (!svg) return "";
	let s = svg.replace(/<\?xml[^>]*\?>\s*/, "").replace(/<svg\b/, '<svg aria-hidden="true"');
	for (const x of [...svg.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]!)) s = s.split(`"${x}"`).join(`"d-${id}-${x}"`).split(`#${x})`).join(`#d-${id}-${x})`).split(`"#${x}"`).join(`"#d-${id}-${x}"`);
	return s;
}
const BRICK_MARK = '<svg viewBox="0 0 1254 1254" fill="currentColor" aria-hidden="true"><path d="M870 412 L869 697 L739 771 L916 877 L1071 788 L1070 527 Z"/><path d="M626 150 L183 403 L183 722 L372 846 L372 514 L626 371 L627 505 L410 629 L410 842 L783 1073 L920 995 L919 902 L470 633 L630 540 L830 658 L830 266 Z"/></svg>';

function themesTable() {
	const all = ["brand-themes", "rayso-themes"].flatMap((f) => JSON.parse(read(resolve(repo, `data/${f}.json`))) as ThemeData[]);
	const byId = Object.fromEntries(all.map((t) => [t.id, t]));
	const rows = read(resolve(web, "content/cli-themes.txt")).trim().split("\n").map((l) => {
		const id = l.trim().split(/\s+/)[0]!;
		const t = byId[id]!;
		const kind = t.frame === "brick" ? "Brick" : t.partner ? "ray.so partner" : "ray.so";
		const modes = t.syntax.dark && t.syntax.light ? "dark, light" : t.syntax.dark ? "dark" : "light";
		const fg = t.syntax.dark?.["--ray-foreground"] ?? "#fff";
		const mark = kind === "Brick" ? BRICK_MARK : kind === "ray.so partner" ? inlineLogo(id) : "";
		return { kind, html: `<tr><td><span class="sw" style="background:linear-gradient(140deg,${t.background.from},${t.background.to});color:${fg}">${mark}</span></td><td><code>${esc(id)}</code></td><td>${esc(t.name)}</td><td>${modes}</td><td>${kind}</td></tr>` };
	});
	let out = "";
	for (const kind of ["Brick", "ray.so partner", "ray.so"]) out += `<tr class="group"><th colspan="5">${kind === "ray.so partner" ? "Partners" : kind}</th></tr>${rows.filter((r) => r.kind === kind).map((r) => r.html).join("")}`;
	return `<div class="table-wrap"><table class="ref"><thead><tr><th>Preview</th><th>Id</th><th>Name</th><th>Modes</th><th>Kind</th></tr></thead><tbody>${out}</tbody></table></div>`;
}

const LIGATURE_FONTS = new Set(["fira-code", "jetbrains-mono", "commit-mono"]);
function fontsTable() {
	const rows = read(resolve(web, "content/cli-fonts.txt")).trim().split("\n").map((id) => {
		const name = id.split("-").map((w) => w[0]!.toUpperCase() + w.slice(1)).join(" ");
		const lig = LIGATURE_FONTS.has(id);
		return `<tr><td><code>${esc(id)}</code></td><td>${name}</td><td>${lig ? "yes" : "no"}</td><td><span class="fp" style="font-family:'plaq-${id}'${lig ? "" : ";font-variant-ligatures:none"}">=&gt; !== Brick</span></td></tr>`;
	});
	return `<div class="table-wrap"><table class="ref"><thead><tr><th>Id</th><th>Name</th><th>Ligatures</th><th>Preview</th></tr></thead><tbody>${rows.join("")}</tbody></table></div>`;
}

const png = (name: string) => {
	try {
		const b = readFileSync(resolve(web, "public", name.replace(/^\//, "")));
		return b.length > 24 ? { w: b.readUInt32BE(16), h: b.readUInt32BE(20) } : null;
	} catch {
		return null;
	}
};

/** Fills the page's generated parts, gives every local image its size, and fixes links the repo files write for GitHub. */
export function fill(html: string): string {
	return html
		.replace("<p>%%options%%</p>", optionsTable())
		.replace("<p>%%themes%%</p>", themesTable())
		.replace("<p>%%fonts%%</p>", fontsTable())
		.replace(/^\s*<h1[^>]*>[\s\S]*?<\/h1>/, "")
		.replaceAll("../web/public/docs/", "/docs/")
		.replace(/<img src="(\/docs\/[^"]+\.png)"/g, (m, src: string) => {
			const s = png(src);
			return s ? `${m} width="${s.w}" height="${s.h}" loading="lazy"` : m;
		});
}
