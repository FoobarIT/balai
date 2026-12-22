//! Les quelques appels directs à Windows, seul endroit avec du code `unsafe`.

use super::task::Progress;
use super::util::is_gone;
use crate::msg;
use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use windows::Wdk::Storage::FileSystem::{
    FileProcessIdsUsingFileInformation, NtQueryInformationFile,
};
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_PROB_DISABLED, CONFIGFLAG_DISABLED, DI_NEEDREBOOT, DI_NEEDRESTART, DICS_DISABLE,
    DICS_ENABLE, DICS_FLAG_CONFIGSPECIFIC, DICS_FLAG_GLOBAL, DIF_PROPERTYCHANGE, DIGCF_ALLCLASSES,
    DN_DISABLEABLE, DN_HAS_PROBLEM, DN_NEED_RESTART, DN_NO_SHOW_IN_DM, DN_ROOT_ENUMERATED,
    DN_STARTED, HDEVINFO, SP_CLASSINSTALL_HEADER, SP_DEVINFO_DATA, SP_DEVINSTALL_PARAMS_W,
    SP_PROPCHANGE_PARAMS, SetupDiCallClassInstaller, SetupDiCreateDeviceInfoList,
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDescriptionW,
    SetupDiGetClassDevsW, SetupDiGetDeviceInstallParamsW, SetupDiGetDevicePropertyW,
    SetupDiOpenDeviceInfoW, SetupDiSetClassInstallParamsW,
};
use windows::Win32::Devices::Properties::{
    DEVPKEY_Device_Class, DEVPKEY_Device_ConfigFlags, DEVPKEY_Device_DevNodeStatus,
    DEVPKEY_Device_DeviceDesc, DEVPKEY_Device_DriverDate, DEVPKEY_Device_DriverProvider,
    DEVPKEY_Device_DriverVersion, DEVPKEY_Device_FriendlyName, DEVPKEY_Device_InstallDate,
    DEVPKEY_Device_InstanceId, DEVPKEY_Device_IsPresent, DEVPKEY_Device_Manufacturer,
    DEVPKEY_Device_Parent, DEVPKEY_Device_ProblemCode, DEVPKEY_Device_Service,
    DEVPROP_TYPE_BOOLEAN, DEVPROP_TYPE_FILETIME, DEVPROP_TYPE_STRING, DEVPROP_TYPE_UINT32,
    DEVPROPTYPE,
};
use windows::Win32::Foundation::{
    CloseHandle, DEVPROPKEY, FILETIME, HANDLE, HWND, LPARAM, WAIT_TIMEOUT, WPARAM,
};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Dwm::{
    DWMWA_CAPTION_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject,
    GetDIBits,
};
use windows::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_COOKIES,
    WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_DISABLE_FEATURE,
    WINHTTP_QUERY_LOCATION, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryHeaders, WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WinHttpSetTimeouts,
};
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, COPY_FILE_FAIL_IF_EXISTS, COPYPROGRESSROUTINE_PROGRESS,
    CopyFileExW, DELETE, FILE_DISPOSITION_INFO, FileDispositionInfo,
    GETFINALPATHNAMEBYHANDLE_FLAGS, GetDiskFreeSpaceExW, GetDriveTypeW, GetFileInformationByHandle,
    GetFileVersionInfoSizeW, GetFileVersionInfoW, GetFinalPathNameByHandleW, GetVolumeInformationW,
    LPPROGRESS_ROUTINE_CALLBACK_REASON, MOVEFILE_WRITE_THROUGH, MoveFileExW, PROGRESS_CANCEL,
    PROGRESS_CONTINUE, SetFileInformationByHandle, VerQueryValueW,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, PROCESSENTRY32W,
    Process32FirstW, Process32NextW, TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::IO::{DeviceIoControl, IO_STATUS_BLOCK};
use windows::Win32::System::Ioctl::{
    IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_PREDICT_FAILURE, IOCTL_STORAGE_QUERY_PROPERTY,
    NVMeDataTypeIdentify, NVMeDataTypeLogPage, ProtocolTypeNvme,
    StorageAdapterProtocolSpecificProperty, StorageDeviceProperty,
    StorageDeviceProtocolSpecificProperty, StorageDeviceSeekPenaltyProperty,
};
use windows::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories,
};
use windows::Win32::System::Power::{ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState};
use windows::Win32::System::Services::{
    CloseServiceHandle, ControlService, DeleteService, OpenSCManagerW, OpenServiceW,
    QueryServiceStatus, SC_MANAGER_CONNECT, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS,
    SERVICE_STATUS, SERVICE_STOP, SERVICE_STOPPED,
};
use windows::Win32::System::TaskScheduler::{
    ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler,
};
use windows::Win32::System::Threading::{
    GetProcessId, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING, FOFX_RECYCLEONDELETE,
    FOFX_SHOWELEVATIONPROMPT, FOLDERID_CommonPrograms, FOLDERID_CommonStartup, FOLDERID_Desktop,
    FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures,
    FOLDERID_ProgramData, FOLDERID_ProgramFiles, FOLDERID_ProgramFilesCommon,
    FOLDERID_ProgramFilesCommonX86, FOLDERID_ProgramFilesX64, FOLDERID_ProgramFilesX86,
    FOLDERID_Programs, FOLDERID_PublicDesktop, FOLDERID_Startup, FOLDERID_Videos, FOLDERID_Windows,
    FileOperation, IFileOperation, IShellItem, IShellLinkW, IsUserAnAdmin, KF_FLAG_DEFAULT,
    SEE_MASK_NOCLOSEPROCESS, SHCreateItemFromParsingName, SHELLEXECUTEINFOW, SHEmptyRecycleBinW,
    SHGetKnownFolderPath, SHQUERYRBINFO, SHQueryRecycleBinW, SLGP_RAWPATH, ShellExecuteExW,
    ShellExecuteW, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, EnumWindows, GW_OWNER, GetClassNameW, GetIconInfo, GetWindow,
    GetWindowThreadProcessId, HICON, ICONINFO, IsWindowVisible, PostMessageW, PrivateExtractIconsW,
    SW_SHOWNORMAL, WM_CLOSE,
};
use windows::core::{BOOL, BSTR, GUID, HSTRING, Interface, PCWSTR, PWSTR, w};

