param(
    [Parameter(Mandatory)][ValidatePattern('^[a-p]{32}$')][string]$ExtensionId,
    [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$destinationPath = [IO.Path]::GetFullPath($Destination)
if (Test-Path -LiteralPath $destinationPath) { throw 'El destino debe ser una carpeta nueva.' }
$oldId = [Environment]::GetEnvironmentVariable('EYRAX_EXTENSION_ID', 'Process')
try {
    $env:EYRAX_EXTENSION_ID = $ExtensionId
    $metadataText = & cargo metadata --locked --no-deps --format-version 1 --manifest-path (Join-Path $root 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo localizar el destino Cargo.' }
    $metadata = $metadataText | ConvertFrom-Json
    # Keep the origin-authorized artifact separate from the default-deny build.
    $isolatedTarget = Join-Path $metadata.target_directory "extension-hosts/$ExtensionId"
    & cargo build --locked --manifest-path (Join-Path $root 'Cargo.toml') --target-dir $isolatedTarget -p eyrax-desktop-session --bin eyrax-native-host
    if ($LASTEXITCODE -ne 0) { throw 'No se pudo compilar el host.' }
    $binary = Join-Path $isolatedTarget 'debug/eyrax-native-host.exe'
    if (!(Test-Path -LiteralPath $binary -PathType Leaf)) { throw 'No se encontró el ejecutable Windows.' }
    New-Item -ItemType Directory -Path $destinationPath | Out-Null
    $hostPath = Join-Path $destinationPath 'eyrax-native-host.exe'
    Copy-Item -LiteralPath $binary -Destination $hostPath
    $manifest = [ordered]@{
        name = 'studio.eyrax.diagnostic'
        description = 'EYRAX local bridge; owner approval required for credentials'
        path = $hostPath
        type = 'stdio'
        allowed_origins = @("chrome-extension://$ExtensionId/")
    }
    $manifestPath = Join-Path $destinationPath 'studio.eyrax.diagnostic.json'
    [IO.File]::WriteAllText($manifestPath, ($manifest | ConvertTo-Json -Depth 3), [Text.UTF8Encoding]::new($false))
    Get-FileHash -LiteralPath $hostPath -Algorithm SHA256
    Write-Output "Manifiesto preparado: $manifestPath"
    Write-Output 'No se ha modificado el registro ni conectado una bóveda.'
} finally {
    [Environment]::SetEnvironmentVariable('EYRAX_EXTENSION_ID', $oldId, 'Process')
}
