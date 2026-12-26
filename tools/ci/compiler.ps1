# SPDX-License-Identifier: MPL-2.0
# Download the reviewed compiler in portable mode on a disposable Windows runner.
[CmdletBinding()]
param([Parameter(Mandatory)][string]$Destination)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$folder = [IO.Path]::GetFullPath($Destination)
if (Test-Path -LiteralPath $folder) { throw "Choose a new compiler folder." }
$package = "$folder.exe"
if (Test-Path -LiteralPath $package) { throw "Choose a new installer path." }
$uri = 'https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe'
Invoke-WebRequest -Uri $uri -OutFile $package -TimeoutSec 300
if ((Get-FileHash -LiteralPath $package).Hash -ne '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0') {
    throw 'Unexpected Inno Setup archive.'
}
$signer = Get-AuthenticodeSignature -LiteralPath $package
if ($signer.Status -ne 'Valid' -or $signer.SignerCertificate.Subject -notlike 'CN=Pyrsys B.V.,*') {
    throw 'Cannot verify the Inno Setup publisher.'
}
$options = @('/PORTABLE=1', '/CURRENTUSER', '/VERYSILENT', '/SUPPRESSMSGBOXES',
             '/NORESTART', '/NOICONS', '/TASKS=""', ('/DIR="' + $folder + '"'))
$process = Start-Process -FilePath $package -ArgumentList $options -PassThru -Wait -WindowStyle Hidden
if ($process.ExitCode -ne 0) { throw "Compiler setup failed with exit code $($process.ExitCode)." }
$compiler = Join-Path $folder 'ISCC.exe'
if (!(Test-Path -LiteralPath $compiler -PathType Leaf)) { throw 'Missing ISCC.exe' }
# windows_release.py also checks the compiler digest, exact version and license.
Write-Output $compiler
