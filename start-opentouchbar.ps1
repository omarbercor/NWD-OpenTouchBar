param(
    [switch]$OpenStudio,
    [switch]$Rebuild,
    [switch]$NoTablet
)

$ErrorActionPreference = "Stop"
$Root = $PSScriptRoot
Set-Location $Root

$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $CargoBin) -and -not ($env:PATH -like "*$CargoBin*")) {
    $env:PATH = "$CargoBin;$env:PATH"
}

Write-Host ""
Write-Host "=== NWD: OpenTouchBar (No-Waste Devices) ===" -ForegroundColor Cyan

$running = Get-Process -Name "phoenixdeck-daemon" -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "[1/4] Deteniendo instancia previa del daemon..." -ForegroundColor Yellow
    $running | Stop-Process -Force
    Start-Sleep -Milliseconds 400
}

$StudioDist = Join-Path $Root "web-studio\dist\index.html"
if ($Rebuild -or -not (Test-Path $StudioDist)) {
    Write-Host "[2/4] Compilando OpenTouchBar Studio..." -ForegroundColor Yellow
    Push-Location (Join-Path $Root "web-studio")
    try {
        npm run build
        if ($LASTEXITCODE -ne 0) { throw "npm run build failed" }
    } finally {
        Pop-Location
    }
} else {
    Write-Host "[2/4] OpenTouchBar Studio listo (web-studio\dist)." -ForegroundColor Green
}

$ReleaseExe = Join-Path $Root "target\release\phoenixdeck-daemon.exe"
$DebugExe = Join-Path $Root "target\debug\phoenixdeck-daemon.exe"
if ($Rebuild -or (-not (Test-Path $ReleaseExe) -and -not (Test-Path $DebugExe))) {
    Write-Host "[3/4] Compilando daemon backend..." -ForegroundColor Yellow
    cargo build -p phoenixdeck-daemon
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
}
$DaemonExe = if (Test-Path $ReleaseExe) { $ReleaseExe } else { $DebugExe }
Write-Host "[3/4] Daemon binario: $DaemonExe" -ForegroundColor Green

if (-not $NoTablet) {
    $DefaultAdb = Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools\adb.exe"
    $Adb = if (Test-Path $DefaultAdb) { $DefaultAdb } else { (Get-Command adb -ErrorAction SilentlyContinue).Source }
    if ($Adb) {
        $devLines = & $Adb devices | Select-String "\tdevice$"
        if ($devLines) {
            Write-Host "[4/4] Configurando tablet Android por USB (adb reverse tcp:9120)..." -ForegroundColor Cyan
            & $Adb reverse tcp:9120 tcp:9120 | Out-Null

            $TokenArg = $null
            $CfgCandidates = @(
                (Join-Path $env:APPDATA "PhoenixDeck\config.json"),
                (Join-Path $Root "config.json")
            )
            foreach ($cfgPath in $CfgCandidates) {
                if (Test-Path $cfgPath) {
                    try {
                        $cfg = Get-Content $cfgPath -Raw | ConvertFrom-Json
                        if ($cfg.pairing_token) { $TokenArg = [string]$cfg.pairing_token; break }
                    } catch {}
                }
            }

            $Component = "com.nwd.opentouchbar/com.phoenixdeck.client.ui.MainActivity"
            if ($TokenArg) {
                & $Adb shell am start -n $Component --es token $TokenArg | Out-Null
            } else {
                & $Adb shell am start -n $Component | Out-Null
            }
            Write-Host "      NWD: OpenTouchBar listo en la tablet." -ForegroundColor Green
        } else {
            Write-Host "[4/4] Sin tablet USB detectada (adb devices vacio). Continuando solo con PC..." -ForegroundColor DarkYellow
        }
    } else {
        Write-Host "[4/4] adb.exe no encontrado; omitiendo arranque automatico de tablet." -ForegroundColor DarkYellow
    }
}

Write-Host ""
Write-Host "OpenTouchBar Studio: http://127.0.0.1:9120" -ForegroundColor Green
Write-Host "Presiona Ctrl+C para detener NWD: OpenTouchBar." -ForegroundColor DarkGray
Write-Host ""

if ($OpenStudio) {
    Start-Process "http://127.0.0.1:9120"
}

& $DaemonExe --show-token
