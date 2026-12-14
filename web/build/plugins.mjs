// Build-time pages: /docs is rendered from markdown (the README's CLI docs, looks/FORMAT.md, CONTRIBUTING.md and the real
// `plaq --help` output), /about from GitHub's contributors. Both are plain HTML in the end.
import { execFile } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { marked } from "marked";

const here = dirname(fileURLToPath(import.meta.url));
const web = resolve(here, "..");
const repo = resolve(web, "..");
const read = (p) => readFileSync(p, "utf8");
const esc = (s) => s.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const slug = (s) => s.toLowerCase().replace(/<[^>]+>/g, "").replace(/[^\w\s-]/g, "").trim().replace(/\s+/g, "-");

// ---- docs ----

const EXAMPLES = {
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
  const rows = [];
  let inOptions = false;
  for (const line of read(resolve(web, "content/cli-help.txt")).split("\n")) {
    if (line.startsWith("Options:")) inOptions = true;
    else if (inOptions && /^\S/.test(line)) break;
    const m = /^\s{2}(?:(-\w), )?\s*(--[\w-]+)(?: <(\w+)>)?\s{2,}(.*)$/.exec(line);
    if (!inOptions || !m || ["--help", "--version"].includes(m[2])) continue;
    const [, short, long, value, rest] = m;
    const def = /\s*\[default: ([^\]]+)\]$/.exec(rest);
    const text = def ? rest.slice(0, def.index) : rest;
    rows.push(
      `<tr><td><code>${short ? `${short}, ` : ""}${long}${value ? ` &lt;${value.toLowerCase()}&gt;` : ""}</code></td><td>${esc(text)}</td><td>${def ? `<code>${esc(def[1])}</code>` : "none"}</td><td><code>${esc(EXAMPLES[long] ?? "")}</code></td></tr>`,
    );
  }
  return `<div class="table-wrap"><table><thead><tr><th>Flag</th><th>What it does</th><th>Default</th><th>Example</th></tr></thead><tbody>${rows.join("")}</tbody></table></div>`;
}

const logoFiles = (id) => {
  try {
    return read(resolve(web, `src/logos/${id}.svg`));
  } catch {
    return "";
  }
};
/** A partner's logo, safe beside others: the prolog goes and ids get a prefix. */
function inlineLogo(id) {
  const svg = logoFiles(id);
  if (!svg) return "";
  let s = svg.replace(/<\?xml[^>]*\?>\s*/, "").replace(/<svg\b/, '<svg aria-hidden="true"');
  for (const x of [...svg.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])) s = s.split(`"${x}"`).join(`"d-${id}-${x}"`).split(`#${x})`).join(`#d-${id}-${x})`).split(`"#${x}"`).join(`"#d-${id}-${x}"`);
  return s;
}
const BRICK_MARK = '<svg viewBox="0 0 1254 1254" fill="currentColor" aria-hidden="true"><path d="M870 412 L869 697 L739 771 L916 877 L1071 788 L1070 527 Z"/><path d="M626 150 L183 403 L183 722 L372 846 L372 514 L626 371 L627 505 L410 629 L410 842 L783 1073 L920 995 L919 902 L470 633 L630 540 L830 658 L830 266 Z"/></svg>';

function themesTable() {
  const all = ["brand-themes", "rayso-themes"].flatMap((f) => JSON.parse(read(resolve(repo, `data/${f}.json`))));
  const byId = Object.fromEntries(all.map((t) => [t.id, t]));
  const rows = read(resolve(web, "content/cli-themes.txt")).trim().split("\n").map((l) => {
    const id = l.trim().split(/\s+/)[0];
    const t = byId[id];
    const kind = t.frame === "brick" ? "Brick" : t.partner ? "ray.so partner" : "ray.so";
    const modes = t.syntax.dark && t.syntax.light ? "dark, light" : t.syntax.dark ? "dark" : "light";
    const fg = t.syntax.dark?.["--ray-foreground"] ?? "#fff";
    const logo = kind === "Brick" ? BRICK_MARK : kind === "ray.so partner" ? inlineLogo(id) : "";
    return { kind, html: `<tr><td><span class="sw" style="background:linear-gradient(140deg,${t.background.from},${t.background.to});color:${fg}">${logo}</span></td><td><code>${esc(id)}</code></td><td>${esc(t.name)}</td><td>${modes}</td><td>${kind}</td></tr>` };
  });
  let out = "";
  for (const kind of ["Brick", "ray.so partner", "ray.so"]) {
    out += `<tr class="group"><th colspan="5">${kind === "ray.so partner" ? "Partners" : kind}</th></tr>` + rows.filter((r) => r.kind === kind).map((r) => r.html).join("");
  }
  return `<div class="table-wrap"><table class="ref"><thead><tr><th>Preview</th><th>Id</th><th>Name</th><th>Modes</th><th>Kind</th></tr></thead><tbody>${out}</tbody></table></div>`;
}
const LIGATURE_FONTS = new Set(["fira-code", "jetbrains-mono", "commit-mono"]);
function fontsTable() {
  const rows = read(resolve(web, "content/cli-fonts.txt")).trim().split("\n").map((id) => {
    const name = id.split("-").map((w) => w[0].toUpperCase() + w.slice(1)).join(" ");
    const lig = LIGATURE_FONTS.has(id);
    return `<tr><td><code>${esc(id)}</code></td><td>${name}</td><td>${lig ? "yes" : "no"}</td><td><span class="fp" style="font-family:'plaq-${id}'${lig ? "" : ";font-variant-ligatures:none"}">=&gt; !== Brick</span></td></tr>`;
  });
  return `<div class="table-wrap"><table class="ref"><thead><tr><th>Id</th><th>Name</th><th>Ligatures</th><th>Preview</th></tr></thead><tbody>${rows.join("")}</tbody></table></div>`;
}

