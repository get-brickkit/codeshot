import { defineCollection } from "astro:content";
import { glob } from "astro/loaders";

// The docs are markdown. Most live in src/content/docs. The look format and the contributing guide stay where
// contributors expect them, in the repo root, and the site reads those files directly.
const docs = defineCollection({ loader: glob({ pattern: "*.md", base: "./src/content/docs" }) });
const repo = defineCollection({
	loader: glob({
		pattern: ["looks/FORMAT.md", "CONTRIBUTING.md"],
		base: "..",
		generateId: ({ entry }) => (entry.startsWith("looks/") ? "look-format" : "contributing"),
	}),
});

export const collections = { docs, repo };
