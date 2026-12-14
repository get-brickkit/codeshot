## Overview

The app at [plaq.brickkit.dev](/) draws the same pictures as the CLI, in your browser, with nothing sent anywhere. Paste code anywhere on the page to start. The image on the stage is the image you export; click the code on it to edit in place.

Your last code and every setting are saved in the browser, and a link made with **Copy URL** restores them, with a custom theme if you use one.

## Shortcuts

On Windows and Linux, use Ctrl where a table says ⌘.

| Keys | Action |
| --- | --- |
| ⌘V | Paste code. Several fenced blocks of markdown make several images; **Download all** saves them. |
| ⌘C | Copy the image (when no text is selected) |
| ⌘S | Save the PNG |
| ⌘⇧S | Save the SVG |
| ⌘⇧C | Copy a link that restores this code and these settings |
| Export menu, **Share on X** | Copy the image, then open X's post box with the link. Paste the image into the post. |
| **Format code** | Format with Prettier, for TypeScript, JavaScript, JSON, CSS, HTML, Markdown and YAML. Prettier loads on the first click. |
| Export menu, **Size** | Export at 1x, 2x or 4x. The scale is remembered. |

## Custom themes

**New** in the theme grid opens the theme editor: a name, a theme to start from, the window design, the background, the font and the syntax colors for dark and light. The image updates as you edit. Themes are saved in your browser, and **Export JSON** writes a file that works with `plaq --theme mine.json` and in `plaq.json`. **Import file** reads one.
