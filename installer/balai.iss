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

en.ContextMenuGroup=Right-click menu:
fr.ContextMenuGroup=Clic droit :
en.ContextMenuTask=Add "Delete with Balai" for files and folders that Windows refuses to delete
fr.ContextMenuTask=Ajouter « Supprimer avec Balai », pour ce que Windows refuse de supprimer
en.ContextMenuLabel=Delete with Balai
fr.ContextMenuLabel=Supprimer avec Balai

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

Name: "contextmenu"; Description: "{cm:ContextMenuTask}"; GroupDescription: "{cm:ContextMenuGroup}"

[Files]
Source: "..\target\release\balai.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\dist\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Balai"; Filename: "{app}\balai.exe"
Name: "{autodesktop}\Balai"; Filename: "{app}\balai.exe"; Tasks: desktopicon

; Les memes cles que src\engine\context_menu.rs.
[Registry]
Root: HKCU; Subkey: "Software\Classes\*\shell\Balai"; ValueType: string; ValueData: "{cm:ContextMenuLabel}"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\*\shell\Balai"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\balai.exe"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\*\shell\Balai"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Single"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\*\shell\Balai\command"; ValueType: string; ValueData: """{app}\balai.exe"" --debloquer ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Balai"; ValueType: string; ValueData: "{cm:ContextMenuLabel}"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Balai"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\balai.exe"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Balai"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Single"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\Balai\command"; ValueType: string; ValueData: """{app}\balai.exe"" --debloquer ""%1"""; Tasks: contextmenu

[Run]
Filename: "{app}\balai.exe"; Description: "{cm:LaunchProgram,Balai}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Reglages et position de la fenetre.
Type: filesandordirs; Name: "{userappdata}\Balai"
; Taille des dossiers aux analyses passees.
Type: filesandordirs; Name: "{localappdata}\Balai\Historique"

[Code]
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Backups: String;
begin
  if Step <> usPostUninstall then
    Exit;
  // Le clic droit a pu etre ajoute depuis les options du logiciel.
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\*\shell\Balai');
  RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\Directory\shell\Balai');
  Backups := ExpandConstant('{localappdata}\Balai\Sauvegardes');
  // En mode silencieux, les sauvegardes sont toujours gardees.
  if DirExists(Backups) then
    if SuppressibleMsgBox(CustomMessage('DeleteBackups'), mbConfirmation,
      MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
      DelTree(Backups, True, True, True);
  RemoveDir(ExpandConstant('{localappdata}\Balai'));
end;
