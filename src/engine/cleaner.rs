//! Catégories de fichiers inutiles : mesure et suppression.

use super::task::Progress;
use super::util::{env_path, is_inside};
use super::winapi;
use crate::msg;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const DAY: Duration = Duration::from_secs(86_400);

/// Un dossier « Temp » à la racine d'un disque a été créé par quelqu'un : on laisse
/// une large marge.
const MONTH: Duration = Duration::from_secs(30 * 86_400);

const BROWSERS: &str = msg!("Fichiers temporaires d'Internet");

pub struct Category {
    pub name: &'static str,
    pub description: &'static str,
    pub default_on: bool,
    pub needs_admin: bool,
    /// Réservée au mode avancé.
    pub advanced: bool,
    source: Source,
}

enum Source {
    RecycleBin,
    Folders(Folders),
}

struct Folders {
    dirs: Vec<PathBuf>,
    /// Ne garde que les fichiers dont le nom commence ainsi ; vide = tous.
    prefixes: &'static [&'static str],
    /// Épargne les fichiers plus récents, sans doute encore utilisés.
    min_age: Duration,
}

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Tally {
    pub files: u64,
    pub bytes: u64,
    /// Fichiers verrouillés ou interdits, laissés en place.
    pub skipped: u64,
}

impl Tally {
    pub fn add(&mut self, other: Tally) {
        self.files += other.files;
        self.bytes += other.bytes;
        self.skipped += other.skipped;
    }
}

/// `base\part` pour chaque `part`, ou rien si la variable d'environnement manque.
fn under(var: &str, parts: &[&str]) -> Vec<PathBuf> {
    in_each(env_path(var).as_slice(), parts)
}

fn in_each(bases: &[PathBuf], parts: &[&str]) -> Vec<PathBuf> {
    let parts_of = |base: &PathBuf| parts.iter().map(|p| base.join(p)).collect::<Vec<_>>();
    bases.iter().flat_map(parts_of).collect()
}

/// Ce que les disques contiennent en dehors du Windows en cours d'utilisation.
struct Elsewhere {
    /// Dossiers `AppData\Local` d'un autre Windows, souvent l'ancien.
    locals: Vec<PathBuf>,
    /// Dossiers `Windows` de ces autres installations.
    windows: Vec<PathBuf>,
    /// Dossiers « Temp » placés à la racine d'un disque.
    temps: Vec<PathBuf>,
    /// Bibliothèques de jeux Steam.
    steam: Vec<PathBuf>,
}

fn elsewhere(drives: &[PathBuf]) -> Elsewhere {
    let mut found = Elsewhere {
        locals: Vec::new(),
        windows: Vec::new(),
        temps: Vec::new(),
        steam: under("ProgramFiles(x86)", &[r"Steam\steamapps"]),
    };
    let current = env_path("SystemRoot");
    for drive in drives {
        let in_use = current.as_ref().is_some_and(|w| is_inside(w, drive));
        if !in_use {
            let users = subdirs(&drive.join("Users"));
            let locals = users
                .into_iter()
                .map(|(_, user)| user.join(r"AppData\Local"));
            found.locals.extend(locals.filter(|l| l.is_dir()));
            let windows = drive.join("Windows");
            found.windows.extend(windows.is_dir().then_some(windows));
        }
        for (name, dir) in subdirs(drive) {
            match name.to_lowercase().as_str() {
                "temp" | "tmp" => found.temps.push(dir),
                "steamapps" => found.steam.push(dir),
                _ => {
                    let library = dir.join("steamapps");
                    found.steam.extend(library.is_dir().then_some(library));
                }
            }
        }
    }
    found
}

fn all_files(dirs: Vec<PathBuf>, min_age: Duration) -> Source {
    Source::Folders(Folders {
        dirs,
        prefixes: &[],
        min_age,
    })
}

