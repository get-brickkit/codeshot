# Look format

A look is a JSON file that describes how plaq draws a window. A look sets the window's size, colors, title bar and code style, and it can add shapes below and above the window. This page is the reference for the format. Both renderers read it: the Rust CLI in `src/looks.rs` and the web app in `web/src/plaq/looks.ts`. To see why the format exists, read [Why looks are data](https://plaq.brickkit.dev/docs/why-looks-are-data).

The built-in looks are the files in `looks/`. Count them with `ls looks/*.json | wc -l`.

To use your own look, put it under `look` in a [theme file](https://plaq.brickkit.dev/docs/how-to#make-your-own-theme-in-a-file).

## Example

This look draws a black page with two grid lines and a square, borderless window.

```json
{
	"extends": "rayso",
	"background": {"solid": {"dark": "#000", "light": "#fff"}},
	"window": {"radius": 0, "fill": "rgba(0,0,0,0)", "rings": [], "shadows": []},
	"bar": {"height": 0, "dots": {"r": 0}},
	"colors": {"line": {"dark": "#1a1a1a", "light": "#ebebeb"}},
	"under": [
		{"when": "background", "rect": {"x": "wx - 150", "y": "wy", "w": "max(1200, win_w + 300)", "h": 1, "fill": "line"}},
		{"when": "background", "rect": {"x": 0, "y": 0, "w": "w", "h": "h", "fill": {"linear": {"angle": 140, "stops": [[0, {"alpha": ["line", 0.5]}], [1, "line"]]}}}}
	]
}
```

![The example look applied to a code window](../web/public/docs/look-example.png)

## Load a look

A renderer needs four inputs: the look, a theme, the mode, and the window's geometry. The theme supplies CSS variables and a foreground color. The mode is dark or light. The geometry is the window size and position.

Follow these steps in order.

1. Parse the file.
2. If the file has `extends`, remove that key. Load the built-in look it names with the same steps. Merge the file into that look.
3. Replace each mode-select object with the value for the current mode. A mode-select object has exactly the keys `dark` and `light`. Check the replacement again, because it can be another mode-select object. Mode-select objects work anywhere in the file: in colors, numbers, expressions, lists and shapes.
4. Read the fields. After merging, every field of `rayso.json` is required, except the ones marked optional.

### Merge rules

- Objects merge key by key.
- Arrays, strings, numbers and `null` replace the earlier value.
- `extends` can chain. A look can extend a look that extends another.

## Look fields

A look has these top-level fields.

| Field | Type | Required | What it sets |
| --- | --- | --- | --- |
| `background` | string or object | yes | What fills the canvas behind the window |
| `window` | object | yes | The window box |
| `bar` | object | yes | The title bar |
| `title` | object | yes | The window title |
| `label` | object or `null` | yes | The language label |
| `code` | object | yes | The code text |
| `colors` | object | no | Names for colors |
| `under` | list of shapes | no | Shapes drawn between the background and the window's shadows |
| `over` | list of shapes | no | Shapes drawn after the code |

The renderer keeps the layout of the window, the bar and the text. It places a window of `win_w` by `win_h` at (`wx`, `wy`) inside a canvas of `w` by `h`, with `padding` around it.

### background

| Value | Result |
| --- | --- |
| `"gradient"` | The theme's own two-color gradient at 140 degrees |
| `"dither"` | The Brick hero dither, painted by the renderer |
| `"none"` | Nothing. Draw your own background with `under` shapes |
| `{"solid": Color}` | A flat color |

### window

| Field | Type | What it does |
| --- | --- | --- |
| `radius` | number | Rounds the corners |
| `fill` | Color | Fills the window |
| `rings` | list of `[outset, width, Color]` | Draws stroked rounded rectangles. A negative outset draws inside the window |
| `shadows` | list of `[dy, blur, spread, Color]` | Draws box shadows. They show only outside the window |
| `shadows_without_background` | boolean | Draws the shadows when the background is off |

### bar

| Field | Type | What it does |
| --- | --- | --- |
| `height` | number | Sets the bar height. A height of 0 hides the title |
| `cy` | number | Sets the vertical center of the dots and the title |
| `rule` | Color or `null` | Draws a line under the bar |
| `dots` | object | Draws the three window dots |

The `dots` object has `r` (radius), `x` (first dot's offset), `step` (spacing) and `color`. A radius of 0 draws no dots.

### title

| Field | Type | What it does |
| --- | --- | --- |
| `mono` | boolean | Sets the title in the code font instead of Inter |
| `size` | number | Sets the font size |
| `spacing` | number | Sets the letter spacing |
| `show` | boolean | Shows the title |
| `color` | Color | Colors the title |
| `x` | number or `null` | Sets the distance from the window's left edge. With `null`, the title is centered |

### label

The value is `null` for no label. Otherwise it is an object.

| Field | Type | What it does |
| --- | --- | --- |
| `font` | font id or `null` | Picks the font. With `null`, the label uses Inter |
| `size` | number | Sets the font size |
| `inset` | number | Sets the distance from the window's right edge |
| `cy` | number | Sets the vertical center |
| `color` | Color | Colors the label |

### code

| Field | Type | What it does |
| --- | --- | --- |
| `size` | number | Sets the font size |
| `line` | number | Sets the line height |
| `pad` | `[top, x, bottom]` | Sets the padding around the code |
| `highlight_bg` | Color | Fills highlighted lines |
| `highlight_bar` | Color | Colors the bar at the left of highlighted lines |
| `line_number` | Color or `null` | Colors line numbers. With `null`, the renderer picks a faded foreground |
| `dim_others` | number or `null` | Sets the opacity of lines that are not highlighted. With `null`, lines are not dimmed |

## Colors

Anywhere the format takes a Color, use one of these forms.

| Form | Example | Result |
| --- | --- | --- |
| CSS color string | `"#1a1a1a"`, `"rgba(0,0,0,0.5)"` | The color. `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, `hsl()`, `hsla()` and `oklch()` work |
| Foreground | `"fg"` | The theme's `--ray-foreground` for the mode. Without it, white in dark mode and black in light mode |
| Theme variable | `"theme:--brick-accent"` | That CSS variable of the theme for the mode. If the theme does not set it, there is no color |
| Name | `"line"` | A color from the look's `colors` object. Names can refer to other names. A name is looked up before CSS parsing |
| Alpha | `{"alpha": ["line", 0.5]}` | The color with its alpha set to the number, from 0 to 1 |
| List | `["theme:--brick-dither", "fg"]` | The first color in the list that resolves. A theme variable the theme does not set does not resolve |

## Expressions

Anywhere a shape takes a number, it takes a number or a string expression, such as `"max(1200, win_w + 300)"`. All math is 32-bit floating point.

### Variables

| Variable | Meaning |
| --- | --- |
| `w`, `h` | Canvas width and height |
| `padding` | Padding around the window |
| `wx`, `wy` | Window position |
| `win_w`, `win_h` | Window width and height |
| `dark` | 1 in dark mode, 0 in light mode |
| `background` | 1 when the background is on, 0 when it is off |
| `title_x` | Left edge of the drawn title |
| `title_baseline` | Baseline of the drawn title |
| `title_w` | Width of the drawn title |
| `title_size` | Font size of the drawn title |

The `title_` variables are 0 when the window has no title. Use `title_size` to test whether there is a title.

### Operators and functions

| Syntax | Meaning |
| --- | --- |
| `+`, `-`, `*`, `/` | Arithmetic. `*` and `/` bind tighter than `+` and `-` |
| `>`, `<`, `>=`, `<=`, `==` | Comparison. The result is 1 or 0. They are left associative |
| `&&`, `\|\|` | Logic. Non-zero is true. The result is 1 or 0 |
| `-x` | Negation |
| `( )` | Grouping |
| `max(a, b, ...)`, `min(a, b, ...)` | Largest or smallest argument |
| `sqrt(a)` | Square root of one argument |

### Templates

A template is a string with expressions in braces, as in `"M{wx} {wy + 40}V0Z"`. Templates are used by `path.d` and `group.transform`.

A number in a template prints as the shortest text that reads back as the same 32-bit float. It has no exponent. Whole numbers print without `.0`. Examples: `64`, `0.5`, `-0.10510424`.

## Shapes

A shape is an object with one kind of shape and an optional `when`.

```json
{"when": "background", "rect": {"x": 0, "y": 0, "w": "w", "h": 1, "fill": "fg"}}
```

- `when` is an expression. The shape is skipped when the value is 0.
- Exactly one kind key is present: `rect`, `circle`, `path`, `image`, `text` or `group`.
- Every number in a shape is an [expression](#expressions).

### Ink fields

`rect`, `circle` and `path` share these fields.

| Field | Type | Default | What it does |
| --- | --- | --- | --- |
| `fill` | Paint | none | Fills the shape. With no fill, the shape has `fill="none"` |
| `stroke` | Paint | none | Strokes the outline |
| `stroke_width` | number | SVG default | Sets the stroke width |
| `dash` | `[on, off]` | solid line | Sets the dash pattern |

### rect

| Field | Type | Default | What it does |
| --- | --- | --- | --- |
| `x`, `y` | number | required | Sets the top left corner |
| `w`, `h` | number | required | Sets the size |
| `r` | number | square corners | Rounds the corners |

```json
{"rect": {"x": "wx", "y": "wy", "w": "win_w", "h": 1, "fill": "line"}}
```

### circle

| Field | Type | Default | What it does |
| --- | --- | --- | --- |
| `x`, `y` | number | required | Sets the center |
| `r` | number | required | Sets the radius |

```json
{"circle": {"x": 8.5, "y": 8.5, "r": 1, "fill": "rgba(255,255,255,0.09)"}}
```

### path

| Field | Type | Default | What it does |
| --- | --- | --- | --- |
| `d` | template | required | Sets the SVG path data |
| `evenodd` | boolean | `false` | Uses the even-odd fill rule. It sets `fill-rule` and `clip-rule` |

```json
{"path": {"d": "M{wx} {wy}h{win_w}", "stroke": "fg", "stroke_width": 1, "dash": [4, 4]}}
```

### image

| Field | Type | Default | What it does |
| --- | --- | --- | --- |
| `asset` | file name | required | Names a file in `assets/rayso/` |
| `x`, `y` | number | required | Sets the top left corner |
| `w`, `h` | number | required | Sets the size |
| `fit` | string | `contain` | Sets how the image fills the box. `fill` stretches it. `cover` fills the box and crops the overflow |

```json
{"image": {"asset": "distortion.webp", "x": 0, "y": 0, "w": "w", "h": "h", "fit": "cover"}}
```

The renderer embeds the file as a data URI. The extension sets the type: `png`, `webp` or `svg`.

### text

| Field | Type | Default | What it does |
| --- | --- | --- | --- |
| `asset` | file name | one of `asset` or `text` | Reads lines from a `.txt` file in `assets/rayso/` |
| `text` | string | one of `asset` or `text` | Sets the lines. Split lines with `\n` |
| `x`, `y` | number | required | Sets where the first line starts |
| `size` | number | required | Sets the font size, which is also the line height |
| `w` | number | none | Sets the box width. Centered text needs it |
| `align` | string | `start` | Aligns each line. `center` centers it in `w` |
| `font` | font id | first built-in font | Picks the font. The first is JetBrains Mono |
| `fill` | Paint | required | Fills the glyphs |

```json
{"text": {"text": "plaq\nby Brick", "x": 24, "y": 24, "size": 14, "fill": "fg"}}
```

The renderer draws the text as one path of glyphs. [Implementation notes](#implementation-notes) give the baseline formula.

### group

A group wraps shapes and applies one effect to all of them.

| Field | Type | Default | What it does |
| --- | --- | --- | --- |
| `children` | list of shapes | empty | Holds the shapes |
| `transform` | template | none | Sets an SVG transform |
| `opacity` | number | 1 | Fades the group |
| `blur` | number | none | Blurs the group. The number is the Gaussian standard deviation |
| `blur_region` | `[x, y, w, h]` | `[-w, -h, 3w, 3h]` | Sets the filter box, where `w` and `h` are the canvas size |
| `clip` | shape | none | Clips the group to the outline of the shape |
| `mask` | `rect` shape | none | Masks the group with the luminance of the rectangle. A gradient fill makes a fade |

```json
{"group": {"opacity": 0.4, "blur": 20, "children": [{"circle": {"x": "w / 2", "y": "h", "r": 200, "fill": "fg"}}]}}
```

## Paints

A Paint is a Color, or one of these objects.

| Paint | Fields | Notes |
| --- | --- | --- |
| `{"linear": {...}}` | `from` and `to`, or `angle` and `box`. `stops`. `opacity` | A line in canvas coordinates. With `angle`, the line follows CSS gradient rules across `box`. The default `box` is the canvas |
| `{"radial": {...}}` | `center`, `radius`, `stops`, `opacity` | An ellipse. `radius` is `[rx, ry]` |
| `{"pattern": {...}}` | `x`, `y`, `w`, `h`, and `asset` or `shapes` | A tile that repeats. Its corner is at (`x`, `y`) |

- `stops` is a list of `[offset, Color]`. The offset is an expression.
- `opacity` is optional. It sets `fill-opacity` or `stroke-opacity` on the shape.
- A pattern `asset` is an SVG file whose root's children form the tile.
- A pattern `shapes` is a list of shapes.

Linear gradient with two points:

```json
{"linear": {"from": [0, 0], "to": ["w", 0], "stops": [[0, "#000"], [1, "#fff"]]}}
```

Radial gradient:

```json
{"radial": {"center": ["w / 2", 0], "radius": ["w / 2", 200], "stops": [[0, "#fff"], [1, "#000"]]}}
```

Pattern of dots:

```json
{"pattern": {"x": 0, "y": 0, "w": 17, "h": 17, "shapes": [{"circle": {"x": 8.5, "y": 8.5, "r": 1, "fill": "#fff"}}]}}
```

## Assets

An asset is a file in `assets/rayso/`. List them with `ls assets/rayso`.

- `clerk-pattern.svg`
- `distortion.webp`
- `e2b-rocks.svg`
- `firecrawl-ascii.txt`
- `manifesto.png`
- `mintlify-pattern-dark.svg`
- `mintlify-pattern-light.svg`
- `resend-resend-pattern-dark.webp`
- `resend-resend-pattern-light.webp`
- `stars.svg`
- `tailwind-beams.webp`
- `triggerdev-pattern.svg`

## What the renderer provides

These parts are code, not data.

- The window layout: size, title room, baselines, and the glyphs of the code, title and label.
- The fonts.
- The window fill, rings, shadows, bar rule, dots and highlight bars. Shadows are masked to the outside of the window.
- `background: "gradient"`, from the theme's `background.from` and `background.to`.
- `background: "dither"`, the Brick hero's per-pixel dither, painted under the SVG, and the fades over it. Only the `brick` look uses it.
- Glyph outlines and metrics for `text`.

## Implementation notes

These notes are for people who write a renderer. Theme authors can skip them.

Colors in SVG:

```
fill="#rrggbb" fill-opacity="a"        (fill-opacity is left out when a >= 1)
stroke="#rrggbb" stroke-opacity="a"
stop-color="#rrggbb" stop-opacity="a"
```

Opacity prints with 3 decimals.

Linear gradient with `angle`. Let `[x, y, w, h]` be the box:

```
sin, cos = sin_cos(radians(angle))
half     = (w * |sin| + h * |cos|) / 2
center   = (x + w / 2, y + h / 2)
from     = center - (sin * half, -cos * half)
to       = center + (sin * half, -cos * half)
```

Radial gradient:

```
cx=0 cy=0 r=1 gradientTransform="translate(x y) scale(rx ry)"
```

Text baseline of line `i`, with `ascent` and `descent` of the font at `size`. The descent is negative:

```
baseline = y + (i + 0.5) * size + (ascent + descent) / 2
```

Centered text starts line `i` at this x, where `advance` is the advance of "0" at `size`:

```
x + (w - chars * advance) / 2
```

A pattern `asset` supplies its tile as the text between the first `>` and the last `</svg>` of the file.

Group attributes are written in this order:

```
<g clip-path mask filter opacity transform>
```

Gradients, patterns, clips, masks and filters are written as `<defs>` just before the element that uses them. Their ids must be unique in the whole SVG.
