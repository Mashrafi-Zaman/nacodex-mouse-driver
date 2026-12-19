[Setup]
AppId={{8F3B9E12-4C61-4E5B-9A2D-7C1D4E2F3A01}
AppName=NACODEX
AppVersion=2.0.1
AppPublisher=NACODEX
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DefaultDirName={autopf}\NACODEX
DefaultGroupName=NACODEX
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=no
OutputDir=dist
OutputBaseFilename=setup
SetupIconFile=assets\favicon.ico
UninstallDisplayIcon={app}\nacodex.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "target_v2\release\nacodex.exe"; DestDir: "{app}"; DestName: "nacodex.exe"; Flags: ignoreversion

[Icons]
Name: "{group}\NACODEX"; Filename: "{app}\nacodex.exe"; IconFilename: "{app}\nacodex.exe"; IconIndex: 0
Name: "{group}\{cm:UninstallProgram,NACODEX}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\NACODEX"; Filename: "{app}\nacodex.exe"; IconFilename: "{app}\nacodex.exe"; IconIndex: 0; Tasks: desktopicon

[Run]
Filename: "{app}\nacodex.exe"; Description: "{cm:LaunchProgram,NACODEX}"; Flags: nowait postinstall skipifsilent

[Code]
procedure StopRunningNacodex();
var
  ResultCode: Integer;
  AppExe: String;
  Tries: Integer;
begin
  AppExe := ExpandConstant('{app}\nacodex.exe');
  if FileExists(AppExe) then
  begin
    Exec(AppExe, '--quit', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    Sleep(400);
  end;
  for Tries := 1 to 3 do
  begin
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM nacodex.exe /T', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
    if ResultCode <> 0 then
      Break;
    Sleep(300);
  end;
  Sleep(300);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopRunningNacodex();
  Result := '';
end;

function InitializeUninstall(): Boolean;
begin
  StopRunningNacodex();
  Result := True;
end;
