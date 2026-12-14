import { defineConfig } from "vite";

// The page reads the repo's own data files (../data, ../looks, ../fonts), so the dev server may serve the parent.
export default defineConfig({
  server: { fs: { allow: [".."] } },
  build: { target: "es2022", assetsInlineLimit: 0 },
});
