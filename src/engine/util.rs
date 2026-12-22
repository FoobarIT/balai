use crate::lang::{self, Lang};
use crate::{msg, tr};
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::SystemTime;

/// Taille lisible, en unités binaires comme l'Explorateur Windows.
pub fn format_size(bytes: u64) -> String {
    let lang = lang::current();
    let units = if lang == Lang::French {
        ["o", "Ko", "Mo", "Go", "To"]
    } else {
        ["B", "KB", "MB", "GB", "TB"]
    };
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < units.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let decimals = if unit == 0 || value >= 100.0 { 0 } else { 1 };
    let text = format!("{value:.decimals$} {}", units[unit]);
    text.replace('.', &lang.separators().1.to_string())
}

/// 1234567 -> « 1 234 567 » en français, « 1,234,567 » en anglais.
pub fn format_count(n: u64) -> String {
    let (separator, _) = lang::current().separators();
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(c);
    }
    out
}

/// « 1 fichier », « 1 234 fichiers ».
pub fn count_of(n: u64, noun: &str) -> String {
    lang::counted(n, &format_count(n), noun)
}

/// Date d'un jour, dans l'ordre habituel de la langue. `time` est en secondes depuis 1970.
pub fn format_date(time: u64) -> String {
    let (year, month, day) = civil_date(time / 86_400);
    tr!(
        "{0}/{1}/{2}",
        format!("{day:02}"),
        format!("{month:02}"),
        year
    )
}

/// Année, mois et jour, à partir du nombre de jours depuis le 1er janvier 1970.
fn civil_date(days: u64) -> (u64, u64, u64) {
    // Le calendrier est compté en cycles de 400 ans commençant le 1er mars de l'an 0, pour
    // que le jour ajouté des années bissextiles tombe en fin d'année.
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = era * 400 + year_of_era + u64::from(month <= 2);
    (year, month, day)
}

pub fn format_age(time: SystemTime) -> String {
    let days = SystemTime::now()
        .duration_since(time)
        .map_or(0, |d| d.as_secs() / 86_400);
    match days {
        0 => tr!("moins de 24 h").into(),
        1..=59 => count_of(days, "jour"),
        60..=729 => count_of(days / 30, "mois"),
        _ => count_of(days / 365, "an"),
    }
}

/// « il y a 3 jours ». `time` est en secondes depuis 1970.
pub fn format_ago(time: u64) -> String {
    let time = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(time);
    let minutes = SystemTime::now()
        .duration_since(time)
        .map_or(0, |d| d.as_secs() / 60);
    match minutes {
        0..60 => tr!("il y a {} min", minutes.max(1)),
        60..1440 => tr!("il y a {} h", minutes / 60),
        _ => tr!("il y a {}", format_age(time)),
    }
}

/// Dossier donné par une variable. Pour ceux de Windows, c'est Windows qui répond : un
/// programme peut fausser les variables d'un compte.
pub fn env_path(var: &str) -> Option<PathBuf> {
    static WINDOWS: OnceLock<Vec<(&str, PathBuf)>> = OnceLock::new();
    let known = WINDOWS.get_or_init(super::winapi::system_folders);
    if let Some((_, path)) = known.iter().find(|(name, _)| *name == var) {
        return Some(path.clone());
    }
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

/// `path` est-il `base`, ou à l'intérieur ? Insensible à la casse, comme Windows.
pub fn is_inside(path: &Path, base: &Path) -> bool {
    let lower = |c: std::path::Component| c.as_os_str().to_string_lossy().to_lowercase();
    let mut parts = path.components().map(lower);
    base.components()
        .map(lower)
        .all(|b| parts.next() == Some(b))
}

/// Prend le dossier de Windows comme dossier de travail. Après un clic droit ou le choix
/// d'un fichier, Balai travaille dans un dossier de l'utilisateur, et Windows refuserait alors
/// de supprimer ce dossier.
pub fn leave_folder() {
    if let Some(windows) = env_path("SystemRoot") {
        let _ = std::env::set_current_dir(windows);
    }
}

pub fn is_windows_folder(path: &Path) -> bool {
    env_path("SystemRoot").is_some_and(|windows| is_inside(path, &windows))
}

/// Pourquoi Balai refuse de supprimer cet élément, même si on le lui demande.
pub fn deletion_refusal(path: &Path) -> Option<&'static str> {
    const PROGRAMS: [&str; 3] = ["program files", "program files (x86)", "programdata"];
    // Rangés avec les logiciels, mais utiles à Windows ou à plusieurs d'entre eux.
    const SHARED: [&str; 5] = [
        "common files",
        "microsoft",
        "package cache",
        "packages",
        "windowsapps",
    ];
    let path = real_path(path);
    if path.parent().is_none() {
        return Some(msg!("Un disque entier ne se supprime pas."));
    }
    if std::env::current_exe().is_ok_and(|exe| is_inside(&exe, &path)) {
        return Some(msg!("Balai se trouve à cet endroit."));
    }

    let needed = msg!("Windows en a besoin : Balai ne le supprime pas.");
    let home = std::env::home_dir().unwrap_or_default();
    let mut important = vec![home.clone(), home.join("AppData")];
    important.extend(["Local", "LocalLow", "Roaming"].map(|n| home.join("AppData").join(n)));
    let variables = [
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramData",
        "PUBLIC",
        "OneDrive",
    ];
    important.extend(variables.iter().filter_map(|v| env_path(v)));
    let personal = super::places::personal_folders().iter();
    important.extend(personal.map(|(_, folder)| folder.clone()));
    if is_windows_folder(&path) || important.iter().any(|i| is_inside(i, &path)) {
        return Some(needed);
    }
    let same = |a: Option<&Path>, b: Option<&Path>| matches!((a, b), (Some(a), Some(b)) if is_inside(a, b) && is_inside(b, a));
    if same(path.parent(), home.parent()) {
        return Some(msg!(
            "C'est le dossier personnel d'un utilisateur de ce PC."
        ));
    }

    if is_protected(&path) {
        let names: Vec<String> = path
            .components()
            .skip(2)
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .collect();
        let software = match &names[..] {
            [place, name, ..] => {
                PROGRAMS.contains(&place.as_str())
                    && !SHARED.contains(&name.as_str())
                    && !name.starts_with("windows")
            }
            _ => false,
        };
        if !software {
            return Some(needed);
        }
    }
    None
}

