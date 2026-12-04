param(
    [Parameter(Mandatory)][string]$WorkDirectory,
    [Parameter(Mandatory)][string]$SessionFile,
    [ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9._-]{0,100}\.log$')][string]$LogName='android-emulator-flow.log'
)
$ErrorActionPreference='Stop'
$workRoot=(Resolve-Path -LiteralPath $WorkDirectory).Path
$session=Get-Content -LiteralPath $SessionFile -Raw|ConvertFrom-Json
if($session.name -notmatch '^eyrax-local-[a-f0-9]{12}$' -or $session.serial -notmatch '^emulator-\d+$' -or $session.serverPort -lt 1024 -or $session.serverPort -gt 65535 -or $session.serverPort -eq 5037){throw 'Se requiere una sesión de emulador EYRAX y servidor ADB aislado.'}
$adb=Join-Path $workRoot 'android-toolchain/sdk/platform-tools/adb.exe'
$name=(& $adb -P $session.serverPort -s $session.serial shell getprop ro.boot.qemu.avd_name|Out-String).Trim()
if($name -eq ''){$name=(& $adb -P $session.serverPort -s $session.serial shell getprop ro.kernel.qemu.avd_name|Out-String).Trim()}
$boot=(& $adb -P $session.serverPort -s $session.serial shell getprop sys.boot_completed|Out-String).Trim()
if($name -ne $session.name -or $boot -ne '1'){throw 'El emulador esperado no está listo; no se instalará nada.'}
$focus=(& $adb -P $session.serverPort -s $session.serial shell dumpsys window displays|Out-String)
if($focus -notmatch 'mCurrentFocus='){$focus=(& $adb -P $session.serverPort -s $session.serial shell dumpsys window windows|Out-String)}
if($LASTEXITCODE -ne 0 -or $focus -match 'mCurrentFocus=.*Application Not Responding'){throw 'El emulador tiene una ventana del sistema bloqueada; resuélvela antes del recorrido gráfico.'}
$buildRoot=Join-Path $workRoot 'android-gradle-build'
foreach($file in @('app/outputs/apk/debug/app-debug.apk','app/outputs/apk/androidTest/debug/app-debug-androidTest.apk')){
    & $adb -P $session.serverPort -s $session.serial install -r (Join-Path $buildRoot $file)
    if($LASTEXITCODE -ne 0){throw 'Falló la instalación de prueba.'}
}
$log=Join-Path $workRoot $LogName
& $adb -P $session.serverPort -s $session.serial shell am instrument -w -r -e class studio.eyrax.android.LocalVaultFlowTest studio.eyrax.android.test/androidx.test.runner.AndroidJUnitRunner *> $log
if($LASTEXITCODE -ne 0 -or !(Get-Content -LiteralPath $log -Raw).Contains('OK (4 tests)')){throw 'El recorrido gráfico no terminó con exactamente cuatro pruebas aprobadas.'}
'PASS: recorrido Android con bóveda Rust real en el emulador aislado.'

