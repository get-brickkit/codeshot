import { defineConfig } from "vite";
import { pages } from "./build/plugins.mjs";

const at = (p: string) => new URL(p, import.meta.url).pathname;

// The page reads the repo's own data files (../data, ../looks, ../fonts), so the dev server may serve the parent.
export default defineConfig({
  server: { fs: { allow: [".."] } },
  plugins: [pages()],
  build: {
    target: "es2022",
    assetsInlineLimit: 0,
    rollupOptions: { input: { main: at("index.html"), docs: at("docs/index.html"), about: at("about/index.html") } },
  },
});