/// Option de lancement : reprendre une désinstallation en administrateur.
pub const UNINSTALL_OPTION: &str = "--desinstaller";

/// Option de lancement : chercher ce qui bloque un fichier, en administrateur.
pub const UNBLOCK_OPTION: &str = "--debloquer";

/// Option de lancement : analyser un disque, en administrateur.
pub const SCAN_OPTION: &str = "--analyser";

/// Option de lancement : ouvrir directement une page, en administrateur.
pub const OPEN_OPTION: &str = "--ouvrir";
pub const DEVICES_PAGE: &str = "pilotes";

/// Pages où montrer cette analyse.
pub const MAP_PAGE: &str = "carte";
pub const DISK_PAGE: &str = "espace";
/// Depuis l'accueil, c'est toute l'analyse du PC qui reprend.
pub const HOME_PAGE: &str = "accueil";

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Identifiant physique du fichier : identique pour deux liens physiques.
pub fn file_id(file: &File) -> Option<(u32, u64)> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY : `file` garde le handle ouvert pendant l'appel.
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info) }.ok()?;
    let index = (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow);
    Some((info.dwVolumeSerialNumber, index))
}

/// Numéro du disque qui contient ce chemin, donné par Windows lors du formatage.
pub fn volume_serial(path: &Path) -> Option<u32> {
    let root: PathBuf = path.components().take(2).collect();
    let root = wide(&root);
    let mut serial = 0;
    // SAFETY : `root` se termine par un zéro et vit pendant l'appel.
    unsafe {
        GetVolumeInformationW(
            PCWSTR(root.as_ptr()),
            None,
            Some(&mut serial),
            None,
            None,
            None,
        )
    }
    .ok()?;
    Some(serial)
}

/// Le lien laissé par un déplacement demande NTFS, le format habituel d'un disque interne.
pub fn supports_links(path: &Path) -> bool {
    let root: PathBuf = path.components().take(2).collect();
    let root = wide(&root);
    let mut format = [0u16; 32];
    // SAFETY : `root` finit par un zéro ; `format` vit pendant l'appel, qui en connaît la taille.
    let answer = unsafe {
        let root = PCWSTR(root.as_ptr());
        GetVolumeInformationW(root, None, None, None, None, Some(&mut format))
    };
    let length = format.iter().position(|&c| c == 0).unwrap_or(0);
    answer.is_ok() && String::from_utf16_lossy(&format[..length]) == "NTFS"
}

/// Octets que ce compte peut encore écrire sur le disque de ce dossier.
pub fn free_space(folder: &Path) -> Option<u64> {
    let folder = wide(folder);
    let mut free = 0;
    // SAFETY : `folder` finit par un zéro, et `free` vit pendant l'appel.
    unsafe { GetDiskFreeSpaceExW(PCWSTR(folder.as_ptr()), Some(&mut free), None, None) }.ok()?;
    Some(free)
}

/// Chemin complet sans limite de longueur.
fn wide_long(path: &Path) -> Vec<u16> {
    let prefix = r"\\?\".encode_utf16();
    prefix.chain(wide(path)).collect()
}

struct CopyWatch<'a> {
    progress: &'a Progress,
    counted: i64,
}

unsafe extern "system" fn watch_copy(
    _size: i64,
    copied: i64,
    _stream_size: i64,
    _stream_copied: i64,
    _stream: u32,
    _reason: LPPROGRESS_ROUTINE_CALLBACK_REASON,
    _from: HANDLE,
    _to: HANDLE,
    watch: *const std::ffi::c_void,
) -> COPYPROGRESSROUTINE_PROGRESS {
    // SAFETY : c'est le `CopyWatch` confié à CopyFileExW, qui rappelle depuis le même fil.
    let watch = unsafe { &mut *watch.cast_mut().cast::<CopyWatch>() };
    watch
        .progress
        .add(0, (copied - watch.counted).max(0) as u64);
    watch.counted = copied;
    if watch.progress.cancelled() {
        PROGRESS_CANCEL
    } else {
        PROGRESS_CONTINUE
    }
}

/// Copie un fichier avec ses dates et ses attributs. S'arrête si l'on annule.
pub fn copy_file(from: &Path, to: &Path, progress: &Progress) -> std::io::Result<()> {
    let (from, to) = (wide_long(from), wide_long(to));
    let mut watch = CopyWatch {
        progress,
        counted: 0,
    };
    // SAFETY : les deux chemins finissent par un zéro ; `watch` vit pendant l'appel.
    unsafe {
        CopyFileExW(
            PCWSTR(from.as_ptr()),
            PCWSTR(to.as_ptr()),
            Some(watch_copy),
            Some((&raw mut watch).cast()),
            None,
            COPY_FILE_FAIL_IF_EXISTS,
        )
    }?;
    progress.add(1, 0);
    Ok(())
}

