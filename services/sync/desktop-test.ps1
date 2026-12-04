$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
$dist = $env:EYRAX_DESKTOP_TEST_DIR
$work = Join-Path (Split-Path $dist) ('desktop-run-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
$type = [Reflection.Assembly]::LoadFrom((Join-Path $dist 'EYRAX-Studio.exe')).GetType('EyraxWindow')
$flags = [Reflection.BindingFlags]'Instance,NonPublic'
$engine = Join-Path $dist 'eyrax-local-windows-x64.exe'
$sync = Join-Path $dist 'eyrax-sync.exe'
$newDevice = '00000000-0000-4000-8000-000000000010'
$env:EYRAX_SYNC_SENDER | & $sync autorizar $env:EYRAX_SYNC_ORIGIN $newDevice
if ($LASTEXITCODE -ne 11) { throw 'El token ordinario debía ser rechazado.' }
$env:EYRAX_SYNC_MANAGER | & $sync autorizar $env:EYRAX_SYNC_ORIGIN $newDevice
if ($LASTEXITCODE) { throw 'El token administrativo debía autorizar el dispositivo.' }
$env:EYRAX_SYNC_MANAGER | & $sync revocar $env:EYRAX_SYNC_ORIGIN $newDevice
if ($LASTEXITCODE) { throw 'El token administrativo debía revocar el dispositivo.' }
$env:EYRAX_SYNC_MANAGER | & $sync autorizar $env:EYRAX_SYNC_ORIGIN $newDevice
if ($LASTEXITCODE -ne 10) { throw 'Un dispositivo revocado no debe reutilizarse.' }
'PASS: alta y revocación desde el auxiliar Rust por HTTPS.'
$senderPath = Join-Path $work 'sender.eyrax'
$receiverPath = Join-Path $work 'receiver.eyrax'
@('nueva','guardar') | & $engine $senderPath | Out-Null
if ($LASTEXITCODE) { throw 'No se pudo crear la bóveda emisora.' }
$receiverMaster = 'Frase maestra distinta para receptor ficticio'
@($receiverMaster, 'guardar') | & $engine --privada $receiverPath | Out-Null
if ($LASTEXITCODE) { throw 'No se pudo crear la bóveda receptora.' }
$key = '01' * 32
$vault = '00000000-0000-4000-8000-000000000001'
$sender = [Activator]::CreateInstance($type, $true)
$receiver = [Activator]::CreateInstance($type, $true)
function Await-Sync($task) {
    $deadline = [DateTime]::UtcNow.AddSeconds(55)
    while (!$task.IsCompleted -and [DateTime]::UtcNow -lt $deadline) {
        [Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 25
    }
    if (!$task.IsCompleted) { throw 'La ventana no terminó la sincronización.' }
    $task.GetAwaiter().GetResult() | Out-Null
}
try {
    $timer = New-Object Windows.Forms.Timer
    $timer.Interval = 100
    $dialogCheck = @{ Failure = $null; Checked = $false }
    $timer.Add_Tick({
        $timer.Stop()
        $dialog = [Windows.Forms.Application]::OpenForms | Where-Object { $_.AcceptButton -and $_.CancelButton } | Select-Object -First 1
        try {
            if (!$dialog) { throw 'No se abrió el diálogo de sincronización.' }
            $action = $dialog.Controls | Where-Object { $_ -is [Windows.Forms.ComboBox] }
            $tokenBox = $dialog.Controls | Where-Object { $_.AccessibleName -eq 'Token de acceso de prueba' }
            $tokenBox.Text = 'ficticio'
            $action.SelectedIndex = 4
            if ($action.SelectedItem -ne 'Revocar dispositivo' -or $tokenBox.Text -or !$tokenBox.UseSystemPasswordChar -or
                $tokenBox.AccessibleName -ne 'Token de administración de prueba') {
                throw 'El diálogo no separó el token ordinario del administrativo.'
            }
            $fields = @($dialog.Controls | Where-Object { $_ -is [Windows.Forms.TextBox] })
            if ($fields[1].Enabled -or !$fields[2].Enabled -or $fields[4].Enabled) {
                throw 'Campos incorrectos para revocar un dispositivo.'
            }
            $dialogCheck.Checked = $true
        } catch {
            $dialogCheck.Failure = $_
        } finally {
            if ($dialog) { $dialog.DialogResult = [Windows.Forms.DialogResult]::Cancel }
        }
    })
    try {
        $timer.Start()
        Await-Sync ($type.GetMethod('ShowSyncDialog', $flags).Invoke($sender, $null))
    } finally { $timer.Dispose() }
    if ($dialogCheck.Failure) { throw $dialogCheck.Failure }
    if (!$dialogCheck.Checked) { throw 'La prueba del diálogo no se ejecutó.' }
    'PASS: diálogo visible, token administrativo oculto y campos de revocación.'
    $manage = $type.GetMethod('ManageDevice', $flags)
    $status = $type.GetField('status', $flags).GetValue($sender)
    $device = '00000000-0000-4000-8000-000000000011'
    $denied = $false
    try {
        Await-Sync ($manage.Invoke($sender, @($false, [string]$env:EYRAX_SYNC_ORIGIN, $device, [string]$env:EYRAX_SYNC_SENDER)))
    } catch {
        if ($_.Exception.GetBaseException().Message -notmatch 'permiso de administración') { throw }
        $denied = $true
    }
    if (!$denied) { throw 'La ventana aceptó un token ordinario para gestionar dispositivos.' }
    Await-Sync ($manage.Invoke($sender, @($false, [string]$env:EYRAX_SYNC_ORIGIN, $device, [string]$env:EYRAX_SYNC_MANAGER)))
    if ($status.Text -ne 'Dispositivo autorizado.') { throw 'La ventana no confirmó el alta.' }
    Await-Sync ($manage.Invoke($sender, @($true, [string]$env:EYRAX_SYNC_ORIGIN, $device, [string]$env:EYRAX_SYNC_MANAGER)))
    if ($status.Text -ne 'Dispositivo revocado.') { throw 'La ventana no confirmó la revocación.' }
    'PASS: gestión de dispositivos desde la ventana sin abrir una bóveda.'
    $type.GetMethod('Open', $flags).Invoke($sender, @([string]$senderPath))
    $shareId = '00000000-0000-4000-8000-000000000020'
    $recipientId = '00000000-0000-4000-8000-000000000006'
    $shareOrigin = [string]$env:EYRAX_SYNC_ORIGIN
    $ownerToken = [string]$env:EYRAX_SYNC_SENDER
    $guestToken = [string]$env:EYRAX_SHARE_GUEST
    $expiry = [DateTime]::UtcNow.AddMinutes(5).ToString('o')
    $shareCode = $type.GetMethod('PublishShareInvitation', $flags).Invoke($sender, @($shareOrigin, $shareId, [string]$vault, $recipientId, '0', [string]$expiry, $ownerToken))
    $readInvitation = $type.GetMethod('ReadShareInvitation', $flags)
    $fields = $readInvitation.Invoke($receiver, @($shareOrigin, $shareId, $guestToken, [string]$shareCode))
    if ($fields[1] -ne 'demo@example.invalid') { throw 'La invitación no mostró la entrada concedida.' }
    $type.GetMethod('RevokeShareInvitation', $flags).Invoke($sender, @($shareOrigin, $shareId, $ownerToken))
    $denied = $false
    try { $readInvitation.Invoke($receiver, @($shareOrigin, $shareId, $guestToken, [string]$shareCode)) }
    catch {
        if ($_.Exception.GetBaseException().Message -notmatch 'no está disponible') { throw }
        $denied = $true
    }
    if (!$denied) { throw 'El lector aceptó una invitación revocada.' }
    'PASS: el propietario publicó y revocó la invitación desde escritorio y el invitado pudo abrirla.'
    $type.GetMethod('OpenPrivate', $flags).Invoke($receiver, @([string]$receiverPath, [Text.Encoding]::UTF8.GetBytes($receiverMaster)))
    $existing = Join-Path $work 'existing.eyrax'
    [IO.File]::WriteAllText($existing, 'preserve')
    $failed = $false
    try {
        Await-Sync ($type.GetMethod('RunSyncTo', $flags).Invoke($sender, @(
            1, [string]$env:EYRAX_SYNC_ORIGIN, [string]$vault,
            '00000000-0000-4000-8000-000000000003', [string]$env:EYRAX_SYNC_SENDER,
            [string]$key, [string]$existing
        )))
    } catch {
        if ($_.Exception.GetBaseException() -isnot [IO.IOException]) { throw }
        $failed = $true
    }
    if (!$failed -or [IO.File]::ReadAllText($existing) -ne 'preserve') { throw 'El destino existente debía conservarse.' }
    if ($type.GetField('source', $flags).GetValue($sender) -ne $senderPath) { throw 'La sesión emisora cambió.' }
    $type.GetMethod('CloseVault', $flags).Invoke($sender, $null)
    $type.GetMethod('Open', $flags).Invoke($sender, @([string]$senderPath))
    foreach ($item in @(
        @{ Form = $sender; Action = 1; Device = '00000000-0000-4000-8000-000000000003'; Token = $env:EYRAX_SYNC_SENDER },
        @{ Form = $receiver; Action = 0; Device = ''; Token = $env:EYRAX_SYNC_RECEIVER }
    )) {
        $task = $type.GetMethod('RunSync', $flags).Invoke($item.Form, @(
            [int]$item.Action, [string]$env:EYRAX_SYNC_ORIGIN, [string]$vault, [string]$item.Device, [string]$item.Token, [string]$key
        ))
        Await-Sync $task
    }
    $entries = $type.GetField('list', $flags).GetValue($receiver).Items
    if ($entries.Count -ne 2) { throw 'La ventana receptora no mostró las dos entradas.' }
    $package = Join-Path $work 'transferencia.eyrax-key'
    $receiverId = '00000000-0000-4000-8000-000000000004'
    $export = $type.GetMethod('ExportSyncKey', $flags).Invoke($sender, @([string]$package, [string]$vault, [string]$receiverId, [string]$key))
    Await-Sync $export
    $code = $export.Result
    if ($code -notmatch '^[a-f0-9]{64}$') { throw 'No se pudo exportar la clave.' }
    $type.GetMethod('OpenPrivate', $flags).Invoke($receiver, @([string]$receiverPath, [Text.Encoding]::UTF8.GetBytes($receiverMaster)))
    $download = $type.GetMethod('DownloadTransfer', $flags)
    $rejected = $false
    try {
        Await-Sync ($download.Invoke($receiver, @([string]$env:EYRAX_SYNC_ORIGIN, [string]$vault, [string]$receiverId, [string]$env:EYRAX_SYNC_RECEIVER, [string]('00' * 32), [string]$package)))
    } catch {
        if ($_.Exception.GetBaseException() -isnot [IO.IOException]) { throw }
        $rejected = $true
    }
    if (!$rejected -or $type.GetField('source', $flags).GetValue($receiver) -ne $receiverPath) {
        throw 'Un código incorrecto debía preservar la bóveda local.'
    }
    Await-Sync ($download.Invoke($receiver, @([string]$env:EYRAX_SYNC_ORIGIN, [string]$vault, [string]$receiverId, [string]$env:EYRAX_SYNC_RECEIVER, [string]$code, [string]$package)))
    if ($type.GetField('list', $flags).GetValue($receiver).Items.Count -ne 2) { throw 'La transferencia no recuperó las entradas.' }
    'PASS: exportación desde escritorio, código incorrecto rechazado y descarga HTTPS con dos entradas.'
    $status = $type.GetField('status', $flags).GetValue($sender).Text
    if ($status -notmatch 'confirmada: 1\.') { throw 'El reintento no recuperó la revisión original.' }
    foreach ($form in @($sender, $receiver)) {
        $subgroup = if ($form -eq $sender) { 'Cambio A' } else { 'Cambio B' }
        $type.GetMethod('Send', $flags).Invoke($form, @('mover 0'))
        $type.GetMethod('Expect', $flags).Invoke($form, @('Escribe categoría')) | Out-Null
        foreach ($field in @('Personal', 'Pruebas', $subgroup)) {
            $type.GetMethod('Send', $flags).Invoke($form, @($field))
        }
        $type.GetMethod('Expect', $flags).Invoke($form, @('Revisión ')) | Out-Null
        $type.GetMethod('Changed', $flags).Invoke($form, $null)
        $type.GetMethod('Save', $flags).Invoke($form, $null)
    }
    $origin = [string]$env:EYRAX_SYNC_ORIGIN
    $run = $type.GetMethod('RunSync', $flags)
    Await-Sync ($run.Invoke($sender, @(1, $origin, $vault,
        '00000000-0000-4000-8000-000000000003', [string]$env:EYRAX_SYNC_SENDER, $key)))
    $receiverSource = $type.GetField('source', $flags).GetValue($receiver)
    $localBytes = [Convert]::ToBase64String([IO.File]::ReadAllBytes($receiverSource))
    $conflict = $false
    try {
        Await-Sync ($run.Invoke($receiver, @(1, $origin, $vault,
            '00000000-0000-4000-8000-000000000004', [string]$env:EYRAX_SYNC_RECEIVER, $key)))
    } catch {
        if ($_.Exception.GetBaseException().Message -notlike 'Conflicto de revisión*') { throw }
        $conflict = $true
    }
    if (!$conflict) { throw 'Se esperaba un conflicto de revisión.' }
    $copy = Join-Path $work 'conflicto.eyrax'
    Await-Sync ($type.GetMethod('RunSyncOperation', $flags).Invoke($receiver, @(
        2, [string]$origin, [string]$vault, [string]$receiverId, [string]$env:EYRAX_SYNC_RECEIVER, [string]$code, [string]$copy, [string]$package)))
    if ($type.GetField('source', $flags).GetValue($receiver) -ne $receiverSource -or
        [Convert]::ToBase64String([IO.File]::ReadAllBytes($receiverSource)) -ne $localBytes -or
        $type.GetField('list', $flags).GetValue($receiver).Items[0] -notlike '*Cambio B*') {
        throw 'La copia remota modificó la bóveda local.'
    }
    $publicAttempt = Start-Process -FilePath $engine -ArgumentList "`"$copy`" `"$copy.unused`"" -WindowStyle Hidden -Wait -PassThru -RedirectStandardError (Join-Path $work 'public-attempt.log')
    if ($publicAttempt.ExitCode -eq 0 -or (Get-Content (Join-Path $work 'public-attempt.log') -Raw) -notmatch 'Authentication') {
        throw 'La clave pública no debe abrir la copia privada.'
    }
    $remote = @($receiverMaster, 'lista', 'salir') | & $engine --privada $copy (Join-Path $work 'unused.eyrax')
    if ($LASTEXITCODE -or !($remote -match '^0:.*Cambio A')) { throw 'La copia remota no contiene el cambio publicado.' }
    'PASS: conflicto de escritorio y copia remota verificada sin modificar la edición local.'
    'PASS: error local, reapertura, reintento y recepción de dos entradas.'
    $type.GetMethod('OpenPrivate', $flags).Invoke($receiver, @([string]$copy, [Text.Encoding]::UTF8.GetBytes($receiverMaster)))
    $type.GetMethod('Send', $flags).Invoke($receiver, @('nueva'))
    $type.GetMethod('Expect', $flags).Invoke($receiver, @('Entrada ficticia ')) | Out-Null
    $type.GetMethod('Changed', $flags).Invoke($receiver, $null)
    $type.GetMethod('Save', $flags).Invoke($receiver, $null)
    $sendTransfer = $type.GetMethod('SendTransfer', $flags)
    Await-Sync ($sendTransfer.Invoke($receiver, @([string]$origin, [string]$vault, [string]$receiverId, [string]$env:EYRAX_SYNC_RECEIVER, [string]$code, [string]$package)))
    if ($type.GetField('status', $flags).GetValue($receiver).Text -notmatch 'confirmada: 3\.') {
        throw 'El dispositivo receptor no publicó la revisión 3 con la clave transferida.'
    }
    $senderSnapshot = [string]$type.GetField('source', $flags).GetValue($sender)
    $backup = [string](Join-Path $work 'respaldo-sincronizado.eyrax')
    $restored = [string](Join-Path $work 'restaurada-sincronizada.eyrax')
    $recoveryPhrase = 'Frase de recuperación ficticia del emisor'
    $restoredPhrase = 'Nueva frase maestra ficticia del emisor'
    $recover = $type.GetMethod('RunRecoveryWithMaster', $flags)
    $recover.Invoke($sender, @('respaldar', $senderSnapshot, $backup, $recoveryPhrase, $null))
    $recover.Invoke($sender, @('restaurar', $backup, $restored, $recoveryPhrase, [Text.Encoding]::UTF8.GetBytes($restoredPhrase)))
    $type.GetMethod('OpenPrivate', $flags).Invoke($sender, @($restored, [Text.Encoding]::UTF8.GetBytes($restoredPhrase)))
    if ($type.GetField('list', $flags).GetValue($sender).Items.Count -ne 2) { throw 'El respaldo debía contener las dos entradas originales.' }
    Await-Sync ($run.Invoke($sender, @(0, [string]$origin, [string]$vault, '', [string]$env:EYRAX_SYNC_SENDER, [string]$key)))
    if ($type.GetField('list', $flags).GetValue($sender).Items.Count -ne 3) { throw 'El equipo original no recibió la entrada nueva.' }
    'PASS: el dispositivo nuevo publicó un cambio con la clave transferida y el equipo original lo recibió.'
    'PASS: una bóveda restaurada con frase nueva retomó la sincronización desde su revisión guardada.'
    $type.GetMethod('OpenPrivate', $flags).Invoke($receiver, @([string]$receiverPath, [Text.Encoding]::UTF8.GetBytes($receiverMaster)))
    Await-Sync ($download.Invoke($receiver, @([string]$origin, [string]$vault, [string]$receiverId, [string]$env:EYRAX_SYNC_RECEIVER, [string]$code, [string]$package)))
    if ($type.GetField('list', $flags).GetValue($receiver).Items.Count -ne 3 -or
        $type.GetField('status', $flags).GetValue($receiver).Text -notmatch 'Revisión remota: 3\.') {
        throw 'La descarga inicial debía aplicar las tres revisiones.'
    }
    'PASS: la descarga inicial aplicó tres revisiones en una operación.'
    $type.GetMethod('OpenPrivate', $flags).Invoke($receiver, @([string]$receiverSource, [Text.Encoding]::UTF8.GetBytes($receiverMaster)))
    $latestCopy = [string](Join-Path $work 'conflicto-multipagina.eyrax')
    Await-Sync ($type.GetMethod('RunSyncOperation', $flags).Invoke($receiver, @(
        2, [string]$origin, [string]$vault, [string]$receiverId, [string]$env:EYRAX_SYNC_RECEIVER, [string]$code, $latestCopy, [string]$package)))
    if ($type.GetField('source', $flags).GetValue($receiver) -ne $receiverSource -or
        [Convert]::ToBase64String([IO.File]::ReadAllBytes($receiverSource)) -ne $localBytes) {
        throw 'La copia multipágina modificó el original.'
    }
    $type.GetMethod('OpenPrivate', $flags).Invoke($receiver, @($latestCopy, [Text.Encoding]::UTF8.GetBytes($receiverMaster)))
    if ($type.GetField('list', $flags).GetValue($receiver).Items.Count -ne 3) {
        throw 'La copia de conflicto no incluyó la última revisión.'
    }
    'PASS: la copia de conflicto incluyó dos revisiones pendientes y preservó el original.'
} finally {
    foreach ($form in @($sender, $receiver)) {
        $type.GetMethod('Stop', $flags).Invoke($form, $null)
        $form.Dispose()
    }
}
