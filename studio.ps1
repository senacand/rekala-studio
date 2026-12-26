# SPDX-License-Identifier: MPL-2.0
# Forward Cargo's flags verbatim. Advanced PowerShell parameter binding
# mistakes -p (package) for -ProgressAction or -PipelineVariable.
param()
[string[]] $CargoArgs = $args
$ErrorActionPreference = 'Stop'
$toolHome = Join-Path $PSScriptRoot '.tools'
$originalPath = $env:Path
$originalCargo = $env:CARGO_HOME
$originalRustup = $env:RUSTUP_HOME
Push-Location -LiteralPath $PSScriptRoot
try {
    if (Test-Path -LiteralPath "$toolHome/cargo/bin/cargo.exe" -PathType Leaf) {
        $env:CARGO_HOME = "$toolHome/cargo"
        $env:RUSTUP_HOME = "$toolHome/rustup"
        $env:Path = "$env:CARGO_HOME/bin;$env:Path"
    }
    if (!$CargoArgs) { $CargoArgs = @('run','--locked') }
    & cargo.exe @CargoArgs
    if ($LASTEXITCODE) { throw "Cargo failed with code $LASTEXITCODE" }
} finally {
    Pop-Location
    $env:Path = $originalPath
    $env:CARGO_HOME = $originalCargo
    $env:RUSTUP_HOME = $originalRustup
}
