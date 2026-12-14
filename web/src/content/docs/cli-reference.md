# CLI reference

## Options

The table is made from the output of `plaq --help`. Regenerate it with `sh web/scripts/cli-help.sh`.

%%options%%

## Fence attributes

Add these attributes to the opening fence of a code block in `--md` mode.

| Attribute | Value | What it does |
| --- | --- | --- |
| `title` | text | Sets the window title. Quote text that has spaces, as in `title="two words"` |
| `highlight` | line list | Highlights lines. The syntax is the same as `--highlight` |

The first word of the fence is the language.

## Themes

`--theme` takes one of these ids. List them with `plaq --themes`. Count them with `plaq --themes | wc -l`, which prints 34.

%%themes%%

## Fonts

`--font` takes one of these ids. List them with `plaq --fonts`. Count them with `plaq --fonts | wc -l`, which prints 9.

%%fonts%%

## Theme file fields

A theme file is a JSON object. Every field is optional except `extends`.

| Field | Type | What it does |
| --- | --- | --- |
| `extends` | theme id | Names the built-in theme to start from |
| `name` | string | Sets the display name |
| `background` | `{"from": Color, "to": Color}` | Sets the two colors of the background gradient |
| `font` | font id | Sets the code font |
| `syntax` | `{"dark": {...}, "light": {...}}` | Sets syntax colors for a mode. Keys are `--ray-*` variables, such as `--ray-token-keyword` |
| `look` | object | Sets the window design. The format is in the [look format](/docs/look-format) |

Objects merge key by key. Fields you leave out keep the value of the base theme.

## Config file fields

plaq reads the first of these files that exists.

1. `./plaq.json`
2. `$XDG_CONFIG_HOME/plaq/config.json`
3. `~/.config/plaq/config.json`

| Field | Matching flag |
| --- | --- |
| `theme` | `--theme`. A theme file path starts from the config file's folder |
| `dark`, `light` | `--dark`, `--light` |
| `padding` | `--padding` |
| `font` | `--font` |
| `line_numbers` | `--line-numbers` |
| `scale` | `--scale` |
| `background` | `--no-bg`. The value `false` turns the background off |
| `ligatures` | `--no-ligatures`. The value `false` turns ligatures off |
