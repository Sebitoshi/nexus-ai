$ErrorActionPreference = 'Stop'
$root = @("$env:LOCALAPPDATA\Programs\Microsoft VS Code", "$env:ProgramFiles\Microsoft VS Code") |
    Where-Object { Test-Path -LiteralPath "$_\bin\code.cmd" } | Select-Object -First 1
if (!$root) { Write-Output 'MISSING'; exit 1 }
$cli = Join-Path $root 'bin\code.cmd'
$work = Join-Path ([IO.Path]::GetTempPath()) ('nexus-code-' + [guid]::NewGuid())
try {
$ext = Join-Path $work 'extension'
[IO.Directory]::CreateDirectory($ext) | Out-Null
$vsix = Join-Path $work 'nexus-local.vsix'
$manifest = $env:NX_JSON | ConvertFrom-Json
[IO.File]::WriteAllText("$ext\package.json",$env:NX_JSON)
[IO.File]::WriteAllText("$ext\extension.js",$env:NX_JS)
[IO.File]::Copy($env:NX_EXE,"$ext\nexus-ai.exe")
$env:NX_JS = $env:NX_JSON = $env:NX_EXE = $null
[IO.File]::WriteAllText("$work\extension.vsixmanifest",@"
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
<Metadata><Identity Language="es-ES" Id="$($manifest.name)" Version="$($manifest.version)" Publisher="$($manifest.publisher)"/>
<DisplayName>NEXUS AI local</DisplayName><Description xml:space="preserve">Asistente local</Description>
<Properties><Property Id="Microsoft.VisualStudio.Code.Engine" Value="$($manifest.engines.vscode)"/></Properties></Metadata>
<Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
<Dependencies/><Assets><Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/></Assets></PackageManifest>
"@)
[IO.File]::WriteAllText("$work\[Content_Types].xml",'<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="json" ContentType="application/json"/><Default Extension="js" ContentType="application/javascript"/><Default Extension="exe" ContentType="application/octet-stream"/><Default Extension="vsixmanifest" ContentType="text/xml"/></Types>')
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip=[IO.Compression.ZipFile]::Open($vsix,'Create')
try {
    foreach($file in 'extension.vsixmanifest','[Content_Types].xml','extension/package.json','extension/extension.js','extension/nexus-ai.exe'){
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,"$work\$file",$file) | Out-Null
    }
} finally { $zip.Dispose() }
$ErrorActionPreference='Continue'
foreach($isolated in $false,$true){
    $options=@()
    if($isolated){
        $profileDir=Join-Path ([IO.Path]::GetTempPath()) 'nexus-vscode'
        $options=@('--extensions-dir',"$profileDir\extensions",'--user-data-dir',"$profileDir\profile")
    }
    & $cli @options --install-extension $vsix 2>&1 | Out-Null
    if($LASTEXITCODE -ne 0){continue}
    $list=& $cli @options --list-extensions --show-versions 2>$null
    if($list -notcontains "$($manifest.publisher).$($manifest.name)@$($manifest.version)"){continue}
    $launch = if($isolated){'--extensions-dir "'+$profileDir+'\extensions" --user-data-dir "'+$profileDir+'\profile"'}else{'--reuse-window'}
    $p=Start-Process -FilePath "$root\Code.exe" -ArgumentList $launch -PassThru -ErrorAction Stop
    if($isolated){Write-Output 'ISOLATED'}else{Write-Output 'OK'}
    exit 0
}
exit 1
} finally {
    foreach($file in 'extension.vsixmanifest','[Content_Types].xml','extension/package.json','extension/extension.js','extension/nexus-ai.exe','nexus-local.vsix'){
        [IO.File]::Delete((Join-Path $work $file))
    }
    if([IO.Directory]::Exists($ext)){[IO.Directory]::Delete($ext)}
    if([IO.Directory]::Exists($work)){[IO.Directory]::Delete($work)}
}
