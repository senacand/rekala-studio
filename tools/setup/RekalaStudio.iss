; SPDX-License-Identifier: MPL-2.0
; Inno Setup 7.1+ x64. windows_release.py supplies an isolated, verified payload.
#ifndef Payload
  #error Compile with windows_release.py
#endif
#ifndef StudioVersion
  #error Missing StudioVersion
#endif
#ifndef WizardAssets
  #error Missing WizardAssets
#endif
#define Brand SourcePath + "..\..\assets\"
[Setup]
AppId={{A587F94A-1580-458C-9B14-FC7E29BA8B8D}
AppName=Rekala Studio
AppVersion={#StudioVersion}
AppPublisher=Rekala Studio
AppSupportURL=https://www.rekala.app/docs/
AppVerName=Rekala Studio {#StudioVersion}
VersionInfoCompany=Rekala Studio
VersionInfoVersion={#StudioVersion}.0
VersionInfoProductName=Rekala Studio
VersionInfoDescription=Rekala Studio {#StudioVersion} for Windows x64
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.19043
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\Rekala Studio
DefaultGroupName=Rekala Studio
UsePreviousGroup=no
DisableDirPage=no
DisableProgramGroupPage=yes
AllowNoIcons=yes
DisableWelcomePage=no
UsePreviousAppDir=yes
UsePreviousTasks=yes
AllowUNCPath=no
CloseApplications=no
RestartApplications=no
UninstallDisplayIcon={app}\Rekala Studio.exe
UninstallFilesDir={app}\Uninstall
UninstallDisplayName=Rekala Studio
SetupIconFile={#WizardAssets}\Rekala-Studio.ico
WizardStyle=modern dynamic
WizardSmallImageFile={#Brand}icon.png
WizardImageFile={#WizardAssets}\Timeline-light.png
WizardImageFileDynamicDark={#WizardAssets}\Timeline-dark.png
Compression=lzma2/normal
SolidCompression=yes
OutputBaseFilename=Rekala-Studio-{#StudioVersion}-Windows-x64-Setup

[Messages]
WelcomeLabel1=Install Rekala Studio {#StudioVersion}
WelcomeLabel2=Setup will install Rekala Studio for your Windows account.%n%nPython, FFmpeg and ffprobe are included. You can edit and export videos offline.%n%nIf Rekala Studio is open, save your work and close it before continuing.
FinishedLabel=Rekala Studio is ready. You can find the media tools' source code and licenses in the ThirdParty\FFmpeg folder inside your installation.

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "RetiredPython.txt"; Flags: dontcopy
Source: "{#Payload}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[InstallDelete]
; The old file shortcut has a different extension from the Internet shortcut.
Type: files; Name: "{group}\Rekala Studio help.lnk"

[Icons]
Name: "{group}\Rekala Studio"; Filename: "{app}\Rekala Studio.exe"; WorkingDir: "{app}"
Name: "{group}\Rekala Studio help"; Filename: "https://www.rekala.app/docs/"
Name: "{group}\FFmpeg source and licenses"; Filename: "{app}\ThirdParty\FFmpeg"
Name: "{userdesktop}\Rekala Studio"; Filename: "{app}\Rekala Studio.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\Rekala Studio.exe"; WorkingDir: "{app}"; Flags: nowait skipifnotsilent; Check: IsEditorUpdate
Filename: "{app}\Rekala Studio.exe"; WorkingDir: "{app}"; Description: "Launch Rekala Studio"; Flags: nowait postinstall skipifsilent

[Code]
#include "RuntimeUpgrade.iss"

// Exercise the actual commit and rollback code with synthetic bytes.
// No legacy component is bundled or executed. The test process always
// exits from InitializeSetup before it can reach a real installation.
procedure VerifyRuntimeTransaction(const Folder, ExeName: String);
var
  Sample, Exe, Manifest, RecordLine, OriginalHash: String;
begin
  Sample := RuntimeFile(Folder, 0);
  Exe := AddBackslash(Folder) + ExeName;
  Manifest := AddBackslash(Folder) + 'SHA256SUMS.txt';
  if not ForceDirectories(ExtractFileDir(Sample)) or not SaveStringToFile(Sample, 'original', False) or
      not SaveStringToFile(Exe, 'fixture', False) then RaiseException('Could not create upgrade fixture.');
  OriginalHash := Retired[0].Hash;
  Retired[0].Hash := GetSHA256OfFile(Sample);
  try
    RecordLine := Retired[0].Hash + '  ' + SiteDir + Retired[0].Name;
    StringChangeEx(RecordLine, '\', '/', True);
    if not SaveStringToFile(Manifest, RecordLine, False) then RaiseException('Could not prepare test manifest.');
    if (CheckRuntime(Folder) <> '') or not FileExists(Sample) then RaiseException('Preflight changed a file.');
    BeginUpgrade(Folder);
    if FileExists(Sample) then RaiseException('Retired runtime module still active.');
    FinishUpgrade(False);
    if not FileExists(Sample) or (GetSHA256OfFile(Sample) <> Retired[0].Hash) then
      RaiseException('Upgrade rollback failed.');
    if not SaveStringToFile(Sample, 'modified', False) or (CheckRuntime(Folder) = '') then
      RaiseException('Upgrade accepted a modified file.');
    if not SaveStringToFile(Sample, 'original', False) then RaiseException('Cannot reset test sample.');
    BeginUpgrade(Folder);
    FinishUpgrade(True);
    if FileExists(Sample) or not FileExists(Exe) then RaiseException('Upgrade commit failed.');
    Log('Rekala Studio verified upgrade rollback and commit');
  finally
    FinishUpgrade(False);
    Retired[0].Hash := OriginalHash;
  end;
end;

// Only used in extraction verification. Each fixture lives under Setup's
// own temporary folder, separate from the verified application files.
procedure VerifyRuntimeCheck(const Clean: String);
var
  I: Integer;
  Folder, Sample: String;
begin
  if CheckRuntime(Clean) <> '' then
    RaiseException('Retired component in application payload');
  for I := 0 to GetArrayLength(Retired) - 1 do
  begin
    Folder := ExpandConstant('{tmp}\UpgradeCheck-') + IntToStr(I);
    Sample := Folder + '\Runtime\Lib\site-packages\' + Retired[I].Name;
    if not ForceDirectories(ExtractFileDir(Sample)) or not SaveStringToFile(Sample, 'sample', False) then
      RaiseException('Cannot create the temporary upgrade check');
    if (CheckRuntime(Folder) = '') or not FileExists(Sample) then
      RaiseException('Upgrade preflight missed a retired component');
  end;
  VerifyRuntimeTransaction(ExpandConstant('{tmp}\Upgrade-transaction'), 'Rekala Studio.exe');
  VerifyRuntimeTransaction(ExpandConstant('{tmp}\Previous-product'), 'MV Studio.exe');
  Log('Rekala Studio verified both installation names');
  Log('Rekala Studio verified runtime preflight ' + IntToStr(GetArrayLength(Retired)));
end;

procedure VerifyEditorUpdate(const ExePath: String);
var
  Held: TFileStream;
  FileVersion: String;
begin
  if not NewerBuild('0.9.9', '0.10.0') or NewerBuild('1.2.3', '1.2.3') or
      NewerBuild('1.3.0', '1.2.9') or NewerBuild('invalid', '1.0.0') then
    RaiseException('Windows version comparison failed.');
  if not GetVersionNumbersString(ExePath, FileVersion) or
      (FileVersion <> '{#StudioVersion}.0') then RaiseException('Incorrect Windows product version.');
  Held := TFileStream.Create(ExePath, fmOpenRead or fmShareDenyWrite);
  try
    if EditorClosed(ExePath) then RaiseException('Setup ignored a running editor.');
  finally
    Held.Free;
  end;
  if not EditorClosed(ExePath) then RaiseException('Setup did not detect a closed editor.');
  Log('Rekala Studio verified update versions and file locks');
end;

// A check uses the same compressed payload as the actual installer. It exits
// before Setup can change the destination, create shortcuts or register it.
procedure VerifyPayload;
var
  Rows: TArrayOfString;
  Root, Manifest, Expected, Relative: String;
  I, Count: Integer;
begin
  Count := ExtractTemporaryFiles('{app}\*');
  Root := ExpandConstant('{tmp}\') + '{app}\';
  Manifest := Root + 'SHA256SUMS.txt';
  if CompareText(GetSHA256OfFile(Manifest), '{#ManifestDigest}') <> 0 then
    RaiseException('Package manifest mismatch');
  if not LoadStringsFromFile(Manifest, Rows) then
    RaiseException('Cannot read package manifest');
  if (Count <> GetArrayLength(Rows) + 1) or (Count < 2) then
    RaiseException('Unexpected package file count');
  for I := 0 to GetArrayLength(Rows) - 1 do
  begin
    Expected := Copy(Rows[I], 1, 64);
    Relative := Copy(Rows[I], 67, Length(Rows[I]));
    StringChangeEx(Relative, '/', '\', True);
    if CompareText(GetSHA256OfFile(Root + Relative), Expected) <> 0 then
      RaiseException('Package file mismatch for ' + Relative);
  end;
  VerifyRuntimeCheck(Root);
  VerifyEditorUpdate(Root + 'Rekala Studio.exe');
  Log('Rekala Studio verified payload ' + IntToStr(Count) + ' {#ManifestDigest}');
end;

function InitializeSetup: Boolean;
begin
  Result := ExpandConstant('{param:MVVerifyPayload|0}') <> '1';
  if Result then
    LoadRetirements
  else
  begin
    // No modal error dialogs in the unattended, extraction-only test.
    // The verifier requires all success markers before accepting a build.
    try
      LoadRetirements;
      VerifyPayload;
    except
      Log('Rekala Studio verification failed. ' + GetExceptionMessage);
    end;
  end;
end;
