use crate::lang::{self, Lang};
use crate::tr;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Taille lisible, en unités binaires comme l'Explorateur Windows.
pub fn format_size(bytes: u64) -> String {
    let french = lang::current() == Lang::French;
    let units = if french {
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
    if french { text.replace('.', ",") } else { text }
}

/// 1234567 -> « 1 234 567 », ou « 1,234,567 » en anglais.
pub fn format_count(n: u64) -> String {
    let separator = match lang::current() {
        Lang::French => '\u{a0}',
        Lang::English => ',',
    };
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

/// « 1 fichier », « 1 234 fichiers » : pluriel régulier, en « s ».
pub fn count_of(n: u64, noun: &str) -> String {
    let count = format_count(n);
    if lang::current() == Lang::English {
        let (one, many) = lang::english_noun(noun);
        return format!("{count} {}", if n == 1 { one } else { many });
    }
    let plural = if n > 1 { "s" } else { "" };
    format!("{count} {noun}{plural}")
}

pub fn format_age(time: SystemTime) -> String {
    let days = SystemTime::now()
        .duration_since(time)
        .map_or(0, |d| d.as_secs() / 86_400);
    match days {
        0 => tr!("moins de 24 h").into(),
        1 => tr!("1 jour").into(),
        2..=59 => tr!("{} jours", days),
        60..=729 => tr!("{} mois", days / 30),
        _ => tr!("{} ans", days / 365),
    }
}

pub fn env_path(var: &str) -> Option<PathBuf> {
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
    const OFFLINE: u32 = 0x1000;
    const RECALL_ON_OPEN: u32 = 0x4_0000;
    const RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
    meta.file_attributes() & (OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS) != 0
}

/// Ouvre un dossier dans l'Explorateur.
pub fn open_folder(path: &Path) {
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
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
    let _ = std::process::Command::new("explorer.exe")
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
