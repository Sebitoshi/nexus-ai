param([switch]$InicializarFirma)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$version=([xml](Get-Content android/AndroidManifest.xml -Raw)).manifest.versionCode
if ($version -notmatch '^[1-9]\d{0,8}$'){throw 'Version incorrecta'}
$work=Join-Path $env:TEMP ("nxwin-"+[guid]::NewGuid())
$files=Join-Path $work 'archivos'
New-Item $files -ItemType Directory | Out-Null
$exe="$PWD\target\Nexus-Setup-$version.exe"
$csc="$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
$refs='/r:System.IO.Compression.dll,System.IO.Compression.FileSystem.dll,System.Windows.Forms.dll,Microsoft.CSharp.dll'
[IO.File]::WriteAllText("$work\Instalar.cs",([IO.File]::ReadAllText("$PWD\Instalar.cs")).Replace('VERSION_NEXUS',$version),[Text.Encoding]::UTF8)
& $csc /nologo /target:winexe /platform:x64 $refs /define:INICIO "/out:$files\Inicio.exe" "$work\Instalar.cs"
if($LASTEXITCODE){throw 'Error en Inicio'}
Copy-Item target/debug/nexus-ai.exe,target/debug/nexus-editor.exe $files
Copy-Item target/debug/nexus-runtime $files -Recurse
$node="$files\nexus-runtime\node.exe"
if ($InicializarFirma) {
    & $node -e "const c=require('crypto'),f=require('fs');f.writeFileSync('.nexus-windows.pem', c.generateKeyPairSync('ed25519').privateKey.export({type:'pkcs8',format:'pem'}),{flag:'wx'})"
    if($LASTEXITCODE){throw 'No se pudo inicializar la firma'}
}
& $node -e "const f=require('fs'),c=require('crypto'),k=c.createPublicKey(f.readFileSync('.nexus-windows.pem')).export({type:'spki',format:'pem'});f.writeFileSync(process.argv[1],f.readFileSync('actualizar.cjs','utf8').replace('CLAVE_PUBLICA',k.replaceAll(String.fromCharCode(10),String.fromCharCode(92)+'n')))" "$files\actualizar.cjs"
if($LASTEXITCODE){throw 'Falta la clave de Windows'}
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($files,"$work\payload.zip",[IO.Compression.CompressionLevel]::Fastest,$false)
& $csc /nologo /target:winexe /platform:x64 $refs "/resource:$work\payload.zip,payload" "/out:$exe" "$work\Instalar.cs"
if($LASTEXITCODE){throw 'Error al compilar el instalador'}
$r=Start-Process -FilePath $exe -ArgumentList '--probar' -WindowStyle Hidden -Wait -PassThru
if($r.ExitCode -ne 0){throw 'Fallo de extraccion del instalador'}
& $node -e "const f=require('fs'),c=require('crypto'),a=require(process.argv[1]),p=process.argv[2],v=Number(process.argv[3]),b=f.readFileSync(p),s=c.sign(null,Buffer.concat([Buffer.from('NEXUS-WINDOWS-'+v+'\n'),b]),f.readFileSync('.nexus-windows.pem'));if(!a.verificar(b,s,v)||a.verificar(b,s,v+1))throw Error('firma');f.writeFileSync(p+'.sig',s)" "$files\actualizar.cjs" $exe $version
if($LASTEXITCODE){throw 'Fallo de firma'}
Write-Output $exe
