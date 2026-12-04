param([Parameter(Mandatory)][string]$Distribution)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
$type=[Reflection.Assembly]::LoadFrom((Resolve-Path -LiteralPath (Join-Path $Distribution 'EYRAX-Studio.exe')).Path).GetType('EyraxWindow')
$form=[Activator]::CreateInstance($type,$true)
$flags=[Reflection.BindingFlags]'Instance,NonPublic'
$timer=New-Object Windows.Forms.Timer
$timer.Interval=100
$state=@{Error=$null; Checked=$false; Cancel=$true}
$timer.Add_Tick({
    $timer.Stop()
    $dialog=[Windows.Forms.Application]::OpenForms | Where-Object { $_.Text -in 'Nueva credencial ficticia','Credencial local','Editar datos de la credencial','Nueva contraseña','Confirmar cambio de contraseña','Desbloquear bóveda','Generar contraseña ficticia','Reglas de la contraseña','Propuesta de contraseña','Historial de contraseñas' } | Select-Object -First 1
    try {
        if (!$dialog) {throw 'Formulario ausente'}
        $fields=@($dialog.Controls | Where-Object {$_ -is [Windows.Forms.TextBox]})
        if ($dialog.Text -eq 'Historial de contraseñas') {
            $rows=$dialog.Controls | Where-Object {$_ -is [Windows.Forms.ListBox]}
            $review=$dialog.Controls | Where-Object Text -eq 'Revisar'
            if ($rows.Items.Count -lt 2 -or $review.Enabled -or $dialog.AcceptButton -ne $dialog.CancelButton) {throw 'Estado inicial del historial incorrecto'}
            $rows.SelectedIndex=$rows.Items.Count-1
            $review.PerformClick()
            $timer.Start()
            return
        }
        if ($dialog.Text -eq 'Generar contraseña ficticia') {
            $fields[0].Text='Bosque'
            $fields[1].Text='Luna'
            $fields[2].Text='Rio'
            $dialog.AcceptButton.PerformClick()
            $timer.Start()
            return
        }
        if ($dialog.Text -eq 'Reglas de la contraseña') {
            $expectedLength=if ($state.SavedPolicy) {20} else {28}
            $expectedSymbols=!$state.SavedPolicy
            if (($dialog.Controls | Where-Object { $_ -is [Windows.Forms.NumericUpDown] }).Value -ne $expectedLength -or
                ($dialog.Controls | Where-Object { $_ -is [Windows.Forms.CheckBox] }).Checked -ne $expectedSymbols) {throw 'No se precargaron las reglas de la entrada'}
            ($dialog.Controls | Where-Object { $_ -is [Windows.Forms.NumericUpDown] }).Value=20
            ($dialog.Controls | Where-Object { $_ -is [Windows.Forms.CheckBox] }).Checked=$false
            $dialog.AcceptButton.PerformClick()
            $timer.Start()
            return
        }
        if ($dialog.Text -eq 'Propuesta de contraseña') {
            if ($fields.Count -ne 1 -or !$fields[0].ReadOnly -or !$fields[0].UseSystemPasswordChar -or
                (!$state.HistoryFlow -and $fields[0].Text -notmatch '^BLR[A-Za-z0-9]{17}$') -or
                ($state.HistoryFlow -and $fields[0].Text -ne 'Clave ficticia de control')) {throw 'Propuesta fuera de las reglas'}
            $state.Checked=$true
            if ($dialog.AcceptButton -ne $dialog.CancelButton) {throw 'La vista previa debe cancelar con Enter'}
            $state.PreviewCancelled=!$state.ContinueProposal
            if ($state.ContinueProposal) {
                $state.Proposed=$fields[0].Text
                ($dialog.Controls | Where-Object Text -eq 'Continuar').PerformClick()
            } else { $dialog.CancelButton.PerformClick() }
            $timer.Start()
            return
        }
        if ($dialog.Text -eq 'Desbloquear bóveda') {
            if ($fields.Count -ne 1 -or !$fields[0].UseSystemPasswordChar) {throw 'La frase debe estar enmascarada'}
            $fields[0].Text=$state.UnlockPhrase
            $state.Checked=$true
            $dialog.AcceptButton.PerformClick()
            return
        }
        if ($dialog.Text -eq 'Nueva contraseña') {
            if ($fields.Count -ne 2 -or @($fields | Where-Object { !$_.UseSystemPasswordChar }).Count) {throw 'Campos sin máscara'}
            foreach ($field in $fields) { $field.Text='Reemplazo ficticio confirmado' }
            $dialog.AcceptButton.PerformClick()
            $timer.Start()
            return
        }
        if ($dialog.Text -eq 'Confirmar cambio de contraseña') {
            if ($state.PreviewCancelled) {throw 'Cancelar la propuesta abrió otra confirmación'}
            if ($dialog.AcceptButton -ne $dialog.CancelButton) {throw 'Cancelar debe ser la acción predeterminada'}
            $state.Checked=$true
            if ($state.Cancel) { $dialog.CancelButton.PerformClick() }
            else { ($dialog.Controls | Where-Object Text -eq 'Confirmar cambio').PerformClick() }
            return
        }
        if ($dialog.Text -eq 'Editar datos de la credencial') {
            if ($fields.Count -ne 3 -or $fields[0].Text -ne 'Prueba gráfica') {throw 'Edición sin datos iniciales'}
            $fields[0].Text='Edición gráfica'
            $fields[1].Text='otra@example.invalid'
            $fields[2].Text='https://example.invalid/nueva'
            $state.Checked=$true
            $dialog.AcceptButton.PerformClick()
            return
        }
        if ($fields.Count -ne 4 -or !$fields[3].UseSystemPasswordChar) {throw 'Campos o máscara incorrectos'}
        if ($dialog.Text -eq 'Credencial local') {
            if (@($fields | Where-Object { !$_.ReadOnly }).Count -or $fields[0].Text -ne 'Prueba gráfica' -or
                $fields[3].Text -ne 'Clave ficticia de control') {throw 'Vista local incorrecta'}
            $reveal=$dialog.Controls | Where-Object { $_ -is [Windows.Forms.CheckBox] }
            $reveal.Checked=$true
            if ($fields[3].UseSystemPasswordChar) {throw 'No se mostró la contraseña'}
            $reveal.Checked=$false
            if (!$fields[3].UseSystemPasswordChar) {throw 'No se volvió a ocultar la contraseña'}
            $state.Checked=$true
            $dialog.CancelButton.PerformClick()
            return
        }
        $fields[0].Text='Prueba gráfica'
        $fields[1].Text='usuario@example.invalid'
        $fields[2].Text='https://example.invalid'
        $fields[3].Text='Clave ficticia de control'
        $state.Checked=$true
        if ($state.Cancel) {$dialog.CancelButton.PerformClick()} else {$dialog.AcceptButton.PerformClick()}
    } catch {
        $state.Error=$_
        if ($dialog) {$dialog.DialogResult=[Windows.Forms.DialogResult]::Cancel}
    }
})
try {
    $master='Frase ficticia de prueba gráfica'
    $type.GetMethod('OpenPrivate',$flags).Invoke($form,@($null,[Text.Encoding]::UTF8.GetBytes($master)))
    $form.Show()
    $historyButton=$form.Controls[0].Controls | Where-Object {$_ -is [Windows.Forms.FlowLayoutPanel]} | ForEach-Object {$_.Controls} | Where-Object Text -eq 'Historial'
    if (!$historyButton -or !$historyButton.Parent.AutoScroll) {throw 'Las acciones de la bóveda deben permitir desplazamiento'}
    $list=$type.GetField('list',$flags).GetValue($form)
    foreach($cancel in $true,$false) {
        $state.Cancel=$cancel
        $state.Checked=$false
        $timer.Start()
        $type.GetMethod('AddLogin',$flags).Invoke($form,$null)
        if ($state.Error) {throw $state.Error}
        if (!$state.Checked) {throw 'No se ejercitó el diálogo'}
        if ($list.Items.Count -ne [int](!$cancel)) {throw 'Cantidad de entradas inesperada'}
    }
    $type.GetMethod('Save',$flags).Invoke($form,$null)
    $path=[string]$type.GetField('source',$flags).GetValue($form)
    $type.GetMethod('CloseVault',$flags).Invoke($form,$null)
    $type.GetMethod('OpenPrivate',$flags).Invoke($form,@($path,[Text.Encoding]::UTF8.GetBytes($master)))
    if ($list.Items.Count -ne 1 -or $list.Items[0] -notlike '*Prueba gráfica') {throw 'La entrada no se conservó'}
    $before=(Get-FileHash -LiteralPath $path).Hash
    $state.Checked=$false
    $timer.Start()
    $type.GetMethod('ViewLogin',$flags).Invoke($form,$null)
    if ($state.Error) {throw $state.Error}
    if (!$state.Checked -or (Get-FileHash -LiteralPath $path).Hash -ne $before) {throw 'Consulta incompleta o archivo cambiado'}
    'PASS: consulta de solo lectura, contraseña oculta al abrir, mostrar y volver a ocultar.'
    $state.Checked=$false
    $timer.Start()
    $type.GetMethod('EditLogin',$flags).Invoke($form,$null)
    if ($state.Error) {throw $state.Error}
    if (!$state.Checked) {throw 'No se ejercitó la edición'}
    $type.GetMethod('Save',$flags).Invoke($form,$null)
    $type.GetMethod('Send',$flags).Invoke($form,@('consultar 1'))
    $fields=$type.GetMethod('Expect',$flags).Invoke($form,@('Credencial: ')) | ConvertFrom-Json
    if ($fields[0] -ne 'Edición gráfica' -or $fields[1] -ne 'otra@example.invalid' -or
        $fields[2] -ne 'https://example.invalid/nueva' -or $fields[3] -ne 'Clave ficticia de control') {
        throw 'La edición no persistió o modificó la contraseña'
    }
    'PASS: edición guardada con contraseña original.'
    foreach ($cancel in $true,$false) {
        $state.Cancel=$cancel
        $state.Checked=$false
        $timer.Start()
        $type.GetMethod('ReplacePassword',$flags).Invoke($form,$null)
        if ($state.Error) {throw $state.Error}
        if (!$state.Checked) {throw 'No se verificó la confirmación'}
        if (!$cancel) { $type.GetMethod('Save',$flags).Invoke($form,$null) }
        $type.GetMethod('Send',$flags).Invoke($form,@('consultar 1'))
        $fields=$type.GetMethod('Expect',$flags).Invoke($form,@('Credencial: ')) | ConvertFrom-Json
        $expected=if ($cancel) {'Clave ficticia de control'} else {'Reemplazo ficticio confirmado'}
        if ($fields[3] -ne $expected) {throw 'Contraseña incorrecta después de cancelar o confirmar'}
    }
    'PASS: cambio manual cancelado y confirmado desde los controles de Windows.'
    $state.Cancel=$true
    $state.Checked=$false
    $timer.Start()
    $type.GetMethod('Propose',$flags).Invoke($form,$null)
    $timer.Stop()
    if ($state.Error) {throw $state.Error}
    if (!$state.Checked) {throw 'No se completó el recorrido del generador'}
    $type.GetMethod('Send',$flags).Invoke($form,@('consultar 1'))
    $fields=$type.GetMethod('Expect',$flags).Invoke($form,@('Credencial: ')) | ConvertFrom-Json
    if ($fields[3] -ne 'Reemplazo ficticio confirmado') {throw 'Cancelar el generador modificó la contraseña'}
    'PASS: generador de 20 caracteres alfanuméricos y cancelación desde Windows.'
    foreach ($cancel in @($true,$false)) {
        $state.ContinueProposal=$true
        $state.PreviewCancelled=$false
        $state.Cancel=$cancel
        $state.Checked=$false
        $timer.Start()
        $type.GetMethod('Propose',$flags).Invoke($form,$null)
        $timer.Stop()
        if ($state.Error) {throw $state.Error}
        if (!$state.Checked) {throw 'Falta aprobación del generador'}
        $type.GetMethod('Send',$flags).Invoke($form,@('consultar 1'))
        $fields=$type.GetMethod('Expect',$flags).Invoke($form,@('Credencial: ')) | ConvertFrom-Json
        $expected=if ($cancel) {'Reemplazo ficticio confirmado'} else {$state.Proposed}
        if ($fields[3] -ne $expected) {throw 'El generador no respetó la aprobación manual'}
    }
    'PASS: continuar exige confirmación; cancelar conserva la clave y confirmar aplica la propuesta.'
    $state.SavedPolicy=$true
    $state.ContinueProposal=$false
    $timer.Start()
    $type.GetMethod('Propose',$flags).Invoke($form,$null)
    $timer.Stop()
    if ($state.Error) {throw $state.Error}
    $state.PreviewCancelled=$false
    $state.ContinueProposal=$true
    'PASS: las reglas confirmadas se precargan; descartar una propuesta conserva las reglas previas.'
    $beforeHistory=$state.Proposed
    $state.HistoryFlow=$true
    foreach ($cancel in @($true,$false)) {
        $state.Cancel=$cancel
        $state.Checked=$false
        $state.PreviewCancelled=$false
        $timer.Start()
        $type.GetMethod('ShowPasswordHistory',$flags).Invoke($form,$null)
        $timer.Stop()
        if ($state.Error) {throw $state.Error}
        if (!$state.Checked) {throw 'No se revisó la propuesta histórica'}
        $type.GetMethod('Send',$flags).Invoke($form,@('consultar 1'))
        $fields=$type.GetMethod('Expect',$flags).Invoke($form,@('Credencial: ')) | ConvertFrom-Json
        $expected=if ($cancel) {$beforeHistory} else {'Clave ficticia de control'}
        if ($fields[3] -ne $expected) {throw 'Historial sin aprobación manual correcta'}
    }
    $state.HistoryFlow=$false
    'PASS: historial oculto, selección explícita, cancelar y confirmar recuperación.'
    $original=[string]$type.GetField('source',$flags).GetValue($form)
    $originalHash=(Get-FileHash -LiteralPath $original).Hash
    $destination=Join-Path ([IO.Path]::GetDirectoryName($original)) ("copia gráfica " + [guid]::NewGuid() + ".eyrax")
    $rejected=$false
    try { $type.GetMethod('SaveSnapshot',$flags).Invoke($form,@($original)) }
    catch { if ($_.Exception.GetBaseException() -isnot [IO.IOException]) {throw}; $rejected=$true }
    if (!$rejected -or (Get-FileHash -LiteralPath $original).Hash -ne $originalHash) {throw 'Se sobrescribió el archivo original'}
    $type.GetMethod('SaveSnapshot',$flags).Invoke($form,@([string]$destination))
    if (!(Test-Path -LiteralPath $destination) -or $type.GetField('source',$flags).GetValue($form) -ne $destination -or $list.Items.Count -ne 1) {
        throw 'La copia no se abrió desde el destino elegido'
    }
    'PASS: Guardar como preservó el original y reabrió una copia en la ruta elegida.'
    $type.GetMethod('Send',$flags).Invoke($form,@('politica 1'))
    $policy=$type.GetMethod('Expect',$flags).Invoke($form,@('Política: ')) | ConvertFrom-Json
    if ($policy.length -ne 20 -or $policy.symbols) {throw 'Las reglas no persistieron después de recuperar historial y reabrir'}
    $search=$type.GetField('search',$flags).GetValue($form)
    $search.Text='edicion grafica'
    if ($list.Items.Count -ne 1) {throw 'La búsqueda no encontró el título con acentos'}
    $search.Text='Cuentas'
    if ($list.Items.Count -ne 1) {throw 'La búsqueda no encontró el grupo'}
    $search.Text='Reemplazo ficticio confirmado'
    if ($list.Items.Count -ne 0) {throw 'La búsqueda incluyó la contraseña'}
    $search.Clear()
    if ($list.Items.Count -ne 1) {throw 'Limpiar la búsqueda no recuperó la lista'}
    'PASS: búsqueda por título y grupo, exclusión de contraseñas y recuperación de la lista.'
    $type.GetMethod('Send',$flags).Invoke($form,@('borrar 1'))
    $null=$type.GetMethod('Expect',$flags).Invoke($form,@('Escribe BORRAR'))
    $type.GetMethod('Send',$flags).Invoke($form,@('BORRAR'))
    $null=$type.GetMethod('Expect',$flags).Invoke($form,@('Revisión '))
    $type.GetMethod('Changed',$flags).Invoke($form,$null)
    if ($list.Items.Count) {throw 'La entrada borrada sigue activa'}
    $trashTimer=New-Object Windows.Forms.Timer
    $trashTimer.Interval=100
    $trashTimer.Add_Tick({
        $trashTimer.Stop()
        $dialog=[Windows.Forms.Application]::OpenForms | Where-Object Text -eq 'Papelera cifrada' | Select-Object -First 1
        try {
            if (!$dialog) {throw 'No se abrió la papelera'}
            $rows=$dialog.Controls | Where-Object {$_ -is [Windows.Forms.ListBox]}
            $restore=$dialog.Controls | Where-Object Text -eq 'Restaurar'
            if ($rows.Items.Count -ne 1 -or $restore.Enabled -or $dialog.AcceptButton -ne $dialog.CancelButton) {throw 'Estado inicial de papelera incorrecto'}
            $rows.SelectedIndex=0
            if (!$restore.Enabled) {throw 'Restaurar no se habilitó'}
            $restore.PerformClick()
        } catch { $state.Error=$_; if ($dialog) {$dialog.DialogResult=[Windows.Forms.DialogResult]::Cancel} }
    })
    try {
        $trashTimer.Start()
        $type.GetMethod('ShowTrash',$flags).Invoke($form,$null)
        if ($state.Error) {throw $state.Error}
        if ($list.Items.Count -ne 1) {throw 'Restaurar no recuperó la entrada'}
    } finally { $trashTimer.Dispose() }
    $type.GetMethod('SaveSnapshot',$flags).Invoke($form,@($null))
    $destination=[string]$type.GetField('source',$flags).GetValue($form)
    'PASS: papelera cifrada desde Windows, selección explícita, restauración y reapertura.'
    $search.Text='edicion'
    $masterBytes=$type.GetField('masterPhrase',$flags).GetValue($form)
    $type.GetMethod('LockVault',$flags).Invoke($form,$null)
    if ($list.Items.Count -or $search.Text -or ($masterBytes -ne 0) -or $type.GetField('session',$flags).GetValue($form)) {
        throw 'El bloqueo dejó una sesión o datos visibles'
    }
    $state.Checked=$false
    $state.UnlockPhrase='Frase incorrecta de prueba'
    $rejected=$false
    $timer.Start()
    try { $type.GetMethod('ToggleVaultLock',$flags).Invoke($form,$null) }
    catch { if ($_.Exception.GetBaseException() -isnot [IO.IOException]) {throw}; $rejected=$true }
    if ($state.Error) {throw $state.Error}
    if (!$state.Checked -or !$rejected -or $list.Items.Count) {throw 'La frase incorrecta debía mantener el bloqueo'}
    $state.Checked=$false
    $state.UnlockPhrase=$master
    $timer.Start()
    $type.GetMethod('ToggleVaultLock',$flags).Invoke($form,$null)
    if ($state.Error) {throw $state.Error}
    if (!$state.Checked) {throw 'No se ejercitó el desbloqueo'}
    if ($list.Items.Count -ne 1) {throw 'La bóveda no se pudo desbloquear'}
    'PASS: el bloqueo limpia la ventana y la frase en memoria de la sesión.'
    $backup="$destination.backup.eyrax"
    $recovery='Frase ficticia para verificación gráfica'
    $status=$type.GetField('status',$flags).GetValue($form)
    $previous=$status.Text
    $export=$type.GetMethod('BackupFile',$flags)
    $task=$export.Invoke($form,@([string]$backup,$recovery))
    if ($status.Text -ne 'Exportando respaldo…') {throw 'Falta el estado de exportación'}
    $deadline=[DateTime]::UtcNow.AddSeconds(45)
    while (!$task.IsCompleted -and [DateTime]::UtcNow -lt $deadline) {
        [Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 25
    }
    if (!$task.IsCompleted) {throw 'La exportación no terminó'}
    $task.GetAwaiter().GetResult() | Out-Null
    $backupHash=(Get-FileHash -LiteralPath $backup).Hash
    $rejected=$false
    try { $export.Invoke($form,@([string]$backup,$recovery)) }
    catch { if ($_.Exception.GetBaseException() -isnot [IO.IOException]) {throw}; $rejected=$true }
    if (!$rejected -or (Get-FileHash -LiteralPath $backup).Hash -ne $backupHash -or $status.Text -ne $previous) {
        throw 'La exportación no preservó el respaldo existente o la sesión'
    }
    'PASS: exportación en segundo plano y rechazo de sobrescritura.'
    $task=$type.GetMethod('VerifyBackupFile',$flags).Invoke($form,@([string]$backup,$recovery))
    if ($status.Text -ne 'Verificando respaldo…') {throw 'Falta el estado de verificación'}
    $deadline=[DateTime]::UtcNow.AddSeconds(45)
    while (!$task.IsCompleted -and [DateTime]::UtcNow -lt $deadline) {
        [Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 25
    }
    if (!$task.IsCompleted) {throw 'La verificación no terminó'}
    $task.GetAwaiter().GetResult()
    if ($status.Text -ne $previous -or $list.Items.Count -ne 1) {throw 'La verificación alteró la sesión'}
    'PASS: verificación en segundo plano y regreso a la bóveda abierta.'
    $restore=$type.GetMethod('RestoreBackupFile',$flags)
    $newMaster='Frase maestra nueva de prueba'
    foreach ($valid in $false,$true) {
        $inputPhrase=if ($valid) {$recovery} else {'Frase de recuperación incorrecta'}
        $task=$restore.Invoke($form,@([string]$backup,[string]$inputPhrase,$newMaster))
        if ($status.Text -ne 'Restaurando respaldo…') {throw 'Falta el estado de restauración'}
        $deadline=[DateTime]::UtcNow.AddSeconds(45)
        while (!$task.IsCompleted -and [DateTime]::UtcNow -lt $deadline) {
            [Windows.Forms.Application]::DoEvents()
            Start-Sleep -Milliseconds 25
        }
        if (!$task.IsCompleted) {throw 'La restauración no terminó'}
        $rejected=$false
        try { $task.GetAwaiter().GetResult() | Out-Null }
        catch { if ($_.Exception.GetBaseException() -isnot [IO.IOException]) {throw}; $rejected=$true }
        $current=$type.GetField('source',$flags).GetValue($form)
        if ($valid) {
            if ($rejected -or $current -eq $destination -or $list.Items.Count -ne 1) {throw 'No se abrió la bóveda restaurada'}
        } elseif (!$rejected -or $current -ne $destination -or $status.Text -ne $previous -or $list.Items.Count -ne 1) {
            throw 'El fallo debía conservar la bóveda abierta'
        }
    }
    'PASS: recuperación en segundo plano, rechazo de frase incorrecta y apertura de la copia válida.'
    $info=New-Object Diagnostics.ProcessStartInfo('powershell.exe','-NoProfile -Command "Start-Sleep -Seconds 30"')
    $info.UseShellExecute=$false
    $info.CreateNoWindow=$true
    $child=[Diagnostics.Process]::Start($info)
    try {
        $timedOut=$false
        try { $type.GetMethod('WaitForRecovery',[Reflection.BindingFlags]'Static,NonPublic').Invoke($null,@($child,1000)) }
        catch {
            if ($_.Exception.GetBaseException().Message -notmatch 'Se agotó el tiempo') {throw}
            $timedOut=$true
        }
        if (!$timedOut -or !$child.HasExited) {throw 'El auxiliar simulado siguió ejecutándose'}
    } finally {
        if (!$child.HasExited) {$child.Kill()}
        $child.Dispose()
    }
    'PASS: un auxiliar que deja de responder se termina al vencer el plazo.'
    $importPath=Join-Path ([IO.Path]::GetDirectoryName($destination)) ('exportación ' + [guid]::NewGuid() + '.json')
    $beforeImport=$type.GetField('source',$flags).GetValue($form)
    $import=$type.GetMethod('ImportJsonFile',$flags)
    foreach ($encrypted in $true,$false) {
        @{encrypted=$encrypted; items=@(@{type=1; name='Credencial importada'; login=@{username='demo@example.invalid'; password='Clave ficticia importada'; totp='otpauth://totp/Prueba?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&algorithm=SHA256&digits=8&period=60'}},
            @{type=1; name='Credencial para revisar'; login=@{password='Otra clave ficticia'; totp='otpauth://hotp/Prueba?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ'}},
            @{type=2; name='Nota ficticia'}, @{type=1; name='Cuenta sin contraseña'; login=@{username='otra@example.invalid'}})} |
            ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $importPath -Encoding UTF8
        $task=$import.Invoke($form,@([string]$importPath,[string]$newMaster))
        $deadline=[DateTime]::UtcNow.AddSeconds(45)
        while (!$task.IsCompleted -and [DateTime]::UtcNow -lt $deadline) {
            [Windows.Forms.Application]::DoEvents()
            Start-Sleep -Milliseconds 25
        }
        if (!$task.IsCompleted) {throw 'La importación no terminó'}
        $rejected=$false
        try { $task.GetAwaiter().GetResult() | Out-Null }
        catch { if ($_.Exception.GetBaseException() -isnot [IO.IOException]) {throw}; $rejected=$true }
        $current=$type.GetField('source',$flags).GetValue($form)
        if ($encrypted) {
            if (!$rejected -or $current -ne $beforeImport) {throw 'El JSON rechazado cambió la sesión'}
        } elseif ($rejected -or $current -eq $beforeImport -or $list.Items.Count -ne 2 -or
            $list.Items[0] -notlike '*Credencial importada' -or $status.Text -notmatch 'Credenciales importadas: 2\. Entradas omitidas: 2\.\s+TOTP importados: 1\. TOTP por revisar: 1\.') {
            throw 'La ventana no abrió la bóveda nueva'
        }
    }
    $type.GetMethod('Send',$flags).Invoke($form,@('totp 1'))
    $codeResult=$type.GetMethod('Expect',$flags).Invoke($form,@('Código TOTP ficticio: '))
    if ($codeResult -notmatch '^\d{8} \((?:[1-9]|[1-5]\d|60) s\)$') {throw 'El perfil importado no produjo ocho dígitos'}
    $type.GetMethod('Send',$flags).Invoke($form,@('totp 3'))
    $type.GetMethod('Expect',$flags).Invoke($form,@('la entrada no tiene TOTP configurado')) | Out-Null
    'PASS: resumen TOTP en la ventana y código de ocho dígitos desde la bóveda importada.'
    $auditPath=Join-Path ([IO.Path]::GetDirectoryName($destination)) ('catálogo ' + [guid]::NewGuid() + '.txt')
    $sha=[Security.Cryptography.SHA1]::Create()
    try { $digest=[BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes('Clave ficticia importada'))).Replace('-','') }
    finally { $sha.Dispose() }
    "${digest}:1" | Set-Content -LiteralPath $auditPath -Encoding ascii
    $auditHash=(Get-FileHash -LiteralPath $current).Hash
    $task=$type.GetMethod('AuditExposureFile',$flags).Invoke($form,@([string]$auditPath))
    $deadline=[DateTime]::UtcNow.AddSeconds(20)
    while (!$task.IsCompleted -and [DateTime]::UtcNow -lt $deadline) {
        [Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 25
    }
    if (!$task.IsCompleted) {throw 'La auditoría no terminó'}
    $findings=@($task.GetAwaiter().GetResult())
    if ($findings.Count -ne 1 -or $findings[0] -ne 'Entrada 1: coincide con el catálogo.' -or
        (Get-FileHash -LiteralPath $current).Hash -ne $auditHash) {throw 'La auditoría cambió el archivo o devolvió un resultado incorrecto'}
    'PASS: auditoría local de exposición reporta solo el ID y preserva la bóveda.'
    'PASS: importación de JSON y preservación de la sesión ante un archivo rechazado.'
    'PASS: formulario, máscara, cancelar, añadir, guardar y volver a abrir.'
} finally {
    $timer.Dispose()
    $type.GetMethod('CloseVault',$flags).Invoke($form,$null)
    $form.Dispose()
}
