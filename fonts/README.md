# Fonts

Static TrueType files built into the binary. Every font here is under the SIL Open Font License 1.1 (`OFL.txt`).

To keep the binary small, the fonts without a Reserved Font Name are subset to Latin, punctuation, arrows and box drawing, with hinting removed (plaq draws unhinted outlines), using fonttools `pyftsubset`. Source Code Pro (Reserved Font Name "Source") and IBM Plex Mono ("Plex") are kept unmodified, since the OFL forbids a modified font from carrying a reserved name.

| Files | Font | Copyright | Source |
| --- | --- | --- | --- |
| `jetbrains-mono-*` | JetBrains Mono | The JetBrains Mono Project Authors | Google Fonts |
| `geist-mono-*` | Geist Mono | The Geist Project Authors | Google Fonts |
| `ibm-plex-mono-*` | IBM Plex Mono | IBM Corp. | Google Fonts |
| `fira-code-*` | Fira Code | The Fira Code Project Authors | Google Fonts |
| `roboto-mono-*` | Roboto Mono | The Roboto Mono Project Authors | Google Fonts |
| `space-mono-*` | Space Mono | The Space Mono Project Authors | Google Fonts |
| `source-code-pro-*` | Source Code Pro | Adobe, Reserved Font Name "Source" | Google Fonts |
| `google-sans-code-*` | Google Sans Code | The Google Sans Code Project Authors | Google Fonts |
| `commit-mono-*` | Commit Mono | Commit Mono authors | github.com/eigilnikolajsen/commit-mono v1.143 |
| `inter-500.ttf` | Inter | The Inter Project Authors | Google Fonts |

## Ligatures

plaq shapes code with `calt` and `liga`. Fira Code, JetBrains Mono and Commit Mono are the bundled fonts that have them. The subsetting above keeps their `calt` lookups: shaping 158,344 symbol sequences gave the same glyph shapes in the subset and in the upstream fonts, so no re-subset was needed.
