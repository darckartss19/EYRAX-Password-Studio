param(
    [Parameter(Mandatory)][string]$ReferenceExecutable,
    [Parameter(Mandatory)][string]$InstalledExecutable
)
$ErrorActionPreference = 'Stop'
& (Join-Path $PSScriptRoot '../verify-nsis-payload.ps1') `
    -ReferenceExecutable $ReferenceExecutable `
    -InstalledExecutable $InstalledExecutable | ConvertTo-Json
