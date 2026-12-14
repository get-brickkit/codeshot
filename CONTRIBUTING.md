# Contributing

plaq is two renderers that draw the same picture: a Rust CLI and a TypeScript port that runs the website. Themes, looks, fonts and highlighting rules are data that both read, so most changes touch data first and code second.

## Prerequisites

- Rust stable (edition 2024), for the CLI: <https://rustup.rs>
- [bun](https://bun.sh), for the website in `web/`

## Repo layout

| Path | What it holds |
| --- | --- |
| `src/` | The CLI: `main.rs` (flags), `render.rs` (layout and SVG), `looks.rs` and `expr.rs` (looks as data), `theme.rs`, `fonts.rs`, `color.rs`, `config.rs` |
| `looks/` | One JSON file per window design, and `FORMAT.md`, the format reference |
| `data/` | Themes (`brand-themes.json`, `rayso-themes.json`) and the scope-to-color rules |
| `assets/` | Images and patterns that looks draw (`assets/rayso/`), and the README's examples |
| `fonts/` | The font files both renderers use |
| `tests/` | CLI tests |
| `web/` | The website: Vite and vanilla TypeScript. `web/src/plaq/` is the port of the renderer |

## Run the CLI

```sh
cargo build --release
./target/release/plaq some-file.ts -o out.png
cargo test
cargo clippy --all-targets -- -D warnings
```

## Run the website

```sh
cd web
bun install
bun run dev        # http://localhost:5173
bun run build      # type-checks with tsc, then builds to web/dist
```

The page reads `../data`, `../looks`, `../fonts` and `../assets` directly, so a change to a theme or a look shows up in the browser at once.

## Add a theme

1. Add an entry to `data/rayso-themes.json` (or `brand-themes.json`): `id`, `name`, `background` (`from`, `to`), and `syntax` for `dark` and `light` with the `--ray-*` variables. Copy a neighbor.
2. Check it: `plaq --themes` lists it, and `plaq sample.ts --theme <id>` draws it.
3. A partner logo for the website's theme tile goes in `web/src/logos/<id>.svg`.

## Add a look

A look is the design of the window: its frame, shadows, title bar, and the shapes drawn under and over it.

1. Add `looks/<id>.json`. Start with `"extends": "rayso"` and change what differs. Add it to the `BUILTIN` list in `src/looks.rs`; the website picks up every file of `looks/` on its own.
2. Name the look after the theme that wears it: a theme draws with the look of its own id, and with `rayso` when there is none.
3. The format is in `looks/FORMAT.md`. If you add a kind of shape, a paint or a field, implement it in **both** `src/looks.rs` and `web/src/plaq/looks.ts`, and write it down in `FORMAT.md` in the same pull request.
4. Put new images in `assets/rayso/` and name them in `ASSETS` in `src/looks.rs`.

## Keep the two renderers in sync

The CLI is the reference. When a pull request changes how something is drawn:

1. Change `src/` and the matching file in `web/src/plaq/` (`render.rs` and `render.ts`, `looks.rs` and `looks.ts`, `expr.rs` and `expr.ts`, `color.rs` and `color.ts`, and so on).
2. Render the same sample with both, for **every theme in both modes**: the CLI with `plaq sample.ts --theme <id> --dark|--light -t sample.ts -l ts`, the website by exporting the PNG with the same settings.
3. Compare the pairs. The images must have the **same size**, and the layers must line up. Text antialiasing differs between resvg and the browser, so a mean pixel difference of about 2 out of 255 is normal; a larger one, or a block that differs when you downscale both, is a bug. Look at the pairs yourself for the frames you touched.

Known differences are listed in the README: the highlighting grammars come from different engines, so a few tokens (property access, for one) take a different color.

## Commits and pull requests

- Conventional commits: `feat(web): ...`, `fix(looks): ...`, `docs: ...`, `refactor: ...`. One change per commit.
- Branch from `main`, open a draft pull request, and describe what changed and how you checked it: the commands you ran and, for drawing changes, the before and after images.
- `cargo test`, `cargo clippy` and `bun run build` pass before you ask for a review.
- Do not commit generated PNGs outside `assets/examples/` and `web/public/docs/`.

## License

By contributing you agree that your work is under the MIT license of this repo.
