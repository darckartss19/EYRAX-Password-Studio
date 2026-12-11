param(
    [Parameter(Mandatory)][string]$PostgresBin,
    [Parameter(Mandatory)][string]$Dotnet,
    [Parameter(Mandatory)][string]$TestAssembly,
    [Parameter(Mandatory)][string]$WorkDirectory
)
$ErrorActionPreference='Stop'
$env:PGCONNECT_TIMEOUT='5'
$b=(Resolve-Path -LiteralPath $PostgresBin).Path
foreach($tool in 'initdb.exe','pg_ctl.exe','psql.exe') {
 if(!(Test-Path -LiteralPath (Join-Path $b $tool) -PathType Leaf)){throw "La distribución PostgreSQL debe incluir $tool."}
}
if(!(Test-Path -LiteralPath $Dotnet -PathType Leaf) -or !(Test-Path -LiteralPath $TestAssembly -PathType Leaf)){throw 'Falta el runtime .NET o el ensamblado de pruebas.'}
$d=New-Item -ItemType Directory (Join-Path (Resolve-Path -LiteralPath $WorkDirectory).Path "pg-api-$([guid]::NewGuid())")
$pw=[guid]::NewGuid().ToString('N')
Set-Content -NoNewline -Encoding ascii "$d/pw" $pw
& "$b/initdb.exe" -D "$d/data" -U postgres -A scram-sha-256 --pwfile="$d/pw" --no-locale -E UTF8 | Out-Null
if($LASTEXITCODE){exit $LASTEXITCODE}
$sock=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0)
$sock.Start()
$port=$sock.LocalEndpoint.Port
$sock.Stop()
try {
 # Do not let daemon-inherited stdout keep the PowerShell pipeline open.
 $start=Start-Process -FilePath "$b/pg_ctl.exe" -ArgumentList "-D `"$d/data`" -l `"$d/server.log`" -o `"-h 127.0.0.1 -p $port`" -w start" -WindowStyle Hidden -RedirectStandardOutput "$d/start.out" -RedirectStandardError "$d/start.err" -PassThru
 $null=$start.Handle # Windows PowerShell 5.1 only reports ExitCode if the handle was opened before exit.
 if(!$start.WaitForExit(30000)){throw 'PostgreSQL no terminó el arranque dentro del plazo.'}
 if($start.ExitCode -ne 0){throw 'No se pudo iniciar PostgreSQL; revisa start.err en la carpeta de prueba.'}
 $env:PGHOST='127.0.0.1'
 $env:PGPORT="$port"
 $env:PGUSER='postgres'
 $env:PGPASSWORD=$pw
 $env:PGDATABASE='postgres'
 $svc=$PSScriptRoot
 foreach($n in '001_replica','002_pull','003_roles','004_devices','005_shares'){
   & "$b/psql.exe" -Xq -v ON_ERROR_STOP=1 -f "$svc/$n.sql"
   if($LASTEXITCODE){exit $LASTEXITCODE}
 }
 $rolePw=[guid]::NewGuid().ToString('N')
 $devicePw=[guid]::NewGuid().ToString('N')
 $sharePw=[guid]::NewGuid().ToString('N')
 @"
CREATE ROLE eyrax_test LOGIN PASSWORD '$rolePw' IN ROLE eyrax_sync_api;
CREATE ROLE eyrax_device_test LOGIN PASSWORD '$devicePw' IN ROLE eyrax_sync_device_admin;
CREATE ROLE eyrax_share_test LOGIN PASSWORD '$sharePw' IN ROLE eyrax_sync_shares;
INSERT INTO eyrax_sync.vaults(id, owner_id) VALUES ('00000000-0000-4000-8000-000000000001','00000000-0000-4000-8000-000000000002');
INSERT INTO eyrax_sync.devices(id, owner_id, revoked_at) VALUES
('00000000-0000-4000-8000-000000000003','00000000-0000-4000-8000-000000000002',NULL),
('00000000-0000-4000-8000-000000000004','00000000-0000-4000-8000-000000000002',NULL),
('00000000-0000-4000-8000-000000000005','00000000-0000-4000-8000-000000000006',NULL),
('00000000-0000-4000-8000-000000000009','00000000-0000-4000-8000-000000000002',now());
"@ | & "$b/psql.exe" -Xq -v ON_ERROR_STOP=1
 if($LASTEXITCODE){exit $LASTEXITCODE}
 $env:ConnectionStrings__Sync="Host=127.0.0.1;Port=$port;Database=postgres;Username=eyrax_test;Password=$rolePw"
 $env:ConnectionStrings__DeviceAdmin="Host=127.0.0.1;Port=$port;Database=postgres;Username=eyrax_device_test;Password=$devicePw"
 $env:ConnectionStrings__Shares="Host=127.0.0.1;Port=$port;Database=postgres;Username=eyrax_share_test;Password=$sharePw"
 & $Dotnet $TestAssembly
 $result=$LASTEXITCODE
} finally {
 if(Test-Path -LiteralPath "$d/data/postmaster.pid") { & "$b/pg_ctl.exe" -D "$d/data" -m fast -w stop }
 Remove-Item -LiteralPath "$d/pw"
}
exit $result