pub fn categories(drives: &[PathBuf]) -> Vec<Category> {
    let elsewhere = elsewhere(drives);
    let mut locals: Vec<PathBuf> = env_path("LOCALAPPDATA").into_iter().collect();
    locals.extend(elsewhere.locals);
    let mut windows: Vec<PathBuf> = env_path("SystemRoot").into_iter().collect();
    windows.extend(elsewhere.windows);

    let mut reports = in_each(
        &locals,
        &[
            "CrashDumps",
            r"Microsoft\Windows\WER\ReportArchive",
            r"Microsoft\Windows\WER\ReportQueue",
        ],
    );
    reports.extend(under(
        "ProgramData",
        &[
            r"Microsoft\Windows\WER\ReportArchive",
            r"Microsoft\Windows\WER\ReportQueue",
        ],
    ));
    let mut graphics = in_each(
        &locals,
        &[
            "D3DSCache",
            r"NVIDIA\DXCache",
            r"NVIDIA\GLCache",
            r"AMD\DxCache",
        ],
    );
    graphics.extend(in_each(&elsewhere.steam, &["shadercache"]));
    let mut dev = in_each(&locals, &[r"npm-cache\_cacache", r"pip\cache"]);
    dev.extend(under("USERPROFILE", &[r".cargo\registry\cache"]));

    vec![
        Category {
            name: msg!("Restes de vos logiciels"),
            description: msg!("Fichiers temporaires oubliés depuis plus d'un jour."),
            default_on: true,
            needs_admin: false,
            advanced: false,
            // Volontairement pas %TEMP% : mal réglé, il pourrait viser n'importe quel dossier.
            source: all_files(in_each(&locals, &["Temp"]), DAY),
        },
        Category {
            name: BROWSERS,
            description: msg!(
                "Chrome, Edge, Firefox… Vos mots de passe, favoris et historique sont conservés."
            ),
            default_on: true,
            needs_admin: false,
            advanced: false,
            source: all_files(
                locals.iter().flat_map(|l| browser_caches(l)).collect(),
                Duration::ZERO,
            ),
        },
        Category {
            name: msg!("Rapports de plantage"),
            description: msg!(
                "Notes techniques écrites quand un logiciel s'est arrêté brutalement."
            ),
            default_on: true,
            needs_admin: false,
            advanced: false,
            source: all_files(reports, Duration::ZERO),
        },
        Category {
            name: msg!("Corbeille"),
            description: msg!("Ce que vous avez déjà jeté. Vous ne pourrez plus le récupérer."),
            default_on: false,
            needs_admin: false,
            advanced: false,
            source: Source::RecycleBin,
        },
        Category {
            name: msg!("Dossiers « Temp » de vos disques"),
            description: msg!(
                "Fichiers de plus d'un mois. Vérifiez que vous n'y rangez rien vous-même."
            ),
            default_on: false,
            needs_admin: false,
            advanced: false,
            source: all_files(elsewhere.temps, MONTH),
        },
        Category {
            name: msg!("Cache des miniatures"),
            description: msg!("Aperçus de l'Explorateur, recréés à la demande."),
            default_on: false,
            needs_admin: false,
            advanced: true,
            source: Source::Folders(Folders {
                dirs: in_each(&locals, &[r"Microsoft\Windows\Explorer"]),
                prefixes: &["thumbcache_", "iconcache_"],
                min_age: Duration::ZERO,
            }),
        },
        Category {
            name: msg!("Fichiers graphiques des jeux"),
            description: msg!(
                "Recréés tout seuls. Vos jeux peuvent être plus lents au premier lancement."
            ),
            default_on: false,
            needs_admin: false,
            advanced: false,
            source: all_files(graphics, Duration::ZERO),
        },
        Category {
            name: msg!("Caches de développement"),
            description: msg!("npm, pip et cargo. Les paquets seront retéléchargés au besoin."),
            default_on: false,
            needs_admin: false,
            advanced: true,
            source: all_files(dev, Duration::ZERO),
        },
        Category {
            name: msg!("Temporaires de Windows"),
            description: msg!("Contenu de Windows\\Temp datant de plus de 24 h."),
            default_on: false,
            needs_admin: true,
            advanced: true,
            source: all_files(in_each(&windows, &["Temp"]), DAY),
        },
        Category {
            name: msg!("Téléchargements de Windows Update"),
            description: msg!("Mises à jour déjà téléchargées. À éviter pendant une mise à jour."),
            default_on: false,
            needs_admin: true,
            advanced: true,
            source: all_files(
                under("SystemRoot", &[r"SoftwareDistribution\Download"]),
                DAY,
            ),
        },
    ]
}

fn browser_caches(local: &Path) -> Vec<PathBuf> {
    const CHROMIUM: [&str; 4] = [
        r"Google\Chrome\User Data",
        r"Microsoft\Edge\User Data",
        r"BraveSoftware\Brave-Browser\User Data",
        r"Vivaldi\User Data",
    ];
    const CHROMIUM_CACHES: [&str; 4] = [
        r"Cache\Cache_Data",
        r"Code Cache\js",
        r"Code Cache\wasm",
        "GPUCache",
    ];
    let mut dirs = Vec::new();
    for browser in CHROMIUM {
        for (name, profile) in subdirs(&local.join(browser)) {
            if name == "Default" || name.starts_with("Profile ") {
                dirs.extend(CHROMIUM_CACHES.map(|cache| profile.join(cache)));
            }
        }
    }
    for (_, profile) in subdirs(&local.join(r"Mozilla\Firefox\Profiles")) {
        dirs.push(profile.join(r"cache2\entries"));
    }
    dirs
}

fn subdirs(dir: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
        .collect()
}

