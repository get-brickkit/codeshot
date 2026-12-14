# Contributing

plaq has two renderers that draw the same picture. The Rust CLI writes PNG files. A TypeScript port runs the website. Themes, looks, fonts and highlighting rules are data that both renderers read. Most changes touch data first and code second.

## Set up

You need Rust stable and [bun](https://bun.sh). Install Rust with [rustup](https://rustup.rs).

The repo has these folders.

| Path | What it holds |
| --- | --- |
| `src/` | The CLI. `main.rs` parses flags. `render.rs` lays out the window and writes the SVG. `looks.rs` and `expr.rs` read looks. `theme.rs`, `fonts.rs`, `color.rs` and `config.rs` hold the rest. |
| `looks/` | One JSON file for each window design, and `FORMAT.md`, the format reference |
| `data/` | Themes and the rules that map syntax scopes to colors |
| `assets/` | Images and patterns that looks draw, in `assets/rayso/`, and the README examples |
| `fonts/` | The font files that both renderers use |
| `tests/` | The CLI tests |
| `web/` | The website, built with Astro and TypeScript. `web/src/plaq/` is the port of the renderer |

## Run the CLI

1. Build the release binary.

	```sh
	cargo build --release
	```

2. Render a file.

	```sh
	./target/release/plaq some-file.ts -o out.png
	```

3. Run the tests and the linter before you open a pull request.

	```sh
	cargo test
	cargo clippy --all-targets -- -D warnings
	```

## Run the website

1. Install the packages.

	```sh
	cd web
	bun install
	```

2. Start the dev server. It prints the address.

	```sh
	bun run dev
	```

3. Check the types and build the site before you open a pull request.

	```sh
	bun run build
	```

The page reads `data/`, `looks/`, `fonts/` and `assets/` from the repo. A change to a theme or a look shows in the browser at once.

## Add a theme

1. Add an entry to `data/rayso-themes.json`. Give it an `id`, a `name`, a `background` with `from` and `to`, and a `syntax` object for `dark` and `light` with the `--ray-*` variables. Copy a neighbor.
2. Check that `plaq --themes` lists the new id.
3. Render a sample with `plaq sample.ts --theme <id>`.
4. For a partner theme, add the logo to `web/src/logos/<id>.svg`. The theme list shows it.
5. Regenerate the docs tables with `sh web/scripts/cli-help.sh`.

## Add a look

A look is the design of a window. It sets the frame, shadows and title bar, and it can draw shapes under and over the window.

1. Create `looks/<id>.json`. Start with `"extends": "rayso"` and change only what differs.
2. Add the id to the `BUILTIN` list in `src/looks.rs`. The website reads every file in `looks/` by itself.
3. Name the look after the theme that wears it. A theme draws with the look of its own id, or with `rayso` when no such look exists.
4. Put new images in `assets/rayso/`. Add each image name to `ASSETS` in `src/looks.rs`.

If you add a kind of shape, a paint or a field, change both renderers. Edit `src/looks.rs` and `web/src/plaq/looks.ts`. Describe the change in `looks/FORMAT.md` in the same pull request.

## Keep the two renderers in sync

The CLI is the reference. When a change affects how plaq draws, follow these steps.

1. Change the code in `src/` and the matching file in `web/src/plaq/`. The pairs are `render.rs` and `render.ts`, `looks.rs` and `looks.ts`, `expr.rs` and `expr.ts`, and `color.rs` and `color.ts`.
2. Render one sample with both renderers for every theme in both modes. For the CLI, run `plaq sample.ts --theme <id> --dark -t sample.ts -l ts`. For the website, export the PNG with the same settings.
3. Compare each pair. The two images must have the same size, and the layers must line up.

Text edges differ a little between resvg and a browser. A mean pixel difference of about 2 out of 255 is normal. A larger difference, or a block that differs when you shrink both images, is a bug. Look at the pairs for the frames you changed.

Some differences are known. The two renderers use different highlighting engines, so a few tokens take another color. Property access is one example.

## Commit and open a pull request

1. Branch from `main`.
2. Write conventional commits, such as `feat(web): add a theme list` or `fix(looks): align the title`. Make one change in each commit.
3. Open a draft pull request. Say what changed and how you checked it. For drawing changes, add the before and after images.
4. Mark the pull request ready when `cargo test`, `cargo clippy` and `bun run build` pass.

Commit generated PNG files only in `assets/examples/` and `web/public/docs/`. Regenerate the docs images with `sh web/scripts/docs-images.sh`.

## License

Your contributions fall under the MIT license of this repo.
