# Builds SerialCraft in release and copies it into build\ as serialcraft.exe. The Linux and macOS counterpart is build.sh.
#
#   .\build.ps1             build
#   .\build.ps1 -Run        then start it
#   .\build.ps1 -Install    then install it for this user: %LOCALAPPDATA%\Programs\SerialCraft\serialcraft.exe, and the
#                           SerialCraft shortcut of the Start menu
#   .\build.ps1 -Uninstall  take those away again (nothing is built)
#
# The icon is in serialcraft.exe, but the Explorer does not draw the big icon of a program that lies on
# \\wsl.localhost: installed on a local disk, SerialCraft shows its logo in the Start menu, the search, the
# taskbar and the Explorer.
#
# Cargo's target directory stays on the Windows side, in %LOCALAPPDATA%\serialcraft\target:
# compiling inside the WSL share is much slower. ASCII only: Windows PowerShell 5 reads this file in
# the system's code page.

param([switch]$Run, [switch]$Install, [switch]$Uninstall)

$ErrorActionPreference = "Stop"
$installed = Join-Path $env:LOCALAPPDATA "Programs\SerialCraft"
$shortcut = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\SerialCraft.lnk"

function Assert-Closed {
    if (Get-Process -Name "serialcraft" -ErrorAction SilentlyContinue) { Write-Error "SerialCraft is open: close it, then run the script again." }
}

if ($Uninstall) {
    Assert-Closed
    Remove-Item $shortcut -ErrorAction SilentlyContinue
    if (Test-Path $installed) { Remove-Item -Recurse $installed }
    Write-Host "SerialCraft removed from $installed and from the Start menu"
    exit 0
}

$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
$env:CARGO_TARGET_DIR = Join-Path $env:LOCALAPPDATA "serialcraft\target"

cargo build --release --manifest-path (Join-Path $PSScriptRoot "Cargo.toml")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$out = Join-Path $PSScriptRoot "build"
New-Item -ItemType Directory -Force $out | Out-Null
Assert-Closed
$exe = Join-Path $out "serialcraft.exe"
Copy-Item (Join-Path $env:CARGO_TARGET_DIR "release\serialcraft.exe") $exe -Force
Write-Host "-> $exe"

if ($Install) {
    # What an installation under a former name left, RSC (0.2.1 and earlier) then zetaSerial: its
    # program and its shortcut. Its settings, elsewhere, are kept.
    foreach ($name in "RSC", "zetaSerial") {
        $former = Join-Path $env:LOCALAPPDATA "Programs\$name"
        $program = Join-Path $former "$name.exe"
        if (Test-Path $program) {
            if (Get-Process -Name $name -ErrorAction SilentlyContinue) { Write-Error "$name, the former name, is open: close it, then run the script again." }
            Remove-Item $program
            if (-not (Get-ChildItem -Force $former)) { Remove-Item $former }
            Remove-Item (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$name.lnk") -ErrorAction SilentlyContinue
            Write-Host "$name, its former name, removed; its settings are kept."
        }
    }
    New-Item -ItemType Directory -Force $installed | Out-Null
    $exe = Join-Path $installed "serialcraft.exe"
    Copy-Item (Join-Path $env:CARGO_TARGET_DIR "release\serialcraft.exe") $exe -Force
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    $link.TargetPath = $exe
    $link.WorkingDirectory = $installed
    $link.IconLocation = "$exe,0"
    $link.Description = "SerialCraft, serial console"
    $link.Save()
    Write-Host "-> $exe"
    Write-Host "-> $shortcut"
}

if ($Run) {
    Start-Process $exe
}
