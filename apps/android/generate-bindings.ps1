param([Parameter(Mandatory)][string]$WorkDirectory)
$ErrorActionPreference='Stop'
$workRoot=(Resolve-Path -LiteralPath $WorkDirectory).Path
$root=(Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$previousTarget=$env:CARGO_TARGET_DIR
try {
    $env:CARGO_TARGET_DIR=Join-Path $workRoot 'target'
    Push-Location $root
    try {
        & cargo build --locked -p eyrax-mobile --features bindgen --bin eyrax-mobile-bindgen
        if($LASTEXITCODE -ne 0){throw 'No se pudo compilar el generador.'}
        # The library used by applications excludes the optional generator feature.
        & cargo build --locked -p eyrax-mobile --lib
        if($LASTEXITCODE -ne 0){throw 'No se pudo compilar la biblioteca local.'}
        $generator=Join-Path $env:CARGO_TARGET_DIR 'debug/eyrax-mobile-bindgen.exe'
        $library=Join-Path $env:CARGO_TARGET_DIR 'debug/eyrax_mobile.dll'
        & $generator generate $library --language kotlin --metadata-no-deps --no-format --out-dir apps/android/generated
        if($LASTEXITCODE -ne 0){throw 'No se pudieron generar los enlaces Kotlin.'}
        Get-FileHash -LiteralPath (Join-Path $PSScriptRoot 'generated/studio/eyrax/core/eyrax_mobile.kt') -Algorithm SHA256
    } finally {Pop-Location}
} finally {$env:CARGO_TARGET_DIR=$previousTarget}
