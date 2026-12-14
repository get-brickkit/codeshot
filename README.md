# codeshot

Render code to a PNG for posts and docs, in Brick's brand style or any [ray.so](https://ray.so) theme. It runs locally with Bun and needs no browser.

![The brick theme](assets/examples/brick.png)

## Install

```sh
git clone https://github.com/get-brickkit/codeshot
cd codeshot && bun install && bun link
```

`bun link` puts `codeshot` on your PATH.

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
| `--theme` | `codeshot --themes` lists 36 | `brick` |
| `--dark`, `--light` | color mode, when the theme has both | theme's own |
| `-p`, `--padding` | `16`, `32`, `64`, `128` | `64` |
| `--no-bg` | transparent background | off |
| `-n`, `--line-numbers` | | off |
| `--highlight` | `2,5-7` | none |
| `--font` | `codeshot --fonts` lists 8 | theme's own, else JetBrains Mono |
| `--scale` | pixel ratio, up to 4 | `2` |
| `-t`, `--title` | window title | file name |
| `-l`, `--lang` | any [Shiki language](https://shiki.style/languages) | from extension, else `ts` |

## Themes

- **Brand:** `brick` (brick-orange gradient), `brick-ink` (near-black), `brick-paper` (cream, light mode). They use Geist Mono and put the Brick logo and `brickkit.dev` in the corner when the padding is 32 or more.
- **ray.so:** all 33 public themes, with their syntax colors, background gradients and fonts. Partner themes (Vercel, Supabase, Stripe and others) use the default window here, not their custom frames or logos.

![The candy theme](assets/examples/candy.png)

## Differences from ray.so

- Söhne Mono is commercial and Commit Mono's font file does not load in Satori, so themes that ask for them use JetBrains Mono.
- Bitmap, Noir and Ice use their gradient, not their image or dot backgrounds.
- No italic comments: only regular and bold weights are loaded.

## How it works

[Shiki](https://shiki.style) tokenizes the code with ray.so's CSS-variables theme, and each token's color is read from the chosen theme. [Satori](https://github.com/vercel/satori) lays out the window, and [resvg](https://github.com/yisibl/resvg-js) turns the SVG into a PNG. Satori applies font ligatures, so runs of symbols are split into single characters to keep `===` as three glyphs, as ray.so does.

## License

MIT. The theme data and CSS-variables theme come from [ray.so](https://github.com/raycast/ray-so) (MIT, Raycast); see `LICENSE`.
