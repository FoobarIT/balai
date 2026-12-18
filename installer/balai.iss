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
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "ar"; MessagesFile: "compiler:Languages\Arabic.isl"
Name: "zh"; MessagesFile: "compiler:Languages\ChineseSimplified.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "ko"; MessagesFile: "compiler:Languages\Korean.isl"

[CustomMessages]
en.DeleteBackups=Balai kept backups of the registry entries it removed. Delete them too?%n%nChoose No if you might want to restore something later.
fr.DeleteBackups=Balai a gardé des sauvegardes des lignes du registre qu'il a retirées. Les supprimer aussi ?%n%nChoisissez Non si vous pourriez vouloir remettre quelque chose plus tard.
de.DeleteBackups=Balai hat Sicherungen der entfernten Registrierungseinträge aufbewahrt. Sollen sie ebenfalls gelöscht werden?%n%nWählen Sie „Nein“, wenn Sie später etwas wiederherstellen möchten.
es.DeleteBackups=Balai ha guardado copias de seguridad de las entradas del Registro que eliminó. ¿Desea eliminarlas también?%n%nElija No si es posible que quiera restaurar algo más adelante.
it.DeleteBackups=Balai ha conservato i backup delle voci del Registro di sistema che ha rimosso. Eliminare anche questi?%n%nScegli No se in futuro potresti voler ripristinare qualcosa.
ar.DeleteBackups=احتفظ Balai بنسخ احتياطية من إدخالات السجل التي أزالها. هل تريد حذفها أيضًا؟%n%nاختر «لا» إذا كنت قد ترغب في استعادة شيء ما لاحقًا.
zh.DeleteBackups=Balai 保留了已移除的注册表项的备份。是否也删除这些备份？%n%n如果以后可能需要还原，请选择“否”。
ja.DeleteBackups=Balai が削除したレジストリ項目のバックアップが残っています。これも削除しますか?%n%n後で元に戻す可能性がある場合は、[いいえ] を選んでください。
ko.DeleteBackups=Balai가 제거한 레지스트리 항목의 백업이 남아 있습니다. 백업도 삭제할까요?%n%n나중에 복원할 수도 있다면 [아니요]를 선택하세요.

en.ContextMenuGroup=Right-click menu:
fr.ContextMenuGroup=Clic droit :
de.ContextMenuGroup=Rechtsklickmenü:
es.ContextMenuGroup=Menú contextual:
it.ContextMenuGroup=Menu contestuale:
ar.ContextMenuGroup=قائمة النقر بزر الماوس الأيمن:
zh.ContextMenuGroup=右键菜单：
ja.ContextMenuGroup=右クリック メニュー:
ko.ContextMenuGroup=마우스 오른쪽 단추 메뉴:
en.ContextMenuTask=Add "Delete with Balai" for files and folders that Windows refuses to delete
fr.ContextMenuTask=Ajouter « Supprimer avec Balai », pour ce que Windows refuse de supprimer
de.ContextMenuTask=„Mit Balai löschen“ hinzufügen, für Dateien und Ordner, die Windows nicht löschen will
es.ContextMenuTask=Añadir «Eliminar con Balai», para lo que Windows no deja eliminar
it.ContextMenuTask=Aggiungi «Elimina con Balai», per ciò che Windows non lascia eliminare
ar.ContextMenuTask=إضافة «حذف باستخدام Balai» للملفات والمجلدات التي يرفض Windows حذفها
zh.ContextMenuTask=添加“使用 Balai 删除”，用于 Windows 拒绝删除的文件和文件夹
ja.ContextMenuTask=Windows で削除できないファイルやフォルダー用に「Balaiで削除」を追加する
ko.ContextMenuTask=Windows에서 삭제되지 않는 파일과 폴더를 위해 "Balai로 삭제" 추가
en.ContextMenuLabel=Delete with Balai
fr.ContextMenuLabel=Supprimer avec Balai
de.ContextMenuLabel=Mit Balai löschen
es.ContextMenuLabel=Eliminar con Balai
it.ContextMenuLabel=Elimina con Balai
ar.ContextMenuLabel=حذف باستخدام Balai
zh.ContextMenuLabel=使用 Balai 删除
ja.ContextMenuLabel=Balaiで削除
ko.ContextMenuLabel=Balai로 삭제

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
