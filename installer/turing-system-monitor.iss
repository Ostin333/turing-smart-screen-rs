#ifndef AppVersion
  #define AppVersion "0.0.0-dev"
#endif
#ifndef BuildDir
  #define BuildDir "..\target\release"
#endif

#define AppName "Turing System Monitor"
#define TaskName "TuringSystemMonitor"
#define AppExe "TuringSystemMonitor.exe"
#define DriverUrl "https://github.com/namazso/PawnIO.Setup/releases/download/2.2.0/PawnIO_setup.exe"
#define DriverSha256 "1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032"
#define DriverSetup "PawnIO_setup.exe"
#define DriverKey "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO"

[Setup]
AppId={{6C3F1E52-7B4A-4E7C-9D21-5A8F0B2C7E91}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=Ostin333
AppPublisherURL=https://github.com/Ostin333/turing-smart-screen-rs
AppSupportURL=https://github.com/Ostin333/turing-smart-screen-rs/issues
AppUpdatesURL=https://github.com/Ostin333/turing-smart-screen-rs/releases
DefaultDirName={localappdata}\Programs\{#AppName}
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=TuringSystemMonitor-Setup-{#AppVersion}
SetupIconFile=..\res\icons\monitor-icon-17865\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "ukrainian"; MessagesFile: "compiler:Languages\Ukrainian.isl"

[CustomMessages]
english.StartMenuIcon=Create a Start menu shortcut
english.OpenSettings=Open {#AppName} to choose your screen and theme
english.FolderNotWritable={#AppName} keeps its settings next to the program, so it needs a folder you can write to without administrator rights.%n%nChoose a folder in your user profile, for example the suggested one.
english.DriverGroup=CPU temperature:
english.DriverTask=Download and install the PawnIO driver (3 MB, needs administrator rights)
english.DriverDownloading=Downloading the PawnIO driver
english.DriverDownloadingHint=It lets {#AppName} read the CPU temperature.
english.DriverDownloadFailed=The PawnIO driver could not be downloaded. {#AppName} will be installed without CPU temperature.%n%nYou can install the driver later from https://pawnio.eu.
english.DriverInstallFailed=The PawnIO driver was not installed, so the CPU temperature will not be shown.%n%nYou can install the driver later from https://pawnio.eu.
ukrainian.DriverGroup=Температура процесора:
ukrainian.DriverTask=Завантажити і встановити драйвер PawnIO (3 МБ, потрібні права адміністратора)
ukrainian.DriverDownloading=Завантаження драйвера PawnIO
ukrainian.DriverDownloadingHint=Він дає {#AppName} змогу читати температуру процесора.
ukrainian.DriverDownloadFailed=Не вдалося завантажити драйвер PawnIO. {#AppName} буде встановлено без температури процесора.%n%nДрайвер можна встановити пізніше з https://pawnio.eu.
ukrainian.DriverInstallFailed=Драйвер PawnIO не встановлено, тому температура процесора не показуватиметься.%n%nДрайвер можна встановити пізніше з https://pawnio.eu.
ukrainian.StartMenuIcon=Створити ярлик у меню «Пуск»
ukrainian.OpenSettings=Відкрити {#AppName}, щоб вибрати екран і тему
ukrainian.FolderNotWritable={#AppName} зберігає налаштування поруч із програмою, тому потрібна папка, у яку можна писати без прав адміністратора.%n%nОберіть папку у своєму профілі, наприклад запропоновану.

[Tasks]
Name: "startmenuicon"; Description: "{cm:StartMenuIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "cpudriver"; Description: "{cm:DriverTask}"; GroupDescription: "{cm:DriverGroup}"; Check: OffersDriver

[Files]
Source: "{#BuildDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "stop-monitor.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\config.yaml"; DestDir: "{app}"; Flags: onlyifdoesntexist
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\res\*"; DestDir: "{app}\res"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\external\*"; DestDir: "{app}\external"; Flags: recursesubdirs createallsubdirs

[InstallDelete]
Type: files; Name: "{app}\main.exe"
Type: files; Name: "{app}\configure.exe"
Type: files; Name: "{app}\theme-editor.exe"
Type: files; Name: "{autoprograms}\{#AppName}.lnk"
Type: files; Name: "{autodesktop}\{#AppName}.lnk"
Type: files; Name: "{autoprograms}\{#AppName} settings.lnk"
Type: files; Name: "{autoprograms}\{#AppName} theme editor.lnk"
Type: files; Name: "{autoprograms}\Налаштування {#AppName}.lnk"
Type: files; Name: "{autoprograms}\Редактор тем {#AppName}.lnk"

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Parameters: "--settings"; WorkingDir: "{app}"; Tasks: startmenuicon
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Parameters: "--settings"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Parameters: "--settings"; Description: "{cm:OpenSettings}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: files; Name: "{app}\log.log"
Type: files; Name: "{app}\log.log.1"
Type: files; Name: "{app}\screencap.png"
Type: filesandordirs; Name: "{app}\tmp"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueName: "{#TaskName}"; Flags: uninsdeletevalue dontcreatekey

[Code]
var
  MonitorWasRunning: Boolean;
  DriverDownloaded: Boolean;
  DriverNeedsRestart: Boolean;
  DriverPage: TDownloadWizardPage;

function OffersDriver(): Boolean;
begin
  Result := not WizardSilent() and not RegKeyExists(HKLM64, '{#DriverKey}') and not RegKeyExists(HKLM32, '{#DriverKey}');
end;

procedure InitializeWizard();
begin
  DriverPage := CreateDownloadPage(CustomMessage('DriverDownloading'), CustomMessage('DriverDownloadingHint'), nil);
end;

procedure DownloadDriver();
begin
  DriverDownloaded := False;
  DriverPage.Clear;
  DriverPage.Add('{#DriverUrl}', '{#DriverSetup}', '{#DriverSha256}');
  DriverPage.Show;
  try
    try
      DriverPage.Download;
      DriverDownloaded := True;
    except
      Log('PawnIO download failed: ' + GetExceptionMessage);
      MsgBox(CustomMessage('DriverDownloadFailed'), mbInformation, MB_OK);
    end;
  finally
    DriverPage.Hide;
  end;
end;

procedure InstallDriver();
var
  Code: Integer;
begin
  if not ShellExec('runas', ExpandConstant('{tmp}\{#DriverSetup}'), '-install -silent', '', SW_HIDE,
    ewWaitUntilTerminated, Code) then
    Code := -1;
  Log('PawnIO setup result: ' + IntToStr(Code));
  DriverNeedsRestart := Code = 3010;
  if (Code <> 0) and not DriverNeedsRestart then
    MsgBox(CustomMessage('DriverInstallFailed'), mbInformation, MB_OK);
end;

function NeedRestart(): Boolean;
begin
  Result := DriverNeedsRestart;
end;

function NearestExistingFolder(Folder: String): String;
begin
  Result := RemoveBackslashUnlessRoot(Folder);
  while (Result <> '') and not DirExists(Result) do
  begin
    if Result = ExtractFileDir(Result) then
      Result := ''
    else
      Result := ExtractFileDir(Result);
  end;
end;

function CanWriteTo(Folder: String): Boolean;
var
  Probe: String;
begin
  Folder := NearestExistingFolder(Folder);
  Result := False;
  if Folder = '' then
    exit;
  Probe := AddBackslash(Folder) + 'tsm-write-test-' + IntToStr(Random(1000000)) + '.tmp';
  if SaveStringToFile(Probe, 'test', False) then
  begin
    DeleteFile(Probe);
    Result := True;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpSelectDir) and not CanWriteTo(WizardDirValue()) then
  begin
    MsgBox(CustomMessage('FolderNotWritable'), mbError, MB_OK);
    Result := False;
  end;
  if (CurPageID = wpReady) and WizardIsTaskSelected('cpudriver') then
    DownloadDriver();
end;

function PowerShellExe(): String;
begin
  Result := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
end;

function StopScriptParams(const Script, Extra: String): String;
begin
  Result := '-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "' + Script + '" -Folder "' +
    ExpandConstant('{app}') + '"' + Extra;
end;

function RunStopScript(const Script, Extra: String): Integer;
var
  Code: Integer;
begin
  if not Exec(PowerShellExe(), StopScriptParams(Script, Extra), '', SW_HIDE, ewWaitUntilTerminated, Code) then
    Code := -1;
  Result := Code;
end;

function StartupTaskExists(): Boolean;
var
  Code: Integer;
begin
  Result := Exec(ExpandConstant('{sys}\schtasks.exe'), '/Query /TN {#TaskName}', '', SW_HIDE,
    ewWaitUntilTerminated, Code) and (Code = 0);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Script: String;
begin
  Result := '';
  ExtractTemporaryFile('stop-monitor.ps1');
  Script := ExpandConstant('{tmp}\stop-monitor.ps1');
  MonitorWasRunning := RunStopScript(Script, ' -Check') = 0;
  if MonitorWasRunning and (RunStopScript(Script, '') <> 0) then
    Result := 'Close {#AppName} from its tray icon menu, then run the setup again.';
end;

procedure PointStartupTaskToApp();
var
  Code: Integer;
begin
  ShellExec('runas', PowerShellExe(), StopScriptParams(ExpandConstant('{app}\stop-monitor.ps1'), ' -RetargetTask'),
    '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

function StartupTaskUsesOldLayout(): Boolean;
begin
  Result := StartupTaskExists() and FileExists(ExpandConstant('{app}\stop-monitor.ps1')) and
    (RunStopScript(ExpandConstant('{app}\stop-monitor.ps1'), ' -CheckTask') = 0);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
begin
  if CurStep <> ssPostInstall then
    exit;
  if StartupTaskUsesOldLayout() then
    PointStartupTaskToApp();
  if DriverDownloaded then
    InstallDriver();
  if MonitorWasRunning then
  begin
    if StartupTaskExists() then
      Exec(ExpandConstant('{sys}\schtasks.exe'), '/Run /TN {#TaskName}', '', SW_HIDE, ewWaitUntilTerminated, Code)
    else
      Exec(ExpandConstant('{app}\{#AppExe}'), '', ExpandConstant('{app}'), SW_SHOWNORMAL, ewNoWait, Code);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Code: Integer;
begin
  if CurUninstallStep <> usUninstall then
    exit;
  RunStopScript(ExpandConstant('{app}\stop-monitor.ps1'), '');
  if StartupTaskExists() then
    ShellExec('runas', ExpandConstant('{sys}\schtasks.exe'), '/Delete /TN {#TaskName} /F', '', SW_HIDE,
      ewWaitUntilTerminated, Code);
end;
