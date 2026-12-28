# assets

What zetaSerial carries besides its code: its logo and icons, the icons' font, the licence notices.

| File | Role |
|---|---|
| `zetaserial.svg` | zetaSerial's logo: a serial connector drawn by hand, a signal on it, on a gradient tile |
| `zetaserial-256.png` | the window's icon under Windows and Linux, drawn from the logo |
| `zetaserial.ico` | the Windows executable's icon (16 to 256 pixels), put into `zetaserial.exe` by `build.rs` |
| `zetaserial.icns` | the icon of `zetaSerial.app` under macOS, 64 to 1024 pixels (macOS draws the smaller ones from these: it spoils those a file gives it), on Apple's grid: the tile 824 pixels in a square of 1024, a soft shadow under it |
| `zetaserial-macos-512.png` | the window's icon under macOS, on the same grid: the Dock shows it while zetaSerial runs |
| `linux/zetaserial-<size>.png` | the Linux icons, 16 to 256 pixels, that `zetaserial.desktop` names |
| `zetaserial.desktop` | zetaSerial's entry in the Linux menus |
| `linux/install.sh` | installs a Linux build for the user, with its menu entry and icon; `--uninstall` takes it away |
| `make_icons.py` | draws `zetaserial.svg`, `zetaserial-256.png`, `zetaserial.ico`, and the macOS icons `zetaserial.icns` and `zetaserial-macos-512.png` (Pillow needed) |
| `make_platform_icons.py` | takes `linux/zetaserial-<size>.png` from `zetaserial.ico`, with Python alone |
| `zetasoft-96.png` | zetaSoft's logo, at the right of the window's tabs, in "About" and at the top of the README, a link to https://zetasoft.fr/: the icon of that site, 96 pixels |
| `fonts/` | the icons' font (Lucide), its licence and where it comes from |
| `licences/` | the licence record zetaSerial carries (`licences.json`), its text (`THIRD-PARTY-LICENSES.txt`), the standard licence texts |

zetaSoft's logo (`zetasoft-96.png`) belongs to Jean-François Erdelyi EI: the Eclipse Public License 2.0, zetaSerial's licence, does not cover it.

To draw zetaSerial's logo again, then the icons of each system:

```bash
python3 assets/make_icons.py
python3 assets/make_platform_icons.py
```