/** Markdown to HTML with ids on the headings; returns the h2 sections for the sidebar. */
function render(md, prefix) {
  const sections = [];
  const renderer = new marked.Renderer();
  renderer.heading = function ({ tokens, depth }) {
    const text = this.parser.parseInline(tokens);
    const id = prefix + slug(text);
    if (depth === 2) sections.push({ id, title: text.replace(/<[^>]+>/g, "") });
    return `<h${depth} id="${id}"><a class="anchor" href="#${id}" aria-label="Link to this section">${text}</a></h${depth}>\n`;
  };
  const html = marked.parse(md.replace(/^# .*\n+/, ""), { renderer, gfm: true });
  return { html, sections };
}

function docs() {
  const groups = [
    { id: "how-to", title: "How-to guides", prefix: "", md: read(resolve(web, "content/how-to.md")) },
    { id: "cli-reference", title: "CLI reference", prefix: "", md: read(resolve(web, "content/cli-reference.md")) },
    { id: "web-app-reference", title: "Web app reference", prefix: "", md: read(resolve(web, "content/webapp.md")) },
    { id: "look-format", title: "Look format", prefix: "", md: read(resolve(repo, "looks/FORMAT.md")) },
    { id: "why-looks-are-data", title: "Why looks are data", prefix: "", md: read(resolve(web, "content/why-looks.md")) },
    { id: "contributing", title: "Contributing", prefix: "", md: read(resolve(repo, "CONTRIBUTING.md")) },
  ];
  let sidebar = "";
  let content = "";
  for (const g of groups) {
    const r = render(g.md, g.prefix);
    const html = r.html.replace("<!--options-->", optionsTable()).replace("<!--themes-->", themesTable()).replace("<!--fonts-->", fontsTable()).replace("<!--look-example-->", '<figure><img src="/docs/look-example.png" alt="The example look applied to a code window" width="1200" /></figure>');
    sidebar += `<div class="toc-group"><a class="toc-title" href="#${g.id}">${g.title}</a><ul>${r.sections.map((s) => `<li><a href="#${s.id}">${s.title}</a></li>`).join("")}</ul></div>`;
    content += `<section class="doc-group"><h1 id="${g.id}">${g.title}</h1>${html}</section>`;
  }
  return { sidebar, content };
}

// ---- about ----

const run = promisify(execFile);
async function gh(path) {
  try {
    const args = ["api", path, "--paginate"];
    const { stdout } = await run("gh", args, { timeout: 20000, maxBuffer: 64 * 1024 * 1024 });
    // --paginate prints one JSON array per page.
    return stdout.replace(/\]\s*\[/g, ",").trim() ? JSON.parse(stdout.replace(/\]\s*\[/g, ",")) : [];
  } catch {
    const out = [];
    for (let page = 1; page <= 50; page++) {
      const r = await fetch(`https://api.github.com/${path}${path.includes("?") ? "&" : "?"}per_page=100&page=${page}`, { signal: AbortSignal.timeout(15000) });
      if (!r.ok) throw new Error(String(r.status));
      const list = await r.json();
      out.push(...list);
      if (list.length < 100) break;
    }
    return out;
  }
}
let github;
const REPO = "get-brickkit/plaq";
function githubData() {
  return (github ??= (async () => {
    const data = { contributors: [] };
    try {
      data.contributors = (await gh(`repos/${REPO}/contributors`)).filter((c) => c.type !== "Bot").map((c) => ({ login: c.login, url: c.html_url, avatar: c.avatar_url, n: c.contributions }));
    } catch {}
    return data;
  })());
}

async function about() {
  const { contributors } = await githubData();
  const people = contributors.length
    ? `<ul class="people">${contributors.map((c) => `<li><a href="${esc(c.url)}" title="${esc(c.login)}, ${c.n} commits"><img src="${esc(c.avatar)}&s=96" alt="${esc(c.login)}" width="48" height="48" loading="lazy" /></a></li>`).join("")}</ul>`
    : `<p class="dim">No contributors to show yet. <a href="https://github.com/${REPO}/blob/main/CONTRIBUTING.md">Be the first.</a></p>`;
  return { people };
}

export function pages() {
  return {
    name: "plaq-pages",
    configureServer(server) {
      // /docs and /about are folders with an index.html: send the bare paths there.
      server.middlewares.use((req, _res, next) => {
        if (req.url === "/docs" || req.url === "/about") req.url += "/";
        next();
      });
    },
    async transformIndexHtml(html, ctx) {
      if (ctx.path.startsWith("/docs")) {
        const d = docs();
        return html.replace("<!--DOCS_SIDEBAR-->", d.sidebar).replace("<!--DOCS_CONTENT-->", d.content);
      }
      if (ctx.path.startsWith("/about")) {
        const a = await about();
        return html.replace("<!--ABOUT_PEOPLE-->", a.people);
      }
      return html;
    },
  };
}
