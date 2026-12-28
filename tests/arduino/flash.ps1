# Flashes SerialCraft's test program onto a board, an Arduino Leonardo unless another is named. Windows.
#
#   tests\arduino\flash.ps1 -Port COM10 -Keep <file.hex>         reads the program a Leonardo holds into a file
#   tests\arduino\flash.ps1 -Port COM10                          compiles and flashes serialcraft_test
#   tests\arduino\flash.ps1 -Port COM10 -Board esp32             the same on an ESP32 (esp32s3, esp32c3...)
#   tests\arduino\flash.ps1 -Port COM10 -Board nucleo_f401re     the same on a Nucleo, by the name printed on it
#
# Flashing erases the program the board holds. The port must carry a USB vendor of the board named:
# 2341 for the Leonardo, a USB bridge's or Espressif's for an ESP32, the ST-Link's for a Nucleo; any
# other is refused. The tools are arduino-cli's, in their folder of their own,
# %LOCALAPPDATA%\serialcraft-arduino: its program, the core of each board (flash.sh names their versions), its
# data, its downloads. This script installs none of them. The program is copied and compiled in a local temporary folder: Windows' tools
# take badly a path under \\wsl.localhost. ASCII only: Windows PowerShell 5 reads this file in the
# system's code page.

param(
    [Parameter(Mandatory = $true)][string]$Port,
    [string]$Board = "leonardo",
    [string]$Keep,
    [string]$Tools = (Join-Path $env:LOCALAPPDATA "serialcraft-arduino")
)

$ErrorActionPreference = "Stop"
$cli = Join-Path $Tools "bin\arduino-cli.exe"
$config = Join-Path $Tools "arduino-cli.yaml"
$packages = Join-Path $Tools "data\packages"
# The board's core, and the USB vendors its port may carry.
switch -Wildcard ($Board) {
    "leonardo" { $core = "arduino:avr"; $vendors = @("2341") }
    "esp32*" { $core = "esp32:esp32"; $vendors = @("10C4", "1A86", "0403", "303A") } # CP210x, CH34x, FTDI, Espressif
    "nucleo_*" { $core = "STMicroelectronics:stm32"; $vendors = @("0483") }
    default { throw "Unknown board '$Board': leonardo, esp32, esp32s3, esp32c3..., nucleo_f401re, nucleo_f411re..." }
}
if ($Keep -and $Board -ne "leonardo") { throw "-Keep reads a Leonardo only." }
$packager, $architecture = $core.Split(":")
$hardware = Join-Path $packages "$packager\hardware\$architecture"
if (-not (Test-Path $hardware)) { throw "No core $core in ${Tools}: install it there with arduino-cli first." }
$fqbn = "${core}:$($Board.ToLowerInvariant())"
if ($Board -like "nucleo_*") {
    # A part of a family, Nucleo_32, _64 or _144, read from the core; flashed through its ST-Link by
    # the OpenOCD of the core.
    $part = $Board.ToUpperInvariant()
    $line = Get-ChildItem $hardware -Recurse -Depth 1 -Filter "boards.txt" | Select-String -Pattern "^(Nucleo_\d+)\.menu\.pnum\.$part=" | Select-Object -First 1
    if ($null -eq $line) { throw "${part}: no such Nucleo in $core." }
    $fqbn = "${core}:$($line.Matches[0].Groups[1].Value):pnum=$part,upload_method=OpenOCDSTLink"
}
$work = Join-Path ([IO.Path]::GetTempPath()) "serialcraft-test"

# The USB identity of the device on a port, as "2341:8036", or nothing.
function Get-UsbId([string]$name) {
    foreach ($entity in Get-CimInstance Win32_PnPEntity) {
        if ($entity.Name -like "*($name)" -and $entity.PNPDeviceID -match 'VID_([0-9A-F]{4})&PID_([0-9A-F]{4})') {
            return "$($Matches[1]):$($Matches[2])"
        }
    }
    return $null
}

# A native program, its error output with the rest: Windows PowerShell 5 would take each of its
# lines for an error.
function Run([string]$program, [string[]]$arguments) {
    $line = '"' + $program + '" ' + (($arguments | ForEach-Object { '"' + $_ + '"' }) -join ' ')
    cmd /c "$line 2>&1" | ForEach-Object { Write-Host "  $_" }
    if ($LASTEXITCODE -ne 0) { throw "Failed ($LASTEXITCODE): $program" }
}

$usb = Get-UsbId $Port
if ($null -eq $usb -or $vendors -notcontains $usb.Split(":")[0]) { throw "$Port carries no $Board (USB '$usb'): refused." }
Write-Host "$Port : $Board, USB $usb"
New-Item -ItemType Directory -Force $work | Out-Null

if ($Keep) {
    # The Leonardo's bootloader starts when its port is opened at 1200 bauds and closed, on a port of
    # its own (USB 2341:0036), for 8 seconds.
    $serial = New-Object System.IO.Ports.SerialPort $Port, 1200
    $serial.Open()
    $serial.Close()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $boot = $null
    while ($null -eq $boot -and $clock.Elapsed.TotalSeconds -lt 10) {
        Start-Sleep -Milliseconds 200
        foreach ($entity in Get-CimInstance Win32_PnPEntity) {
            if ($entity.PNPDeviceID -match 'VID_2341&PID_0036' -and $entity.Name -match '\((COM\d+)\)') { $boot = $Matches[1] }
        }
    }
    if ($null -eq $boot) { throw "No bootloader port within 10 s." }
    Write-Host "bootloader on $boot"
    $avrdude = Get-ChildItem (Join-Path $packages "arduino\tools\avrdude") -Recurse -Filter "avrdude.exe" | Select-Object -First 1
    $conf = Get-ChildItem (Join-Path $packages "arduino\tools\avrdude") -Recurse -Filter "avrdude.conf" | Select-Object -First 1
    $local = Join-Path $work "kept.hex"
    Remove-Item $local -ErrorAction SilentlyContinue
    Run $avrdude.FullName @("-C", $conf.FullName, "-p", "atmega32u4", "-c", "avr109", "-P", $boot, "-b", "57600", "-D", "-U", "flash:r:${local}:i")
    Copy-Item $local $Keep -Force
    Write-Host ("kept: {0} ({1} bytes)" -f $Keep, (Get-Item $Keep).Length)
    return
}

$sketch = Join-Path $work "serialcraft_test"
$build = Join-Path $work "build"
New-Item -ItemType Directory -Force $sketch | Out-Null
Copy-Item (Join-Path $PSScriptRoot "serialcraft_test\*") $sketch -Force
Run $cli @("--config-file", $config, "compile", "--fqbn", $fqbn, "--build-path", $build, $sketch)
Run $cli @("--config-file", $config, "upload", "-p", $Port, "--fqbn", $fqbn, "--input-dir", $build, $sketch)
Write-Host "serialcraft_test flashed on $Port ($Board)"
