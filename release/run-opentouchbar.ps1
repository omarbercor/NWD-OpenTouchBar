$ErrorActionPreference = "Stop"
$ToolsDir = $PSScriptRoot
$RootDir = Split-Path $ToolsDir -Parent
$DaemonExe = Join-Path $RootDir "opentouchbar-daemon.exe"

Write-Host ""
Write-Host "=== NWD: OpenTouchBar v0.0.01-beta ===" -ForegroundColor Cyan

if (-not (Test-Path $DaemonExe)) {
    Write-Host "ERROR: No se encontro opentouchbar-daemon.exe en $RootDir" -ForegroundColor Red
    Read-Host "Presiona Enter para salir"
    exit 1
}

Get-Process -Name "opentouchbar-daemon", "phoenixdeck-daemon" -ErrorAction SilentlyContinue | ForEach-Object {
    Write-Host "[1/3] Deteniendo instancia previa ($($_.ProcessName))..." -ForegroundColor Yellow
    $_ | Stop-Process -Force
    Start-Sleep -Milliseconds 350
}

Write-Host "[2/3] Iniciando daemon de Windows en http://127.0.0.1:9120 ..." -ForegroundColor Cyan
$proc = Start-Process -FilePath $DaemonExe -ArgumentList "--show-token" -WorkingDirectory $RootDir -NoNewWindow -PassThru

$healthOk = $false
for ($i = 0; $i -lt 30; $i++) {
    if ($proc.HasExited) { break }
    try {
        $resp = Invoke-WebRequest -Uri "http://127.0.0.1:9120/api/v1/health" -UseBasicParsing -TimeoutSec 2
        if ($resp.StatusCode -eq 200) { $healthOk = $true; break }
    } catch {}
    Start-Sleep -Milliseconds 250
}

if (-not $healthOk) {
    Write-Host "ERROR: El daemon no respondio en http://127.0.0.1:9120 (codigo salida: $($proc.ExitCode))." -ForegroundColor Red
    if (-not $proc.HasExited) { $proc | Stop-Process -Force }
    Read-Host "Presiona Enter para salir"
    exit 1
}

$BundledAdb = Join-Path $ToolsDir "adb.exe"
$SdkAdb = Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools\adb.exe"
$Adb = if (Test-Path $BundledAdb) { $BundledAdb } elseif (Test-Path $SdkAdb) { $SdkAdb } else { (Get-Command adb -ErrorAction SilentlyContinue).Source }

if ($Adb) {
    $devLines = & $Adb devices | Select-String "\tdevice$"
    if ($devLines) {
        Write-Host "[3/3] Conectando tablet por USB (adb reverse tcp:9120)..." -ForegroundColor Cyan
        & $Adb reverse tcp:9120 tcp:9120 | Out-Null

        $TokenArg = $null
        $CfgPath = Join-Path $env:APPDATA "PhoenixDeck\config.json"
        if (Test-Path $CfgPath) {
            try {
                $cfg = Get-Content $CfgPath -Raw | ConvertFrom-Json
                if ($cfg.pairing_token) { $TokenArg = [string]$cfg.pairing_token }
            } catch {}
        }

        $Component = "com.nwd.opentouchbar/com.phoenixdeck.client.ui.MainActivity"
        if ($TokenArg) {
            & $Adb shell am start -n $Component --es token $TokenArg | Out-Null
        } else {
            & $Adb shell am start -n $Component | Out-Null
        }
        Write-Host "      Tablet lista y sincronizada!" -ForegroundColor Green
    } else {
        Write-Host "[3/3] Sin tablet USB detectada. Puedes abrir la app luego o usar Studio en PC." -ForegroundColor Yellow
    }
}

Write-Host ""
Write-Host "Abriendo OpenTouchBar Studio en tu navegador: http://127.0.0.1:9120" -ForegroundColor Green
Write-Host "Deja esta ventana abierta mientras uses OpenTouchBar (Ctrl+C para cerrar)." -ForegroundColor DarkGray
Write-Host ""
Start-Process "http://127.0.0.1:9120"

try {
    $proc.WaitForExit()
} finally {
    if ($proc -and -not $proc.HasExited) {
        $proc | Stop-Process -Force -ErrorAction SilentlyContinue
    }
}
