# Builds Sp9ceVerb on Windows x64 (CLAP, LV2 and VST3) through OpenPluginSDK's
# Windows packager (MSVC, static CRT, path-remapped, verified).
#   scripts\build_windows.ps1              build dist\windows\Sp9ceVerb.{clap,lv2,vst3}
#   scripts\build_windows.ps1 -Install     also copy into user plug-in folders only
[CmdletBinding()]
param(
    [switch]$Install,
    [string]$Formats = 'clap,lv2,vst3',
    [string]$OpenPluginSdk = $env:OPENPLUGIN_SDK,
    [string]$Vst3Sdk = $env:VST3_SDK,
    [string]$Out = '',
    [string]$WorkDir = ''
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

function Find-Dep([string]$override, [string[]]$relPaths, [string]$sentinel) {
    if ($override -and (Test-Path -LiteralPath (Join-Path $override $sentinel))) {
        return (Resolve-Path -LiteralPath $override).Path
    }
    $bases = @(
        (Join-Path $root '..'),
        (Join-Path $root '..\..'),
        (Join-Path $root '..\Dependencies'),
        (Join-Path $root '..\..\Dependencies'),
        (Join-Path $root '..\SDKs'),
        (Join-Path $root '..\..\SDKs'),
        (Join-Path $env:USERPROFILE 'Dependencies'),
        (Join-Path $env:USERPROFILE 'SDKs')
    )
    foreach ($base in $bases) {
        foreach ($rel in $relPaths) {
            $dir = Join-Path $base $rel
            if (Test-Path -LiteralPath (Join-Path $dir $sentinel)) {
                return (Resolve-Path -LiteralPath $dir).Path
            }
        }
    }
    return $null
}

$sdk = Find-Dep $OpenPluginSdk @('OpenPluginSDK') 'crates\openplugin\Cargo.toml'
if (-not $sdk) { throw 'OpenPluginSDK not found; set OPENPLUGIN_SDK or pass -OpenPluginSdk' }

$needVst3 = ($Formats -split ',') -contains 'vst3'
$vst3 = $null
if ($needVst3) {
    $vst3 = Find-Dep $Vst3Sdk @('vst3sdk', 'clap-wrapper\build\cpm\vst3sdk') 'public.sdk\source\main\dllmain.cpp'
    if (-not $vst3) { throw 'VST3 SDK not found; set VST3_SDK or pass -Vst3Sdk' }
}

$manifest = Join-Path $root 'plugin\Cargo.toml'
$version = (Select-String -Path $manifest -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value

if (-not $Out) { $Out = Join-Path $root 'dist\windows' }
if (-not $WorkDir) { $WorkDir = Join-Path $root 'plugin\target\windows-build' }
New-Item -ItemType Directory -Force -Path $Out, (Join-Path $WorkDir '.cargo') | Out-Null
$Out = (Resolve-Path -LiteralPath $Out).Path
$WorkDir = (Resolve-Path -LiteralPath $WorkDir).Path

# Cargo reads .cargo/config.toml from the working directory, supplying the SDK
# patches without modifying any file in the repository.
$sdkToml = $sdk -replace '\\', '/'
$patchToml = @"
[patch.crates-io]
openplugin = { path = '$sdkToml/crates/openplugin' }
goodlookindri-shell = { path = '$sdkToml/crates/goodlookindri/shell' }
"@
[IO.File]::WriteAllText((Join-Path $WorkDir '.cargo\config.toml'), $patchToml, (New-Object Text.UTF8Encoding $false))

$buildArgs = @{
    ManifestPath = $manifest
    Name         = 'Sp9ceVerb'
    Version      = $version
    Manufacturer = 'OpenGrid'
    BundleId     = 'com.opengrid.sp9ceverb'
    TtlBin       = 'sp9ceverb-lv2-ttl'
    Editor       = $true
    Tail         = $true
    Formats      = $Formats
    Out          = $Out
    WorkDir      = $WorkDir
}
if ($vst3) { $buildArgs['Vst3Sdk'] = $vst3 }

Push-Location $WorkDir
try {
    & (Join-Path $sdk 'scripts\windows\build_plugin.ps1') @buildArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}

if ($Install) {
    $common = Join-Path $env:LOCALAPPDATA 'Programs\Common'
    if (Test-Path -LiteralPath (Join-Path $Out 'Sp9ceVerb.clap')) {
        $dst = Join-Path $common 'CLAP'
        New-Item -ItemType Directory -Force -Path $dst | Out-Null
        Copy-Item -LiteralPath (Join-Path $Out 'Sp9ceVerb.clap') -Destination (Join-Path $dst 'Sp9ceVerb.clap') -Force
        Write-Output "installed $dst\Sp9ceVerb.clap"
    }
    if (Test-Path -LiteralPath (Join-Path $Out 'Sp9ceVerb.vst3')) {
        $dst = Join-Path $common 'VST3'
        New-Item -ItemType Directory -Force -Path $dst | Out-Null
        $target = Join-Path $dst 'Sp9ceVerb.vst3'
        if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
        Copy-Item -LiteralPath (Join-Path $Out 'Sp9ceVerb.vst3') -Destination $target -Recurse
        Write-Output "installed $target"
    }
    if (Test-Path -LiteralPath (Join-Path $Out 'Sp9ceVerb.lv2')) {
        $dst = Join-Path $env:APPDATA 'LV2'
        New-Item -ItemType Directory -Force -Path $dst | Out-Null
        $target = Join-Path $dst 'Sp9ceVerb.lv2'
        if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
        Copy-Item -LiteralPath (Join-Path $Out 'Sp9ceVerb.lv2') -Destination $target -Recurse
        Write-Output "installed $target"
    }
}
