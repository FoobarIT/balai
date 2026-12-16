//! Les quelques appels directs à Windows, seul endroit avec du code `unsafe`.

use super::task::Progress;
use crate::msg;
use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, WAIT_TIMEOUT};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Dwm::{
    DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject,
    GetDIBits,
};
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, GetDriveTypeW, GetFileInformationByHandle, GetFileVersionInfoSizeW,
    GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, DeleteService, OpenSCManagerW, OpenServiceW,
    QueryServiceStatus, SC_MANAGER_CONNECT, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS,
    SERVICE_STATUS, SERVICE_STOP, SERVICE_STOPPED,
};
use windows::Win32::System::TaskScheduler::{
    ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler,
};
use windows::Win32::System::Threading::{
    GetProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING, FOFX_RECYCLEONDELETE,
    FOFX_SHOWELEVATIONPROMPT, FOLDERID_CommonPrograms, FOLDERID_CommonStartup, FOLDERID_Desktop,
    FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_Programs,
    FOLDERID_PublicDesktop, FOLDERID_Startup, FOLDERID_Videos, FileOperation, IFileOperation,
    IShellItem, IShellLinkW, IsUserAnAdmin, KF_FLAG_DEFAULT, SEE_MASK_NOCLOSEPROCESS,
    SHCreateItemFromParsingName, SHELLEXECUTEINFOW, SHEmptyRecycleBinW, SHGetKnownFolderPath,
    SHQUERYRBINFO, SHQueryRecycleBinW, SLGP_RAWPATH, ShellExecuteExW, ShellExecuteW, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetIconInfo, HICON, ICONINFO, PrivateExtractIconsW, SW_SHOWNORMAL,
};
use windows::core::{BSTR, GUID, HSTRING, Interface, PCWSTR, PWSTR, w};

/// Option de lancement : reprendre une désinstallation en administrateur.
pub const UNINSTALL_OPTION: &str = "--desinstaller";

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Identifiant physique du fichier : identique pour deux liens physiques.
pub fn file_id(path: &Path) -> Option<(u32, u64)> {
    let file = File::open(path).ok()?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY : `file` garde le handle ouvert pendant l'appel.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }.ok()?;
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Some((info.dwVolumeSerialNumber, index))
}

