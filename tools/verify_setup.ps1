# SPDX-License-Identifier: MPL-2.0
# For a locally compiled windows_release.py distribution only. The check
# switch stops Setup before installation. Never use a silent-install flag.
[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$Release)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$dir = (Resolve-Path -LiteralPath $Release).Path
$dist = (Resolve-Path -LiteralPath (Join-Path $root "dist")).Path
if (-not $dir.StartsWith($dist + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Select an output directory below dist.'
}
$null=[IO.Directory]::CreateDirectory((Join-Path $root 'work'))
$version=(& (Join-Path $root 'Runtime\python.exe') -I -B -X utf8 (Join-Path $PSScriptRoot 'release_version.py'))
if ($LASTEXITCODE -or !$version) { throw 'Unable to read the product version.' }
$prefix="Rekala-Studio-$version-Windows-x64"
$installer=$null
$zip=$null
$hashes=Get-Content -LiteralPath (Join-Path $dir 'SHA256SUMS.txt')
foreach ($row in $hashes) {
    if ($row -notmatch '^([a-f0-9]{64})  ([a-zA-Z0-9.-]+)$') { throw 'Invalid distribution manifest' }
    $hash=$Matches[1]
    $name=$Matches[2]
    $file=Join-Path $dir $name
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $hash) { throw "File changed: $name" }
    if ($name -ceq "$prefix-Setup.exe") { $installer=$file }
    if ($name -ceq "$prefix-Portable.zip") { $zip=$file }
}
if (!$installer -or !$zip) { throw "Missing Rekala Studio release artifacts" }
Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive=[System.IO.Compression.ZipFile]::OpenRead($zip)
try {
    $count=$archive.Entries.Count
    $hash=[Security.Cryptography.SHA256]::Create()
    $stream=$archive.GetEntry('Rekala Studio/SHA256SUMS.txt').Open()
    try {
        $digest=([BitConverter]::ToString($hash.ComputeHash($stream))).Replace('-','').ToLowerInvariant()
    } finally {
        $stream.Dispose()
        $hash.Dispose()
    }
} finally {
    $archive.Dispose()
}
$check=Join-Path $root ("work\verify-setup-"+[guid]::NewGuid().ToString("N")+".log")
$process=Start-Process -FilePath $installer -WindowStyle Hidden -PassThru -ArgumentList "/MVVerifyPayload=1 /NORESTART /LOG=""$check"""
if (!$process.WaitForExit(120000)) {
    throw "Setup check timed out. Check PID $($process.Id) and $check"
}
$pass="Rekala Studio verified payload $count $digest"
if (!(Select-String -LiteralPath $check -SimpleMatch $pass)) {
    Get-Content -LiteralPath $check -Tail 10
    throw "Setup did not confirm extraction. Read $check"
}
$retired = @(Get-Content -LiteralPath (Join-Path $PSScriptRoot 'setup\RetiredPython.txt'))
$preflight = "Rekala Studio verified runtime preflight $($retired.Count)"
if (!$retired.Count -or !(Select-String -LiteralPath $check -SimpleMatch $preflight)) {
    throw "Setup did not confirm the runtime upgrade check. Read $check"
}
$transaction = 'Rekala Studio verified upgrade rollback and commit'
if (!(Select-String -LiteralPath $check -SimpleMatch $transaction)) {
    throw "Setup did not confirm runtime recovery. Read $check"
}
if (!(Select-String -LiteralPath $check -SimpleMatch 'Rekala Studio verified both installation names')) {
    throw "Setup did not verify both the previous and current executable names. Read $check"
}
$updates = 'Rekala Studio verified update versions and file locks'
if (!(Select-String -LiteralPath $check -SimpleMatch $updates)) {
    throw "Setup did not verify version checks and Windows file locks. Read $check"
}
Write-Output $updates
Write-Output $transaction
Write-Output $preflight
Write-Output $pass
Write-Output $check
