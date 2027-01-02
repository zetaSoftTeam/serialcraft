# Developing SerialCraft

How SerialCraft is built, tested, measured and published. For what SerialCraft does, see the [user guide](guide.md).

- [Build and install](#build-and-install)
- [Releases](#releases)
- [Development](#development)
- [Performance](#performance)
- [Vocabulary](#vocabulary)
- [The files](#the-files)
- [Dependencies and licences](#dependencies-and-licences)

## Build and install

SerialCraft is built from its sources with Rust (1.100 or later). With [rustup](https://rustup.rs), nothing to choose: it takes the version `rust-toolchain.toml` names, the one the CI checks, and installs it the first time.

| System | Command | Result | Build folder |
|---|---|---|---|
| Windows (Rust and the Visual Studio Build Tools) | `.\build.ps1`, `.\build.ps1 -Run` to start it, `.\build.ps1 -Install` to install it | `build\serialcraft.exe`, with its icon | `%LOCALAPPDATA%\serialcraft\target` |
| Linux x86 | `./build.sh`, or `./build.sh --run` | `build/linux-x86/serialcraft`, for the glibc of the machine that built it | `~/.cache/serialcraft/target-<number>` |
| Linux x86, to hand out | `./build.sh --linux-x86` | `build/linux-x86/serialcraft`, for glibc 2.31 and later (Ubuntu 20.04, Debian 11 and later) | same |
| Linux arm64, from Linux x86 | `./build.sh --linux-arm64` | `build/linux-arm64/serialcraft`, for glibc 2.31 and later | same |
| macOS | `./build.sh`, or `./build.sh --run` | `build/macos/SerialCraft.app`, with its icon, signed ad hoc | same |

- **The builds with zig** (`--linux-x86`, `--linux-arm64`) need `cargo-zigbuild` and zig (variable `ZIG`), and for arm64 `rustup target add aarch64-unknown-linux-gnu`.
- **The build folder** under Linux and macOS is the copy's own, its number drawn from the copy's path: `bash scripts/verify.sh --build-folder` prints it. The gate builds there too, unless `CARGO_TARGET_DIR` names another folder. To be removed with a copy no longer used.
- **The release build** optimises the whole program at once (LTO): a smaller executable, for a rebuild of about a minute (62 s after a change of SerialCraft's code, on an Apple M1 Pro, on 2026-12-03).
- **`build.ps1`** refuses to replace `build\serialcraft.exe`, to install or to uninstall while SerialCraft is open.

**Installing from source**

- **Windows**: `.\build.ps1 -Install` installs SerialCraft for the user, `%LOCALAPPDATA%\Programs\SerialCraft\serialcraft.exe`, with its shortcut in the Start menu. `.\build.ps1 -Uninstall` removes them.
- **Linux**: `./build.sh --install` installs SerialCraft for the user, with its entry and icon in the menus: `~/.local/bin/serialcraft`, `~/.local/share/applications/serialcraft.desktop`, `~/.local/share/icons/hicolor/<size>/apps/serialcraft.png`. `./build.sh --uninstall` removes them. A release archive does the same: both run [`packaging/linux/install.sh`](../packaging/linux/install.sh).
- **macOS**: `SerialCraft.app` is the application, its icon included; move it to Applications.

## Releases

A tag `v<version>`, the version of `Cargo.toml`, publishes a release: `.github/workflows/release.yml` builds SerialCraft on each system, packs it with `LICENSE` and the components' notices (a `.zip` for Windows, a `.dmg` for macOS, a `.tar.gz` for Linux), then publishes the archives with their SHA-256 (`SHA256SUMS.txt`) and an attestation of where they were built (`gh attestation verify <archive> --repo zetaSoftTeam/serialcraft`). The archives of RSC, up to 0.2.1, were built under the repository's former names: `--owner zetaSoftTeam` in place of `--repo`, and `--owner jferdelyi` for 0.1.0. `SerialCraft.app` is signed ad hoc, which costs nothing; the executables are not signed with a paid certificate. Run by hand (Run workflow, in the Actions tab), the same workflow builds the archives and keeps them with the run, without publishing anything.

```bash
git tag -a v0.3.0 -m "SerialCraft 0.3.0"
git push origin v0.3.0
```

## Development

### Commands

```bash
bash scripts/verify.sh          # the gate, before every commit: PASS, FAIL or NOT RUN per check; the CI runs it on each system
bash scripts/verify.sh --search-only                                  # its checks that build nothing, in a few seconds
cargo clippy --all-targets      # no warning tolerated: lints in deny
cargo test                      # the whole suite
cargo audit                     # the packages against the RustSec advisories: a vulnerability fails, an unmaintained package warns
SERIALCRAFT_CAPTURES=1 cargo test captures                                    # the window, light and dark, in build/captures
SERIALCRAFT_SCREENSHOTS=1 cargo test --lib readme_screenshots                 # the README's screenshots, in English, in docs/screenshots
SERIALCRAFT_LICENCES=write cargo test --test licences write_the_record       # make the licence record again, for every system: run `cargo fetch` first
SERIALCRAFT_PORT=COM3 cargo test --test real_port -- --ignored --nocapture    # a real port: opens it, reads 3 s, closes it
SERIALCRAFT_PORT=COM3 cargo test --lib real_device -- --ignored --nocapture   # the window on a copy of your settings: the current tab connects with its profile, reads 5 s, disconnects
SERIALCRAFT_ARDUINO=COM3 cargo test --test arduino -- --ignored --nocapture --test-threads=1  # an Arduino running the test program: console, size, menu, readings, throughput
tests/terminal/record.sh                                              # record real programs again in tmux (under Linux)
cargo test --release --test measures -- --ignored --nocapture --test-threads=1       # measurements: console, plot, terminal, memory, list of the ports
SERIALCRAFT_RUNS=5 cargo test --release --lib measure_frames -- --ignored --nocapture --test-threads=1  # measurements: time of a frame (15 runs without SERIALCRAFT_RUNS)
cargo test --release --lib frame_time_of_the_curves -- --ignored --nocapture                   # measurements: one frame of the plot, 5 curves of 100,000 points
cargo test --lib audit -- --ignored --nocapture --test-threads 1                                # accessibility (WCAG 2.2 AA): contrast, accessibility tree, keyboard, 200%; on a machine with a GPU
```

### Where the tests are

Rust keeps two kinds of tests, and SerialCraft follows its rule:

- **Unit tests, in `src/`**, next to the code they test, in modules marked `#[cfg(test)]`: `cargo test` builds them, the program you run never holds them. They see inside the library, which the window's tests and the accessibility audit need: they build the window on ports played in memory, `FakePorts` (`src/link/fake.rs`, compiled for the tests only), where a test puts what the device sends and reads what SerialCraft wrote. `src/ui/tests/window.rs`, for one, starts with `FakePorts::with(&["COM7"])`.
- **Integration tests, in `tests/`**: each file is a program of its own that sees only SerialCraft's public interface, as another program using the library would, or the files of the repository: the licences, the icons, the scripts, the terminal against tmux ([`tests/terminal/README.md`](../tests/terminal/README.md)), real pseudo-terminals, a real port, the Arduino ([`tests/arduino/README.md`](../tests/arduino/README.md)), the measures.

- **Under Linux, the tests of the desktop's theme** (`src/desktop.rs`) and of its notifications (`src/opening.rs`) start a D-Bus daemon of their own: they need `dbus-daemon` (the package of that name on Debian and Ubuntu, there on most desktops).
- **A script edited from Windows** (on `\\wsl.localhost`) loses its right to be run, and `./build.sh` then answers "Permission denied". `tests/scripts.rs` sees it under Linux and macOS and gives the command that repairs it (`chmod +x <script>`). The same test has each shell read its scripts without running them (`bash -n`, `sh -n`).

### The accessibility audit

The accessibility audit (`src/ui/audit/`, one file per criterion: contrast, names and targets, keyboard, 200%, colour and drags, screen readers; one for the window's surface, without a frame, and one for its look: the grid behind the curves, the marks and the legend, the distance from a text to its edge) measures the window against WCAG 2.2 AA in the test harness, without judging. The contrast of each pair of colours drawn, light and dark; the accessibility tree of each screen (role, name, size of the targets); Tab from end to end, the focused image compared with the same one without focus; the keys that could leave the terminal's screen; each screen at 200%. Its tables and captures go into `SERIALCRAFT_AUDIT`, otherwise into `build/audit`. `looks` captures the screens at 100%, light and dark, and the focus outline. Ordinary tests of the same files keep what it had corrected:
- the focus outline, the order of Tab, leaving the terminal's screen, the separation with the keyboard, the settings that keep the keyboard, a name for each control, the pill's whole name, the contrast of each pair of colours;
- at the size by default, the list of the settings' sections whole, without scrolling;
- at the least size: the whole status line, right of the tabs if need be, each section of the settings reached, the section chosen in view, the line of shortcuts and the cards of a profile and of a device whole, the curves and the **Display** choice, the window that holds on a Full HD screen at 200% and on a 1366 × 768 laptop at 150%, the first start maximised on a screen too low;
- the vertical marks of each chart, over seven ranges of values, at both sizes, each written whole and apart from the others;
- without colour or drag: a tab's state by its mark and in words, the name at the end of each curve, the legend out of the charts, the separation at a click, the pause's buttons; the visible labels of the send line and of the search;
- for screen readers: the console's lines in view and its frame in the window, the rows of the terminal's screen and its cursor, the values of each chart, the status line announced, once per change; the console with the keyboard (Page Up, Page Down, Home, End).

What the audit does not see: what a real screen reader says (Narrator, NVDA). `scripts\device-check.ps1 -Curves` reads the real window's tree through UI Automation, as Narrator does, and listens to Windows' announcements, saying nothing aloud.

### The real window

- **`.\scripts\window-check.ps1`** (Windows) goes through the real window of `build\serialcraft.exe` as a person would, through Windows accessibility, without moving the mouse: its opening after it was closed maximized (shown once, never hidden, and maximized; `-Opening` for this alone), the least size, the Profiles section, About, a licence, the window that saves the notices (its type checked as `*.txt`, then cancelled), and the terminal's line of shortcuts. With `-Port COM3`, the port of an unnamed USB device: the Devices section too, a profile of the library chosen through the pill, and the device named. It captures the window at each stage in `build\captures\window-<theme>-*.png`, except the save window, which shows your folders. Temporary settings; the port is listed, never opened; `-Theme dark` for a single theme. `-WithoutOpenGL`, on a machine that has none to draw with, checks the message that says so, alone.
- **`./scripts/window-check.sh`** (Linux) opens the real window as after it was closed maximized, through X11, and checks it is maximized. With `--captures <folder>`, it then walks through it by the mouse, light and dark, a simulated device connected (`scripts/fake-device.py`): the curves, the pause, the profile's menu, a right click, the settings; each step captured, and a click that changes nothing stops it. It takes `xdotool`, `xprop` and a window manager, and ImageMagick for the captures; the settings are temporary.
- **`./scripts/window-check-macos.sh <folder>`** (macOS) opens the real window, light and dark, checks that the system shows it, and captures the screen. It is made for GitHub's machines: on a Mac of one's own, the terminal needs the rights to control the computer and to record the screen.
- **`.\scripts\device-check.ps1 -Port COM3`** (Windows): the real window of `build\serialcraft.exe` on an Arduino running the test program, with Windows' real keyboard. Temporary settings (one tab on this port, in terminal mode); it clicks **Connect** through accessibility, brings the window to the front, then types `size`, `menu`, down arrow, Enter, `colours`, `measures` and Ctrl+C. Before each key, it checks SerialCraft's window is in front, and stops otherwise. Type nothing during its 20 s or so. Captures in `build\captures\device-*.png`. With `-Curves`, the curves on and `pressure` in the lower chart, then what a screen reader receives, read through UI Automation: the terminal screen's rows, the status line, the console's lines; last, it closes the port while listening to Windows' announcements.

### Measuring

- **Measurements in Rust** write their CSV into `SERIALCRAFT_MEASURES`, otherwise into `build/measures`.
- **`.\scripts\measure.ps1`** (Windows) measures the start and the rest of `build\serialcraft.exe`, with temporary settings (27 starts by default; `-Starts` and `-Rests` for fewer), and writes its CSV into `build\measures` or into the folder of `-Out`. `-Tabs 4` opens SerialCraft on 4 tabs without a port; `-Terminal` puts them in terminal mode; `-Exe` measures another executable, an earlier version for instance.
- **`./scripts/measure.sh`** (macOS and Linux) measures the same on the program `./build.sh` made, with the same options written `--starts`, `--rests`, `--settle`, `--window`, `--tabs`, `--exe`, `--terminal`, `--out`. Under macOS, a small Swift program, compiled on the spot (the Command Line Tools are needed), watches the list of the windows for SerialCraft's, without any permission. Under Linux, the start is measured on X11 only, with `xdotool` (SerialCraft then runs without `WAYLAND_DISPLAY`); otherwise only the rest is. Its memory columns are `private_mb` (macOS: the footprint; Linux: the private pages) and `resident_mb` (RSS): they do not compare with Windows' `private_mb` and `working_set_mb`.

### The logo and the icons

How they are drawn is in [`assets/README.md`](../assets/README.md).

## Performance

Measured on 2026-11-19 on a single build, on an AMD Ryzen AI 7 350 under Windows 11, on mains power, each series started after a minute of calm (medians, `release` build).

| Measurement | Result |
|---|---|
| Executable | 13.4 MB under Windows, 18.7 MB under Linux x86, 16.4 MB under Linux arm64, 10.9 MB under macOS, about 0.8 MB of which for the licence notices (release 0.2.0, 2026-12-03) |
| Start to SerialCraft's window | 111.1 ms (107.5 to 115.2) |
| Rest, one tab without a port, line mode | 8.6 ms of processor per second (5.5 to 8.6); 102.7 MB of private memory |
| Rest, one tab without a port, terminal mode | 7.8 ms of processor per second (7.8 to 12.5); 102.7 MB of private memory |
| Rest, 4 tabs without a port (2026-11-17, not measured again) | 15.6 ms of processor per second, 127 MB of private memory |
| Console | 52 MB of log per second (49 to 54), about 570 times what 921,600 baud carry |
| Plot | 1,050,000 lines of values per second (944,000 to 1,074,000), about 370 times 921,600 baud |
| Memory of a console line | 307 to 349 bytes: 3.5 MB for 10,000 lines, 307 MB for 1,000,000 |
| Memory of a curve point | 52 to 73 bytes, its reading number included: 18.4 MB for 100,000 lines of 3 values |
| One frame of the console, data at 921,600 baud | 0.47 ms with 10,000 lines kept, 0.56 ms with 100,000, 0.83 ms with 1,000,000 (egui's part only, the tree for screen readers included); 0.26 to 0.32 ms when nothing comes |
| One frame of the plot, 5 curves of 100,000 points, all shown | 3.3 ms; 0.6 ms over 1 min |
| List of the ports | 6.0 ms for 1 port, made by a single thread for all tabs: every second while a tab has not its port open, every 2 s when all have |
| Terminal mode: the screen's throughput | 73 MB/s on an ESP-IDF log (about 800 times 921,600 baud), 106 MB/s on a whiptail menu drawn again |
| Terminal mode: one frame of a full screen, 128×27 | 0.28 ms, 0.44 ms while data comes at 921,600 baud |
| Terminal mode: the history | about 1.3 KB a row, 13.4 MB for 10,000 rows |

From one campaign to the next, on unchanged code, the throughput and frame figures moved by up to 30% on this machine. A smaller gap does not read as a change: to judge a change, measure before and after in the same session.

The drawing handles only the visible lines, and the folding of long lines follows the console as it goes: the cost of a frame hardly depends on the number of lines kept any more.

## Vocabulary

One name for each notion, in the window, the docs and the commits. The names in the code and the keys of the settings file keep their first name, so that a settings file is read by every version.

| Notion | French | English | In the code | Settings keys |
|---|---|---|---|---|
| The file where everything that arrives is written | journal | log | `Journal`, `journal.rs` | `journal_folder`, `journal_on_connect`, `journal_timestamps` |
| The panel under the console | Courbes | Plot | `Display::Curves`, `plot_view/` | `plot` |
| A series drawn in the plot | courbe | curve | `Curve` | |
| A line of values, a point for each curve | mesure | reading | `plot.rs` | `plot_prefix` |
| Its number, along the horizontal axis | numéro de la mesure | reading number | `XAxis::Number` | `plot_x` |
| The two charts of the plot | du haut, du bas | upper, lower | `plot_below` | `plot_below` |
| The line of the port, its link and its problem | ligne d'état | status line | `state_line` | |
| The settings section of the theme and the language | Apparence | Appearance | `Section::Look` | `theme`, `language` |
| The lines retained by the console | lignes gardées | lines kept | `scrollback` | `scrollback` |
| The settings, written to the disk | gardés | saved | `settings/mod.rs` | |
| The verbs of the buttons | Modifier, Créer, Chercher | Edit, Create, Search | | |

`the_english_texts_keep_to_the_glossary` (`src/ui/tests/window.rs`) reads the English of every `t!` and `tr!` and fails on a word this table retired.

## The files

| File | Role |
|---|---|
| `Cargo.toml`, `Cargo.lock` | the package, its own root; versions pinned, lints in deny, LTO in release |
| `LICENSE` | SerialCraft's licence: the Eclipse Public License 2.0 |
| `build.rs` | under Windows, the icon and the properties of `serialcraft.exe` |
| `build.ps1`, `build.sh` | release build and copy into `build/`; under Windows and Linux, install and uninstall; under macOS, `SerialCraft.app`; Linux x86 and arm64 for glibc 2.31 (`--linux-x86`, `--linux-arm64`) |
| `scripts/measure.ps1`, `scripts/measure.sh` | SerialCraft's start and rest, on one or several tabs, as CSV: `measure.ps1` under Windows, `measure.sh` under macOS and Linux |
| `scripts/verify.sh` | the gate: searches (dashes, invisible characters, secrets, paths of a machine, line ends), the linters of the scripts (ruff, shellcheck, PSScriptAnalyzer) and of the Arduino program (clang-tidy), the formatters (rustfmt, ruff, shfmt, PSScriptAnalyzer, clang-format), whether each mutation still applies, clippy, the ratchet, the practices, the tests, the RustSec advisories; its logs in `build/verify` |
| `scripts/window-check.ps1`, `scripts/window-check.sh`, `scripts/window-check-macos.sh` | the real window: its opening after it was closed maximized, then a walk with its captures, through accessibility under Windows, by the mouse under Linux; under macOS, its opening and a capture |
| `scripts/fake-device.py` | a device on a pseudo-terminal that sends three readings, for `window-check.sh` |
| `scripts/device-check.ps1` | under Windows, the real window on an Arduino running the test program, with the real keyboard, with its captures |
| `src/main.rs` | the executable: the window |
| `src/lib.rs` | the modules |
| `src/display.rs` | under WSL, the window through X11 rather than Wayland, whose server can stop on the borders a window draws itself; a window closed maximized, opened at its size then maximized where it must be: under Windows, where it flickered, and through X11, where it could come back not maximized |
| `src/desktop.rs` | under Linux, the desktop's theme, asked of its settings service (the XDG portal) and followed when it changes: the window library does not give it |
| `src/opening.rs` | what is said when the window cannot open: on the terminal, and in a notification of the desktop under Linux, a message under Windows and macOS |
| `src/i18n.rs` | `t!` and `tr!`: each text in French and in English |
| `src/settings/` | general profile, library of profiles, named devices, tabs; safe reading and writing of the file (`mod.rs`); the values of a setting (`values.rs`), said plainly (`describe.rs`); the list of a profile's settings (`profile.rs`); the files of earlier versions converted (`legacy.rs`); a file copied beside itself before another takes its place (`aside.rs`); its tests by theme (`tests/`) |
| `src/former_name.rs` | the settings and the window's place kept under the former names, zetaSerial and RSC (up to 0.2.1), taken over at the first start |
| `src/ports.rs` | the system's ports, their product and USB identity; finding a device again |
| `src/link/` | the ports' threads: what the window uses, commands, events and a tab's end of the thread (`mod.rs`); the single thread that lists the ports for all tabs (`watch.rs`); the thread that owns a tab's port: open, read, write, close (`worker.rs`); the machine's real ports (`system.rs`); ports played in memory for the tests (`fake.rs`); its tests (`tests.rs`) |
| `src/console/` | the text received (`mod.rs`); a line and what it shows (`line.rs`); the bytes received made into lines, UTF-8 and sequences cut between two reads, ANSI colours (`decode.rs`); the folding of long lines as it goes (`wrap.rs`); its tests by theme (`tests/`) |
| `src/terminal/` | the terminal mode: the screen (vt100) and its history (`mod.rs`); the answers to the device's questions (`answers.rs`); DEC's line drawing set (`line_drawing.rs`); keys and paste as bytes (`keys.rs`); its tests (`tests.rs`) |
| `src/plot.rs` | the readings: parsing the lines, curves, reduction to the width shown, CSV export |
| `src/send.rs` | the line to send: line ending, escapes, hexadecimal, history |
| `src/journal.rs` | the log, written as it goes |
| `src/licences.rs` | the licence record the program carries, and its whole text |
| `src/update.rs` | whether a newer SerialCraft is out: the request to GitHub, its answer read, the versions compared |
| `src/ui/mod.rs` | the window: its public parts, a tab's state (`Session`), `App`, its making, its step (`tick`) and its drawing from top to bottom, the link with eframe |
| `src/ui/session.rs` | a tab's link: its port's events, open, close, reconnect, send a line, the lines given to the plot and the log; add and close a tab; save the settings |
| `src/ui/files.rs` | the files: the save window and its types, export or copy the console, the log, the readings' CSV, send a file |
| `src/ui/top.rs` | the top of the window: tabs, the sign of a newer version, connection bar, baud rate, status line and switches |
| `src/ui/updates.rs` | the check for updates, shared by the sign and About: asked at start and at a click, its answer kept |
| `src/ui/pill.rs` | the profile pill and its menu: choose a profile of the library, make one from the current one, name the device |
| `src/ui/middle.rs` | the middle: console or terminal, plot, separation, the terminal's line of shortcuts |
| `src/ui/bottom.rs` | the bottom: send line and actions |
| `src/ui/tests/` | the window's tests, one file per theme (link, profiles, files, terminal, console and curves, window, appearance, updates, what is run by hand), and their helpers in `mod.rs` |
| `src/ui/console_view/` | the console on screen, visible lines only, scrolling followed (`mod.rs`); a frame's scene and the lines in view for screen readers (`scene.rs`); selection, mouse and keyboard (`input.rs`); drawing the rows and the minimap (`paint.rs`); its tests (`tests.rs`) |
| `src/ui/terminal_view.rs` | the terminal's screen: cells and colours, cursor, selection, history at the wheel, keyboard |
| `src/ui/plot_view/` | the plot under the console, their heights and what the window gives them (`mod.rs`); their bar (`bar.rs`); one or two charts and the vertical scale over the part chosen (`charts.rs`); the marks, the values written short, what the pointer shows (`marks.rs`); their tests (`tests.rs`) |
| `src/ui/icons.rs` | the Lucide icons used, by name |
| `src/ui/widgets.rs` | icon button, switch, choice in a list, segmented choice, label with its explanation; the painted text areas and their lines for screen readers |
| `src/ui/settings_window/` | the settings window: profile edited at the top, sections at the left (`mod.rs`); a section's rows (`rows.rs`); a profile's sections (`profile.rs`); the library of profiles (`profiles.rs`); the named devices (`devices.rs`); Appearance and About (`application.rs`) |
| `src/ui/theme.rs` | the colours of the light and dark themes, the filled buttons and their states, the console, the logo |
| `src/ui/audit/` | the window's accessibility audit (WCAG 2.2 AA), one file per criterion, as ignored tests run by hand, and the tests that keep what it had corrected; the screens and common helpers in `mod.rs` |
| `tests/pty.rs` | a real serial terminal of the system (a pair of pseudo-terminals), Linux and macOS; a real bash and vi on the terminal's screen, from end to end |
| `tests/terminal.rs`, `tests/terminal/` | the terminal's screen compared with tmux's, cell by cell, on real programs (bash, vi, less, nano, a whiptail menu, curses in 256 colours); `record.sh` records them, under Linux |
| `tests/real_port.rs` | a real port named by `SERIALCRAFT_PORT`, run by hand |
| `tests/arduino.rs`, `tests/arduino/` | the board on the port `SERIALCRAFT_ARDUINO` names, run by hand: the link's thread, the terminal's screen and SerialCraft's console on the test program; `serialcraft_test/` is that program, `lint/` what the gate's linter reads it with, `flash.ps1` (Windows) and `flash.sh` (macOS, Linux) flash it: see [`tests/arduino/README.md`](../tests/arduino/README.md) |
| `tests/measures.rs` | the measurements of the console, the plot and the list of the ports, with an allocator that counts memory, run by hand |
| `tests/assets.rs` | the form of each system's icons and of the `.desktop` file; under macOS, the icon the system draws at each size |
| `tests/licences.rs` | the licence record: making it, and checking it follows the machine's dependencies |
| `tests/ratchet.rs` | the figures that never get worse: 600 lines a file at most, no module of `src/` in a cycle, the lines found twice; a figure that goes down is lowered there in the same commit. It lists the files with git: in an archive of the sources, without the repository, it fails |
| `tests/practices.rs` | what the commits and the files must show: the kind of each commit, a test with a feature, a test and a mutation with a fix, no test removed or ignored in silence, no draw without a seed in a test, the actions of the CI pinned; an exception is a line of the commit's message, `No-test:`, `No-mutation:` or `Tests-removed:`, with its reason. It reads the history with git: in a shallow clone or an archive of the sources, it fails |
| `tests/verify.rs` | under Linux and macOS, the gate run alone with false tools: a check that fails fails it, a tool missing or at another version is NOT RUN, a search that reads nothing is no pass, each copy of the repository has its build folder |
| `tests/build_script.rs` | under Linux and macOS, `build.sh` run alone with false tools: the options it refuses, the tool or the target it says is missing, the program each system and each target gets, the one left in place by a build that fails, the application of macOS |
| `tests/mutations.toml` | faults to put in the code, each with the test that must then fail: on the files changed most often, and the faults already fixed. They run by hand; its first lines say how |
| `tests/scripts.rs` | under Linux and macOS, each script run straight (`*.sh`, or a first line `#!/`) keeps its right to be run, and its shell reads it without error (`bash -n`, `sh -n`); no PowerShell script holds a variable cut by a colon, which PowerShell refuses |
| `assets/fonts/` | the icons' font (Lucide 1.74.0), its licence and where it comes from |
| `assets/licences/` | the licence record (`licences.json`, which the program carries), its text (`THIRD-PARTY-LICENSES.txt`), the standard texts and where they come from (`texts/`) |
| `assets/` | the logo and icons, what draws them: see [`assets/README.md`](../assets/README.md) |
| `packaging/linux/` | the entry of the menus, `install.sh`, and `lay-out.sh`, which lays an archive out |
| `packaging/macos/` | the `Info.plist` of `SerialCraft.app`, and `dmg.sh`, which makes the disk image |
| `rust-toolchain.toml` | the version of Rust, with clippy and rustfmt, that rustup takes in this folder: for you, the CI and the releases |
| `rustfmt.toml` | the form of the Rust code: lines of 160 characters at most |
| `.git-blame-ignore-revs` | the commits that only changed the form of the code, which `git blame` can pass over: `git config blame.ignoreRevsFile .git-blame-ignore-revs` |
| `CONTRIBUTING.md` | the rules of the code: the gate, where code goes, what is not changed without a decision, what the gate does not check |
| `ROADMAP.md` | what comes next, what waits for a demand, and what is not planned |
| `docs/guide.md`, `docs/development.md` | the user guide, and this page |
| `docs/screenshots/` | the README's screenshots, drawn by `readme_screenshots` (`src/ui/tests/by_hand.rs`) |
| `.github/workflows/ci.yml` | the CI: the gate on Windows, macOS and Linux; and the packages against the RustSec advisories |
| `.github/workflows/window.yml` | the real window on GitHub's machines, before a change of it reaches `main`: run by hand, or by a push on a branch `trial/...`; its captures are the run's files, to be looked at |
| `.github/workflows/release.yml` | the release: the archives of each system, their SHA-256 and their attestation, on a version tag |
| `.github/dependabot.yml` | once a month, a pull request with the newer versions of the actions these workflows run; nothing is merged by itself |
| `.github/pull_request_template.md`, `.github/ISSUE_TEMPLATE/` | what a pull request and a bug report ask for |

## Dependencies and licences

| Package | Version | Role |
|---|---|---|
| eframe | 0.36.2 | the window, drawn through OpenGL with glow rather than wgpu (141 MB at rest instead of 348 under Windows, measured on 2026-11-17) |
| egui_plot | 0.37.0 | the plot |
| serialport | 4.10.1 | the ports, without libudev |
| vt100, vte | 0.18.1, 0.15.0 | the terminal mode's screen |
| serde, serde_json | 1.0.230, 1.0.157 | the settings |
| rfd | 0.15.4 | the system's file windows, and the message that says why the window did not open under Windows and macOS |
| chrono | 0.4.45 | the local time |
| ureq | 3.5.2 | **Check for updates**: one HTTPS request to GitHub, at start and at a click, through rustls and its ring cryptography, Mozilla's roots built in (webpki-roots), without OpenSSL or gzip |
| winit (Linux) | 0.30.13 | under Wayland, the title bar the window draws itself; under WSL, the choice of X11 |
| zbus (Linux) | 5.19.3 | the desktop's theme, asked over D-Bus, and the notification that says why the window did not open; eframe and rfd bring it already |
| xkbcommon-dl (Linux) | 0.4.2 | whether the keyboard's library is there for X11: winit, which brings it already, panics without |
| winresource (Windows, build) | 0.1.31 | the icon of `serialcraft.exe` |
| egui_kittest, ab_glyph (tests) | 0.36.2, 0.2.33 | the window driven without a screen; the fonts' tables |
| Lucide | 1.74.0 | the icons' font (ISC, and MIT for what comes from Feather) |

**Licences**, on 2026-12-02, from the licence each package declares:

- 298 packages in the executable of at least one target (154 under Windows, 246 under Linux x86 and arm64, 171 under macOS), mostly under MIT or Apache-2.0 at choice; with them, in each executable, the Lucide font and Rust's standard library;
- ask for something:
  - `serialport`, under MPL-2.0: its files stay under that licence, and its notice says where its source code is;
  - the window's fonts (`epaint_default_fonts`), under OFL-1.1 and Ubuntu Font 1.0;
  - 16 packages under Unicode-3.0, a permissive licence with a notice to keep;
  - for **Check for updates**, `ring` (Apache-2.0 and ISC, with BoringSSL's notices), `rustls-webpki` and `untrusted` (ISC), `subtle` (BSD-3-Clause) and Mozilla's roots in `webpki-roots` (CDLA-Permissive-2.0): permissive licences whose notices are kept.

The components' notices go with each copy:

- **SerialCraft carries them in itself**: Settings, About. Each component, its licence, where its source code is, and its texts. **Save the notices…** writes, into a file to join to a copy (`SerialCraft-LICENSES.txt`), SerialCraft's licence then all these notices. The components' alone are also in `assets/licences/THIRD-PARTY-LICENSES.txt`.
- **The record** is `assets/licences/licences.json`, made by `tests/licences.rs`:
  - the list of each target comes from `cargo tree`, along the program's dependencies only (not `cargo metadata`, which would count `wgpu`, turned on by a dependency of the tests);
  - the texts come from each package's licence files, in cargo's cache;
  - a package that joins none gets the standard text of its licence, after its authors (`assets/licences/texts/`, with where they come from).
- **After an update of the packages**, the test suite fails until the record is made again. Make it again on a machine whose cargo cache has the packages of the four targets (`cargo fetch --locked` if some are missing):

```bash
SERIALCRAFT_LICENCES=write cargo test --test licences write_the_record
```
