// SPDX-License-Identifier: MPL-2.0
// Remove an obsolete module only if this installer knows its exact bytes
// AND the previous Rekala Studio installation lists that same file. An old
// manifest is evidence of ownership, never a source of paths to remove.
type
  TRetiredFile = record
    Name, Hash, Backup: String;
  end;
var
  Retired: array of TRetiredFile;
  UpgradeFolder: String;

const
  Registration = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{A587F94A-1580-458C-9B14-FC7E29BA8B8D}_is1';
  SiteDir = 'Runtime\Lib\site-packages\';

procedure LoadRetirements;
var
  Lines: TArrayOfString;
  Policy, Name: String;
  I, Sep: Integer;
begin
  ExtractTemporaryFile('RetiredPython.txt');
  Policy := ExpandConstant('{tmp}\RetiredPython.txt');
  if CompareText(GetSHA256OfFile(Policy), '{#RetiredDigest}') <> 0 then
    RaiseException('Runtime upgrade rules do not match this installer.');
  if not LoadStringsFromFile(Policy, Lines) or (GetArrayLength(Lines) = 0) then
    RaiseException('Missing runtime upgrade rules.');
  SetArrayLength(Retired, GetArrayLength(Lines));
  for I := 0 to GetArrayLength(Lines) - 1 do
  begin
    Sep := Pos('  ', Lines[I]);
    Name := Copy(Lines[I], Sep + 2, Length(Lines[I]));
    StringChangeEx(Name, '/', '\', True);
    Retired[I].Name := Name;
    Retired[I].Hash := Copy(Lines[I], 1, Sep - 1);
  end;
end;

// Reject junctions, symlinks and other reparse points before accessing a
// candidate, including through a redirected parent in the application.
function PlainPath(const Folder, Path: String): Boolean;
var
  Current, Parent: String;
  Info: TFindRec;
begin
  Result := False;
  Current := Path;
  if CompareText(Copy(Path, 1, Length(AddBackslash(Folder))), AddBackslash(Folder)) <> 0 then Exit;
  repeat
    if not FindFirst(Current, Info) then Exit;
    FindClose(Info);
    if (Info.Attributes and FILE_ATTRIBUTE_REPARSE_POINT) <> 0 then Exit;
    if CompareText(Current, Folder) = 0 then Break;
    Parent := ExtractFileDir(Current);
    if Parent = Current then Exit;
    Current := Parent;
  until False;
  Result := True;
end;

function Listed(const Lines: TArrayOfString; const Item: TRetiredFile): Boolean;
var
  Row: String;
  J: Integer;
begin
  Row := Item.Hash + '  ' + SiteDir + Item.Name;
  StringChangeEx(Row, '\', '/', True);
  Result := True;
  for J := 0 to GetArrayLength(Lines) - 1 do
    if CompareText(Lines[J], Row) = 0 then Exit;
  Result := False;
end;

function RuntimeFile(const Folder: String; const I: Integer): String;
begin
  Result := AddBackslash(Folder) + SiteDir + Retired[I].Name;
end;

// Preparing to install is read-only. Going back, changing directories or
// cancelling the wizard at this point must never affect the old version.
function CheckRuntime(const Folder: String): String;
var
  Lines: TArrayOfString;
  Path, Manifest, Exe: String;
  I: Integer;
  Size: Int64;
begin
  Result := '';
  for I := 0 to GetArrayLength(Retired) - 1 do
  begin
    Path := RuntimeFile(Folder, I);
    if not FileOrDirExists(Path) then Continue;
    Result := 'Setup could not verify this file as part of the previous version of Rekala Studio.' + #13#10 +
      Path + #13#10#13#10 + 'Back up the file and move it out of this folder, or choose another installation folder.';
    if (Retired[I].Hash = '-') or not PlainPath(Folder, Path) or not FileExists(Path) then Exit;
    if GetArrayLength(Lines) = 0 then
    begin
      Manifest := AddBackslash(Folder) + 'SHA256SUMS.txt';
      Exe := AddBackslash(Folder) + 'Rekala Studio.exe';
      // Existing installations predate the product rename. Keep all manifest,
      // plain-path and exact retired-file hash checks for both executable names.
      if not FileOrDirExists(Exe) then Exe := AddBackslash(Folder) + 'MV Studio.exe';
      if not PlainPath(Folder, Exe) or not FileExists(Exe) or
         not PlainPath(Folder, Manifest) or not FileSize64(Manifest, Size) or
         (Size > 8388608) or not LoadStringsFromFile(Manifest, Lines) then Exit;
    end;
    if not Listed(Lines, Retired[I]) or not FileSize64(Path, Size) or (Size > 16777216) or
       (CompareText(GetSHA256OfFile(Path), Retired[I].Hash) <> 0) then Exit;
    Result := '';
  end;
end;

procedure FinishUpgrade(const Commit: Boolean);
var
  I: Integer;
  Backup, Original: String;
begin
  if UpgradeFolder = '' then Exit;
  for I := GetArrayLength(Retired) - 1 downto 0 do
  begin
    Backup := Retired[I].Backup;
    if Backup = '' then Continue;
    Original := RuntimeFile(UpgradeFolder, I);
    try
      if not PlainPath(UpgradeFolder, Backup) then
        Log('Runtime backup is unavailable. ' + Backup)
      else if not Commit then
      begin
        if FileOrDirExists(Original) then
          Log('A file already exists. Preserved ' + Backup)
        else if not RenameFile(Backup, Original) then
          Log('Could not restore the runtime file. Preserved ' + Backup);
      end
      else if CompareText(GetSHA256OfFile(Backup), Retired[I].Hash) <> 0 then
        Log('Preserved a modified runtime backup. ' + Backup)
      else if not DeleteFile(Backup) then
        Log('Preserved the runtime backup. ' + Backup);
    except
      Log('Runtime backup retained. ' + Backup + ' ' + GetExceptionMessage);
    end;
    Retired[I].Backup := '';
  end;
  UpgradeFolder := '';
end;

// A same-directory rename is reversible and keeps the file out of Python's
// import path. Only dispose of these exact backups once setup succeeds.
procedure BeginUpgrade(const Folder: String);
var
  I: Integer;
  Path, Backup, Problem: String;
begin
  Problem := CheckRuntime(Folder);
  if Problem <> '' then RaiseException(Problem);
  UpgradeFolder := Folder;
  try
    for I := 0 to GetArrayLength(Retired) - 1 do
    begin
      Path := RuntimeFile(Folder, I);
      if not FileExists(Path) then Continue;
      Backup := Path + '.rekala-' + GetDateTimeString('yyyymmddhhnnsszzz', '-', ':') + '.bak';
      if not PlainPath(Folder, Path) or FileOrDirExists(Backup) then
        RaiseException('Setup could not safely back up ' + Path);
      if not RenameFile(Path, Backup) then
        RaiseException('Close Rekala Studio and try the update again. Setup could not move ' + Path);
      Retired[I].Backup := Backup;
      if not PlainPath(Folder, Backup) or (CompareText(GetSHA256OfFile(Backup), Retired[I].Hash) <> 0) then
        RaiseException('A file changed during setup. Try the update again. ' + Path);
      Log('Staged retired runtime module ' + Retired[I].Name);
    end;
  except
    Problem := GetExceptionMessage;
    FinishUpgrade(False);
    RaiseException(Problem);
  end;
end;

// A background update uses the *same* per-user installer as a manual
// upgrade. Never retarget it or close another editor to make it succeed.
function IsEditorUpdate: Boolean;
begin
  Result := WizardSilent and (ExpandConstant('{param:REKALAUPDATE|}') <> '');
end;

function NewerBuild(const OldVersion, NewVersion: String): Boolean;
var
  Installed, Target: Int64;
begin
  Result := StrToVersion(OldVersion, Installed) and StrToVersion(NewVersion, Target) and
    (ComparePackedVersion(Target, Installed) > 0);
end;

function EditorClosed(const ExePath: String): Boolean;
var
  Probe: TFileStream;
begin
  Result := False;
  try
    Probe := TFileStream.Create(ExePath, fmOpenReadWrite or fmShareExclusive);
    Probe.Free;
    Result := True;
  except
    // The requesting editor may still be saving its preferences.
  end;
end;

function CheckEditorUpdate(const Folder: String): String;
var
  Original, Installed, ExePath, FileVersion: String;
  Attempts: Integer;
begin
  Result := 'The installed copy has changed. Open Rekala Studio and check for updates again.';
  if not RegQueryStringValue(HKCU64, Registration, 'InstallLocation', Original) or
     not RegQueryStringValue(HKCU64, Registration, 'DisplayVersion', Installed) then Exit;
  if (CompareText(AddBackslash(Original), AddBackslash(Folder)) <> 0) or
     (Installed <> ExpandConstant('{param:REKALAUPDATE|}')) or
     not NewerBuild(Installed, '{#StudioVersion}') then Exit;
  ExePath := AddBackslash(Folder) + 'Rekala Studio.exe';
  if not PlainPath(Folder, ExePath) or not GetVersionNumbersString(ExePath, FileVersion) or
     (FileVersion <> Installed + '.0') then Exit;
  for Attempts := 1 to 60 do
  begin
    if EditorClosed(ExePath) then
    begin
      Result := '';
      Exit;
    end;
    Sleep(250);
  end;
  Result := 'Rekala Studio is still in use. Save your work, close all copies, then try again.';
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if IsEditorUpdate then Result := CheckEditorUpdate(WizardDirValue);
  if Result = '' then Result := CheckRuntime(WizardDirValue);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then BeginUpgrade(ExpandConstant('{app}'));
  if CurStep = ssDone then FinishUpgrade(True);
end;

procedure DeinitializeSetup;
begin
  FinishUpgrade(False);
end;