/// (nombre d'éléments, octets) dans la Corbeille de ce disque.
pub fn recycle_bin_content(drive: &Path) -> (u64, u64) {
    let drive = wide(drive);
    let mut info = SHQUERYRBINFO {
        cbSize: size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    // SAFETY : `info` est valide, sa taille est renseignée, et `drive` finit par un zéro.
    match unsafe { SHQueryRecycleBinW(PCWSTR(drive.as_ptr()), &mut info) } {
        Ok(()) => (info.i64NumItems.max(0) as u64, info.i64Size.max(0) as u64),
        Err(_) => (0, 0),
    }
}

pub fn empty_recycle_bin(drive: &Path) -> bool {
    let drive = wide(drive);
    const NO_CONFIRMATION: u32 = 1;
    const NO_PROGRESS_UI: u32 = 2;
    const NO_SOUND: u32 = 4;
    let flags = NO_CONFIRMATION | NO_PROGRESS_UI | NO_SOUND;
    // SAFETY : `drive` finit par un zéro et vit pendant l'appel.
    unsafe { SHEmptyRecycleBinW(None, PCWSTR(drive.as_ptr()), flags) }.is_ok()
}

pub struct RecycleReport {
    pub deleted: Vec<PathBuf>,
    pub failed: Vec<PathBuf>,
}

/// Envoie des fichiers à la Corbeille, par lots.
pub fn recycle(paths: Vec<PathBuf>, progress: &Progress) -> RecycleReport {
    recycle_with(paths, false, progress)
}

/// Comme `recycle`, mais Windows peut demander l'accord d'un administrateur pour
/// les fichiers communs à tous les comptes.
pub fn recycle_shared(paths: Vec<PathBuf>, progress: &Progress) -> RecycleReport {
    recycle_with(paths, true, progress)
}

fn recycle_with(paths: Vec<PathBuf>, ask_admin: bool, progress: &Progress) -> RecycleReport {
    progress.begin_stage(msg!("Envoi à la Corbeille"), 0);
    with_com(|| {
        for batch in paths.chunks(100) {
            if progress.cancelled() {
                break;
            }
            // L'erreur éventuelle ne dit pas quel fichier a échoué : c'est la
            // vérification sur le disque, plus bas, qui fait foi.
            let _ = recycle_batch(batch, ask_admin);
            progress.add(batch.len() as u64, 0);
        }
    });
    let (failed, deleted) = paths
        .into_iter()
        .partition(|p| std::fs::symlink_metadata(p).is_ok());
    RecycleReport { deleted, failed }
}

fn recycle_batch(paths: &[PathBuf], ask_admin: bool) -> windows::core::Result<()> {
    // SAFETY : COM est initialisé par l'appelant, et chaque tampon UTF-16 vit
    // jusqu'à la fin de l'appel qui le lit.
    unsafe {
        let operation: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        // WANTNUKEWARNING : si un fichier ne peut pas aller dans la Corbeille (trop
        // gros, lecteur réseau), Windows demande avant de le détruire.
        let mut flags = FOFX_RECYCLEONDELETE
            | FOF_WANTNUKEWARNING
            | FOF_NOCONFIRMATION
            | FOF_SILENT
            | FOF_NOERRORUI;
        if ask_admin {
            flags |= FOFX_SHOWELEVATIONPROMPT;
        }
        operation.SetOperationFlags(flags)?;
        for path in paths {
            let name = wide(path);
            let item: windows::core::Result<IShellItem> =
                SHCreateItemFromParsingName(PCWSTR(name.as_ptr()), None);
            if let Ok(item) = item {
                operation.DeleteItem(&item, None)?;
            }
        }
        operation.PerformOperations()
    }
}

/// Emplacement réel des dossiers personnels, même déplacés ou repris par OneDrive.
pub fn personal_folders() -> Vec<(&'static str, PathBuf)> {
    [
        (msg!("Bureau"), FOLDERID_Desktop),
        (msg!("Documents"), FOLDERID_Documents),
        (msg!("Images"), FOLDERID_Pictures),
        (msg!("Vidéos"), FOLDERID_Videos),
        (msg!("Musique"), FOLDERID_Music),
        (msg!("Téléchargements"), FOLDERID_Downloads),
    ]
    .into_iter()
    .filter_map(|(label, id)| Some((label, known_folder(&id)?)))
    .collect()
}

/// Dossiers « Démarrage » ; `true` pour celui commun à tous les comptes.
pub fn startup_folders() -> Vec<(PathBuf, bool)> {
    [(FOLDERID_Startup, false), (FOLDERID_CommonStartup, true)]
        .into_iter()
        .filter_map(|(id, all_users)| Some((known_folder(&id)?, all_users)))
        .collect()
}

/// Bureau et menu Démarrer ; `true` pour ceux communs à tous les comptes.
pub fn shortcut_folders() -> Vec<(PathBuf, bool)> {
    [
        (FOLDERID_Desktop, false),
        (FOLDERID_Programs, false),
        (FOLDERID_PublicDesktop, true),
        (FOLDERID_CommonPrograms, true),
    ]
    .into_iter()
    .filter_map(|(id, all_users)| Some((known_folder(&id)?, all_users)))
    .collect()
}

/// Ce que chaque raccourci ouvre, tel qu'enregistré : rien n'est lancé ni corrigé.
pub fn shortcut_targets(shortcuts: &[PathBuf]) -> Vec<Option<String>> {
    with_com(|| shortcuts.iter().map(|s| shortcut_target(s)).collect())
}

fn shortcut_target(shortcut: &Path) -> Option<String> {
    let name = wide(shortcut);
    let mut target = [0u16; 1024];
    // SAFETY : COM est initialisé par l'appelant ; les deux tampons vivent pendant
    // les appels, et Windows connaît la taille de `target`.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(PCWSTR(name.as_ptr()), STGM_READ).ok()?;
        let flags = SLGP_RAWPATH.0 as u32;
        link.GetPath(&mut target, std::ptr::null_mut(), flags)
            .ok()?;
    }
    let end = target.iter().position(|&c| c == 0)?;
    (end > 0).then(|| String::from_utf16_lossy(&target[..end]))
}

