# assets

What SerialCraft carries besides its code: its logo and icons, the icons' font, the licence notices.

| File | Role |
|---|---|
| `serialcraft.svg` | SerialCraft's logo: a serial connector drawn by hand, a signal on it, on a gradient tile |
| `serialcraft-256.png` | the window's icon under Windows and Linux, and the README's, drawn from the logo |
| `serialcraft.ico` | the Windows executable's icon (16 to 256 pixels), put into `serialcraft.exe` by `build.rs` |
| `serialcraft.icns` | the icon of `SerialCraft.app` under macOS, 64 to 1024 pixels (macOS draws the smaller ones from these: it spoils those a file gives it), on Apple's grid: the tile 824 pixels in a square of 1024, a soft shadow under it |
| `serialcraft-macos-512.png` | the window's icon under macOS, on the same grid: the Dock shows it while SerialCraft runs |
| `linux/serialcraft-<size>.png` | the Linux icons, 16 to 256 pixels, that [`serialcraft.desktop`](../packaging/linux/serialcraft.desktop) names |
| `make_icons.py` | draws `serialcraft.svg`, `serialcraft-256.png`, `serialcraft.ico`, and the macOS icons `serialcraft.icns` and `serialcraft-macos-512.png` (Pillow needed) |
| `make_platform_icons.py` | takes `linux/serialcraft-<size>.png` from `serialcraft.ico`, with Python alone |
| `zetasoft-96.png` | zetaSoft's logo, at the right of the window's tabs and in "About", a link to https://zetasoft.fr/: the icon of that site, 96 pixels |
| `fonts/` | the icons' font (Lucide), its licence and where it comes from |
| `licences/` | the licence record SerialCraft carries (`licences.json`), its text (`THIRD-PARTY-LICENSES.txt`), the standard licence texts |

zetaSoft's logo (`zetasoft-96.png`) belongs to Jean-François Erdelyi EI: the Eclipse Public License 2.0, SerialCraft's licence, does not cover it.

To draw SerialCraft's logo again, then the icons of each system:

```bash
python3 assets/make_icons.py
python3 assets/make_platform_icons.py
```