/// Vrai chemin d'un élément, sans nom court (« PROGRA~1 ») et sans passer par un lien.
/// Si l'élément est lui-même un lien, c'est le chemin du lien qui est donné.
pub fn real_path(path: &Path) -> PathBuf {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    // Un lien est supprimé sans toucher à ce qu'il vise : son propre nom compte.
    // Pour un élément absent, seul le chemin de son dossier peut être vérifié.
    let itself = std::fs::symlink_metadata(&path).is_ok_and(|m| !m.is_symlink());
    let real = match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) if !itself => {
            parent.canonicalize().map(|parent| parent.join(name))
        }
        _ => path.canonicalize(),
    };
    let Ok(real) = real else { return path };
    let text = real.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        _ => path,
    }
}

/// Emplacements gérés par Windows ou par les installateurs : le logiciel les
/// mesure, mais ne propose jamais d'y supprimer un fichier.
pub fn is_protected(path: &Path) -> bool {
    const SYSTEM_DIRS: [&str; 5] = [
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "ProgramData",
    ];
    // Éléments système à la racine de n'importe quel lecteur.
    const ROOT_ITEMS: [&str; 17] = [
        // Un autre Windows, ou des logiciels, sur un second disque.
        "windows",
        "windows.old",
        "program files",
        "program files (x86)",
        "programdata",
        "perflogs",
        "msocache",
        "$recycle.bin",
        "system volume information",
        "$winreagent",
        "$windows.~bt",
        "recovery",
        "boot",
        "windowsapps",
        "pagefile.sys",
        "hiberfil.sys",
        "swapfile.sys",
    ];
    if SYSTEM_DIRS
        .iter()
        .filter_map(|v| env_path(v))
        .any(|base| is_inside(path, &base))
    {
        return true;
    }
    // Composants : préfixe « C: », racine « \ », puis le premier nom.
    path.components().nth(2).is_some_and(|first| {
        let first = first.as_os_str().to_string_lossy().to_lowercase();
        ROOT_ITEMS.contains(&first.as_str())
    })
}

/// Dossiers dont les doublons sont voulus : en retirer un casse un programme.
pub fn is_technical(name: &str) -> bool {
    const NAMES: [&str; 17] = [
        "appdata",
        "node_modules",
        "target",
        "venv",
        "site-packages",
        "steamapps",
        "steamlibrary",
        "xboxgames",
        "epic games",
        "riot games",
        "gog games",
        "gog galaxy",
        "ubisoft",
        // Sauvegardes de jeux, souvent rangées dans Documents.
        "my games",
        "saved games",
        "savegames",
        "sports interactive",
    ];
    // Par convention, un point en tête désigne un dossier interne à un logiciel.
    name.starts_with('.') || NAMES.contains(&name.to_lowercase().as_str())
}

