param(
    [Parameter(Mandatory)][string]$WorkDirectory,
    [Parameter(Mandatory)][string]$Archive,
    [switch]$ExperimentalGnu
)
$ErrorActionPreference='Stop'
$workRoot=(Resolve-Path -LiteralPath $WorkDirectory).Path
$archivePath=[IO.Path]::GetFullPath($Archive)
if (Test-Path -LiteralPath $archivePath) {throw 'El ZIP ya existe. Elige una ruta nueva.'}
$manifest=Join-Path $PSScriptRoot 'src-tauri/Cargo.toml'
$target=if ($ExperimentalGnu) {'x86_64-pc-windows-gnu'} else {'x86_64-pc-windows-msvc'}
$previousTarget=$env:CARGO_TARGET_DIR
try {
    $env:CARGO_TARGET_DIR=Join-Path $workRoot 'target-tauri-package'
    $specFile=$null
    if ($ExperimentalGnu) {
        $specs=(& gcc -dumpspecs|Out-String)
        if ($LASTEXITCODE) {throw 'No se pudieron consultar las reglas del enlazador GNU.'}
        if ($specs.Contains('default-manifest.o')) {
            $endfile=[regex]::Match($specs,'(?ms)^\*endfile:\r?\n(?<rule>.*?)(?:\r?\n){2}')
            $defaultManifest='%{!shared:%:if-exists(default-manifest.o%s)}'
            if (!$endfile.Success -or !$endfile.Groups['rule'].Value.Contains($defaultManifest)) {
                throw 'La regla GNU del manifiesto cambió; revísala antes de empaquetar.'
            }
            # Keep EYRAX's explicit manifest instead of linking two resource-ID 1 manifests.
            $rule=$endfile.Groups['rule'].Value.Replace($defaultManifest,'')
            $specFile=Join-Path $workRoot ('tauri-manifest-'+[guid]::NewGuid()+'.specs')
            "*endfile:`n$rule`n"|Set-Content -LiteralPath $specFile -Encoding ascii
        }
    }
    if ($specFile) {
        & cargo rustc --locked --manifest-path $manifest --target $target --bin eyrax-studio-tauri -- -C "link-arg=-specs=$specFile"
    } else {
        & cargo build --locked --manifest-path $manifest --target $target
    }
    if ($LASTEXITCODE) {throw 'No se pudo compilar Tauri; revisa las herramientas C++, SDK y Rust del destino elegido.'}
    $executable=Join-Path $env:CARGO_TARGET_DIR "$target/debug/eyrax-studio-tauri.exe"
    & (Join-Path $PSScriptRoot 'verify-windows-manifest.ps1') -Executable $executable
    $stage=Join-Path $workRoot ('tauri-package-'+[guid]::NewGuid())
    New-Item -ItemType Directory -Path $stage | Out-Null
    Copy-Item -LiteralPath $executable -Destination (Join-Path $stage 'EYRAX-Tauri.exe')
    $loader=Join-Path $env:CARGO_TARGET_DIR "$target/debug/WebView2Loader.dll"
    if (Test-Path -LiteralPath $loader) {Copy-Item -LiteralPath $loader -Destination $stage}
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'README.md') -Destination $stage
    Compress-Archive -Path (Join-Path $stage '*') -DestinationPath $archivePath
    Get-FileHash -LiteralPath $archivePath -Algorithm SHA256
} finally { $env:CARGO_TARGET_DIR=$previousTarget }