impl Category {
    pub fn concerns_browsers(&self) -> bool {
        self.name == BROWSERS
    }

    pub fn empties_recycle_bin(&self) -> bool {
        matches!(self.source, Source::RecycleBin)
    }

    pub fn measure(&self, drive: &Path, progress: &Progress) -> Tally {
        self.run(drive, false, progress)
    }

    /// Supprime définitivement, sans passer par la Corbeille.
    pub fn clean(&self, drive: &Path, progress: &Progress) -> Tally {
        self.run(drive, true, progress)
    }

    fn run(&self, drive: &Path, delete: bool, progress: &Progress) -> Tally {
        match &self.source {
            Source::RecycleBin => {
                let (files, bytes) = winapi::recycle_bin_content(drive);
                if delete && files > 0 && !winapi::empty_recycle_bin(drive) {
                    return Tally {
                        skipped: files,
                        ..Default::default()
                    };
                }
                Tally {
                    files,
                    bytes,
                    skipped: 0,
                }
            }
            Source::Folders(folders) => {
                let now = SystemTime::now();
                let mut sweep = Sweep {
                    prefixes: folders.prefixes,
                    older_than: now.checked_sub(folders.min_age).unwrap_or(now),
                    delete,
                    guard: None,
                    progress,
                    tally: Tally::default(),
                };
                let admin = winapi::is_admin();
                let dirs = folders.dirs.iter();
                for dir in dirs.filter(|d| is_deep_enough(d) && is_inside(d, drive)) {
                    // Administrateur, Balai peut tout effacer : un lien posé par un autre
                    // programme ne doit pas l'emmener ailleurs.
                    if admin && !sweep.stay_in(dir) {
                        continue;
                    }
                    sweep.visit(dir);
                }
                sweep.tally
            }
        }
    }
}

/// Garde-fou : jamais une racine de lecteur, ni un dossier de premier niveau qui
/// ne s'appelle pas « Temp ».
fn is_deep_enough(dir: &Path) -> bool {
    let name = dir.file_name().unwrap_or_default().to_string_lossy();
    let temp = ["temp", "tmp"].contains(&name.to_lowercase().as_str());
    dir.is_absolute() && dir.components().count() >= if temp { 3 } else { 4 }
}

struct Sweep<'a> {
    prefixes: &'a [&'a str],
    older_than: SystemTime,
    delete: bool,
    /// Emplacement réel du dossier visé, dont aucune suppression ne doit sortir.
    guard: Option<PathBuf>,
    progress: &'a Progress,
    tally: Tally,
}

