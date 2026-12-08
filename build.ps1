$ErrorActionPreference = "Stop"
$Root = $PSScriptRoot
$Cargo = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
if (-not (Test-Path -LiteralPath $Cargo)) { throw "Rust cargo was not found at $Cargo" }
$Target = "C:\t\capyos-500"
New-Item -ItemType Directory -Force -Path $Target | Out-Null
python (Join-Path $Root "tools\mkres.py") (Join-Path $Root "nb-port\res\res.o") CapyOS CapyOS.exe 5.0.0.0
$env:CARGO_TARGET_DIR = $Target
& $Cargo build --manifest-path (Join-Path $Root "nb-port\Cargo.toml") --release
if ($LASTEXITCODE -ne 0) { throw "CapyOS build failed with exit code $LASTEXITCODE" }
$Dist = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $Dist | Out-Null
Copy-Item -LiteralPath (Join-Path $Target "release\CapyOS.exe") -Destination (Join-Path $Dist "CapyOS-5.0.0.0.exe") -Force
python (Join-Path $Root "tools\publish.py") 5.0.0.0