/// Transforme un dossier vide en lien vers un autre. Aucun droit particulier n'est demandé.
pub fn make_junction(link: &Path, target: &Path) -> std::io::Result<()> {
    const FSCTL_SET_REPARSE_POINT: u32 = 0x9_00A4;
    const MOUNT_POINT: u32 = 0xA000_0003;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const OPEN_FOLDER_ITSELF: u32 = 0x0200_0000 | 0x0020_0000;
    let shown: Vec<u16> = target.as_os_str().encode_wide().collect();
    let prefix = r"\??\".encode_utf16();
    let real: Vec<u16> = prefix.chain(shown.iter().copied()).collect();
    let (real_size, shown_size) = (real.len() as u16 * 2, shown.len() as u16 * 2);
    // REPARSE_DATA_BUFFER : taille, position et longueur des deux noms, puis les noms.
    let mut data = words(&[MOUNT_POINT]);
    let length = 8 + real_size + 2 + shown_size + 2;
    for value in [length, 0, 0, real_size, real_size + 2, shown_size] {
        data.extend(value.to_le_bytes());
    }
    for unit in real.iter().chain([&0]).chain(&shown).chain([&0]) {
        data.extend(unit.to_le_bytes());
    }
    let mut options = std::fs::OpenOptions::new();
    options.access_mode(GENERIC_WRITE);
    let folder = options.custom_flags(OPEN_FOLDER_ITSELF).open(link)?;
    let mut answer = 0;
    // SAFETY : `folder` reste ouvert, et la taille annoncée est celle de `data`.
    unsafe {
        DeviceIoControl(
            HANDLE(folder.as_raw_handle()),
            FSCTL_SET_REPARSE_POINT,
            Some(data.as_ptr().cast()),
            data.len() as u32,
            None,
            0,
            Some(&mut answer),
            None,
        )
    }?;
    Ok(())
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
    let (failed, deleted) = paths.into_iter().partition(|p| !is_gone(p));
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

/// Réponses brutes d'un disque ; `engine::drives` les interprète.
#[derive(Default)]
pub struct RawDrive {
    pub number: u32,
    /// STORAGE_DEVICE_DESCRIPTOR.
    pub descriptor: Vec<u8>,
    pub size: u64,
    /// Un bras doit-il se déplacer ? Vrai pour un disque à plateaux.
    pub seek_penalty: Option<bool>,
    /// Fiche d'identité d'un disque NVMe.
    pub identity: Option<Vec<u8>>,
    /// Journal de santé d'un disque NVMe.
    pub nvme_health: Option<Vec<u8>>,
    pub prediction: Option<Prediction>,
}

/// Avis du disque sur sa propre panne, et relevé SMART qui l'accompagne.
pub struct Prediction {
    pub failing: bool,
    pub details: Vec<u8>,
}

/// Ouvre un disque pour l'interroger seulement, sans pouvoir lire ni changer son contenu.
fn open_device(name: &str) -> Option<File> {
    const SHARE_ALL: u32 = 7;
    let mut options = std::fs::OpenOptions::new();
    options.access_mode(0).share_mode(SHARE_ALL);
    options.open(format!(r"\\.\{name}")).ok()
}

/// Pose une question à un disque, et renvoie au plus `size` octets de réponse.
fn ask_device(device: &File, question: u32, input: &[u8], size: usize) -> Option<Vec<u8>> {
    let mut answer = vec![0u8; size];
    let mut length = 0;
    // SAFETY : `device` reste ouvert, et les tailles annoncées sont celles des tampons.
    unsafe {
        DeviceIoControl(
            HANDLE(device.as_raw_handle()),
            question,
            (!input.is_empty()).then_some(input.as_ptr().cast()),
            input.len() as u32,
            Some(answer.as_mut_ptr().cast()),
            size as u32,
            Some(&mut length),
            None,
        )
    }
    .ok()?;
    answer.truncate(length as usize);
    Some(answer)
}

/// Mots de 32 bits, tels que Windows les attend.
fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// Lit `size` octets d'information auprès d'un disque NVMe.
fn ask_nvme(device: &File, property: i32, kind: i32, page: u32, size: usize) -> Option<Vec<u8>> {
    // STORAGE_PROPERTY_QUERY, puis STORAGE_PROTOCOL_SPECIFIC_DATA et ses 40 octets.
    const HEADER: usize = 8;
    const DETAILS: u32 = 40;
    let protocol = ProtocolTypeNvme.0 as u32;
    let mut query = words(&[property as u32, 0, protocol, kind as u32, page, 0]);
    query.extend(words(&[DETAILS, size as u32]));
    // Windows veut la même taille à l'aller et au retour.
    let total = HEADER + DETAILS as usize + size;
    query.resize(total, 0);
    let answer = ask_device(device, IOCTL_STORAGE_QUERY_PROPERTY, &query, total)?;
    let offset = answer.get(HEADER + 16..HEADER + 20)?;
    let start = HEADER + u32::from_le_bytes(offset.try_into().ok()?) as usize;
    Some(answer.get(start..start.checked_add(size)?)?.to_vec())
}

/// Interroge les disques physiques branchés.
pub fn raw_drives() -> Vec<RawDrive> {
    (0..64).filter_map(raw_drive).collect()
}

fn raw_drive(number: u32) -> Option<RawDrive> {
    let device = open_device(&format!("PhysicalDrive{number}"))?;
    let property = |id: i32, size| {
        let query = words(&[id as u32, 0, 0]);
        ask_device(&device, IOCTL_STORAGE_QUERY_PROPERTY, &query, size)
    };
    let descriptor = property(StorageDeviceProperty.0, 1024)?;
    // DISK_GEOMETRY_EX : la taille suit les 24 octets de DISK_GEOMETRY. Elle manque
    // dans un lecteur de cartes vide.
    let geometry = ask_device(&device, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], 256)?;
    let size = u64::from_le_bytes(geometry.get(24..32)?.try_into().ok()?);
    if size == 0 {
        return None;
    }
    let (about, logs) = (NVMeDataTypeIdentify.0, NVMeDataTypeLogPage.0);
    let adapter = StorageAdapterProtocolSpecificProperty.0;
    let itself = StorageDeviceProtocolSpecificProperty.0;
    let prediction = ask_device(&device, IOCTL_STORAGE_PREDICT_FAILURE, &[], 516);
    Some(RawDrive {
        number,
        size,
        seek_penalty: property(StorageDeviceSeekPenaltyProperty.0, 12)
            .and_then(|answer| Some(*answer.get(8)? != 0)),
        identity: ask_nvme(&device, adapter, about, 1, 4096),
        nvme_health: ask_nvme(&device, itself, logs, 2, 512),
        prediction: prediction.and_then(|answer| {
            Some(Prediction {
                failing: answer.get(..4)?.iter().any(|&b| b != 0),
                details: answer[4..].to_vec(),
            })
        }),
        descriptor,
    })
}

