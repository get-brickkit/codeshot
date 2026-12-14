# codeshot

Render code to a PNG for posts and docs, in Brick's brand style or any [ray.so](https://ray.so) theme. One Rust binary with the fonts and themes inside: no browser, no network, about 0.3 s an image.

![The brick theme](assets/examples/brick.png)

## Install

```sh
cargo install --git https://github.com/get-brickkit/codeshot
```

## Use

```sh
codeshot orders.ts -o ship.png                  # file name becomes the window title
pbpaste | codeshot - -l ts -t orders.ts         # read stdin
codeshot orders.ts --theme candy --light -p 32  # any ray.so theme, mode and padding
codeshot orders.ts -n --highlight 9-10          # line numbers, highlighted lines
codeshot --md thread.md -o out/                 # every fenced block: out/01.png, 02.png, ...
```

In `--md` mode a block sets its own title and highlighted lines:

````md
```ts title=billing.ts highlight=2
export const charge = billing.action({
  rateLimit: { per: "ip", max: 5, windowMs: 60_000 },
})
```
````

| Option | Values | Default |
| --- | --- | --- |
| `--theme` | `codeshot --themes` lists 34 | `brick` |
| `--dark`, `--light` | color mode, when the theme has both | theme's own |
| `-p`, `--padding` | `16`, `32`, `64`, `128` | `64` |
| `--no-bg` | transparent background | off |
| `-n`, `--line-numbers`, `--no-line-numbers` | show or hide; some partner themes show them by default | theme's own |
| `--highlight` | `2,5-7` | none |
| `--font` | `codeshot --fonts` lists 9 | theme's own, else JetBrains Mono |
| `--scale` | pixel ratio, up to 4 | `2` |
| `-t`, `--title` | window title | file name |
| `-l`, `--lang` | a language name or extension: `ts`, `tsx`, `bash`, `rust`, ... | from the extension, else `ts` |

## Themes

- **Brand:** `brick`, the code window from brickkit.dev's docs (square corners, a title bar with the file name, Geist Mono, and the docs' ink, muted and brick-accent colors) on the home page hero's dithered glow, in dark or light. It puts the Brick logo and `brickkit.dev` in the corner when the padding is 32 or more. Use `-p 128` to show more of the dither.
- **ray.so:** all 33 public themes, with their syntax colors, background gradients and fonts. Partner themes (Vercel, Supabase, Stripe and others) use the default window here, not their custom frames or logos.

![The candy theme](assets/examples/candy.png)

## Differences from ray.so

- Themes that use Söhne Mono (commercial) get JetBrains Mono.
- Bitmap, Noir and Ice use their gradient, not their image or dot backgrounds.
- No italic comments: only regular and bold weights are built in.
- The grammars come from [bat](https://github.com/sharkdp/bat) through `two-face`, not Shiki, so a few tokens color differently (property access such as `.status`, for one).
- Every character takes one cell, so CJK and emoji overlap their neighbors.

## How it works

[syntect](https://github.com/trishume/syntect) tokenizes the code with TextMate grammars. Each theme becomes a syntect theme through ray.so's own scope-to-color rules (`data/rayso-scopes.json`), so a keyword gets the color ray.so gives keywords. The window is laid out as SVG, with ray.so's sizes, and [resvg](https://github.com/linebender/resvg) turns it into a PNG. Text is drawn as glyph outlines read with `skrifa`, one per character on the monospace grid, so `===` stays three glyphs as ray.so shows it.

## Develop

```sh
cargo test
cargo run --release -- some-file.ts -o out.png
```

## License

MIT. The theme data and scope rules come from [ray.so](https://github.com/raycast/ray-so) (MIT, Raycast); see `LICENSE`. The fonts are under the SIL Open Font License; see `fonts/README.md`.
