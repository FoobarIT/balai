; Installateur de Balai, compile par scripts\release.ps1 (Inno Setup).
; Installe pour le compte courant : aucun droit d'administrateur demande.

#ifndef AppVersion
  #error Lancez scripts\release.ps1, qui donne la version.
#endif

[Setup]
AppId={{6F0B6C1E-4C0B-4E0E-9B5D-7B0C1B0A1A52}
AppName=Balai
AppVersion={#AppVersion}
AppPublisher=FoobarIT
AppPublisherURL=https://github.com/FoobarIT/balai
AppSupportURL=https://github.com/FoobarIT/balai/issues
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\Balai
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\balai.exe
UninstallDisplayName=Balai
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=Balai-Setup-{#AppVersion}

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[CustomMessages]
en.DeleteBackups=Balai kept backups of the registry entries it removed. Delete them too?%n%nChoose No if you might want to restore something later.
fr.DeleteBackups=Balai a gardé des sauvegardes des lignes du registre qu'il a retirées. Les supprimer aussi ?%n%nChoisissez Non si vous pourriez vouloir remettre quelque chose plus tard.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\balai.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\dist\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Balai"; Filename: "{app}\balai.exe"
Name: "{autodesktop}\Balai"; Filename: "{app}\balai.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\balai.exe"; Description: "{cm:LaunchProgram,Balai}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Reglages et position de la fenetre.
Type: filesandordirs; Name: "{userappdata}\Balai"

[Code]
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Backups: String;
begin
  if Step <> usPostUninstall then
    Exit;
  Backups := ExpandConstant('{localappdata}\Balai\Sauvegardes');
  // En mode silencieux, les sauvegardes sont toujours gardees.
  if DirExists(Backups) then
    if SuppressibleMsgBox(CustomMessage('DeleteBackups'), mbConfirmation,
      MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
      DelTree(Backups, True, True, True);
  RemoveDir(ExpandConstant('{localappdata}\Balai'));
end;
