param(
    [switch]$SkipAndroidTests,
    [string]$Version = "v0.0.01-beta"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path $PSScriptRoot -Parent
Set-Location $Root

$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if ((Test-Path $CargoBin) -and -not ($env:PATH -like "*$CargoBin*")) {
    $env:PATH = "$CargoBin;$env:PATH"
}

if (-not $env:JAVA_HOME -or -not (Test-Path (Join-Path $env:JAVA_HOME "bin\java.exe"))) {
    $JdkCandidate = Get-ChildItem "C:\Program Files\Eclipse Adoptium\jdk-17*" -Directory -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($JdkCandidate) {
        $env:JAVA_HOME = $JdkCandidate.FullName
    }
}

Write-Host ""
Write-Host "=== Empaquetando NWD: OpenTouchBar $Version ===" -ForegroundColor Cyan

Write-Host "[1/5] Compilando OpenTouchBar Studio (npm run build)..." -ForegroundColor Yellow
Push-Location (Join-Path $Root "web-studio")
try {
    npm run build
    if ($LASTEXITCODE -ne 0) { throw "npm run build failed" }
} finally {
    Pop-Location
}

Write-Host "[2/5] Compilando daemon Windows en modo Release..." -ForegroundColor Yellow
cargo build -p phoenixdeck-daemon --release
if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }

Write-Host "[3/5] Compilando APK Android..." -ForegroundColor Yellow
Push-Location (Join-Path $Root "android-client")
try {
    if (-not $SkipAndroidTests) {
        .\gradlew.bat testDebugUnitTest :app:assembleDebug
    } else {
        .\gradlew.bat :app:assembleDebug
    }
    if ($LASTEXITCODE -ne 0) {
        .\gradlew.bat --stop | Out-Null
        $AppBuild = Join-Path (Get-Location) "app\build"
        if (Test-Path $AppBuild) { Remove-Item -Recurse -Force $AppBuild }
        .\gradlew.bat :app:assembleDebug
        if ($LASTEXITCODE -ne 0) { throw "Gradle :app:assembleDebug failed" }
    }
} finally {
    Pop-Location
}

$PackageName = "NWD-OpenTouchBar-$Version"
$DistRoot = Join-Path $Root "dist"
$PkgDir = Join-Path $DistRoot $PackageName
$ZipPath = Join-Path $DistRoot "$PackageName-win64.zip"

Write-Host "[4/5] Ensamblando paquete portable en $PkgDir ..." -ForegroundColor Yellow
Get-Process -Name "adb", "NWD-OpenTouchBar" -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($DistRoot, [System.StringComparison]::OrdinalIgnoreCase) } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 250
if (Test-Path $PkgDir) { Remove-Item -Recurse -Force $PkgDir }
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
New-Item -ItemType Directory -Path $PkgDir | Out-Null
foreach ($sub in @("studio", "profiles", "android", "docs", "tools")) {
    New-Item -ItemType Directory -Path (Join-Path $PkgDir $sub) | Out-Null
}

Copy-Item (Join-Path $Root "target\release\phoenixdeck-daemon.exe") (Join-Path $PkgDir "NWD-OpenTouchBar.exe")
Copy-Item (Join-Path $Root "web-studio\dist\*") (Join-Path $PkgDir "studio") -Recurse
Copy-Item (Join-Path $Root "release\starter-profiles\*.json") (Join-Path $PkgDir "profiles")
Copy-Item (Join-Path $Root "android-client\app\build\outputs\apk\debug\app-debug.apk") (Join-Path $PkgDir "android\$PackageName.apk")

foreach ($doc in @("ai_profilebuilder.md", "PROFILE_SCHEMA.md", "ACTIONS_JSON_GUIDE.md")) {
    Copy-Item (Join-Path $Root "docs\$doc") (Join-Path $PkgDir "docs\$doc")
}

Copy-Item (Join-Path $Root "release\LEEME.txt") (Join-Path $PkgDir "LEEME.txt")
Copy-Item (Join-Path $Root "LICENSE") (Join-Path $PkgDir "LICENSE")

$SdkPlatformTools = Join-Path $env:LOCALAPPDATA "Android\Sdk\platform-tools"
foreach ($adbFile in @("adb.exe", "AdbWinApi.dll", "AdbWinUsbApi.dll")) {
    $src = Join-Path $SdkPlatformTools $adbFile
    if (-not (Test-Path $src)) { throw "Falta herramienta ADB requerida: $src" }
    Copy-Item $src (Join-Path $PkgDir "tools\$adbFile")
}

Write-Host "[5/5] Comprimiendo $ZipPath ..." -ForegroundColor Yellow
Compress-Archive -Path $PkgDir -DestinationPath $ZipPath -CompressionLevel Optimal

Write-Host ""
Write-Host "Paquete listo!" -ForegroundColor Green
Write-Host "Carpeta portable : $PkgDir"
Write-Host "Archivo ZIP      : $ZipPath"
