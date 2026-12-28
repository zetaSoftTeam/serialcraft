# Fonts

| File | Role | Where it comes from |
|---|---|---|
| `lucide.ttf` | the window's icons (buttons, the sections of the settings) | npm package `lucide-static` 1.74.0, file `font/lucide.ttf`, as it is |
| `LICENSE-lucide.txt` | its licence: ISC, and MIT for the icons taken from Feather | the `LICENSE` file of the same package, as it is |

The icons are called by name in `src/ui/icons.rs`, with the code point that `font/codepoints.json` of the same package gives. To change version, take these two files from one package, then run the tests: they check that each icon used is in the font.
