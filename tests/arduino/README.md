# The test program for a real board

[`serialcraft_test.ino`](serialcraft_test/serialcraft_test.ino) is one program for an Arduino Leonardo, an ESP32 and an ST Nucleo: a small console `test>` that handles its own echo, Backspace, the up arrow and Ctrl+C. Its commands exercise SerialCraft on a real device:

- `help` and `version`: the console and line editing;
- `size`: the device asks the screen's size (`ESC [ 6 n`, `ESC [ 18 t`) and shows SerialCraft's answers; in line mode, it says no terminal answered;
- `menu`: a menu on the alternate screen, in a frame of DEC's set, the chosen line in reverse, driven with the arrows, Enter and Escape;
- `colours`: the 16 colours, the cube of 256, direct colours; `journal`: coloured lines like ESP-IDF's;
- `measures`: `temp=21.50 pressure=1013.2 count=42` every 100 ms, until Ctrl+C, Enter or `q`;
- `flow`: 3 s of numbered lines as fast as USB takes them, then their count and the throughput.

Flashing erases the program the board holds.

## Running the tests

With the program on the board, nothing else using its port:

```bash
SERIALCRAFT_ARDUINO=COM3 cargo test --test arduino -- --ignored --nocapture --test-threads=1
```

Under Windows, `.\scripts\device-check.ps1 -Port COM3` drives the real window on it: see [Development](../../docs/development.md#the-real-window).

## Flashing it, macOS and Linux

`tests/arduino/flash.sh --port /dev/cu.usbmodem1101` (`/dev/ttyACM0` or so under Linux) builds and flashes the program with arduino-cli. `--board esp32` or `--board nucleo_f401re` names another board than the Leonardo. `--keep <file.hex>` first reads the program a Leonardo holds, through its bootloader, to put it back later. It refuses a port whose USB vendor is not one of the board named.

It takes arduino-cli from `~/.cache/serialcraft-arduino/bin`, the `PATH` or, under macOS, the Arduino IDE, and never downloads it; the first run installs the core `arduino:avr` 1.8.8 into `~/.cache/serialcraft-arduino` (about 50 MB downloaded, 380 MB installed; `--tools` for another folder), never into your own Arduino folders.

`--board` brings the core of its board the first time: `esp32:esp32` 3.3.12 (several GB installed) or `STMicroelectronics:stm32` 3.1.0 (about 360 MB downloaded).

`--build-only` compiles the program without a board, to check the tools first. On a Mac with Apple silicon, the Arduino tools need Rosetta 2; under Linux, opening the port needs the group `dialout`.

## Flashing it, Windows

`tests\arduino\flash.ps1 -Port COM3` builds and flashes the program with arduino-cli, kept with its `arduino:avr` core in `%LOCALAPPDATA%\serialcraft-arduino` (about 460 MB; `-Tools` for another folder). `-Board esp32` or `-Board nucleo_f401re` names another board than the Leonardo; its core must be in that folder. `-Keep <file.hex>` first reads the program a Leonardo holds, through its bootloader, to put it back later. It refuses a port whose USB vendor is not one of the board named.

### Setting up the tools

Once, by hand, in PowerShell. arduino-cli 1.6.1, whose SHA-256 must be `AF2575009A30A0E7963985322857C8EC2439F8ED026C06F293219EE314F99D87`:

```powershell
$tools = Join-Path $env:LOCALAPPDATA "serialcraft-arduino"
$name = "arduino-cli_1.6.1_Windows_64bit.zip"
$zip = Join-Path $tools "staging\$name"
New-Item -ItemType Directory -Force (Join-Path $tools "staging") | Out-Null
Invoke-WebRequest -UseBasicParsing "https://github.com/arduino/arduino-cli/releases/download/v1.6.1/$name" -OutFile $zip
(Get-FileHash $zip -Algorithm SHA256).Hash
Expand-Archive $zip (Join-Path $tools "bin")
```

Then its settings, which keep everything in that folder, and the core of the Leonardo, without its USB drivers:

```powershell
$root = $tools.Replace("\", "/")
$config = Join-Path $tools "arduino-cli.yaml"
$yaml = "directories:`n  data: `"$root/data`"`n  downloads: `"$root/staging`"`n  user: `"$root/user`"`n"
[IO.File]::WriteAllText($config, $yaml)
$cli = Join-Path $tools "bin\arduino-cli.exe"
& $cli --config-file $config core update-index
& $cli --config-file $config core install "arduino:avr@1.8.8" --skip-post-install
```

### Putting back what `-Keep` saved

The bootloader is started again: the Leonardo's port opened then closed at 1200 bauds. For 8 seconds, it answers on a port of its own (USB `2341:0036`, seen in the Device Manager), COM8 below. The file holds the whole memory, the bootloader included, which does not write over itself: only the program's part, the first 28,672 bytes, goes back. avrdude reads what it wrote again and compares it. The bootloader keeps the same port from one time to the next: when COM8 is not the right one, read it during those 8 seconds, then run the last three lines again.

```powershell
$kept = "C:\path\to\kept.hex"
$avrdude = (Get-ChildItem "$tools\data\packages\arduino\tools\avrdude" -Recurse -Filter avrdude.exe)[0].FullName
$conf = (Get-ChildItem "$tools\data\packages\arduino\tools\avrdude" -Recurse -Filter avrdude.conf)[0].FullName
$program = Join-Path $env:TEMP "program.hex"
Get-Content $kept | Where-Object { $_.Substring(7, 2) -ne "00" -or [Convert]::ToInt32($_.Substring(3, 4), 16) -lt 0x7000 } | Set-Content -Encoding ascii $program
$serial = New-Object System.IO.Ports.SerialPort "COM5", 1200
$serial.Open(); $serial.Close(); Start-Sleep -Seconds 2
& $avrdude -C $conf -p atmega32u4 -c avr109 -P COM8 -b 57600 -U "flash:w:${program}:i"
```
