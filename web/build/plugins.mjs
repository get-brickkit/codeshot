// Build-time pages: /docs is rendered from markdown (the README's CLI docs, looks/FORMAT.md, CONTRIBUTING.md and the real
// `plaq --help` output), /about from GitHub's contributors and stargazers. Both are plain HTML in the end: the pages make
// no requests when they load.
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

function themesGrid() {
  const all = ["brand-themes", "rayso-themes"].flatMap((f) => JSON.parse(read(resolve(repo, `data/${f}.json`))));
  const byId = Object.fromEntries(all.map((t) => [t.id, t]));
  const items = read(resolve(web, "content/cli-themes.txt"))
    .trim()
    .split("\n")
    .map((l) => {
      const [id, ...rest] = l.trim().split(/\s{2,}/);
      const t = byId[id];
      const modes = rest.find((r) => /dark|light/.test(r)) ?? "";
      return `<li><span class="sw" style="background:linear-gradient(140deg,${t?.background.from ?? "#333"},${t?.background.to ?? "#555"})"></span><code>${esc(id)}</code><span class="dim">${esc(modes)}</span></li>`;
    });
  return `<ul class="theme-list">${items.join("")}</ul>`;
}
const fontsList = () =>
  `<p>Fonts: ${read(resolve(web, "content/cli-fonts.txt")).trim().split("\n").map((f) => `<code>${esc(f)}</code>`).join(", ")}.</p>`;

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
    { id: "cli", title: "CLI", prefix: "", md: read(resolve(web, "content/cli.md")) },
    { id: "web-app", title: "The web app", prefix: "app-", md: read(resolve(web, "content/webapp.md")) },
    { id: "look-format", title: "Look format", prefix: "look-", md: read(resolve(repo, "looks/FORMAT.md")) },
    { id: "contributing", title: "Contributing", prefix: "contributing-", md: read(resolve(repo, "CONTRIBUTING.md")) },
  ];
  let sidebar = "";
  let content = "";
  for (const g of groups) {
    const r = render(g.md, g.prefix);
    const html = r.html.replace("<!--options-->", optionsTable()).replace("<!--themes-->", themesGrid()).replace("<!--fonts-->", fontsList());
    sidebar += `<div class="toc-group"><a class="toc-title" href="#${g.id}">${g.title}</a><ul>${r.sections.map((s) => `<li><a href="#${s.id}">${s.title}</a></li>`).join("")}</ul></div>`;
    content += `<section class="doc-group"><h1 id="${g.id}">${g.title}</h1>${html}</section>`;
  }
  return { sidebar, content };
}

// ---- about ----

const run = promisify(execFile);
async function gh(path, accept) {
  try {
    const args = ["api", path, "--paginate", ...(accept ? ["-H", `Accept: ${accept}`] : [])];
    const { stdout } = await run("gh", args, { timeout: 20000, maxBuffer: 64 * 1024 * 1024 });
    // --paginate prints one JSON array per page.
    return stdout.replace(/\]\s*\[/g, ",").trim() ? JSON.parse(stdout.replace(/\]\s*\[/g, ",")) : [];
  } catch {
    const out = [];
    for (let page = 1; page <= 50; page++) {
      const r = await fetch(`https://api.github.com/${path}${path.includes("?") ? "&" : "?"}per_page=100&page=${page}`, { headers: accept ? { Accept: accept } : {}, signal: AbortSignal.timeout(15000) });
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
    const data = { contributors: [], stars: [] };
    try {
      data.contributors = (await gh(`repos/${REPO}/contributors`)).filter((c) => c.type !== "Bot").map((c) => ({ login: c.login, url: c.html_url, avatar: c.avatar_url, n: c.contributions }));
    } catch {}
    try {
      data.stars = (await gh(`repos/${REPO}/stargazers`, "application/vnd.github.star+json")).map((s) => s.starred_at).filter(Boolean).sort();
    } catch {}
    return data;
  })());
}

function chart(stars) {
  const W = 640, H = stars.length < 3 ? 80 : 160, P = 8;
  const now = Date.now();
  const times = stars.map((s) => Date.parse(s));
  const first = times[0] ?? now;
  // A repo with one day of stars still gets a window to draw in.
  const t0 = Math.min(first, now - 30 * 864e5);
  const x = (t) => P + ((t - t0) / (now - t0)) * (W - 2 * P);
  const y = (n) => H - P - (n / Math.max(stars.length, 1)) * (H - 2 * P - 8);
  let d = `M${x(t0)} ${y(0)}`;
  times.forEach((t, i) => (d += ` L${x(t).toFixed(1)} ${y(i).toFixed(1)} L${x(t).toFixed(1)} ${y(i + 1).toFixed(1)}`));
  d += ` L${x(now)} ${y(stars.length)}`;
  const date = (t) => new Date(t).toISOString().slice(0, 10);
  return `<svg class="chart" viewBox="0 0 ${W} ${H}" role="img" aria-label="${stars.length} stars since ${date(t0)}"><path d="${d} L${x(now)} ${H - P} L${x(t0)} ${H - P} Z" class="area"/><path d="${d}" class="line"/><line x1="${P}" y1="${H - P}" x2="${W - P}" y2="${H - P}" class="axis"/><text x="${P}" y="${H - 14}" class="tick">${date(t0)}</text><text x="${W - P}" y="${H - 14}" text-anchor="end" class="tick">${date(now)}</text></svg>`;
}

async function about() {
  const { contributors, stars } = await githubData();
  const people = contributors.length
    ? `<ul class="people">${contributors.map((c) => `<li><a href="${esc(c.url)}" title="${esc(c.login)}, ${c.n} commits"><img src="${esc(c.avatar)}&s=96" alt="${esc(c.login)}" width="48" height="48" loading="lazy" /></a></li>`).join("")}</ul>`
    : `<p class="dim">No contributors to show yet. <a href="https://github.com/${REPO}/blob/main/CONTRIBUTING.md">Be the first.</a></p>`;
  const stargraph = `<p class="stat"><b>${stars.length}</b> ${stars.length === 1 ? "star" : "stars"} on GitHub</p>${chart(stars)}`;
  return { people, stargraph };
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
        return html.replace("<!--ABOUT_PEOPLE-->", a.people).replace("<!--ABOUT_STARS-->", a.stargraph);
      }
      return html;
    },
  };
}
