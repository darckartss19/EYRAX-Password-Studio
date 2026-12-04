$ErrorActionPreference = 'Stop'
$testRoot = Join-Path ([IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../../../../work'))) ('prepare-host-test-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $testRoot | Out-Null
$script:calls = @()
function global:cargo {
    $script:calls += ,@($args)
    $global:LASTEXITCODE = 0
    if ($args[0] -eq 'metadata') {
        @{target_directory=(Join-Path $testRoot 'ordinary-target')} | ConvertTo-Json -Compress
    } elseif ($args[0] -eq 'build') {
        if ($script:failBuild) { $global:LASTEXITCODE = 1; return }
        $index = [array]::IndexOf($args, '--target-dir')
        if ($index -lt 0) { throw 'FAIL: build must use an isolated target directory.' }
        $target = $args[$index + 1]
        if (Test-Path -LiteralPath (Join-Path $testRoot 'ordinary-target')) { throw 'FAIL: ordinary target touched.' }
        New-Item -ItemType Directory -Path (Join-Path $target 'debug') -Force | Out-Null
        [IO.File]::WriteAllText((Join-Path $target 'debug/eyrax-native-host.exe'), 'synthetic executable fixture')
    } else { throw 'Unexpected cargo command.' }
}
$previousId = $env:EYRAX_EXTENSION_ID
try {
    $env:EYRAX_EXTENSION_ID = 'prior-value'
    $destination = Join-Path $testRoot 'host'
    & (Join-Path $PSScriptRoot 'prepare-host.ps1') -ExtensionId ('a' * 32) -Destination $destination | Out-Null
    if ($env:EYRAX_EXTENSION_ID -ne 'prior-value') { throw 'FAIL: process environment changed.' }
    $manifest = Get-Content -LiteralPath (Join-Path $destination 'studio.eyrax.diagnostic.json') -Raw | ConvertFrom-Json
    if ($manifest.allowed_origins[0] -ne ('chrome-extension://' + ('a' * 32) + '/')) { throw 'FAIL: origin mismatch.' }
    if (!(Test-Path -LiteralPath $manifest.path -PathType Leaf)) { throw 'FAIL: missing prepared executable.' }
    $script:failBuild = $true
    $failedDestination = Join-Path $testRoot 'failed-host'
    $rejected = $false
    try {
        & (Join-Path $PSScriptRoot 'prepare-host.ps1') -ExtensionId ('b' * 32) -Destination $failedDestination | Out-Null
    } catch { $rejected = $true }
    if (!$rejected -or (Test-Path -LiteralPath $failedDestination)) { throw 'FAIL: failed build published a host.' }
    if ($env:EYRAX_EXTENSION_ID -ne 'prior-value') { throw 'FAIL: failed build changed environment.' }
    'PASS: isolated build, exact manifest, environment restored on success/failure, failed build not published. Cargo simulated; no registration performed.'
} finally {
    $env:EYRAX_EXTENSION_ID = $previousId
    Remove-Item Function:/cargo
}
