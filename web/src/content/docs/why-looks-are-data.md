# Why looks are data

## One format for two renderers

plaq has two renderers. The Rust CLI writes PNG files in a terminal. The web app draws the same image in a browser. They must agree on every pixel of layout, or an image from the CLI would not match the preview on the site.

Drawing each partner theme's window in code would need a Rust file and a TypeScript file for every frame. Instead, each window is a JSON file in `looks/`. Both renderers read the same files. Count them with `ls looks/*.json | wc -l`, which prints 24.

## What the format keeps out of data

A look describes a window. It does not describe how to lay out text. Sizes of the window, the title room and the glyphs of the code stay in the renderers. A new theme author can change colors, shapes, images and spacing without writing code. A renderer author implements the format once and gets every look.

## What it costs

Data has no loops or functions. A look reaches the same result with expressions such as `max(1200, win_w + 300)`, with `when` conditions, and with patterns. When a design needs more, the format grows a new kind of shape. Each new kind must work in both renderers before it lands. [Contributing](/docs/contributing) describes how to keep them in sync.
