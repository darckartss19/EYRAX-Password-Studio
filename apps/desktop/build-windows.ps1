param(
    [Parameter(Mandatory)][string]$WorkDirectory,
    [Parameter(Mandatory)][string]$Archive,
    [switch]$Optimized
)

$ErrorActionPreference = 'Stop'
$work = (Resolve-Path -LiteralPath $WorkDirectory).Path
$project = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '../..')).Path
$archivePath = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Archive)
if ([IO.Path]::GetExtension($archivePath) -ne '.zip' -or (Test-Path -LiteralPath $archivePath)) {
    throw 'Indica un archivo ZIP nuevo.'
}

$target = Join-Path $work 'target-windows-desktop'
$stage = New-Item -ItemType Directory (Join-Path $work ('desktop-' + [guid]::NewGuid()))
$compiler = Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319/csc.exe'
$compilerOption = if ($Optimized) { '/optimize+' } else { '/optimize-' }
& $compiler /nologo /warnaserror /reference:System.Web.Extensions.dll /target:winexe /platform:x64 $compilerOption `
    "/out:$($stage.FullName)\EYRAX-Studio.exe" `
    (Join-Path $PSScriptRoot 'EyraxWindow.cs') (Join-Path $PSScriptRoot 'EyraxWindow.Sync.cs')
if ($LASTEXITCODE) { throw "Falló la compilación de la ventana ($LASTEXITCODE)." }

$binaries = [ordered]@{
    'eyrax-local' = 'eyrax-local-windows-x64.exe'
    'eyrax-recovery' = 'eyrax-recovery-windows-x64.exe'
    'eyrax-sync' = 'eyrax-sync.exe'
    'eyrax-share' = 'eyrax-share.exe'
    'eyrax-import' = 'eyrax-import.exe'
}
$rustTarget = 'x86_64-pc-windows-gnu'
$cargoArguments = @('build', '--locked', '--no-default-features', '--manifest-path',
    (Join-Path $project 'Cargo.toml'), '--target-dir', $target, '--target', $rustTarget)
$profile = 'debug'
if ($Optimized) {
    $cargoArguments += '--release'
    $profile = 'release'
}
foreach ($name in $binaries.Keys) { $cargoArguments += @('--bin', $name) }
& cargo @cargoArguments
if ($LASTEXITCODE) { throw "Falló la compilación de Rust ($LASTEXITCODE)." }
foreach ($name in $binaries.Keys) {
    Copy-Item -LiteralPath (Join-Path $target "$rustTarget/$profile/$name.exe") -Destination (Join-Path $stage.FullName $binaries[$name])
}

$files = Get-ChildItem -LiteralPath $stage.FullName -File
Compress-Archive -LiteralPath $files.FullName -DestinationPath $archivePath
Get-FileHash -LiteralPath $archivePath