/// Lettres attribuées par Windows, et numéros des disques physiques derrière chacune.
pub fn drive_letters() -> Vec<(char, Vec<u32>)> {
    ('A'..='Z')
        .filter_map(|letter| Some((letter, disks_behind(&open_device(&format!("{letter}:"))?)?)))
        .collect()
}

fn disks_behind(volume: &File) -> Option<Vec<u32>> {
    const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x56_0000;
    let answer = ask_device(volume, IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS, &[], 1024)?;
    // VOLUME_DISK_EXTENTS : 8 octets, puis 24 par morceau de disque.
    let parts = answer.get(8..)?.as_chunks::<24>().0.iter();
    let disks = parts.map(|p| u32::from_le_bytes([p[0], p[1], p[2], p[3]]));
    Some(disks.collect())
}

/// Numéro du disque physique derrière « C: », et `true` s'il lit vite plusieurs fichiers à la
/// fois. Dans le doute, le disque est considéré comme lent.
pub fn disk_of(letter: &str) -> Option<(u32, bool)> {
    let volume = open_device(letter)?;
    let query = words(&[StorageDeviceSeekPenaltyProperty.0 as u32, 0, 0]);
    let answer = ask_device(&volume, IOCTL_STORAGE_QUERY_PROPERTY, &query, 12);
    let fast = answer.is_some_and(|a| a.get(8) == Some(&0));
    Some((*disks_behind(&volume)?.first()?, fast))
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

/// Dossiers de Windows et des logiciels, sous le nom de la variable qui les désigne.
pub fn system_folders() -> Vec<(&'static str, PathBuf)> {
    [
        ("SystemRoot", FOLDERID_Windows),
        ("ProgramFiles", FOLDERID_ProgramFiles),
        ("ProgramFiles(x86)", FOLDERID_ProgramFilesX86),
        ("ProgramW6432", FOLDERID_ProgramFilesX64),
        ("ProgramData", FOLDERID_ProgramData),
        ("CommonProgramFiles", FOLDERID_ProgramFilesCommon),
        ("CommonProgramFiles(x86)", FOLDERID_ProgramFilesCommonX86),
    ]
    .into_iter()
    .filter_map(|(name, id)| Some((name, known_folder(&id)?)))
    .collect()
}

/// Les DLL viennent du dossier de Windows, jamais de celui de Balai : un programme
/// malveillant pourrait y en déposer une. À appeler avant tout le reste.
pub fn use_system_libraries() {
    // SAFETY : simple réglage du processus, sans pointeur.
    let _ = unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) };
}

