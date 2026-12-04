param([Parameter(Mandatory)][string]$Manifest, [Parameter(Mandatory)][string]$ExpectedSha256)
$ErrorActionPreference = 'Stop'
$manager = Join-Path $PSScriptRoot 'manage-host.ps1'
$manifestPath = [IO.Path]::GetFullPath($Manifest)
$id = ((Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json).allowed_origins[0] -split '/')[2]
$receipt = Join-Path ([IO.Path]::GetDirectoryName($manifestPath)) 'eyrax-registration.json'
if (Test-Path -LiteralPath $receipt) { throw 'Use a new prepared folder without a registration receipt.' }
$keyPath = 'Software\Google\Chrome\NativeMessagingHosts\studio.eyrax.diagnostic'
foreach ($hive in @([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryHive]::LocalMachine)) {
    foreach ($view in @([Microsoft.Win32.RegistryView]::Registry32,[Microsoft.Win32.RegistryView]::Registry64)) {
        $root=[Microsoft.Win32.RegistryKey]::OpenBaseKey($hive,$view)
        try { $key=$root.OpenSubKey($keyPath); if ($key) { $key.Dispose(); throw 'Existing registration; refusing test.' } } finally { $root.Dispose() }
    }
}
function Must-Reject([scriptblock]$Operation) {
    $rejected=$false
    try { & $Operation | Out-Null } catch { $rejected=$true }
    if (!$rejected) { throw 'Expected operation to reject.' }
}
Must-Reject { & $manager -Action Install -Manifest $manifestPath -ExtensionId $id -ExpectedSha256 ('0'*64) }
if (Test-Path -LiteralPath $receipt) { throw 'Wrong hash created a receipt.' }
$installed=$false
try {
    & $manager -Action Install -Manifest $manifestPath -ExtensionId $id -ExpectedSha256 $ExpectedSha256
    $installed=$true
    if ((Get-Content -LiteralPath $receipt -Raw | ConvertFrom-Json).state -ne 'active') { throw 'Installation not active.' }
    Must-Reject { & $manager -Action Install -Manifest $manifestPath -ExtensionId $id -ExpectedSha256 $ExpectedSha256 }
    $root=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryView]::Registry32)
    try {
        $key=$root.OpenSubKey($keyPath,$true)
        try { $key.SetValue('test-extra','preserve-me') } finally {$key.Dispose()}
        try {
            Must-Reject { & $manager -Action Remove -Manifest $manifestPath }
            $key=$root.OpenSubKey($keyPath)
            try { if ($key.GetValue('test-extra') -ne 'preserve-me') { throw 'Extra value was removed.' } } finally {$key.Dispose()}
        } finally {
            $key=$root.OpenSubKey($keyPath,$true)
            try { $key.DeleteValue('test-extra') } finally {$key.Dispose()}
        }
    } finally { $root.Dispose() }
} finally {
    if ($installed) { & $manager -Action Remove -Manifest $manifestPath }
}
& $manager -Action Remove -Manifest $manifestPath
if ((Get-Content -LiteralPath $receipt -Raw | ConvertFrom-Json).state -ne 'removed') { throw 'Removal receipt missing.' }
try {
    & $manager -Action Install -Manifest $manifestPath -ExtensionId $id -ExpectedSha256 $ExpectedSha256
} finally { & $manager -Action Remove -Manifest $manifestPath }
'PASS: wrong hash rejected; installation active; duplicate rejected; changed registration preserved; removal, repeated removal and reinstall passed.'
