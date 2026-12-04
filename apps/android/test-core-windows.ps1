param(
    [Parameter(Mandatory)][string]$WorkDirectory,
    [Parameter(Mandatory)][string]$JavaDirectory
)
$ErrorActionPreference='Stop'
$workRoot=(Resolve-Path -LiteralPath $WorkDirectory).Path
$javaRoot=(Resolve-Path -LiteralPath $JavaDirectory).Path
if(!(Test-Path -LiteralPath (Join-Path $javaRoot 'bin/java.exe') -PathType Leaf)){throw 'Indica una carpeta JDK válida.'}
$previousJava=$env:JAVA_HOME
$previousGradle=$env:GRADLE_USER_HOME
$previousTemp=$env:TEMP
$previousTmp=$env:TMP
try {
    $env:TEMP=Join-Path $workRoot 'runtime-temp'
    New-Item -ItemType Directory -Path $env:TEMP -Force|Out-Null
    $env:TMP=$env:TEMP
    $env:JAVA_HOME=$javaRoot
    $env:GRADLE_USER_HOME=Join-Path $workRoot 'android-toolchain/gradle-cache'
    & (Join-Path $PSScriptRoot 'generate-bindings.ps1') -WorkDirectory $workRoot
    $buildRoot=Join-Path $workRoot 'android-gradle-build'
    $library=Join-Path $workRoot 'target/debug/eyrax_mobile.dll'
    & (Join-Path $PSScriptRoot 'gradlew.bat') -p $PSScriptRoot --no-daemon --project-cache-dir (Join-Path $workRoot 'android-toolchain/project-cache') "-PeyraxBuildRoot=$buildRoot" "-PeyraxNativeLibrary=$library" "-PeyraxTestWork=$workRoot" :core:test --rerun-tasks
    if($LASTEXITCODE -ne 0){throw 'Falló la prueba Kotlin con biblioteca nativa.'}
    $result=Join-Path $buildRoot 'core/test-results/test/TEST-studio.eyrax.core.NativeVaultTest.xml'
    $report=[xml](Get-Content -LiteralPath $result -Raw)
    if($report.testsuite.tests -ne '7' -or $report.testsuite.failures -ne '0' -or $report.testsuite.errors -ne '0' -or $report.testsuite.skipped -ne '0'){
        throw 'Se esperaban exactamente siete pruebas Kotlin aprobadas, sin omisiones.'
    }
    $browser=[xml](Get-Content -LiteralPath (Join-Path $buildRoot 'core/test-results/test/TEST-studio.eyrax.core.EntryBrowserTest.xml') -Raw)
    if($browser.testsuite.tests -ne '2' -or $browser.testsuite.failures -ne '0' -or $browser.testsuite.errors -ne '0' -or $browser.testsuite.skipped -ne '0'){
        throw 'Se esperaban dos pruebas adicionales de búsqueda y navegación, sin omisiones.'
    }
    $countdown=[xml](Get-Content -LiteralPath (Join-Path $buildRoot 'core/test-results/test/TEST-studio.eyrax.core.TotpCountdownTest.xml') -Raw)
    if($countdown.testsuite.tests -ne '2' -or $countdown.testsuite.failures -ne '0' -or $countdown.testsuite.errors -ne '0' -or $countdown.testsuite.skipped -ne '0'){
        throw 'Se esperaban dos pruebas de vencimiento TOTP, sin omisiones.'
    }
    $master=[xml](Get-Content -LiteralPath (Join-Path $buildRoot 'core/test-results/test/TEST-studio.eyrax.core.MasterPhraseTest.xml') -Raw)
    if($master.testsuite.tests -ne '3' -or $master.testsuite.failures -ne '0' -or $master.testsuite.errors -ne '0' -or $master.testsuite.skipped -ne '0'){
        throw 'Se esperaban tres pruebas de límites UTF-8 de frase maestra, sin omisiones.'
    }
    'PASS: siete pruebas Kotlin contra Rust, dos de búsqueda/navegación, dos de vencimiento TOTP y tres de frase maestra.'
} finally {
    $env:JAVA_HOME=$previousJava
    $env:GRADLE_USER_HOME=$previousGradle
    $env:TEMP=$previousTemp
    $env:TMP=$previousTmp
}
