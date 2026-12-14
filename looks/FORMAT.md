# Look format

A look is a JSON file that says how a window is drawn. `looks/*.json` are the built-in looks. A renderer needs the look, a theme (its CSS variables and foreground), the mode (`dark` true or false) and the window's geometry. The result is the style values below and two lists of SVG fragments.

## Loading

1. Parse the file. If it has `"extends": "<id>"`, remove that key, load the built-in look `<id>` the same way, and merge the file into it.
2. Merge: objects merge key by key; arrays, strings, numbers and `null` replace.
3. Mode select: every object whose keys are exactly `"dark"` and `"light"` is replaced by the value of the current mode (then checked again). This works anywhere in the file: colors, numbers, expressions, lists, shapes.
4. Read the fields below. All fields of `rayso.json` are required after merging, except the ones marked optional.

## Fields

```
background  "gradient" | "dither" | "none" | {"solid": Color}
window      radius, fill Color, rings [[outset, width, Color]...], shadows [[dy, blur, spread, Color]...],
            shadows_without_background bool
bar         height, cy, rule Color|null, dots {r, x, step, color Color}
title       mono bool, size, spacing, show bool, color Color, x number|null
label       null | {font id|null, size, inset, cy, color Color}
code        size, line, pad [top, x, bottom], highlight_bg Color, highlight_bar Color,
            line_number Color|null, dim_others number|null
colors      {name: Color}   (optional)
under, over [Shape...]      (optional; under is drawn between the background and the window's shadows, over after the code)
```

Window, bar and text layout stay in the renderer: the window is `win_w` x `win_h` at (`wx`, `wy`) inside a canvas `w` x `h` with `padding` around it. A ring is a stroked rounded rect grown by `outset` (negative draws inside). `title.x` null centers the title, a number starts it that far from the window's left edge. A dot radius of 0 draws no dots. `bar.height` 0 hides the title.

`background`: `gradient` is the theme's own two-color 140deg gradient, `dither` the brick hero (needs the renderer's dither, see Renderer primitives), `none` draws nothing, `solid` a flat color.

## Colors

A Color is one of:

- a CSS color string: `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()`/`rgba()`, `hsl()`/`hsla()`, `oklch()`;
- `"fg"`: the theme's foreground for the mode (`--ray-foreground`, else white or black);
- `"theme:--var"`: that CSS variable of the theme for the mode; no color if unset;
- a name from `colors` (looked up before CSS parsing; names may refer to names);
- `{"alpha": [Color, a]}`: the color with alpha set to `a`;
- an array of Colors: the first one that resolves (a `theme:` that is unset does not).

`rgba` alpha, `{"alpha"}` and hex alpha give `a` in 0..1. Written to SVG as `fill="#rrggbb" fill-opacity="a"` (opacity left out when a >= 1), `stroke`/`stroke-opacity` likewise, and `stop-color`/`stop-opacity` in gradients; opacity prints with 3 decimals.

## Expressions

Anywhere a shape takes a number, it takes a number or a string expression. All math is f32.

```
expr   := or            or  := and ("||" and)*       and := cmp ("&&" cmp)*
cmp    := add ((">=" | "<=" | "==" | ">" | "<") add)*   (left associative)
add    := mul (("+" | "-") mul)*      mul := unary (("*" | "/") unary)*
unary  := "-" unary | atom     atom := number | variable | "(" or ")" | func "(" or ("," or)* ")"
func   := max | min | sqrt (one argument)
```

Comparisons and `&&`/`||` give 1 or 0; `&&`/`||` treat non-zero as true. A shape's `when` is true when its value is non-zero. Variables:

`w h padding wx wy win_w win_h dark background title_x title_baseline title_w title_size`

`w h`: canvas. `wx wy win_w win_h`: window. `dark`, `background`: 1 or 0. `title_*`: the drawn title (x, baseline, width, size), all 0 when there is no title, so `title_size` is a test for "has a title".

A template is a string with `{expression}` holes, for `path.d` and `group.transform`. A number prints as Rust `{}` does for f32: shortest text that reads back the same f32, no exponent, integers without ".0" (`64`, `0.5`, `-0.10510424`).

## Shapes

A shape is `{"when": expr (optional), "<kind>": {...}}` with exactly one kind. A shape whose `when` is 0 is skipped. Each kind writes one SVG element. Numbers below are expressions.

