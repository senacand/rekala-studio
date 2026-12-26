# SPDX-License-Identifier: MPL-2.0
# Windows development check. Uses the same locked workspace as studio.ps1.
# Add -WithBridge to verify the Python adapter against the Rust operation registry.
param([switch] $WithBridge)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$studio = Join-Path $root 'studio.ps1'
$originalPath = $env:Path
$originalCargo = $env:CARGO_HOME
$originalRustup = $env:RUSTUP_HOME

function Test-UiBoundary {
    # The gallery can open a window via its dev-dependency. Editor controls
    # must remain testable without a window, renderer or project.
    $tree = & $studio tree --locked -p rekala-ui --edges normal --prefix none
    $forbidden = $tree | Where-Object { $_ -match '^(rekala-studio|eframe|egui-wgpu|egui-winit|wgpu|rodio|rfd|winit) v' }
    if ($forbidden) {
        throw "Move the editor or platform dependency out of rekala-ui. $($forbidden -join ', ')"
    }
}

function Test-HeadlessBuild {
    param([string] $Name, [string[]] $Features)
    Write-Host "Checking $Name without the desktop"
    # Check normal dependencies including transitive ones. Examples and dev
    # tools may still use UI libraries without affecting a headless consumer.
    $tree = & $studio tree --locked --no-default-features @Features --edges normal --prefix none
    $unexpected = $tree | Where-Object { $_ -match '^(eframe|egui|egui-wgpu|egui-winit|rfd|rodio|winit) v' }
    if ($unexpected) {
        throw "The $Name build now imports desktop dependencies. $($unexpected -join ', ')"
    }
    & $studio clippy --locked --no-default-features @Features --all-targets '--' '-Dwarnings'
    & $studio test --locked --no-default-features @Features --lib --tests '--' --quiet
}

Push-Location -LiteralPath $root
try {
    if (!(Test-Path -LiteralPath $studio -PathType Leaf)) { throw 'Missing studio.ps1' }
    & (Join-Path $PSScriptRoot 'check_contributor_docs.ps1')
    Write-Host 'Checking formatting'
    & $studio fmt --all '--' --check
    Write-Host 'Checking the independent UI components'
    Test-UiBoundary
    & $studio clippy --locked -p rekala-ui --all-targets '--' '-Dwarnings'
    & $studio test --locked -p rekala-ui '--' --quiet
    Test-HeadlessBuild -Name Core -Features @()
    Test-HeadlessBuild -Name MCP -Features @('--features', 'mcp')
    Write-Host 'Checking the desktop with shader tools'
    & $studio clippy --locked --all-targets --features shader-tools '--' '-Dwarnings'
    & $studio test --locked --features shader-tools --lib --bins --tests '--' --quiet
    # The release profile omits the debug capture/exercise switches.
    & $studio clippy --locked --release --features shader-tools --bin rekala-studio '--' '-Dwarnings'

    if ($WithBridge) {
        $python = $env:REKALA_STUDIO_TEST_PYTHON
        if (!$python) { $python = Join-Path $root 'Runtime/python.exe' }
        if (!(Test-Path -LiteralPath $python -PathType Leaf)) {
            throw 'Place the runtime in Runtime or set REKALA_STUDIO_TEST_PYTHON to an absolute Python executable path.'
        }
        Write-Host 'Checking Python stdio and the Rust operation contract'
        & $python -I -B -X utf8 tools/bridge/test_bridge.py
        if ($LASTEXITCODE) { throw "The bridge tests failed with code $LASTEXITCODE" }
        & $studio test --locked --no-default-features --features mcp --lib stdio_matches_app '--' --ignored
    }
    Write-Host 'Architecture checks passed'
} finally {
    Pop-Location
    $env:Path = $originalPath
    $env:CARGO_HOME = $originalCargo
    $env:RUSTUP_HOME = $originalRustup
}
