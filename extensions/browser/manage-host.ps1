param(
    [Parameter(Mandatory)][ValidateSet('Install','Remove')][string]$Action,
    [Parameter(Mandatory)][string]$Manifest,
    [ValidatePattern('^[a-p]{32}$')][string]$ExtensionId,
    [ValidatePattern('^[0-9a-fA-F]{64}$')][string]$ExpectedSha256
)
$ErrorActionPreference = 'Stop'
$keyPath = 'Software\Google\Chrome\NativeMessagingHosts\studio.eyrax.diagnostic'
$manifestPath = [IO.Path]::GetFullPath($Manifest)
if ($manifestPath.StartsWith('\\')) { throw 'Se requiere una ruta local.' }
$receiptPath = Join-Path ([IO.Path]::GetDirectoryName($manifestPath)) 'eyrax-registration.json'
$views = @([Microsoft.Win32.RegistryView]::Registry32, [Microsoft.Win32.RegistryView]::Registry64)

function Read-Registration($Hive, $View) {
    $root = [Microsoft.Win32.RegistryKey]::OpenBaseKey($Hive, $View)
    try {
        $key = $root.OpenSubKey($keyPath)
        if ($null -eq $key) { return $null }
        try {
            return @{ Value=$key.GetValue('', $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames); Values=$key.ValueCount; Children=$key.SubKeyCount }
        } finally { $key.Dispose() }
    } finally { $root.Dispose() }
}

if ($Action -eq 'Install') {
    if (!$ExtensionId -or !$ExpectedSha256) { throw 'Indica el ID exacto y el SHA256 de la compilación.' }
    $receiptMode = [IO.FileMode]::CreateNew
    if (Test-Path -LiteralPath $receiptPath) {
        $previous = Get-Content -LiteralPath $receiptPath -Raw | ConvertFrom-Json
        if ($previous.version -ne 1 -or $previous.manifest -cne $manifestPath -or $previous.state -ne 'removed') {
            throw 'Ya existe un recibo; revisa o retira la instalación anterior.'
        }
        $receiptMode = [IO.FileMode]::Truncate
    }
    $data = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    $fields = @($data.PSObject.Properties.Name | Sort-Object)
    if (($fields -join ',') -ne 'allowed_origins,description,name,path,type' -or
        $data.name -isnot [string] -or $data.type -isnot [string] -or $data.path -isnot [string] -or
        $data.allowed_origins -isnot [array] -or
        $data.name -cne 'studio.eyrax.diagnostic' -or $data.type -cne 'stdio' -or
        $data.description -isnot [string] -or !$data.description -or $data.description.Length -gt 2048 -or
        @($data.allowed_origins).Count -ne 1 -or $data.allowed_origins[0] -cne "chrome-extension://$ExtensionId/") {
        throw 'El manifiesto no corresponde al host y origen esperados.'
    }
    $binary = Join-Path ([IO.Path]::GetDirectoryName($manifestPath)) 'eyrax-native-host.exe'
    if ($data.path -cne $binary -or (Get-FileHash -LiteralPath $binary -Algorithm SHA256).Hash -ine $ExpectedSha256) {
        throw 'El ejecutable no coincide con la ruta y huella esperadas.'
    }
    foreach ($hive in @([Microsoft.Win32.RegistryHive]::CurrentUser, [Microsoft.Win32.RegistryHive]::LocalMachine)) {
        foreach ($view in $views) {
            if ($null -ne (Read-Registration $hive $view)) { throw 'Ya existe un conector registrado; no se reemplazará.' }
        }
    }
    $receipt = @{ version=1; manifest=$manifestPath; sha256=$ExpectedSha256; extensionId=$ExtensionId; state='preparing' }
    $bytes = [Text.UTF8Encoding]::new($false).GetBytes(($receipt | ConvertTo-Json))
    $stream = [IO.File]::Open($receiptPath, $receiptMode, [IO.FileAccess]::Write, [IO.FileShare]::None)
    try { $stream.Write($bytes,0,$bytes.Length) } finally { $stream.Dispose() }
    $root = [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser, $views[0])
    try {
        $key = $root.CreateSubKey($keyPath)
        try {
            if ($key.ValueCount -ne 0 -or $key.SubKeyCount -ne 0) { throw 'El registro cambió durante la instalación; se conserva.' }
            $key.SetValue('', $manifestPath, [Microsoft.Win32.RegistryValueKind]::String)
        } finally { $key.Dispose() }
    } finally { $root.Dispose() }
    $receipt.state = 'active'
    [IO.File]::WriteAllText($receiptPath, ($receipt | ConvertTo-Json), [Text.UTF8Encoding]::new($false))
    'Conector registrado para el usuario actual. No se ha abierto ninguna bóveda.'
} else {
    $receipt = Get-Content -LiteralPath $receiptPath -Raw | ConvertFrom-Json
    if ($receipt.version -ne 1 -or $receipt.manifest -cne $manifestPath -or $receipt.state -notin @('preparing','active','removed')) {
        throw 'El recibo no corresponde a esta instalación.'
    }
    # Validate all views before deleting any; never remove extra values or children.
    foreach ($view in $views) {
        $current = Read-Registration ([Microsoft.Win32.RegistryHive]::CurrentUser) $view
        if ($null -ne $current -and !(($current.Children -eq 0) -and
            (($current.Values -eq 1 -and $current.Value -ceq $manifestPath) -or
             ($receipt.state -eq 'preparing' -and $current.Values -eq 0)))) {
            throw 'La configuración cambió; no se borrará.'
        }
    }
    foreach ($view in $views) {
        if ($null -eq (Read-Registration ([Microsoft.Win32.RegistryHive]::CurrentUser) $view)) { continue }
        $root = [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser, $view)
        try { $root.DeleteSubKey($keyPath, $false) } finally { $root.Dispose() }
    }
    $receipt.state = 'removed'
    [IO.File]::WriteAllText($receiptPath, ($receipt | ConvertTo-Json), [Text.UTF8Encoding]::new($false))
    'Conector retirado. Los archivos y las bóvedas se conservan.'
}
