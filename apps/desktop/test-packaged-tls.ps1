$ErrorActionPreference = 'Stop'
foreach ($name in 'EYRAX_DESKTOP_TEST_DIR', 'EYRAX_SYNC_ORIGIN', 'EYRAX_SYNC_TEST_CERT', 'EYRAX_SYNC_MANAGER') {
    if (![Environment]::GetEnvironmentVariable($name)) { throw "Falta $name. Usa el servidor local de pruebas." }
}
$sync = Join-Path $env:EYRAX_DESKTOP_TEST_DIR 'eyrax-sync.exe'
$env:EYRAX_SYNC_MANAGER | & $sync autorizar $env:EYRAX_SYNC_ORIGIN '00000000-0000-4000-8000-000000000010'
if ($LASTEXITCODE -ne 12) {
    throw "El auxiliar del ZIP debía rechazar la conexión al certificado de prueba. Código: $LASTEXITCODE."
}
'PASS: el auxiliar distribuido rechaza el certificado TLS de prueba.'