/// Morceaux de programmes : chaque logiciel a besoin de sa propre copie. Les .exe
/// n'y sont pas, car les installateurs téléchargés deux fois sont fréquents.
pub fn is_program_part(path: &Path) -> bool {
    const EXTENSIONS: [&str; 10] = [
        "dll", "sys", "lib", "ocx", "drv", "mui", "pyd", "node", "pdb", "vst3",
    ];
    path.extension().is_some_and(|e| {
        let extension = e.to_string_lossy().to_lowercase();
        EXTENSIONS.contains(&extension.as_str())
    })
}

/// Reconnaît le dossier d'un jeu ou d'un logiciel à son contenu (noms en
/// minuscules). Chacun a besoin de ses propres fichiers, même en double.
pub fn is_program_folder(names: &[String]) -> bool {
    let ends = |end: &str| names.iter().any(|n| n.ends_with(end));
    let has = |name: &str| names.iter().any(|n| n == name);
    let uninstaller = |n: &String| n.starts_with("unins") && n.ends_with(".exe");
    ends(".exe")
        && (ends(".dll")
            || ends(".pak")
            || ends(".pck")
            || has("engine")
            || has("binaries")
            || names.iter().any(uninstaller))
}

/// Fichier qui appartient sans doute à un logiciel plutôt qu'à l'utilisateur.
pub fn belongs_to_software(path: &Path) -> bool {
    is_protected(path)
        || is_program_part(path)
        || path
            .components()
            .any(|c| is_technical(&c.as_os_str().to_string_lossy()))
}

/// Fichier « en ligne uniquement » (OneDrive…) : il n'occupe pas le disque, et
/// le lire déclencherait son téléchargement.
pub fn is_cloud_only(meta: &std::fs::Metadata) -> bool {
    attributes_cloud_only(meta.file_attributes())
}

pub fn attributes_cloud_only(attributes: u32) -> bool {
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x4_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
    attributes & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

/// Vrai si cet élément a disparu d'un disque toujours branché.
pub fn is_gone(path: &Path) -> bool {
    let missing = std::fs::symlink_metadata(path)
        .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound);
    missing && path.ancestors().last().is_some_and(Path::exists)
}

/// L'Explorateur, désigné par son chemin complet : sinon, Windows lancerait d'abord un faux
/// « explorer.exe » placé à côté de Balai.
fn explorer() -> std::process::Command {
    let folder = env_path("SystemRoot").unwrap_or_default();
    std::process::Command::new(folder.join("explorer.exe"))
}

/// Ouvre un dossier dans l'Explorateur.
pub fn open_folder(path: &Path) {
    let _ = explorer().arg(path).spawn();
}

/// Navigateurs en cours d'exécution, dont les fichiers sont verrouillés.
pub fn open_browsers() -> Vec<&'static str> {
    const BROWSERS: [(&str, &str); 5] = [
        ("chrome.exe", "Google Chrome"),
        ("msedge.exe", "Microsoft Edge"),
        ("firefox.exe", "Firefox"),
        ("brave.exe", "Brave"),
        ("vivaldi.exe", "Vivaldi"),
    ];
    let running = super::winapi::processes();
    let is_running = |exe: &str| running.iter().any(|p| p.name.eq_ignore_ascii_case(exe));
    BROWSERS
        .into_iter()
        .filter(|(exe, _)| is_running(exe))
        .map(|(_, name)| name)
        .collect()
}

/// Ouvre l'Explorateur avec l'élément sélectionné.
pub fn reveal(path: &Path) {
    // `"` est interdit dans un chemin Windows : pas d'échappement nécessaire.
    let _ = explorer()
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn();
}

#[cfg(test)]
pub mod testing {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use windows_registry::{CURRENT_USER, Key};

    /// Dossier temporaire supprimé en fin de test.
    pub struct TempDir(pub PathBuf);

    impl TempDir {
        pub fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let id = NEXT.fetch_add(1, Relaxed);
            let dir = std::env::temp_dir().join(format!("balai-test-{}-{id}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        pub fn file(&self, relative: &str, content: &[u8]) -> PathBuf {
            let path = self.0.join(relative.replace('/', "\\"));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, content).unwrap();
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Clé de registre d'essai, sans effet sur Windows, supprimée à la fin.
    pub struct TestKey(pub String, pub Key);

    impl TestKey {
        pub fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let id = NEXT.fetch_add(1, Relaxed);
            let path = format!(r"Software\balai-test-{}-{id}", std::process::id());
            let key = CURRENT_USER.create(&path).unwrap();
            Self(path, key)
        }
    }