#[cfg(test)]
pub fn create_shortcut(shortcut: &Path, target: &Path) {
    let (name, target) = (wide(shortcut), wide(target));
    // SAFETY : mêmes garanties que `shortcut_target`.
    with_com(|| unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
        link.SetPath(PCWSTR(target.as_ptr())).unwrap();
        let file: IPersistFile = link.cast().unwrap();
        file.Save(PCWSTR(name.as_ptr()), true).unwrap();
    });
}

/// Disques internes branchés, comme « C:\ » et « D:\ ».
pub fn drives() -> Vec<PathBuf> {
    ('A'..='Z')
        .map(|letter| PathBuf::from(format!(r"{letter}:\")))
        .filter(|root| is_fixed_drive(root))
        .collect()
}

/// Disque interne branché, par opposition à une clé USB, au réseau ou à rien.
pub fn is_fixed_drive(root: &Path) -> bool {
    const DRIVE_FIXED: u32 = 3;
    let root = wide(root);
    // SAFETY : `root` finit par un zéro et vit pendant l'appel.
    unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) == DRIVE_FIXED }
}

/// Exécute `work` avec COM initialisé sur ce thread.
fn with_com<T>(work: impl FnOnce() -> T) -> T {
    // SAFETY : initialisation de ce thread, équilibrée ci-dessous.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let result = work();
    if com.is_ok() {
        // SAFETY : répond au CoInitializeEx réussi ; `work` a libéré ses objets.
        unsafe { CoUninitialize() };
    }
    result
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY : Windows alloue la chaîne ; elle est copiée, puis libérée une fois.
    let path = unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let path = raw.to_string();
        CoTaskMemFree(Some(raw.as_ptr().cast()));
        path.ok()?
    };
    Some(PathBuf::from(path))
}

/// Description d'un programme, telle que l'affiche l'Explorateur.
pub fn file_description(program: &Path) -> Option<String> {
    version_text(program, "FileDescription")
}

/// Texte de l'onglet « Détails » : CompanyName, ProductName…
pub fn version_text(program: &Path, field: &str) -> Option<String> {
    let name = wide(program);
    let name = PCWSTR(name.as_ptr());
    // SAFETY : `name` finit par un zéro et vit pendant les deux appels ; `info` a
    // exactement la taille annoncée par Windows.
    let info = unsafe {
        let size = GetFileVersionInfoSizeW(name, None);
        if size == 0 {
            return None;
        }
        let mut info = vec![0u8; size as usize];
        GetFileVersionInfoW(name, None, size, info.as_mut_ptr().cast()).ok()?;
        info
    };
    // Langue et page de code du premier bloc de textes.
    let language: Vec<u16> = version_value(&info, r"\VarFileInfo\Translation", 2)?;
    let [language, code_page] = language[..] else {
        return None;
    };
    let path = format!(r"\StringFileInfo\{language:04x}{code_page:04x}\{field}");
    let text: Vec<u16> = version_value(&info, &path, usize::MAX)?;
    let text = String::from_utf16_lossy(&text);
    let text = text.trim_matches(['\0', ' ']);
    (!text.is_empty()).then(|| text.to_owned())
}

/// Lit au plus `max` mots de 16 bits dans un bloc d'informations de version.
fn version_value(info: &[u8], path: &str, max: usize) -> Option<Vec<u16>> {
    let path = wide(Path::new(path));
    let mut start = std::ptr::null_mut();
    let mut length = 0;
    // SAFETY : `info` est un bloc valide ; le résultat pointe à l'intérieur.
    let found = unsafe {
        VerQueryValueW(
            info.as_ptr().cast(),
            PCWSTR(path.as_ptr()),
            &mut start,
            &mut length,
        )
    };
    if !found.as_bool() || start.is_null() {
        return None;
    }
    // Ne fait pas confiance à la longueur annoncée : on reste dans `info`.
    let offset = (start as usize).checked_sub(info.as_ptr() as usize)?;
    let words = info.get(offset..)?.as_chunks::<2>().0.iter();
    let words = words.map(|b| u16::from_le_bytes(*b));
    Some(if max == usize::MAX {
        words.take(length as usize).collect()
    } else {
        words.take(max).collect()
    })
}

