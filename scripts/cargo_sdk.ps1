# Runs cargo with the OpenPluginSDK and GoodLookinDri path patches on Windows.
# Usage (from plugin/): ..\scripts\cargo_sdk.ps1 test --release
$ErrorActionPreference = 'Stop'

function Find-Sdk {
    if ($env:OPENPLUGIN_SDK -and (Test-Path -LiteralPath (Join-Path $env:OPENPLUGIN_SDK 'crates\openplugin\Cargo.toml'))) {
        return (Resolve-Path -LiteralPath $env:OPENPLUGIN_SDK).Path
    }
    $root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
    $candidates = @(
        (Join-Path $root '..\OpenPluginSDK'),
        (Join-Path $root '..\..\OpenPluginSDK'),
        (Join-Path $root '..\Dependencies\OpenPluginSDK'),
        (Join-Path $root '..\..\Dependencies\OpenPluginSDK'),
        (Join-Path $env:USERPROFILE 'Dependencies\OpenPluginSDK')
    )
    foreach ($dir in $candidates) {
        if (Test-Path -LiteralPath (Join-Path $dir 'crates\openplugin\Cargo.toml')) {
            return (Resolve-Path -LiteralPath $dir).Path
        }
    }
    throw 'OpenPluginSDK not found; set OPENPLUGIN_SDK'
}

if ($args.Count -lt 1) {
    throw 'usage: scripts\cargo_sdk.ps1 <cargo subcommand> [args...]'
}
$sdk = (Find-Sdk) -replace '\\', '/'
$sub = $args[0]
$rest = if ($args.Count -gt 1) { $args[1..($args.Count - 1)] } else { @() }
& cargo $sub `
    --config "patch.crates-io.openplugin.path='$sdk/crates/openplugin'" `
    --config "patch.crates-io.goodlookindri-shell.path='$sdk/crates/goodlookindri/shell'" `
    @rest
exit $LASTEXITCODE
