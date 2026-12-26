# SPDX-License-Identifier: MPL-2.0
# Test the installed layout without inheriting a developer's media tools.
param(
    [Parameter(Mandatory=$true)] [string] $Build,
    [ValidateSet("vulkan","dx12")] [string] $Backend = "vulkan",
    [ValidateSet("skill_check","looks_check","surface_check")] [string] $Check = "skill_check",
    [string] $SkillPath = ""
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$buildPath = (Resolve-Path -LiteralPath $Build).Path
$runtime = Join-Path $buildPath "Runtime"
$python = Join-Path $runtime "python.exe"
$skill = if ($SkillPath) { (Resolve-Path -LiteralPath $SkillPath).Path } else { Join-Path $buildPath "Skills/rekala-studio" }
$exe = Join-Path $buildPath "Rekala Studio.exe"
$scriptPath = Join-Path $PSScriptRoot ($Check + ".py")
foreach ($item in @($python,$exe,$scriptPath,(Join-Path $skill 'SKILL.md'))) {
    if (!(Test-Path -LiteralPath $item -PathType Leaf)) { throw "Missing $item" }
}

$name = 'release-' + $Backend + '-' + [guid]::NewGuid().ToString('N').Substring(0,10)
$lab = New-Item -ItemType Directory -Path (Join-Path $root "work/$name") -ErrorAction Stop
$case = Join-Path $lab.FullName 'Test Cut 東京'
Write-Output $lab.FullName
$previous = @{}
foreach ($key in "Path","DXC","WGPU_BACKEND","REKALA_STUDIO_SHADER_CACHE","REKALA_STUDIO_CACHE_DIR") {
    $previous[$key] = [Environment]::GetEnvironmentVariable($key,'Process')
}
$process = $null
$log = Join-Path $lab.FullName 'player.log'
Push-Location -LiteralPath $lab.FullName
try {
    $env:WGPU_BACKEND = $Backend
    $env:REKALA_STUDIO_SHADER_CACHE = Join-Path $lab.FullName 'shader cache'
    $env:REKALA_STUDIO_CACHE_DIR = Join-Path $lab.FullName 'cache'
    $env:DXC = $null
    $env:Path = "$env:SystemRoot\System32;$env:SystemRoot"
    & $python -I -B -X utf8 (Join-Path $PSScriptRoot 'prepare_runtime.py') --verify $runtime
    if ($LASTEXITCODE) { throw "Runtime check failed with code $LASTEXITCODE" }
    $options = '--new-project "' + $case + '" --mcp --width 1376 --height 840'
    $process = Start-Process -FilePath $exe -ArgumentList $options -WorkingDirectory $lab.FullName `
        -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $lab.FullName 'output.log') `
        -RedirectStandardError $log
    # Wait for the public connection, independent of where private IPC is stored.
    $adapter = Join-Path $runtime 'Tools/bridge/rekala_mcp.py'
    $priorAdapter = Join-Path $runtime 'Tools/bridge/mvstudio_mcp.py'
    if ((Get-FileHash -LiteralPath $adapter).Hash -ne (Get-FileHash -LiteralPath $priorAdapter).Hash) {
        throw 'The compatibility entry point and current MCP adapter must be identical'
    }
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        if ($process.HasExited) { throw "Editor exited with code $($process.ExitCode)" }
        if ($timer.Elapsed.TotalSeconds -gt 30) { throw "Editor did not accept an MCP connection" }
        Start-Sleep -Milliseconds 180
        if (Test-Path -LiteralPath $case -PathType Container) {
            $null = & $python -I -B -X utf8 $adapter --project $case --check 2>&1
            if ($LASTEXITCODE -eq 0) { break }
        }
    } while ($true)
    if (Test-Path -LiteralPath (Join-Path $case '.mvstudio-link')) {
        throw "Unexpected MCP transport directory inside packaged project"
    }
    $arguments = @('-I','-B','-X','utf8',$scriptPath,$case,$runtime,'--skill',$skill)
    if ($Check -eq 'skill_check') { $arguments += '--visual' }
    & $python @arguments
    if ($LASTEXITCODE -ne 0) { throw "$Check failed with code $LASTEXITCODE" }
    if (Test-Path -LiteralPath (Join-Path $case '.mvstudio-reviews')) {
        throw 'An MCP review left a temporary file in the project'
    }
} finally {
    foreach ($entry in $previous.GetEnumerator()) {
        # Preserve absent versus empty on PowerShell 7.5+. The .NET
        # string overload can turn $null into an empty WGPU_BACKEND,
        # which leaves the next editor in this shell without a backend.
        Set-Item -LiteralPath ('Env:' + $entry.Key) -Value $entry.Value
    }
    Pop-Location
    if ($process -and !$process.HasExited) {
        $null = $process.CloseMainWindow()
        if (!$process.WaitForExit(8000)) {
            Write-Warning "The temporary test editor is still open (PID $($process.Id))"
        }
    }
    if (Test-Path -LiteralPath $log) { Get-Content -LiteralPath $log -Tail 8 }
}