/// Empêche la mise en veille tant qu'un travail est en cours. À appeler toujours depuis le
/// même fil : Windows annule la demande à la fin de celui-ci.
pub fn keep_awake(working: bool) {
    let wanted = if working {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    // SAFETY : simple réglage, sans pointeur.
    unsafe { SetThreadExecutionState(wanted) };
}

/// Un appareil connu de Windows, comme le Gestionnaire de périphériques le montre.
pub struct DeviceInfo {
    /// Identifiant d'instance, stable d'un démarrage à l'autre.
    pub id: String,
    pub name: String,
    /// Nom technique de sa catégorie : « MEDIA », « Net », « Camera »…
    pub class: String,
    /// Nom de sa catégorie dans le Gestionnaire de périphériques, dans la langue de Windows.
    pub category: String,
    /// Auteur du pilote, et fabricant de l'appareil.
    pub provider: String,
    pub manufacturer: String,
    /// Branché en ce moment.
    pub present: bool,
    pub disabled: bool,
    /// Windows accepte de l'arrêter.
    pub disableable: bool,
    /// Masqué aussi dans le Gestionnaire de périphériques.
    pub hidden: bool,
    /// Créé par un logiciel, sans matériel derrière.
    pub software: bool,
    /// Lancé, et attend un redémarrage du PC pour finir un changement.
    pub started: bool,
    pub restart: bool,
    /// Code d'erreur du Gestionnaire de périphériques, 0 sans problème.
    pub problem: u32,
    pub driver_version: String,
    /// Date du pilote, en secondes depuis 1970.
    pub driver_date: Option<u64>,
    /// Installation de ce pilote sur ce PC, en secondes depuis 1970.
    pub installed: Option<u64>,
    /// Identifiant de l'appareil auquel il est branché.
    pub parent: String,
    /// Nom du service qui le fait marcher, comme « USBHUB3 ».
    pub service: String,
}

/// Ferme la liste d'appareils à la fin.
struct DeviceSet(HDEVINFO);

impl Drop for DeviceSet {
    fn drop(&mut self) {
        // SAFETY : la liste vient de SetupAPI et n'est plus utilisée après.
        let _ = unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

fn device_property(
    set: &DeviceSet,
    data: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
) -> Option<(DEVPROPTYPE, Vec<u8>)> {
    let (mut kind, mut size) = (DEVPROPTYPE::default(), 0u32);
    // SAFETY : premier appel sans tampon, pour connaître la taille.
    let _ =
        unsafe { SetupDiGetDevicePropertyW(set.0, data, key, &mut kind, None, Some(&mut size), 0) };
    if size == 0 {
        return None;
    }
    let mut buffer = vec![0u8; size as usize];
    // SAFETY : le tampon a la taille demandée par Windows.
    unsafe { SetupDiGetDevicePropertyW(set.0, data, key, &mut kind, Some(&mut buffer), None, 0) }
        .ok()?;
    Some((kind, buffer))
}

fn device_text(set: &DeviceSet, data: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> String {
    match device_property(set, data, key) {
        Some((DEVPROP_TYPE_STRING, bytes)) => {
            let units: Vec<u16> = bytes
                .as_chunks()
                .0
                .iter()
                .map(|&b| u16::from_le_bytes(b))
                .collect();
            let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
            String::from_utf16_lossy(&units[..end]).trim().to_owned()
        }
        _ => String::new(),
    }
}

fn device_number(set: &DeviceSet, data: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<u32> {
    match device_property(set, data, key)? {
        (DEVPROP_TYPE_UINT32, bytes) if bytes.len() == 4 => {
            Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        }
        _ => None,
    }
}

/// Date en secondes depuis 1970.
fn device_date(set: &DeviceSet, data: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> Option<u64> {
    const SECONDS_1601_TO_1970: u64 = 11_644_473_600;
    match device_property(set, data, key)? {
        (DEVPROP_TYPE_FILETIME, bytes) => {
            let ticks = u64::from_le_bytes(bytes.get(..8)?.try_into().ok()?);
            (ticks / 10_000_000).checked_sub(SECONDS_1601_TO_1970)
        }
        _ => None,
    }
}

fn device_flag(set: &DeviceSet, data: &SP_DEVINFO_DATA, key: &DEVPROPKEY) -> bool {
    // DEVPROP_TRUE vaut -1, DEVPROP_FALSE vaut 0.
    matches!(device_property(set, data, key), Some((DEVPROP_TYPE_BOOLEAN, b)) if b.first().is_some_and(|&v| v != 0))
}

/// Tous les appareils connus de Windows, débranchés compris. Ne change rien.
pub fn devices() -> Vec<DeviceInfo> {
    // SAFETY : sans catégorie ni fenêtre ; la liste est fermée par `DeviceSet`.
    let Ok(set) = (unsafe { SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_ALLCLASSES) })
    else {
        return Vec::new();
    };
    let set = DeviceSet(set);
    let mut found = Vec::new();
    // Une centaine d'appareils pour une vingtaine de catégories.
    let mut categories: Vec<(GUID, String)> = Vec::new();
    for index in 0.. {
        let mut data = SP_DEVINFO_DATA {
            cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        // SAFETY : `data` est préparé avec sa taille ; l'erreur marque la fin de la liste.
        if unsafe { SetupDiEnumDeviceInfo(set.0, index, &mut data) }.is_err() {
            break;
        }
        let id = device_text(&set, &data, &DEVPKEY_Device_InstanceId);
        if id.is_empty() {
            continue;
        }
        let mut name = device_text(&set, &data, &DEVPKEY_Device_FriendlyName);
        if name.is_empty() {
            name = device_text(&set, &data, &DEVPKEY_Device_DeviceDesc);
        }
        let status = device_number(&set, &data, &DEVPKEY_Device_DevNodeStatus).unwrap_or(0);
        let problem = device_number(&set, &data, &DEVPKEY_Device_ProblemCode).unwrap_or(0);
        let config = device_number(&set, &data, &DEVPKEY_Device_ConfigFlags).unwrap_or(0);
        let present = device_flag(&set, &data, &DEVPKEY_Device_IsPresent);
        let upper = id.to_ascii_uppercase();
        let category = match categories.iter().find(|(guid, _)| *guid == data.ClassGuid) {
            Some((_, name)) => name.clone(),
            None => {
                let name = class_description(&data.ClassGuid);
                categories.push((data.ClassGuid, name.clone()));
                name
            }
        };
        found.push(DeviceInfo {
            name,
            class: device_text(&set, &data, &DEVPKEY_Device_Class),
            category,
            provider: device_text(&set, &data, &DEVPKEY_Device_DriverProvider),
            manufacturer: device_text(&set, &data, &DEVPKEY_Device_Manufacturer),
            disabled: config & CONFIGFLAG_DISABLED.0 != 0
                || (present && status & DN_HAS_PROBLEM.0 != 0 && problem == CM_PROB_DISABLED.0),
            disableable: present && status & DN_DISABLEABLE.0 != 0,
            hidden: status & DN_NO_SHOW_IN_DM.0 != 0,
            started: status & DN_STARTED.0 != 0,
            restart: status & DN_NEED_RESTART.0 != 0,
            problem: if present && status & DN_HAS_PROBLEM.0 != 0 {
                problem
            } else {
                0
            },
            driver_version: device_text(&set, &data, &DEVPKEY_Device_DriverVersion),
            driver_date: device_date(&set, &data, &DEVPKEY_Device_DriverDate),
            installed: device_date(&set, &data, &DEVPKEY_Device_InstallDate),
            parent: device_text(&set, &data, &DEVPKEY_Device_Parent),
            service: device_text(&set, &data, &DEVPKEY_Device_Service),
            software: status & DN_ROOT_ENUMERATED.0 != 0
                || upper.starts_with(r"ROOT\")
                || upper.starts_with(r"SWD\"),
            present,
            id,
        });
    }
    found
}

fn class_description(guid: &GUID) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY : le tampon a sa taille, et Windows le termine par un zéro.
    if unsafe { SetupDiGetClassDescriptionW(guid, &mut buffer, None) }.is_err() {
        return String::new();
    }
    let end = buffer.iter().position(|&u| u == 0).unwrap_or(buffer.len());
    // Certaines finissent par « : » dans la langue de Windows.
    let name = String::from_utf16_lossy(&buffer[..end]);
    name.trim()
        .trim_end_matches([':', ' ', '\u{a0}', '\u{202f}'])
        .to_owned()
}

/// Résultat d'un changement accepté par Windows.
#[derive(Debug, PartialEq)]
pub enum DeviceChange {
    Done,
    /// Pris en compte au prochain redémarrage.
    AfterRestart,
}

/// Arrête ou remet en marche un appareil, comme le Gestionnaire de périphériques. Le
/// changement dure après un redémarrage. Il faut être administrateur.
pub fn set_device_enabled(id: &str, enabled: bool) -> windows::core::Result<DeviceChange> {
    // SAFETY : liste vide, fermée par `DeviceSet`.
    let set = DeviceSet(unsafe { SetupDiCreateDeviceInfoList(None, None) }?);
    let mut data = SP_DEVINFO_DATA {
        cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
        ..Default::default()
    };
    // SAFETY : l'identifiant finit par un zéro et vit pendant l'appel.
    unsafe { SetupDiOpenDeviceInfoW(set.0, &HSTRING::from(id), None, 0, Some(&mut data)) }?;
    let change = |scope| {
        let params = SP_PROPCHANGE_PARAMS {
            ClassInstallHeader: SP_CLASSINSTALL_HEADER {
                cbSize: size_of::<SP_CLASSINSTALL_HEADER>() as u32,
                InstallFunction: DIF_PROPERTYCHANGE,
            },
            StateChange: if enabled { DICS_ENABLE } else { DICS_DISABLE },
            Scope: scope,
            HwProfile: 0,
        };
        let size = size_of::<SP_PROPCHANGE_PARAMS>() as u32;
        // SAFETY : `params` commence par son en-tête et vit pendant les deux appels.
        unsafe {
            SetupDiSetClassInstallParamsW(
                set.0,
                Some(&data),
                Some(&params.ClassInstallHeader),
                size,
            )?;
            SetupDiCallClassInstaller(DIF_PROPERTYCHANGE, set.0, Some(&data))
        }
    };
    // Comme l'outil de Microsoft : la remise en marche vaut pour tous les profils, puis
    // pour celui en cours, qui peut l'avoir gardé à l'arrêt.
    if enabled {
        let global = change(DICS_FLAG_GLOBAL);
        change(DICS_FLAG_CONFIGSPECIFIC).or(global)?;
    } else {
        change(DICS_FLAG_GLOBAL)?;
    }
    let mut install = SP_DEVINSTALL_PARAMS_W {
        cbSize: size_of::<SP_DEVINSTALL_PARAMS_W>() as u32,
        ..Default::default()
    };
    // SAFETY : `install` est préparé avec sa taille.
    let restart = unsafe { SetupDiGetDeviceInstallParamsW(set.0, Some(&data), &mut install) }
        .is_ok_and(|()| install.Flags.0 & (DI_NEEDREBOOT.0 | DI_NEEDRESTART.0) != 0);
    Ok(if restart {
        DeviceChange::AfterRestart
    } else {
        DeviceChange::Done
    })
}

/// Renomme sans rien remplacer, et rend la main une fois le changement écrit sur le disque.
pub fn rename_and_flush(from: &Path, to: &Path) -> std::io::Result<()> {
    let (from, to) = (wide_long(from), wide_long(to));
    let (from, to) = (PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr()));
    // SAFETY : les deux chemins finissent par un zéro et vivent pendant l'appel.
    unsafe { MoveFileExW(from, to, MOVEFILE_WRITE_THROUGH) }.map_err(Into::into)
}

const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// Emplacement réel d'un élément ouvert, tous liens résolus.
fn final_path(file: &File) -> Option<PathBuf> {
    let mut path = vec![0u16; 1024];
    loop {
        let flags = GETFINALPATHNAMEBYHANDLE_FLAGS(0);
        // SAFETY : le handle est ouvert, et Windows connaît la taille du tampon.
        let length =
            unsafe { GetFinalPathNameByHandleW(HANDLE(file.as_raw_handle()), &mut path, flags) }
                as usize;
        if length == 0 {
            return None;
        }
        if length < path.len() {
            return Some(PathBuf::from(String::from_utf16(&path[..length]).ok()?));
        }
        path.resize(length + 1, 0);
    }
}

/// Emplacement réel d'un dossier.
pub fn folder_path(folder: &Path) -> Option<PathBuf> {
    let mut options = File::options();
    options.access_mode(0);
    options.custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    final_path(&options.open(folder).ok()?)
}

/// Supprime un fichier ou un dossier vide, à condition qu'il soit vraiment dans `base` (donné
/// par [`folder_path`]). La vérification et la suppression portent sur le même élément
/// ouvert : un dossier remplacé entre-temps par un lien ne change donc rien.
pub fn delete_inside(path: &Path, base: &Path) -> bool {
    let mut options = File::options();
    options.access_mode(DELETE.0);
    options.custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT);
    let Ok(file) = options.open(path) else {
        return false;
    };
    if !final_path(&file).is_some_and(|real| real != base && real.starts_with(base)) {
        return false;
    }
    let order = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY : le handle est ouvert, `order` vit pendant l'appel et sa taille est exacte.
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            (&raw const order).cast(),
            size_of_val(&order) as u32,
        )
    }
    .is_ok()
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
        let details = process_details(process.pid);
        let inside = details.is_some_and(|d| super::util::is_inside(&d.exe, folder));
        if inside && !found.contains(&process.name) {
            found.push(process.name);
        }
    }
    found
}

pub struct ProcessDetails {
    pub exe: PathBuf,
    /// Date de lancement : un numéro de programme peut resservir après sa fermeture.
    pub started: u64,
}

/// `None` si le programme est fermé, ou si Windows refuse de répondre.
pub fn process_details(pid: u32) -> Option<ProcessDetails> {
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    // SAFETY : `length` donne la taille de `path`, et le handle est fermé une fois.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let text = PWSTR(path.as_mut_ptr());
        let read = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, text, &mut length);
        // Windows garde le numéro d'un programme fermé tant qu'un autre programme le surveille.
        let started = start_time(handle);
        let _ = CloseHandle(handle);
        read.ok()?;
        let path = String::from_utf16_lossy(path.get(..length as usize)?);
        Some(ProcessDetails {
            exe: path.into(),
            started: started?,
        })
    }
}