pub struct Process {
    pub pid: u32,
    pub parent: u32,
    /// Comme « firefox.exe ».
    pub name: String,
}

/// Programmes en cours d'exécution.
pub fn processes() -> Vec<Process> {
    let mut found = Vec::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY : la taille de `entry` est renseignée, et le handle est fermé une fois.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return found;
        };
        let mut next = Process32FirstW(snapshot, &mut entry);
        while next.is_ok() {
            let name = &entry.szExeFile;
            let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
            found.push(Process {
                pid: entry.th32ProcessID,
                parent: entry.th32ParentProcessID,
                name: String::from_utf16_lossy(&name[..end]),
            });
            next = Process32NextW(snapshot, &mut entry);
        }
        let _ = CloseHandle(snapshot);
    }
    found
}

/// Programmes ouverts depuis ce dossier, qui empêcheraient de le retirer.
pub fn running_in(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for process in processes() {
        let mut path = [0u16; 1024];
        let mut length = path.len() as u32;
        // SAFETY : `length` donne la taille de `path`, et le handle est fermé une fois.
        let read = unsafe {
            let access = PROCESS_QUERY_LIMITED_INFORMATION;
            let Ok(handle) = OpenProcess(access, false, process.pid) else {
                continue;
            };
            let text = PWSTR(path.as_mut_ptr());
            let read = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, text, &mut length);
            let _ = CloseHandle(handle);
            read
        };
        let path = String::from_utf16_lossy(&path[..length as usize]);
        let inside = read.is_ok() && super::util::is_inside(Path::new(&path), folder);
        if inside && !found.contains(&process.name) {
            found.push(process.name);
        }
    }
    found
}

/// Arrête puis retire un service. Réservé à l'administrateur.
pub fn delete_service(name: &str) -> std::io::Result<()> {
    const DELETE: u32 = 0x1_0000;
    let name = HSTRING::from(name);
    // SAFETY : chaque handle est fermé une fois, et `status` vit pendant les appels.
    unsafe {
        let manager = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)?;
        let access = SERVICE_STOP | SERVICE_QUERY_STATUS | DELETE;
        let service = OpenServiceW(manager, &name, access);
        let result = service.and_then(|service| {
            let mut status = SERVICE_STATUS::default();
            // Échoue si le service est déjà arrêté : sans importance.
            let _ = ControlService(service, SERVICE_CONTROL_STOP, &mut status);
            for _ in 0..25 {
                let asked = QueryServiceStatus(service, &mut status);
                if asked.is_err() || status.dwCurrentState == SERVICE_STOPPED {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
            let result = DeleteService(service);
            let _ = CloseServiceHandle(service);
            result
        });
        let _ = CloseServiceHandle(manager);
        Ok(result?)
    }
}

/// Tâches planifiées lisibles : chemin, puis description en XML.
pub fn tasks() -> Vec<(String, String)> {
    with_com(|| {
        let mut found = Vec::new();
        if let Ok(root) = task_folder() {
            list_tasks(&root, &mut found);
        }
        found
    })
}

/// Dossier racine du Planificateur. COM doit être initialisé.
fn task_folder() -> windows::core::Result<ITaskFolder> {
    let none = VARIANT::default();
    // SAFETY : COM est initialisé par l'appelant, et `none` vit pendant l'appel.
    unsafe {
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&none, &none, &none, &none)?;
        service.GetFolder(&BSTR::from("\\"))
    }
}