- `rect`: `x y w h`, `r` (rx, optional) + ink.
- `circle`: `x y r` (center and radius) + ink.
- `path`: `d` (template of SVG path data), `evenodd` (bool; adds `fill-rule` and `clip-rule` evenodd) + ink.
- `image`: `asset x y w h`, `fit`: `contain` (default), `fill` (stretch, `preserveAspectRatio="none"`) or `cover` (`xMidYMid slice`). Embedded as a data URI; the mime type follows the extension (`png`, `webp`, `svg`).
- `text`: `asset` (a `.txt`) or `text` (lines split at `\n`), `x y size`, `w`, `align` (`start` default, or `center`; centered needs `w`), `font` (built-in font id, default the first, i.e. the default code font), `fill` Paint. One path of glyphs. Line `i` starts at `x` (centered: `x + (w - chars * advance) / 2`, `advance` of "0" at `size`), its baseline at `y + (i + 0.5) * size + (ascent + descent) / 2` with the font's ascent and descent (descent is negative) at `size`.
- `group`: `children` [Shape], `transform` (template), `opacity`, `blur` (Gaussian stdDeviation) with `blur_region` `[x, y, w, h]` (the filter box; default `[-w, -h, 3w, 3h]`), `clip` (a shape whose outline clips), `mask` (a `rect` painted with a luminance mask, usually a gradient). Written `<g clip-path mask filter opacity transform>`.

Ink (rect, circle, path): `fill` Paint (none means `fill="none"`), `stroke` Paint, `stroke_width`, `dash` `[on, off]`.

A Paint is a Color or:

- `{"linear": {"from": [x, y], "to": [x, y], "stops": S, "opacity": n}}`: user-space line. Or instead of from/to, `"angle": deg` with `"box": [x, y, w, h]` (default the canvas): a CSS gradient line. With `sin, cos = sin_cos(radians(deg))`, `half = (w*|sin| + h*|cos|) / 2`, center `(x + w/2, y + h/2)`, the line runs from `center - (sin*half, -cos*half)` to `center + (sin*half, -cos*half)`.
- `{"radial": {"center": [x, y], "radius": [rx, ry], "stops": S, "opacity": n}}`: written as `cx=0 cy=0 r=1 gradientTransform="translate(x y) scale(rx ry)"`.
- `{"pattern": {"x", "y", "w", "h", "asset" | "shapes"}}`: a tile of that size with its origin at (x, y), user-space units. `asset` is an SVG file whose root's children are the tile; `shapes` is a list of Shapes.

`S` is a list of `[offset expr, Color]`. `opacity` (optional number) adds `fill-opacity` or `stroke-opacity` on the element. Gradients, patterns, clips, masks and filters are written as `<defs>` just before the element that uses them, with ids that are unique in the whole SVG.

## Assets

Names in `assets/rayso/`: `clerk-pattern.svg distortion.webp e2b-rocks.svg firecrawl-ascii.txt manifesto.png mintlify-pattern-dark.svg mintlify-pattern-light.svg resend-resend-pattern-dark.webp resend-resend-pattern-light.webp stars.svg tailwind-beams.webp triggerdev-pattern.svg`.

## Renderer primitives (not data)

- Window layout: size, title room, baselines, glyph drawing for code, title and label, the fonts.
- Window fill, rings, shadows (masked to outside the window), bar rule, dots, highlight bars.
- `background: "gradient"`, from the theme's `background.from` and `to`.
- `background: "dither"`: the brick hero's per-pixel dither painted under the SVG, and the fades over it. Used by `brick` only.
- `text` needs the font's glyph outlines and metrics.

## Example

```json
{
  "extends": "rayso",
  "background": {"solid": {"dark": "#000", "light": "#fff"}},
  "window": {"radius": 0, "fill": "rgba(0,0,0,0)", "rings": [], "shadows": []},
  "bar": {"height": 0, "dots": {"r": 0}},
  "colors": {"line": {"dark": "#1a1a1a", "light": "#ebebeb"}},
  "under": [
    {"when": "background", "rect": {"x": "wx - 150", "y": "wy", "w": "max(1200, win_w + 300)", "h": 1, "fill": "line"}},
    {"when": "background", "rect": {"x": 0, "y": 0, "w": "w", "h": "h",
      "fill": {"linear": {"angle": 140, "stops": [[0, {"alpha": ["line", 0.5]}], [1, "line"]]}}}}
  ]
}
```
