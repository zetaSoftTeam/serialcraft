<p align="center"><img src="assets/serialcraft-256.png" width="96" height="96" alt="SerialCraft's icon"></p>

<h1 align="center">SerialCraft</h1>

<p align="center"><strong>A desktop serial console for boards, sensors and modems:<br>several ports at once, profiles, curves and a full terminal mode.</strong></p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="docs/guide.md">User guide</a> ·
  <a href="CONTRIBUTING.md">Contributing</a> ·
  <a href="https://zetasoft.fr/">zetaSoft</a>
</p>

<p align="center">
  <a href="https://github.com/zetaSoftTeam/serialcraft/actions/workflows/ci.yml"><img src="https://github.com/zetaSoftTeam/serialcraft/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/zetaSoftTeam/serialcraft/releases/latest"><img src="https://img.shields.io/github/v/release/zetaSoftTeam/serialcraft" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-EPL--2.0-blue" alt="Licence: EPL-2.0"></a>
  <img src="https://img.shields.io/badge/platforms-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-informational" alt="Windows, macOS, Linux">
</p>

![SerialCraft showing a board's start-up log in colour, a line sent and its answer](docs/screenshots/console-dark.png)

Pick a port, read what the device sends, send it lines or files, watch its readings as curves, or use it as a full terminal. Nothing to set up to begin.

## Download

Take the file for your system from the [latest release](https://github.com/zetaSoftTeam/serialcraft/releases/latest):

| System | File | Then |
|---|---|---|
| Windows, x86-64 | `serialcraft-<version>-windows-x64-portable.zip` | extract it and run `serialcraft.exe` |
| macOS, Apple silicon | `serialcraft-<version>-macos-aarch64.dmg` | open it and drop `SerialCraft.app` on Applications |
| Linux, x86-64 | `serialcraft-<version>-linux-x86_64.tar.gz` | extract it and run `./install.sh`: SerialCraft is in your menus |
| Linux, arm64 (Raspberry Pi OS 64-bit) | `serialcraft-<version>-linux-aarch64.tar.gz` | the same |

SerialCraft's executables are not signed with a paid certificate: the first time, Windows SmartScreen or [macOS](https://support.apple.com/guide/mac-help/mh40616/mac) may say their publisher is unknown. Each release publishes the SHA-256 of its files (`SHA256SUMS.txt`) and an attestation that they were built here, from the tagged sources: `gh attestation verify <file> --repo zetaSoftTeam/serialcraft`.

Under Linux, serial ports belong to a group: `sudo usermod -aG dialout $USER` (`uucp` on Arch), then log out and in again.

**You had RSC?** It is SerialCraft's former name, up to 0.2.1. SerialCraft takes over its settings at its first start. Under Linux, `./install.sh` takes RSC away; under Windows and macOS, delete it yourself.

## Getting started

1. Plug the device in, pick it in the first list of the bar, set the baud rate, then **Connect**. What the device sends shows in the console.
2. Type a line at the bottom, then Enter; the up and down arrows bring back the lines already sent.
3. For other settings, click the **General profile** pill in the bar: create a profile from it, and give it to the device with **Name this device…** in the same menu: SerialCraft then finds the device again on any port, with its profile.

## Features

- **Several ports at once**, one per tab; a USB device you name is found again on any port.
- **A console** in colour or in hexadecimal, with timestamps, a minimap, copy, export and a log written as it goes.
- **A plot** of the readings a device writes (`temp=21.5 hum=40`, the Arduino plotter's format): curves in one or two charts, exported as CSV.
- **A full terminal mode**: shells, vi, menus, 256 and direct colours, line drawing. Its screen is checked against tmux's on six recorded programs.
- **A library of profiles**, each with all its link and display values.
- **Keyboard and screen readers**: checked against WCAG 2.2 AA by automated tests.
- **French or English**, light or dark.
- **The network for updates only**: at each start, and when you click **Check for updates** in About, SerialCraft sends one request to GitHub for its latest version. A switch in About turns the check at start off. Nothing else goes out.
- **No `unsafe`** in SerialCraft's own code.

| The plot of the readings, in two charts | The terminal mode: a device's menu |
|---|---|
| ![The curves temp, hum and wind in two charts under the console](docs/screenshots/curves.png) | ![A device's setup menu in a frame, a line chosen, a strip of colours](docs/screenshots/terminal.png) |
| **The profile pill: a profile per device** | **The light theme** |
| ![The profile menu open on Board 3: General, ESP32 921600, GPS 9600, a new profile](docs/screenshots/profile-menu.png) | ![The console in the light theme](docs/screenshots/console-light.png) |

## Why SerialCraft

SerialCraft started from what PuTTY does for a serial port, and is built around boards that come and go:

- a port that goes away closes nothing: the tab says so and, by default, opens it again as soon as the device is back;
- a profile is one click away, on the pill of the bar; a named device takes its profile on any port;
- the log of a session starts and stops with one button, written as it goes.

It also owes to Arduino's serial monitor and plotter (open it and read, the same format of readings, without the IDE), to Windows Terminal (copy and paste) and to tmux (the reference its terminal is checked against). SerialCraft is independent: it holds none of their code and is not affiliated with them.

## Build from source

With [Rust](https://rustup.rs) 1.100 or later:

| System | Command | Result |
|---|---|---|
| Windows | `.\build.ps1 -Install` | SerialCraft installed for you, in the Start menu |
| macOS | `./build.sh` | `build/macos/SerialCraft.app` |
| Linux | `./build.sh --install` | SerialCraft installed for you, in your menus |

## Documentation

- [User guide](docs/guide.md): the window, the terminal mode, profiles and settings, the settings file, security.
- [Development](docs/development.md): building, tests, measurements, releases, the files, dependencies and licences.
- [Contributing](CONTRIBUTING.md): the rules of the code, and the gate to pass before a commit.
- [Roadmap](ROADMAP.md): what comes next, and what is not planned.
- [Security policy](SECURITY.md): the versions followed, and how to report a vulnerability in private.

Something does not work? [Open an issue](https://github.com/zetaSoftTeam/serialcraft/issues/new/choose), with SerialCraft's version, your system and the device. A vulnerability goes through the security policy instead.

## Platforms

| Platform | State |
|---|---|
| Windows 11, x86-64 | tested: test suite, the real window, real devices |
| Linux x86-64 | tested: test suite, the real window; on an X11 desktop and under WSL, install `libxkbcommon-x11` (`libxkbcommon-x11-0` on Debian and Ubuntu): without it, SerialCraft cannot open through X11, and says so; under WSL, [a defect of WSL's display](https://github.com/microsoft/wslg/issues/1386) can close the window as it starts |
| macOS, Apple silicon | tested: test suite, the serial link on real boards; `SerialCraft.app` built and started |
| Linux arm64 | test suite and the real window in an Ubuntu 24.04 container; never run on a Raspberry Pi |

## Licence

SerialCraft © 2026 Jean-François Erdelyi, under the [Eclipse Public License 2.0](LICENSE). The licences of the components it is made of are in SerialCraft itself (Settings, About) and in each archive. zetaSoft's logo, in SerialCraft's window and in About, is not covered by that licence: it belongs to Jean-François Erdelyi EI.