fn list_tasks(folder: &ITaskFolder, found: &mut Vec<(String, String)>) {
    // SAFETY : objets COM valides ; les positions commencent à 1.
    unsafe {
        if let Ok(tasks) = folder.GetTasks(TASK_ENUM_HIDDEN.0) {
            for index in 1..=tasks.Count().unwrap_or(0) {
                let task = tasks.get_Item(&VARIANT::from(index));
                let text = task.and_then(|t| Ok((t.Path()?.to_string(), t.Xml()?.to_string())));
                found.extend(text);
            }
        }
        if let Ok(folders) = folder.GetFolders(0) {
            for index in 1..=folders.Count().unwrap_or(0) {
                if let Ok(child) = folders.get_Item(&VARIANT::from(index)) {
                    list_tasks(&child, found);
                }
            }
        }
    }
}

pub fn delete_task(path: &str) -> bool {
    let path = BSTR::from(path.trim_start_matches('\\'));
    // SAFETY : objet COM valide, et `path` vit pendant l'appel.
    with_com(|| unsafe { task_folder().and_then(|folder| folder.DeleteTask(&path, 0)) }).is_ok()
}

/// Tâche désactivée et sans déclencheur : elle ne se lance jamais.
#[cfg(test)]
pub fn create_test_task(name: &str, program: &str) {
    use windows::Win32::System::TaskScheduler::{TASK_CREATE, TASK_LOGON_INTERACTIVE_TOKEN};
    let xml = format!(
        "<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\
         <Triggers/><Settings><Enabled>false</Enabled></Settings>\
         <Actions><Exec><Command>{program}</Command></Exec></Actions></Task>"
    );
    let none = VARIANT::default();
    // SAFETY : mêmes garanties que `delete_task`.
    with_com(|| unsafe {
        let (name, xml) = (BSTR::from(name), BSTR::from(xml));
        let (mode, logon) = (TASK_CREATE.0, TASK_LOGON_INTERACTIVE_TOKEN);
        let folder = task_folder().unwrap();
        folder
            .RegisterTask(&name, &xml, mode, &none, &none, logon, &none)
            .unwrap();
    });
}

/// Windows est-il en français ?
pub fn windows_speaks_french() -> bool {
    const FRENCH: u16 = 0x0c;
    // SAFETY : fonction sans paramètre. Les 10 premiers bits donnent la langue.
    unsafe { GetUserDefaultUILanguage() & 0x3ff == FRENCH }
}

/// Programme lancé par nos soins.
pub struct Launched(HANDLE);

impl Launched {
    pub fn pid(&self) -> u32 {
        // SAFETY : le handle reste ouvert tant que `self` existe.
        unsafe { GetProcessId(self.0) }
    }

    pub fn is_running(&self) -> bool {
        // SAFETY : idem ; un délai nul ne fait que lire l'état.
        unsafe { WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT }
    }
}