impl Sweep<'_> {
    /// Renvoie `false` si ce dossier est absent, ou si on l'atteint par un lien.
    fn stay_in(&mut self, dir: &Path) -> bool {
        self.guard = winapi::folder_path(dir);
        let is_link = |path: &Path| std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink());
        self.guard.is_some() && !dir.ancestors().any(is_link)
    }

    fn remove_file(&self, path: &Path) -> bool {
        match &self.guard {
            Some(base) => winapi::delete_inside(path, base),
            None => std::fs::remove_file(path).is_ok(),
        }
    }

    /// Échoue, comme voulu, si le dossier n'est pas vide.
    fn remove_folder(&self, path: &Path) {
        match &self.guard {
            Some(base) => {
                winapi::delete_inside(path, base);
            }
            None => {
                let _ = std::fs::remove_dir(path);
            }
        }
    }

    fn visit(&mut self, dir: &Path) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            if self.progress.cancelled() {
                return;
            }
            let Ok(meta) = entry.metadata() else { continue };
            // Ne jamais sortir du dossier visé en suivant un lien ou une jonction.
            if meta.is_symlink() {
                continue;
            }
            // Un fichier extrait d'une archive garde une vieille date de
            // modification : la date de création compte aussi.
            let old_enough = [meta.modified(), meta.created()]
                .into_iter()
                .flatten()
                .all(|t| t <= self.older_than);
            let path = entry.path();
            if meta.is_dir() {
                self.visit(&path);
                if self.delete && self.prefixes.is_empty() && old_enough {
                    self.remove_folder(&path);
                }
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let wanted =
                self.prefixes.is_empty() || self.prefixes.iter().any(|p| name.starts_with(p));
            if !wanted || !old_enough {
                continue;
            }
            if self.delete && !self.remove_file(&path) {
                self.tally.skipped += 1;
                continue;
            }
            self.tally.files += 1;
            self.tally.bytes += meta.len();
            self.progress.add(1, meta.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::{TempDir, junction};

    fn category(dir: &Path, prefixes: &'static [&'static str], min_age: Duration) -> Category {
        Category {
            name: "test",
            description: "",
            default_on: true,
            needs_admin: false,
            advanced: false,
            source: Source::Folders(Folders {
                dirs: vec![dir.to_path_buf()],
                prefixes,
                min_age,
            }),
        }
    }

    #[test]
    fn measuring_deletes_nothing_and_cleaning_matches_it() {
        let dir = TempDir::new();
        let file = dir.file("cache/sub/a.tmp", &[0; 300]);
        let root = dir.0.join("cache");
        let category = category(&root, &[], Duration::ZERO);
        let expected = Tally {
            files: 1,
            bytes: 300,
            skipped: 0,
        };

        assert_eq!(category.measure(&dir.0, &Progress::default()), expected);
        assert!(file.exists());
        assert_eq!(category.clean(&dir.0, &Progress::default()), expected);
        assert!(!root.join("sub").exists());
        assert!(root.exists(), "le dossier visé lui-même est conservé");
    }

    #[test]
    fn junctions_are_never_followed() {
        let dir = TempDir::new();
        let precious = dir.file("documents/these.txt", b"precieux");
        let cache = dir.0.join("cache");
        std::fs::create_dir(&cache).unwrap();
        junction(&cache.join("lien"), &dir.0.join("documents"));

        let tally = category(&cache, &[], Duration::ZERO).clean(&dir.0, &Progress::default());
        assert_eq!(tally, Tally::default());
        assert!(precious.exists());
    }

    #[test]
    fn recent_and_unrelated_files_are_spared() {
        let dir = TempDir::new();
        let cache = dir.0.join("c");
        let recent = dir.file("c/recent.tmp", b"x");
        category(&cache, &[], DAY).clean(&dir.0, &Progress::default());
        assert!(recent.exists());

        let thumb = dir.file("c/thumbcache_32.db", b"x");
        category(&cache, &["thumbcache_"], Duration::ZERO).clean(&dir.0, &Progress::default());
        assert!(recent.exists() && !thumb.exists());
    }

    #[test]
    fn shallow_folders_are_refused() {
        assert!(!is_deep_enough(Path::new(r"C:\")));
        assert!(!is_deep_enough(Path::new(r"C:\Users")));
        assert!(!is_deep_enough(Path::new(r"Temp\a\b\c\d")));
        assert!(is_deep_enough(Path::new(r"C:\Windows\Temp")));
        assert!(is_deep_enough(Path::new(r"D:\Temp")));
        assert!(!is_deep_enough(Path::new(r"D:\Photos")));
    }

    #[test]
    fn other_disks_are_searched_and_cleaned_separately() {
        let dir = TempDir::new();
        let old = dir.file("disque/Users/Ancien/AppData/Local/Temp/a.tmp", b"x");
        dir.file("disque/Jeux/steamapps/shadercache/b.bin", b"x");
        dir.file("disque/Temp/c.txt", b"x");
        let disk = dir.0.join("disque");
        let found = elsewhere(std::slice::from_ref(&disk));
        assert_eq!(found.locals, [disk.join(r"Users\Ancien\AppData\Local")]);
        assert!(found.steam.contains(&disk.join(r"Jeux\steamapps")));
        assert_eq!(found.temps, [disk.join("Temp")]);

        let temp = category(old.parent().unwrap(), &[], Duration::ZERO);
        let other = dir.0.join("autre");
        assert_eq!(temp.clean(&other, &Progress::default()), Tally::default());
        assert!(old.exists(), "un autre disque était demandé");
        assert_eq!(temp.clean(&disk, &Progress::default()).files, 1);
    }

    /// Ce que fait un Balai administrateur, sans en avoir besoin pour le test.
    #[test]
    fn links_never_lead_an_administrator_elsewhere() {
        let dir = TempDir::new();
        let precious = dir.file("Ailleurs/précieux.txt", b"x");
        let inside = dir.file("Reste/Sous-dossier/a.tmp", b"x");
        let base = dir.0.join("Reste");
        let trap = dir.0.join("Piège");
        junction(&trap, precious.parent().unwrap());
        let progress = Progress::default();
        let mut sweep = Sweep {
            prefixes: &[],
            older_than: SystemTime::now() + Duration::from_secs(60),
            delete: true,
            guard: None,
            progress: &progress,
            tally: Tally::default(),
        };
        assert!(!sweep.stay_in(&trap), "dossier remplacé par un lien");
        assert!(!sweep.stay_in(&dir.0.join("absent")));

        assert!(sweep.stay_in(&base));
        // Un lien apparu après la vérification : le chemin mène dehors.
        junction(&base.join("lien"), precious.parent().unwrap());
        assert!(!sweep.remove_file(&base.join(r"lien\précieux.txt")));
        assert!(precious.is_file());
        sweep.visit(&base);
        assert!(precious.is_file() && !inside.exists());
        assert_eq!(sweep.tally.files, 1);
        assert!(!base.join("Sous-dossier").exists() && base.is_dir());
    }
}
