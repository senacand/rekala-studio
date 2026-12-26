# SPDX-License-Identifier: MPL-2.0
# Prepare optional Windows development inputs inside this checkout.
[CmdletBinding()]
param(
    [string]$Python = 'python.exe',
    [switch]$WithDxc,
    [switch]$Offline
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$cache = Join-Path $root '.tools'
$runtime = Join-Path $root 'Runtime'
$null = [IO.Directory]::CreateDirectory($cache)

function Get-VerifiedInput {
    param([string]$Name, [uri]$Url, [string]$Digest)
    if ($Name -notmatch '^[a-zA-Z0-9_.+-]+$' -or $Url.Scheme -ne 'https' -or $Digest -notmatch '^[a-f0-9]{64}$') {
        throw "Invalid dependency entry for $Name"
    }
    $path = Join-Path $cache $Name
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) {
        if ($Offline) { throw "Missing offline input $path" }
        $temp = Join-Path $cache ([guid]::NewGuid().ToString('N') + '.download')
        Write-Host "Downloading $Name"
        try {
            Invoke-WebRequest -Uri $Url -OutFile $temp -TimeoutSec 300
            if ((Get-FileHash -LiteralPath $temp -Algorithm SHA256).Hash -ne $Digest) {
                throw "Downloaded file does not match the pinned checksum for $Name"
            }
            [IO.File]::Move($temp, $path)
        } finally {
            if (Test-Path -LiteralPath $temp -PathType Leaf) { Remove-Item -LiteralPath $temp }
        }
    }
    if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $Digest) {
        throw "Unexpected checksum. Check the cached input $path"
    }
    return $path
}

$pins = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'runtime_inputs.json') | ConvertFrom-Json
foreach ($pin in $pins.PSObject.Properties.Value) {
    $null = Get-VerifiedInput $pin.file $pin.url $pin.sha256
}
$builder = Join-Path $PSScriptRoot 'prepare_runtime.py'
if (!(Test-Path -LiteralPath $runtime)) {
    & $Python -I -B -X utf8 $builder --output $runtime
    if ($LASTEXITCODE) { throw 'Could not prepare Python. Use a trusted Python 3.12 interpreter.' }
}
& (Join-Path $runtime 'python.exe') -I -B -X utf8 $builder --verify $runtime
if ($LASTEXITCODE) {
    throw 'The existing Runtime did not pass verification. Move it aside and retry.'
}

if ($WithDxc) {
    $url = 'https://github.com/microsoft/DirectXShaderCompiler/releases/download/v1.10.2611/dxc_2026_11_26.zip'
    $archive = Get-VerifiedInput 'dxc_2026_11_26.zip' $url 'c3a3a2ae487b80907671eb2b141749a875fe316f50de228d1bf20eb96374f113'
    $output = Join-Path $cache 'dxc'
    if (!(Test-Path -LiteralPath $output)) {
        Expand-Archive -LiteralPath $archive -DestinationPath $output
    }
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        foreach ($name in 'bin/x64/dxc.exe','bin/x64/dxcompiler.dll','bin/x64/dxil.dll','LICENCE-MIT.txt','LICENSE-LLVM.txt','LICENSE-MS.txt') {
            $file = Join-Path $output $name
            # Microsoft's ZIP uses Windows separators in the central directory.
            $entry = $zip.GetEntry($name)
            if (!$entry) { $entry = $zip.GetEntry($name.Replace('/', '\')) }
            if (!$entry) { throw "Missing DXC archive member $name" }
            $stream = $entry.Open()
            try {
                $expected = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash
            } finally {
                $stream.Dispose()
            }
            if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $expected) {
                throw "Check the DXC installation at $file"
            }
        }
    } finally {
        $zip.Dispose()
    }
    Write-Host 'Verified the DirectX Shader Compiler and notices.'
}

foreach ($name in 'ffmpeg.exe','ffprobe.exe') {
    if (!(Get-Command -Name $name -CommandType Application -ErrorAction SilentlyContinue)) {
        Write-Warning "$name is missing from PATH. See tools/media/README.md for debug and release options."
    }
}
