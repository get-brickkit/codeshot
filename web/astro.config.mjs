import { readFileSync } from "node:fs";
import { copyFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import sitemap from "@astrojs/sitemap";
import { defineConfig } from "astro/config";

const brick = JSON.parse(readFileSync(new URL("./src/brick-shiki.json", import.meta.url), "utf8"));

/** @astrojs/sitemap writes sitemap-index.xml and sitemap-0.xml. Many tools look for sitemap.xml, so it gets a copy. */
const sitemapCopy = () => ({
	name: "sitemap-copy",
	hooks: {
		"astro:build:done": ({ dir }) => {
			try {
				copyFileSync(new URL("sitemap-0.xml", dir), fileURLToPath(new URL("sitemap.xml", dir)));
			} catch {
				// No sitemap, no copy.
			}
		},
	},
});

export default defineConfig({
	site: "https://plaq.brickkit.dev",
	trailingSlash: "never",
	devToolbar: { enabled: false },
	build: { format: "file" },
	integrations: [sitemap(), sitemapCopy()],
	markdown: { shikiConfig: { theme: brick, wrap: false } },
	// The page reads the repo's own data files (../data, ../looks, ../fonts, ../assets).
	vite: { server: { fs: { allow: [".."] } }, build: { assetsInlineLimit: 0 } },
});