    impl Drop for TestKey {
        fn drop(&mut self) {
            let _ = CURRENT_USER.remove_tree(&self.0);
        }
    }

    pub fn junction(link: &Path, target: &Path) {
        let output = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "création de la jonction impossible"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_follow_the_calendar() {
        assert_eq!(civil_date(0), (1970, 1, 1));
        assert_eq!(civil_date(1_700_000_000 / 86_400), (2023, 11, 14));
        // 29 février d'une année bissextile, et lendemain du 31 décembre.
        assert_eq!(civil_date(19_782), (2024, 2, 29));
        assert_eq!(civil_date(20_089), (2025, 1, 1));
    }

    #[test]
    fn sizes_are_readable() {
        assert_eq!(format_size(0), "0 o");
        assert_eq!(format_size(1536), "1,5 Ko");
        assert_eq!(format_size(250 * 1024 * 1024), "250 Mo");
        assert_eq!(format_count(1234567), "1\u{a0}234\u{a0}567");
        assert_eq!(count_of(0, "fichier"), "0 fichier");
        assert_eq!(count_of(2, "fichier"), "2 fichiers");
    }

    #[test]
    fn system_locations_are_protected() {
        assert!(is_protected(Path::new(r"c:\windows\System32\a.dll")));
        assert!(is_protected(Path::new(r"C:\Program Files\App\app.exe")));
        assert!(is_protected(Path::new(r"D:\System Volume Information\x")));
        assert!(is_protected(Path::new(r"C:\pagefile.sys")));
        assert!(is_protected(Path::new(r"Q:\Program Files\Jeu\son.wav")));
        assert!(is_protected(Path::new(r"Q:\Windows\a.dll")));
        assert!(!is_protected(Path::new(r"C:\WindowsPhotos\a.jpg")));
        assert!(!is_protected(Path::new(r"D:\Films\boot\a.mkv")));
    }

    #[test]
    fn important_places_cannot_be_deleted() {
        let refused = |path: &Path| deletion_refusal(path).is_some();
        let home = std::env::home_dir().unwrap();
        let programs = env_path("ProgramFiles").unwrap();
        let windows = env_path("SystemRoot").unwrap();
        for path in [
            PathBuf::from(r"C:\"),
            PathBuf::from(r"Q:\"),
            windows.join("System32"),
            windows.clone(),
            home.parent().unwrap().to_path_buf(),
            home.clone(),
            home.with_file_name("Quelqu'un d'autre"),
            home.join("AppData"),
            home.join(r"AppData\Local"),
            PathBuf::from(home.to_string_lossy().to_uppercase()),
            home.join(r"AppData\.."),
            programs.clone(),
            programs.join("Common Files"),
            programs.join("Windows Defender"),
            programs.join("WindowsApps"),
            PathBuf::from(r"C:\PROGRA~1"),
            PathBuf::from(r"C:\pagefile.sys"),
            PathBuf::from(r"Q:\System Volume Information"),
            PathBuf::from(r"Q:\Program Files"),
            std::env::current_exe().unwrap(),
        ] {
            assert!(refused(&path), "{}", path.display());
        }
        for (_, folder) in crate::engine::places::personal_folders() {
            assert!(refused(folder), "{}", folder.display());
            assert!(!refused(&folder.join("Vieux projet")));
        }
        assert!(!refused(&programs.join("Vieux logiciel")));
        assert!(!refused(Path::new(r"Q:\Program Files\Jeu\son.wav")));
        assert!(!refused(Path::new(r"Q:\Jeux")));
    }

    #[test]
    fn program_folders_are_recognised() {
        let folder = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
            is_program_folder(&names)
        };
        assert!(folder(&["jeu.exe", "unityplayer.dll", "jeu_data"]));
        assert!(folder(&["jeu.exe", "engine"]));
        assert!(folder(&["unins000.exe", "lisezmoi.txt"]));
        // Des installateurs téléchargés, ou un dossier de photos.
        assert!(!folder(&["setup.exe", "setup (1).exe", "facture.pdf"]));
        assert!(!folder(&["a.jpg", "b.jpg"]));
    }

    #[test]
    fn software_files_are_recognised() {
        assert!(belongs_to_software(Path::new(
            r"D:\x\AppData\Local\jeu.sav"
        )));
        assert!(belongs_to_software(Path::new(r"D:\Musique\Synthé\son.DLL")));
        assert!(belongs_to_software(Path::new(r"D:\x\.outil\a.jsonl")));
        assert!(belongs_to_software(Path::new(
            r"D:\Documents\My Games\partie.sav"
        )));
        assert!(!belongs_to_software(Path::new(r"D:\Vidéos\mariage.mp4")));
    }
}
