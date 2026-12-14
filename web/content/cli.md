## Install

```sh
cargo install --git https://github.com/get-brickkit/plaq
```

This builds one binary with the fonts, themes and looks inside. It needs a Rust toolchain ([rustup.rs](https://rustup.rs)). Prebuilt binaries are not published yet.

```sh
plaq --version
```

## Quick start

Render a file. The file name becomes the window title.

```sh
plaq orders.ts -o ship.png
```

![The default brick theme](/docs/quick-start.png)

Read from stdin with `-`. There is no file name, so pass the title and the language yourself.

```sh
pbpaste | plaq - -l ts -t orders.ts -o ship.png
```

Pick a theme, a mode and the padding around the window.

```sh
plaq orders.ts --theme candy --light -p 32
```

Render every fenced code block of a markdown file, to `out/01.png`, `out/02.png` and on.

```sh
plaq --md thread.md -o out/
```

## Options reference

Every flag, with its default and an example. This table is made from the output of `plaq --help`.

<!--options-->

## Themes and fonts

`plaq --themes` lists every theme with its modes. `plaq --fonts` lists the fonts. Pass an id to `--theme` or `--font`.

<!--themes-->

The `brick` theme is Brick's own code window on the hero's dithered glow, in dark or light, with the Brick logo and `brickkit.dev` in the corner when the padding is 32 or more. The other 33 are ray.so's public themes with their syntax colors, backgrounds and fonts. Partner themes (Vercel, Supabase, Stripe and others) draw their own frames: gridlines, brackets, glows, patterns and headers.

<!--fonts-->

## Markdown mode

`--md` renders each fenced code block of a markdown file. A block sets its own title and highlighted lines on the fence line.

````md
```ts title=billing.ts highlight=2
export const charge = billing.action({
  rateLimit: { per: "ip", max: 5, windowMs: 60_000 },
})
```
````

| Attribute | Meaning |
| --- | --- |
| `title=name` | The window title. `title="two words"` takes quotes. |
| `highlight=2,5-7` | Lines to highlight, as for `--highlight`. |

The first word of the fence is the language. Everything else (`--theme`, `--light`, `-p`) applies to every block.

## Your own theme

`--theme` also takes the path of a JSON file. The file may extend a built-in theme and override any of its fields: the background colors, the font, and single syntax colors for `dark` or `light`. Fields you leave out stay as they are.

```json
{
  "extends": "candy",
  "name": "Dusk",
  "background": { "from": "#1b1535", "to": "#4b2a6b" },
  "syntax": { "dark": { "--ray-token-keyword": "#ffb86b" } },
  "look": { "window": { "radius": 6 } }
}
```

```sh
plaq orders.ts --theme mine.json
```

![A theme file in use](/docs/own-theme.png)

The optional `look` is the window's design, in the [look format](#look-format). A look can `extends` any built-in look (a file of `looks/`, such as `rayso`, `brick` or `vercel`); without it, the look builds on the one the theme already has, or on `rayso`. A mistake names the file and the expression.

The web app makes and exports these files: pick **New** in the theme grid, and **Export JSON** in the editor.

## Config file

plaq reads the first of these files that exists:

1. `./plaq.json`
2. `$XDG_CONFIG_HOME/plaq/config.json`
3. `~/.config/plaq/config.json`

Its fields are the flags: `theme` (an id, or a theme file path that starts from the config file's folder), `dark`, `light`, `padding`, `font`, `line_numbers`, `scale` and `background` (`false` is `--no-bg`). A flag on the command line overrides the file.

```json
{ "theme": "themes/mine.json", "padding": 32, "line_numbers": true }
```

## Recipes

### Images for an X thread

Write the thread in markdown with one fenced block per post, then render them all.

```sh
plaq --md thread.md --theme brick -p 64 -o thread/
```

![The first image of the thread](/docs/thread/01.png)

### Light mode for docs

```sh
plaq orders.ts --theme brick --light -p 32 -o docs/orders.png
```

![Brick in light mode](/docs/light.png)

### A transparent background

`--no-bg` leaves out the background and its shadow, so the window sits on your page.

```sh
plaq orders.ts --theme vercel --no-bg -p 16 -o orders.png
```

![A window with no background](/docs/transparent.png)

### Highlight lines and show line numbers

```sh
plaq orders.ts --theme candy -n --highlight 6-7
```

![Lines 6 and 7 highlighted](/docs/highlight.png)
