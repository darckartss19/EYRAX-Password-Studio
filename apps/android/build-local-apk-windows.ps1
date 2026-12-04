param(
    [Parameter(Mandatory)][string]$WorkDirectory,
    [Parameter(Mandatory)][string]$JavaDirectory,
    [Parameter(Mandatory)][string]$AndroidSdk,
    [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference='Stop'
$workRoot=(Resolve-Path -LiteralPath $WorkDirectory).Path
$java=(Resolve-Path -LiteralPath $JavaDirectory).Path
$sdk=(Resolve-Path -LiteralPath $AndroidSdk).Path
$destinationPath=[IO.Path]::GetFullPath($Destination)
if(Test-Path -LiteralPath $destinationPath){throw 'El destino del APK debe ser nuevo.'}
$settings=@{
    JAVA_HOME=$java
    GRADLE_USER_HOME=(Join-Path $workRoot 'android-toolchain/gradle-cache')
    ANDROID_HOME=$sdk
    ANDROID_SDK_ROOT=$sdk
    ANDROID_USER_HOME=(Join-Path $workRoot 'android-toolchain/android-user')
    TEMP=(Join-Path $workRoot 'runtime-temp')
    TMP=(Join-Path $workRoot 'runtime-temp')
}
$previous=@{}
foreach($name in $settings.Keys){$previous[$name]=[Environment]::GetEnvironmentVariable($name,'Process');[Environment]::SetEnvironmentVariable($name,$settings[$name],'Process')}
try {
    New-Item -ItemType Directory -Path $env:TEMP -Force|Out-Null
    & (Join-Path $PSScriptRoot 'generate-bindings.ps1') -WorkDirectory $workRoot
    & (Join-Path $PSScriptRoot 'build-native-windows.ps1') -WorkDirectory $workRoot -AndroidSdk $sdk
    $buildRoot=Join-Path $workRoot 'android-gradle-build'
    & (Join-Path $PSScriptRoot 'gradlew.bat') -p $PSScriptRoot --no-daemon --project-cache-dir (Join-Path $workRoot 'android-toolchain/project-cache') "-PeyraxBuildRoot=$buildRoot" "-PeyraxNativeRoot=$workRoot/android-native-libs" "-PeyraxNativeLibrary=$workRoot/target/debug/eyrax_mobile.dll" "-PeyraxTestWork=$workRoot" :app:assembleDebug :app:assembleDebugAndroidTest :app:lintDebug :core:test
    if($LASTEXITCODE -ne 0){throw 'No se pudo compilar o verificar la aplicación.'}
    $apk=Join-Path $buildRoot 'app/outputs/apk/debug/app-debug.apk'
    $tools=Join-Path $sdk 'build-tools/36.0.0'
    & (Join-Path $tools 'apksigner.bat') verify $apk
    if($LASTEXITCODE -ne 0){throw 'La firma de prueba del APK no es válida.'}
    & (Join-Path $tools 'zipalign.exe') -c -P 16 4 $apk
    if($LASTEXITCODE -ne 0){throw 'La alineación del APK no es válida.'}
    $permissions=& (Join-Path $tools 'aapt2.exe') dump permissions $apk
    if($LASTEXITCODE -ne 0 -or $permissions -match 'android.permission.INTERNET'){throw 'Este APK local no debe solicitar Internet.'}
    [IO.File]::Copy($apk,$destinationPath,$false)
    Get-FileHash -LiteralPath $destinationPath -Algorithm SHA256
    'APK local debug. Usa solo datos ficticios; no constituye la beta completa.'
} finally {
    foreach($name in $previous.Keys){[Environment]::SetEnvironmentVariable($name,$previous[$name],'Process')}
}