impl Drop for Launched {
    fn drop(&mut self) {
        // SAFETY : handle reçu de ShellExecuteExW, fermé une seule fois.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Lance un programme comme un double-clic : Windows demande l'accord d'un
/// administrateur si le programme en a besoin. `None` s'il ne s'est pas ouvert.
pub fn launch(program: &Path, options: &str) -> Option<Launched> {
    let folder = wide(program.parent()?);
    let program = wide(program);
    let options = HSTRING::from(options);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpFile: PCWSTR(program.as_ptr()),
        lpParameters: PCWSTR(options.as_ptr()),
        lpDirectory: PCWSTR(folder.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY : la taille est renseignée, et les textes vivent pendant l'appel.
    with_com(|| unsafe { ShellExecuteExW(&mut info) }).ok()?;
    (!info.hProcess.is_invalid()).then_some(Launched(info.hProcess))
}

/// Image carrée, quatre octets par point.
pub struct Picture {
    pub side: usize,
    pub rgba: Vec<u8>,
}

/// Icône d'un programme ou d'un fichier `.ico`.
pub fn icon(file: &Path, index: i32) -> Option<Picture> {
    const SIDE: i32 = 48;
    let path = wide(file);
    let mut name = [0u16; 260];
    name.get_mut(..path.len())?.copy_from_slice(&path);
    let mut icons = [HICON::default()];
    // SAFETY : l'icône obtenue est détruite une fois, après lecture.
    unsafe {
        let found = PrivateExtractIconsW(&name, index, SIDE, SIDE, Some(&mut icons), None, 0);
        if found == 0 || found == u32::MAX || icons[0].is_invalid() {
            return None;
        }
        let picture = icon_pixels(icons[0], SIDE);
        let _ = DestroyIcon(icons[0]);
        picture
    }
}

/// # Safety
/// `icon` doit être une icône valide.
unsafe fn icon_pixels(icon: HICON, side: i32) -> Option<Picture> {
    let mut info = ICONINFO::default();
    let mut rgba = vec![0u8; (side * side * 4) as usize];
    let mut format = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side,
            // Négatif : première ligne en haut.
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY : `rgba` a la taille décrite par `format` ; les images et le contexte
    // créés ici sont libérés une fois.
    let lines = unsafe {
        GetIconInfo(icon, &mut info).ok()?;
        let context = CreateCompatibleDC(None);
        let lines = GetDIBits(
            context,
            info.hbmColor,
            0,
            side as u32,
            Some(rgba.as_mut_ptr().cast()),
            &mut format,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(context);
        let _ = DeleteObject(info.hbmColor.into());
        let _ = DeleteObject(info.hbmMask.into());
        lines
    };
    if lines != side {
        return None;
    }
    // Les très vieilles icônes n'ont pas de transparence.
    let opaque = rgba.iter().skip(3).step_by(4).all(|&alpha| alpha == 0);
    for pixel in rgba.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        if opaque {
            pixel[3] = 255;
        }
    }
    Some(Picture {
        side: side as usize,
        rgba,
    })
}

/// Barre de titre de la même couleur que le logiciel. Sans effet avant Windows 11.
pub fn color_title_bar(window: isize, [r, g, b]: [u8; 3], dark: bool) {
    let window = HWND(window as *mut _);
    let color = u32::from_le_bytes([r, g, b, 0]);
    let size = size_of::<u32>() as u32;
    for (attribute, value) in [
        (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(dark)),
        (DWMWA_CAPTION_COLOR, color),
    ] {
        // SAFETY : `value` vit pendant l'appel et sa taille est exacte.
        let _ =
            unsafe { DwmSetWindowAttribute(window, attribute, (&raw const value).cast(), size) };
    }
}

pub fn is_admin() -> bool {
    // SAFETY : fonction sans paramètre.
    unsafe { IsUserAnAdmin() }.as_bool()
}

/// Relance le logiciel avec une demande d'élévation. `false` si elle est refusée.
pub fn restart_as_admin() -> bool {
    restart_with("")
}

/// Pareil, en reprenant la désinstallation de ce logiciel.
pub fn restart_to_uninstall(id: &str) -> bool {
    // Ce texte ne sert qu'à retrouver une ligne de la liste, jamais à lancer quoi que ce soit.
    restart_with(&format!("{UNINSTALL_OPTION} \"{}\"", id.replace('"', "")))
}

fn restart_with(options: &str) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe = wide(&exe);
    let options = HSTRING::from(options);
    let (file, options) = (PCWSTR(exe.as_ptr()), PCWSTR(options.as_ptr()));
    // SAFETY : les deux textes finissent par un zéro et vivent pendant l'appel.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("runas"),
            file,
            options,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // Par convention, une valeur supérieure à 32 signifie « réussi ».
    result.0 as usize > 32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::TempDir;

    #[test]
    fn running_programs_include_this_one() {
        let exe = std::env::current_exe().unwrap();
        let name = exe.file_name().unwrap().to_string_lossy().into_owned();
        assert!(processes().iter().any(|p| p.name == name));
    }

    #[test]
    fn recycles_files_and_reports_the_truth() {
        let dir = TempDir::new();
        let thrown = dir.file("à jeter.txt", b"balai-test");
        let kept = dir.file("garde.txt", b"x");
        let drive = dir.0.ancestors().last().unwrap();
        let (before, _) = recycle_bin_content(drive);

        let report = recycle(vec![thrown.clone()], &Progress::default());
        assert_eq!(report.deleted, std::slice::from_ref(&thrown));
        assert!(report.failed.is_empty());
        assert!(!thrown.exists() && kept.exists());
        // Bien dans la Corbeille, pas détruit.
        assert!(recycle_bin_content(drive).0 > before);
    }
}