/// Date de lancement d'un programme encore ouvert.
///
/// # Safety
/// `process` doit être un handle ouvert, avec le droit de lire ses informations.
unsafe fn start_time(process: HANDLE) -> Option<u64> {
    let mut times = [FILETIME::default(); 4];
    let [started, ended, kernel, user] = &mut times;
    // SAFETY : les quatre dates vivent pendant l'appel.
    unsafe { GetProcessTimes(process, started, ended, kernel, user) }.ok()?;
    let value = |t: &FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    (value(ended) == 0).then(|| value(started))
}

/// Arrête un programme sur-le-champ, si c'est toujours celui lancé à cette date, et
/// attend qu'il ait tout libéré.
pub fn stop_process(pid: u32, started: u64) {
    let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE;
    // SAFETY : le même handle sert à vérifier puis à arrêter, et il est fermé une fois.
    unsafe {
        let Ok(handle) = OpenProcess(access, false, pid) else {
            return;
        };
        let stopped = start_time(handle) == Some(started) && TerminateProcess(handle, 1).is_ok();
        if stopped {
            WaitForSingleObject(handle, 3000);
        }
        let _ = CloseHandle(handle);
    }
}

/// Programmes lancés depuis ce dossier, ou qui y ont chargé un composant (.dll).
pub fn loaded_from(folder: &Path) -> Vec<(u32, PathBuf)> {
    let mut found = Vec::new();
    for process in processes() {
        let mut entry = MODULEENTRY32W {
            dwSize: size_of::<MODULEENTRY32W>() as u32,
            ..Default::default()
        };
        // Le numéro 0 désignerait Balai lui-même.
        if process.pid == 0 {
            continue;
        }
        // SAFETY : la taille de `entry` est renseignée, et le handle est fermé une fois.
        unsafe {
            let kinds = TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32;
            let Ok(snapshot) = CreateToolhelp32Snapshot(kinds, process.pid) else {
                // Programme protégé : au moins son propre emplacement.
                let exe = process_details(process.pid).map(|d| d.exe);
                found.extend(
                    exe.filter(|exe| super::util::is_inside(exe, folder))
                        .map(|exe| (process.pid, exe)),
                );
                continue;
            };
            let mut next = Module32FirstW(snapshot, &mut entry);
            while next.is_ok() {
                let path = &entry.szExePath;
                let end = path.iter().position(|&c| c == 0).unwrap_or(path.len());
                let path = PathBuf::from(String::from_utf16_lossy(&path[..end]));
                if super::util::is_inside(&path, folder) {
                    found.push((process.pid, path));
                }
                next = Module32NextW(snapshot, &mut entry);
            }
            let _ = CloseHandle(snapshot);
        }
    }
    found
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum FileUse {
    Free,
    /// Un programme l'utilise sans permettre qu'on le supprime.
    Locked,
    /// Le compte n'a pas le droit de le supprimer.
    Denied,
}

/// Ouvre un élément sans gêner personne, et sans suivre les liens. Ne change rien.
fn open_shared(path: &Path, access: u32) -> std::io::Result<File> {
    const SHARE_ALL: u32 = 7;
    const BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    std::fs::OpenOptions::new()
        .access_mode(access)
        .share_mode(SHARE_ALL)
        .custom_flags(BACKUP_SEMANTICS | OPEN_REPARSE_POINT)
        .open(path)
}

/// Essai rapide : Windows accepterait-il de supprimer cet élément ? Rien n'est supprimé.
pub fn file_use(path: &Path) -> FileUse {
    const DELETE: u32 = 0x1_0000;
    const ACCESS_DENIED: i32 = 5;
    const SHARING_VIOLATION: i32 = 32;
    match open_shared(path, DELETE) {
        Ok(_) => FileUse::Free,
        Err(error) => match error.raw_os_error() {
            Some(SHARING_VIOLATION) => FileUse::Locked,
            Some(ACCESS_DENIED) => FileUse::Denied,
            _ => FileUse::Free,
        },
    }
}

/// Numéros des programmes qui ont ouvert ce fichier ou ce dossier.
pub fn file_users(path: &Path) -> Vec<u32> {
    const READ_ATTRIBUTES: u32 = 0x80;
    let Ok(file) = open_shared(path, READ_ATTRIBUTES) else {
        return Vec::new();
    };
    // Le nombre de programmes, puis leurs numéros.
    let mut list = vec![0usize; 1024];
    let mut status = IO_STATUS_BLOCK::default();
    // SAFETY : `file` reste ouvert, et la taille annoncée est celle de `list`.
    let result = unsafe {
        NtQueryInformationFile(
            HANDLE(file.as_raw_handle()),
            &mut status,
            list.as_mut_ptr().cast(),
            size_of_val(&list[..]) as u32,
            FileProcessIdsUsingFileInformation,
        )
    };
    if result.is_err() {
        return Vec::new();
    }
    // Le nombre occupe 32 bits ; le reste de la case n'a pas de sens.
    let count = list[0] as u32 as usize;
    list.iter().skip(1).take(count).map(|&p| p as u32).collect()
}

/// Fenêtres principales d'un programme. `folders` ne garde que les dossiers ouverts par
/// l'Explorateur, pour ne pas toucher au bureau ni à la barre des tâches.
pub fn windows_of(pid: u32, folders: bool) -> Vec<isize> {
    struct Search {
        pid: u32,
        folders: bool,
        found: Vec<isize>,
    }
    unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY : `search` est l'adresse donnée à EnumWindows, qui nous appelle aussitôt.
        unsafe {
            let search = &mut *(search.0 as *mut Search);
            let mut owner = 0;
            GetWindowThreadProcessId(window, Some(&mut owner));
            let main = owner == search.pid
                && IsWindowVisible(window).as_bool()
                && GetWindow(window, GW_OWNER).is_err();
            let mut name = [0u16; 64];
            if main {
                let length = GetClassNameW(window, &mut name) as usize;
                let name = String::from_utf16_lossy(&name[..length.min(64)]);
                if !search.folders || name == "CabinetWClass" {
                    search.found.push(window.0 as isize);
                }
            }
        }
        true.into()
    }
    let mut search = Search {
        pid,
        folders,
        found: Vec::new(),
    };
    // SAFETY : `search` vit pendant tout l'appel.
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(&raw mut search as isize)) };
    search.found
}

