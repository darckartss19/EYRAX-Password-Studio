param(
    [Parameter(Mandatory)][string]$Distribution,
    [Parameter(Mandatory)][string]$WorkDirectory,
    [Parameter(Mandatory)][string]$BackupDirectory
)

$ErrorActionPreference = 'Stop'
$distributionPath = (Resolve-Path -LiteralPath $Distribution).Path
$workPath = (Resolve-Path -LiteralPath $WorkDirectory).Path
$backupPath = (Resolve-Path -LiteralPath $BackupDirectory).Path
$local = Join-Path $distributionPath 'eyrax-local-windows-x64.exe'
$recovery = Join-Path $distributionPath 'eyrax-recovery-windows-x64.exe'
$id = [guid]::NewGuid().ToString('N')
$source = Join-Path $workPath "origen-$id.eyrax"
$restored = Join-Path $workPath "restaurada-$id.eyrax"
$backup = Join-Path $backupPath "respaldo-$id.eyrax"
$originalPhrase = 'Frase maestra ficticia del origen'
$recoveryPhrase = 'Frase ficticia para el respaldo portatil'
$restoredPhrase = 'Frase maestra ficticia del destino'

@($originalPhrase, 'nueva', 'guardar') | & $local --privada $source | Out-Null
if ($LASTEXITCODE -or !(Test-Path -LiteralPath $source)) { throw 'No se guardó la bóveda ficticia.' }
$sourceHash = (Get-FileHash -LiteralPath $source).Hash
@($recoveryPhrase, $originalPhrase) | & $recovery respaldar-privada $source $backup | Out-Null
if ($LASTEXITCODE -or !(Test-Path -LiteralPath $backup)) { throw 'No se creó el respaldo cifrado.' }
$backupHash = (Get-FileHash -LiteralPath $backup).Hash
$recoveryPhrase | & $recovery verificar $backup | Out-Null
if ($LASTEXITCODE) { throw 'El respaldo no se pudo autenticar.' }
@($recoveryPhrase, $restoredPhrase) | & $recovery restaurar-privada $backup $restored | Out-Null
if ($LASTEXITCODE) { throw 'No se pudo restaurar el respaldo.' }
$rows = @($restoredPhrase, 'lista', 'salir') | & $local --privada $restored "$restored.unused"
if ($LASTEXITCODE -or !($rows -match '^Revisión 1$') -or @($rows -match '^1: ').Count -ne 1) {
    throw 'La bóveda restaurada no contiene la entrada y la revisión esperadas.'
}
if ((Get-FileHash -LiteralPath $source).Hash -ne $sourceHash -or
    (Get-FileHash -LiteralPath $backup).Hash -ne $backupHash) {
    throw 'Cambió el origen o el respaldo durante el recorrido.'
}

[PSCustomObject]@{
    Result = 'PASS'
    Backup = $backup
    Restored = $restored
    Revision = 1
}
