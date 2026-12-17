$ErrorActionPreference = "Stop"
$ToolsDir = $PSScriptRoot
$RootDir = Split-Path $ToolsDir -Parent
$ApkPath = Join-Path $RootDir "android\NWD-OpenTouchBar-v0.0.01-beta.apk"

$BundledAdb = Join-Path $ToolsDir "adb.exe"
$SdkAdb = Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools\adb.exe"
$Adb = if (Test-Path $BundledAdb) { $BundledAdb } elseif (Test-Path $SdkAdb) { $SdkAdb } else { (Get-Command adb -ErrorAction SilentlyContinue).Source }

Write-Host ""
Write-Host "=== NWD: OpenTouchBar v0.0.01-beta — Instalador Android ===" -ForegroundColor Cyan

if (-not (Test-Path $ApkPath)) {
    Write-Host "ERROR: No se encontro el APK en $ApkPath" -ForegroundColor Red
    Read-Host "Presiona Enter para salir"
    exit 1
}

if (-not $Adb) {
    Write-Host "No se encontro adb.exe en tools\ ni en el sistema." -ForegroundColor Yellow
    Write-Host "Alternativa manual: copia $ApkPath a tu tablet e instalalo tocando el archivo." -ForegroundColor White
    Read-Host "Presiona Enter para salir"
    exit 1
}

Write-Host "Buscando tablet Android por USB..." -ForegroundColor Gray
$devOutput = & $Adb devices
$ready = $devOutput | Select-String "\tdevice$"
$unauth = $devOutput | Select-String "\tunauthorized$"

if ($unauth) {
    Write-Host "La tablet aparece como 'unauthorized'." -ForegroundColor Yellow
    Write-Host "Desbloquea la pantalla de tu tablet, acepta 'Permitir depuracion USB' y vuelve a ejecutar este paso." -ForegroundColor White
    Read-Host "Presiona Enter para salir"
    exit 1
}

if (-not $ready) {
    Write-Host "No se detecto ninguna tablet conectada con Depuracion USB activa." -ForegroundColor Yellow
    Write-Host "1) Usa un cable USB de datos (no solo carga)." -ForegroundColor White
    Write-Host "2) En Android ve a Ajustes > Acerca de > toca 7 veces 'Numero de compilacion' > Opciones de desarrollador > activa 'Depuracion USB'." -ForegroundColor White
    Write-Host "3) Alternativa: copia android\NWD-OpenTouchBar-v0.0.01-beta.apk directo a la tablet e instalalo manualmente." -ForegroundColor White
    Read-Host "Presiona Enter para salir"
    exit 1
}

Write-Host "Instalando $ApkPath ..." -ForegroundColor Cyan
& $Adb install -r $ApkPath
if ($LASTEXITCODE -ne 0) {
    Write-Host "No se pudo instalar por ADB. Intenta copiar el APK a tu tablet e instalarlo manualmente." -ForegroundColor Red
    Read-Host "Presiona Enter para salir"
    exit 1
}

Write-Host ""
Write-Host "Instalacion completada! Ahora ejecuta '2-Iniciar-OpenTouchBar.cmd'." -ForegroundColor Green
Read-Host "Presiona Enter para continuar"