/// Comme un clic sur la croix de la fenêtre.
pub fn close_window(window: isize) {
    let window = HWND(window as *mut _);
    // SAFETY : sans effet si la fenêtre n'existe plus.
    let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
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

/// Numéro de la langue de Windows, sans le pays.
pub fn windows_language() -> u16 {
    // SAFETY : fonction sans paramètre. Les 10 premiers bits donnent la langue.
    unsafe { GetUserDefaultUILanguage() & 0x3ff }
}

/// Programme lancé par Balai.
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

/// Pareil, en reprenant la recherche de ce qui bloque cet endroit.
pub fn restart_to_unblock(target: &Path) -> bool {
    restart_with(&unblock_options(target))
}

/// Pareil, en rouvrant cette page.
pub fn restart_to_open(page: &str) -> bool {
    restart_with(&format!("{OPEN_OPTION} {page}"))
}

/// Pareil, en analysant cet endroit ; un chemin vide désigne tous les disques.
/// Balai se rouvre sur `page`.
pub fn restart_to_scan(root: &Path, page: &str) -> bool {
    restart_with(&scan_options(root, page))
}

fn scan_options(root: &Path, page: &str) -> String {
    format!("{SCAN_OPTION} {page} {}", quoted(root))
}

fn unblock_options(target: &Path) -> String {
    format!("{UNBLOCK_OPTION} {}", quoted(target))
}

fn quoted(target: &Path) -> String {
    let path = target.display().to_string();
    // Une barre finale (« E:\ ») annulerait le guillemet qui la suit.
    let end = if path.ends_with('\\') { "\\" } else { "" };
    format!("\"{path}{end}\"")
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

/// Handle de WinHTTP, fermé tout seul.
struct Internet(*mut std::ffi::c_void);

impl Internet {
    fn new(handle: *mut std::ffi::c_void) -> Option<Self> {
        (!handle.is_null()).then_some(Self(handle))
    }
}

impl Drop for Internet {
    fn drop(&mut self) {
        // SAFETY : handle non nul reçu de WinHTTP, fermé une seule fois.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Adresse vers laquelle ce site renvoie (HTTPS), sans y aller ni lire la page.
/// `None` si le site ne répond pas ou ne renvoie nulle part.
pub fn redirection(host: &str, path: &str) -> Option<String> {
    const TIMEOUT: i32 = 10_000;
    let (host, path) = (HSTRING::from(host), HSTRING::from(path));
    let none = PCWSTR::null();
    let disabled = (WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES).to_ne_bytes();
    let mut address = [0u16; 1024];
    let mut bytes = size_of_val(&address) as u32;
    // SAFETY : textes et tampon vivent pendant les appels ; `bytes` est la taille du tampon.
    // Les handles sont fermés dans l'ordre inverse de leur création.
    unsafe {
        let proxy = WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY;
        let session = Internet::new(WinHttpOpen(w!("Balai"), proxy, none, none, 0))?;
        WinHttpSetTimeouts(session.0, TIMEOUT, TIMEOUT, TIMEOUT, TIMEOUT).ok()?;
        let port = INTERNET_DEFAULT_HTTPS_PORT;
        let site = Internet::new(WinHttpConnect(session.0, &host, port, 0))?;
        let request = Internet::new(WinHttpOpenRequest(
            site.0,
            w!("HEAD"),
            &path,
            none,
            none,
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let option = WINHTTP_OPTION_DISABLE_FEATURE;
        WinHttpSetOption(Some(request.0), option, Some(&disabled)).ok()?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).ok()?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).ok()?;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_LOCATION,
            none,
            Some(address.as_mut_ptr().cast()),
            &mut bytes,
            std::ptr::null_mut(),
        )
        .ok()?;
    }
    String::from_utf16(address.get(..bytes as usize / 2)?).ok()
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
    fn a_whole_drive_survives_the_restart() {
        let options = unblock_options(Path::new(r"E:\"));
        assert_eq!(options, r#"--debloquer "E:\\""#);
        let options = unblock_options(Path::new(r"E:\Mes films"));
        assert_eq!(options, r#"--debloquer "E:\Mes films""#);
        let options = scan_options(Path::new(r"E:\"), MAP_PAGE);
        assert_eq!(options, r#"--analyser carte "E:\\""#);
        assert_eq!(
            scan_options(Path::new(""), DISK_PAGE),
            r#"--analyser espace """#
        );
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
