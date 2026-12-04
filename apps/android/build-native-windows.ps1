param(
    [Parameter(Mandatory)][string]$WorkDirectory,
    [Parameter(Mandatory)][string]$AndroidSdk,
    [ValidateSet('arm64-v8a','x86_64')][string[]]$Abis=@('arm64-v8a','x86_64')
)
$ErrorActionPreference='Stop'
$workRoot=(Resolve-Path -LiteralPath $WorkDirectory).Path
$sdk=(Resolve-Path -LiteralPath $AndroidSdk).Path
$root=(Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$bin=Join-Path $sdk 'ndk/28.2.13676358/toolchains/llvm/prebuilt/windows-x86_64/bin'
foreach($tool in 'clang.exe','llvm-ar.exe','llvm-readelf.exe','llvm-nm.exe'){
    if(!(Test-Path -LiteralPath (Join-Path $bin $tool) -PathType Leaf)){throw 'Se requiere Android NDK 28.2.13676358 para Windows.'}
}
$previousTarget=$env:CARGO_TARGET_DIR
$previousTemp=$env:TEMP
$previousTmp=$env:TMP
try {
    $env:TEMP=Join-Path $workRoot 'runtime-temp'
    New-Item -ItemType Directory -Path $env:TEMP -Force|Out-Null
    $env:TMP=$env:TEMP
    $env:CARGO_TARGET_DIR=Join-Path $workRoot 'target-android'
    foreach($abi in $Abis){
        $triple=if($abi -eq 'arm64-v8a'){'aarch64-linux-android'}else{'x86_64-linux-android'}
        $key=$triple.Replace('-','_')
        $cargoKey=$key.ToUpperInvariant()
        $settings=@{
            "CARGO_TARGET_${cargoKey}_LINKER"=(Join-Path $bin 'clang.exe')
            "CARGO_TARGET_${cargoKey}_RUSTFLAGS"="-C link-arg=--target=${triple}26 -C link-arg=-Wl,-z,max-page-size=16384"
            "CC_$key"=(Join-Path $bin "${triple}26-clang.cmd")
            "AR_$key"=(Join-Path $bin 'llvm-ar.exe')
        }
        $previous=@{}
        foreach($name in $settings.Keys){$previous[$name]=[Environment]::GetEnvironmentVariable($name,'Process');[Environment]::SetEnvironmentVariable($name,$settings[$name],'Process')}
        try {
            & cargo build --locked --manifest-path (Join-Path $root 'Cargo.toml') -p eyrax-mobile --lib --release --target $triple
            if($LASTEXITCODE -ne 0){throw "No se pudo compilar la biblioteca $abi."}
            $library=Join-Path $env:CARGO_TARGET_DIR "$triple/release/libeyrax_mobile.so"
            $bytes=[IO.File]::ReadAllBytes($library)
            $machine=if($abi -eq 'arm64-v8a'){183}else{62}
            if($bytes.Length -lt 64 -or $bytes[0] -ne 127 -or [Text.Encoding]::ASCII.GetString($bytes,1,3) -ne 'ELF' -or $bytes[4] -ne 2 -or [BitConverter]::ToUInt16($bytes,18) -ne $machine){throw 'El binario no es ELF de 64 bits para la arquitectura esperada.'}
            $headers=& (Join-Path $bin 'llvm-readelf.exe') -l -W $library
            if($LASTEXITCODE -ne 0){throw 'No se pudieron inspeccionar los segmentos ELF.'}
            $loads=@($headers|Where-Object {$_ -match '^\s+LOAD\s'})
            if(!$loads.Count){throw 'La biblioteca no contiene segmentos cargables.'}
            foreach($load in $loads){
                $alignment=($load.Trim() -split '\s+')[-1]
                if([Convert]::ToInt64($alignment.Replace('0x',''),16) -lt 16384){throw 'La biblioteca no está alineada para páginas de 16 KB.'}
            }
            $symbols=& (Join-Path $bin 'llvm-nm.exe') --dynamic --defined-only $library
            if($LASTEXITCODE -ne 0 -or !($symbols -match 'uniffi_eyrax_mobile_fn_constructor_mobilevault_new')){throw 'Falta el constructor exportado del puente móvil.'}
            $destination=Join-Path $workRoot "android-native-libs/$abi"
            New-Item -ItemType Directory -Path $destination -Force|Out-Null
            Copy-Item -LiteralPath $library -Destination $destination
            Get-FileHash -LiteralPath (Join-Path $destination 'libeyrax_mobile.so') -Algorithm SHA256
        } finally {
            foreach($name in $previous.Keys){[Environment]::SetEnvironmentVariable($name,$previous[$name],'Process')}
        }
    }
} finally {
    $env:CARGO_TARGET_DIR=$previousTarget
    $env:TEMP=$previousTemp
    $env:TMP=$previousTmp
}
