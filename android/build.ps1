param([string]$Tools="$env:TEMP\nxapk", [switch]$InicializarFirma)
$ErrorActionPreference='Stop'
function Checked([scriptblock]$action){ & $action; if($LASTEXITCODE){throw "Falló $action"} }
$root=$PSScriptRoot
$jdk=(Get-ChildItem $Tools -Directory -Filter 'jdk-17*' | Select-Object -First 1).FullName
$bin="$Tools\android-15"
$jar="$Tools\android-35\android.jar"
$sys="$Tools\rust-std-1.101.0-aarch64-linux-android\rust-std-aarch64-linux-android"
$llama="$Tools\llama-b13735"
$work=Join-Path $Tools ([guid]::NewGuid())
$libs="$work\lib\arm64-v8a"
New-Item -Type Directory -Path $libs,"$work\classes","$work\assets" | Out-Null
$env:Path="$jdk\bin;$env:USERPROFILE\.cargo\bin;C:\Program Files\LLVM\bin;$env:Path"
$env:JAVA_HOME=$jdk
$version=([xml](Get-Content "$root\AndroidManifest.xml" -Raw)).manifest.versionCode
$out=Join-Path $root "..\target\Nexus-Mobile-$version.apk"
Push-Location $work
try{
    $libFiles=@(
        'libggml-base.so','libggml-cpu-android_armv8.0_1.so','libggml-rpc.so','libggml.so',
        'libllama.so','libllama-common.so','libmtmd.so','libllama-server-impl.so'
    )
    foreach($file in $libFiles){ Copy-Item "$llama\$file" "$libs\$file" }
    Copy-Item "$llama\llama-server" "$libs\libllama-server-exec.so"
    $strip=Join-Path 'C:\Program Files\LLVM\bin' 'llvm-strip.exe'
    if(Test-Path $strip){
        foreach($file in (Get-ChildItem $libs -Filter '*.so')){
            & $strip --strip-unneeded $file.FullName 2>$null
        }
    }
    Checked { rustc --edition=2021 --target aarch64-linux-android --sysroot $sys --crate-type lib --emit=obj -C panic=abort -C opt-level=3 -C relocation-model=pic "$root\lib.rs" -o nexus.o }
    Checked { ld.lld -shared -z defs -z max-page-size=16384 -soname libnexus.so nexus.o "-L$libs" -l:libggml-base.so -l:libggml-cpu-android_armv8.0_1.so -l:libggml-rpc.so -o "$libs\libnexus.so" }
    Checked { java -jar "$Tools\ecj.jar" -1.8 -encoding UTF-8 -bootclasspath "$jar;$bin\core-lambda-stubs.jar" -d classes "$root\Main.java" "$root\Actualizador.java" "$root\Lan.java" "$root\NodoRed.java" "$root\Host.java" "$root\HostService.java" "$root\Worker.java" }
    Checked { jar cf classes.jar -C classes . }
    Checked { java -cp "$bin\lib\d8.jar" com.android.tools.r8.D8 --min-api 28 --lib $jar --output . classes.jar }
    Checked { & "$bin\aapt2.exe" link -I $jar --manifest "$root\AndroidManifest.xml" -o app.apk }
    Copy-Item "$root\..\crates\nexus-ui\ui\movil.html" "$work\assets\movil.html"
    Checked { jar uf app.apk classes.dex lib assets }
    Checked { & "$bin\zipalign.exe" -f 4 app.apk aligned.apk }
    $ks=Join-Path $root '..\.nexus-release.p12'
    $secret=Join-Path $root '..\.env'
    if($InicializarFirma){
        if((Test-Path $ks) -or (Test-Path $secret)){throw 'Firma existente. No se reemplazará.'}
        $env:NX_SIGN=[guid]::NewGuid().ToString('N')
        "NX_SIGN=$env:NX_SIGN" | Out-File $secret -Encoding ASCII -NoClobber
        Checked { keytool -genkeypair -storetype PKCS12 -keystore $ks -storepass:env NX_SIGN -keypass:env NX_SIGN -alias nexus -keyalg RSA -keysize 3072 -validity 12000 -dname "CN=NEXUS AI Mobile" }
    }else{
        if(!(Test-Path $ks) -or !(Test-Path $secret)){throw 'Falta la firma original. Restaura el respaldo.'}
        if(!((Get-Content $secret -Raw) -match '(?m)^NX_SIGN=([^\r\n]+)')){throw 'Falta NX_SIGN'}
        $env:NX_SIGN=$Matches[1]
    }
    Checked { java -jar "$bin\lib\apksigner.jar" sign --ks $ks --ks-pass env:NX_SIGN --out $out aligned.apk }
    Checked { java -jar "$bin\lib\apksigner.jar" verify --print-certs --verbose $out }
}finally{$env:NX_SIGN=$null;Pop-Location}
