//! Deux copies identiques peuvent être utiles toutes les deux : plusieurs packs de sons,
//! projets ou jeux contiennent souvent les mêmes fichiers, et chacun a besoin des siens.
//!
//! Leur contenu ne permet pas de le savoir, mais leurs dossiers donnent un bon indice. Deux
//! ensembles différents ne partagent qu'une partie de leurs fichiers, alors qu'un dossier
//! copié les partage presque tous.
//!
//! Sans indice clair, la copie est seulement « à vérifier » : montrée, mais jamais cochée.

use super::duplicates::{Group, Role};
use super::task::Progress;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Type de fichier, pour n'afficher que celui qui intéresse l'utilisateur.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Image,
    Video,
    Audio,
    Document,
    Archive,
    Other,
}

impl Kind {
    pub const ALL: [Self; 6] = [
        Self::Image,
        Self::Video,
        Self::Audio,
        Self::Document,
        Self::Archive,
        Self::Other,
    ];

    pub fn of(path: &Path) -> Self {
        let extension = extension(path);
        let known = FORMATS.iter().find(|(_, list)| list.contains(&&*extension));
        known.map_or(Self::Other, |(kind, _)| *kind)
    }
}

/// Formats que l'on crée, échange ou ouvre soi-même.
const FORMATS: &[(Kind, &[&str])] = &[
    (
        Kind::Image,
        &[
            "ai", "arw", "bmp", "cr2", "cr3", "dng", "gif", "heic", "heif", "jpeg", "jpg", "nef",
            "orf", "png", "psd", "raw", "rw2", "svg", "tif", "tiff", "webp",
        ],
    ),
    (
        Kind::Video,
        &[
            "3gp", "avi", "flv", "m2ts", "m4v", "mkv", "mov", "mp4", "mpeg", "mpg", "mts", "ts",
            "vob", "webm", "wmv",
        ],
    ),
    (
        Kind::Audio,
        &[
            "aac", "aif", "aiff", "flac", "m4a", "mp3", "ogg", "opus", "wav", "wma",
        ],
    ),
    (
        Kind::Document,
        &[
            "csv", "doc", "docx", "eml", "epub", "md", "mobi", "odp", "ods", "odt", "pdf", "ppt",
            "pptx", "pst", "rtf", "txt", "xls", "xlsx",
        ],
    ),
    (
        Kind::Archive,
        &[
            "7z", "exe", "gz", "img", "iso", "msi", "msix", "rar", "tar", "vhd", "vhdx", "zip",
        ],
    ),
];

/// Les sons bruts sont surtout des morceaux de packs et de projets.
const RAW_SOUNDS: &[&str] = &["aif", "aiff", "wav"];

/// Fichiers qui en accompagnent d'autres, ou que n'importe quel logiciel peut écrire. Ils
/// n'aident pas à comprendre à quoi sert leur dossier, et leurs copies restent « à vérifier ».
const NEUTRAL: &[&str] = &[
    "aae",
    "bak",
    "crdownload",
    "cue",
    "db",
    "ds_store",
    "htm",
    "html",
    "ini",
    "json",
    "lnk",
    "log",
    "m3u",
    "nfo",
    "nomedia",
    "part",
    "srt",
    "stl",
    "thm",
    "tmp",
    "torrent",
    "url",
    "xml",
    "xmp",
];

/// Dossiers remontés pour savoir si un fichier fait partie d'un projet.
const PROJECT_DEPTH: usize = 3;

/// Au-delà, comparer chaque copie à toutes les autres serait long pour rien.
const COMPARED: usize = 64;

/// Contenu d'un dossier.
#[derive(Clone, Copy, Default)]
pub struct Content {
    pub files: u64,
    pub bytes: u64,
    /// Fichiers assez gros pour être comparés.
    pub compared: u64,
    /// Fichiers lus par un logiciel.
    pub parts: u64,
}

impl Content {
    fn add(&mut self, other: Self) {
        self.files += other.files;
        self.bytes += other.bytes;
        self.compared += other.compared;
        self.parts += other.parts;
    }

    /// Surtout fait de fichiers lus par un logiciel.
    fn is_for_software(&self) -> bool {
        self.parts * 2 >= self.files
    }
}

/// Ce que dit la place de deux copies.
#[derive(PartialEq)]
enum Verdict {
    /// Une seule suffit : même dossier, ou dossier copié en entier.
    Extra,
    /// Chacune sert là où elle est.
    Needed,
    Unknown,
}

/// Les deux dossiers où les chemins de deux copies se séparent.
struct Fork {
    tops: [PathBuf; 2],
    /// Les deux copies y ont le même chemin : « Pack A\Sons\x » et « Pack B\Sons\x ».
    same_place: bool,
}

/// En minuscules. Un nom comme « .nomedia » compte pour une extension.
fn extension(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let end = name.rsplit_once('.').map_or("", |(_, end)| end);
    end.to_lowercase()
}

/// Lu par un logiciel, qui l'attend à sa place.
pub fn is_for_software(path: &Path) -> bool {
    let extension = &*extension(path);
    RAW_SOUNDS.contains(&extension)
        || Kind::of(path) == Kind::Other && !NEUTRAL.contains(&extension)
}

/// Photo, film ou document : rangé par quelqu'un, pas par un logiciel.
fn is_personal_file(path: &Path) -> bool {
    Kind::of(path) != Kind::Other && !is_for_software(path) && extension(path) != "exe"
}

/// Repère les copies sans doute utiles à leur place. `folders` : contenu direct de chaque
/// dossier parcouru. `personal` : dossiers comme Téléchargements, jamais pris pour un pack.
pub fn mark_needed(
    groups: &mut [Group],
    folders: &HashMap<PathBuf, Content>,
    personal: impl Fn(&Path) -> bool + Sync,
    progress: &Progress,
) {
    // Fichiers partagés par chaque paire de dossiers.
    let mut shared: HashMap<[PathBuf; 2], u64> = HashMap::new();
    for group in &*groups {
        if progress.cancelled() {
            return;
        }
        let mut pairs = HashSet::new();
        for (i, a) in copies(group) {
            for (_, b) in copies(group).filter(|&(j, _)| j > i) {
                if let Some(mut fork) = fork(a, b) {
                    fork.tops.sort();
                    pairs.insert(fork.tops);
                }
            }
        }
        for pair in pairs {
            *shared.entry(pair).or_default() += 1;
        }
    }

    // Contenu de ces dossiers, sous-dossiers compris.
    let mut contents: HashMap<&Path, Content> = HashMap::new();
    for top in shared.keys().flatten() {
        contents.insert(top, Content::default());
    }
    for (folder, content) in folders {
        for parent in folder.ancestors() {
            if let Some(total) = contents.get_mut(parent) {
                total.add(*content);
            }
        }
    }

    // Un montage, un morceau ou un site a besoin des images et des sons rangés avec lui.
    let in_project = |path: &Path| {
        path.ancestors()
            .skip(1)
            .take(PROJECT_DEPTH)
            .take_while(|folder| !personal(folder))
            .any(|folder| folders.get(folder).is_some_and(|content| content.parts > 0))
    };
    let verdict = |a: &Path, b: &Path| {
        if a.parent() == b.parent() {
            // Côte à côte sous deux noms sans rapport : un logiciel peut demander les deux.
            return if named_as_copy(a.file_stem(), b.file_stem()) {
                Verdict::Extra
            } else if is_for_software(a) {
                Verdict::Needed
            } else if in_project(a) || !is_personal_file(a) {
                Verdict::Unknown
            } else {
                Verdict::Extra
            };
        }
        // Un logiciel attend ses fichiers sous leur nom : une copie renommée ne lui sert pas.
        let part = is_for_software(a) && same_name(a, b);
        let unsure = if part {
            Verdict::Needed
        } else {
            Verdict::Unknown
        };
        let Some(fork) = fork(a, b) else {
            return unsure;
        };
        let [x, y] = fork.tops.each_ref().map(|top| contents[top.as_path()]);
        let mut pair = fork.tops.clone();
        pair.sort();
        let shared = shared[&pair];
        let smallest = x.compared.min(y.compared);
        let same_content = (x.files, x.bytes) == (y.files, y.bytes) && shared * 10 >= smallest * 9;
        // Deux petits packs peuvent contenir exactement les mêmes sons : il faut plus d'indices.
        let [first, second] = &fork.tops;
        let copied = || named_as_copy(first.file_name(), second.file_name());
        if same_content && (x.parts == 0 || copied()) {
            return Verdict::Extra;
        }
        let packs = !fork.tops.iter().any(|top| personal(top))
            && (x.is_for_software() && y.is_for_software()
                || fork.same_place && shared * 2 < smallest);
        if packs { Verdict::Needed } else { unsure }
    };
    let roles: Vec<HashMap<usize, Role>> = groups
        .par_iter()
        .map(|group| {
            if progress.cancelled() {
                return HashMap::new();
            }
            let role = |i: usize, a: &Path| {
                let mut needed = false;
                for (_, b) in copies(group).filter(|&(j, _)| j != i) {
                    match verdict(a, b) {
                        Verdict::Extra => return Role::Copy,
                        Verdict::Needed => needed = true,
                        Verdict::Unknown => {}
                    }
                }
                if needed {
                    Role::Needed
                } else if is_personal_file(a) && !in_project(a) {
                    Role::Copy
                } else {
                    Role::Unsure
                }
            };
            copies(group).map(|(i, a)| (i, role(i, a))).collect()
        })
        .collect();
    for (group, roles) in groups.iter_mut().zip(roles) {
        // Au-delà de la limite, la prudence : rien n'est coché sans avoir été comparé.
        let needed = roles.values().filter(|&&r| r == Role::Needed).count();
        let others = if needed * 2 > roles.len() {
            Role::Needed
        } else {
            Role::Unsure
        };
        for (i, file) in group.files.iter_mut().enumerate() {
            if file.role == Role::Copy {
                file.role = roles.get(&i).copied().unwrap_or(others);
            }
        }
    }
}

fn same_name(a: &Path, b: &Path) -> bool {
    let name = |path: &Path| path.file_name().map(|n| n.to_string_lossy().to_lowercase());
    name(a) == name(b)
}

/// « Pack » et « Pack - Copie », « Pack » et « Pack (1) », ou « Pack » et « Copie de Pack ».
fn named_as_copy(a: Option<&OsStr>, b: Option<&OsStr>) -> bool {
    let [a, b] = [a, b].map(|name| name.unwrap_or_default().to_string_lossy().to_lowercase());
    let copied = |copy: &str, original: &str| {
        copy.strip_prefix(original).is_some_and(is_copy_end)
            || copy.strip_suffix(original).is_some_and(is_copy_start)
    };
    a != b && (copied(&a, &b) || copied(&b, &a))
}

/// Ce que Windows ou un navigateur ajoute au nom d'une copie, en minuscules.
fn is_copy_end(end: &str) -> bool {
    let number = |text: &str| {
        let inside = text.strip_prefix('(').and_then(|n| n.strip_suffix(')'));
        // « Vacances (2023) » n'est pas une copie.
        inside.is_some_and(|n| n.parse::<u32>().is_ok_and(|n| n < 100))
    };
    let end = end.trim_start_matches([' ', '-', '_']);
    let after = end
        .strip_prefix("copie")
        .or_else(|| end.strip_prefix("copy"));
    number(end) || after.is_some_and(|rest| rest.is_empty() || number(rest.trim_start()))
}

fn is_copy_start(start: &str) -> bool {
    ["copie de ", "copy of "].contains(&start)
}

/// Le fichier, ou un de ses dossiers, porte un nom de copie.
pub fn looks_copied(path: &Path) -> bool {
    let name = |name: &OsStr| {
        let name = name.to_string_lossy().to_lowercase();
        let ends = || {
            name.char_indices()
                .filter(|(_, c)| [' ', '(', '-', '_'].contains(c))
        };
        name.starts_with("copie de ")
            || name.starts_with("copy of ")
            || ends().any(|(i, _)| i > 0 && is_copy_end(&name[i..]))
    };
    path.file_stem().is_some_and(name)
        || path
            .ancestors()
            .skip(1)
            .filter_map(Path::file_name)
            .any(name)
}

/// Les copies à départager : une sauvegarde probable est déjà mise de côté.
fn copies(group: &Group) -> impl Iterator<Item = (usize, &Path)> {
    let files = group.files.iter().enumerate();
    files
        .filter(|(_, file)| file.role == Role::Copy)
        .map(|(i, file)| (i, file.path.as_path()))
        .take(COMPARED)
}

/// `None` si les deux copies sont sur deux disques, ou si l'un des dossiers contient l'autre.
fn fork(a: &Path, b: &Path) -> Option<Fork> {
    let (a, b) = (a.parent()?, b.parent()?);
    let common = a
        .components()
        .zip(b.components())
        .take_while(|(a, b)| a == b)
        .count();
    if common == 0 {
        return None;
    }
    let mut rests = [a.components(), b.components()];
    for rest in &mut rests {
        rest.nth(common)?;
    }
    let top = |folder: &Path| folder.components().take(common + 1).collect();
    let [x, y] = rests;
    Some(Fork {
        tops: [top(a), top(b)],
        same_place: x.as_path() == y.as_path() && x.as_path() != Path::new(""),
    })
}

#[cfg(test)]
mod tests {
    use super::{Kind, is_for_software, looks_copied};
    use crate::engine::duplicates::{Group, Keep, Options, Role, find};
    use crate::engine::task::Progress;
    use crate::engine::util::testing::TempDir;

    const KIB: usize = 1 << 10;

    fn search(dir: &TempDir) -> Vec<Group> {
        let options = Options {
            min_size: 1,
            skip_technical: true,
        };
        find(std::slice::from_ref(&dir.0), options, &Progress::default()).unwrap()
    }

    /// Un contenu différent pour chaque nom.
    fn fill(dir: &TempDir, folder: &str, names: &[&str]) {
        for name in names {
            let file = name.rsplit('/').next().unwrap();
            dir.file(&format!("{folder}/{name}"), &file.repeat(KIB).into_bytes());
        }
    }

    fn all_needed(groups: &[Group]) -> bool {
        let mut files = groups.iter().flat_map(|g| &g.files);
        files.all(|f| f.role == Role::Needed)
    }

    #[test]
    fn packs_that_reuse_the_same_presets_keep_them() {
        let dir = TempDir::new();
        let common = ["Presets/Basse.fxp", "Sons/Kick.wav", "Guide.pdf"];
        for pack in ["Pack A", "Pack B", "Pack C"] {
            fill(&dir, pack, &common);
            let own = |n| format!("Presets/{pack} {n}.fxp");
            fill(&dir, pack, &[&own(1), &own(2), &own(3)]);
        }
        let mut groups = search(&dir);
        assert_eq!(groups.len(), 3);
        assert!(all_needed(&groups));
        for group in &mut groups {
            group.select_all_but(Keep::Best);
            assert_eq!((group.selected(), group.wasted()), (0, 0));
            assert!(group.is_needed());
        }
    }

    /// Une même bibliothèque d'instruments, où chaque extension a son dossier.
    #[test]
    fn expansions_of_one_library_each_keep_their_samples() {
        let dir = TempDir::new();
        let names = ["ROM", "XpADK", "XpEP4", "XpFAR", "XpFPV", "XpPM", "XpStra"];
        for (i, name) in names.into_iter().enumerate() {
            let folder = format!("Nexus Library/Samples/{name}");
            fill(&dir, &folder, &["AtmoDick2.nxs"]);
            // Les premières ne contiennent rien d'autre : leur contenu est le même.
            if i > 2 {
                fill(&dir, &folder, &[&format!("{name} Lead.nxs")]);
            }
        }
        let mut groups = search(&dir);
        assert_eq!((groups.len(), groups[0].files.len()), (1, names.len()));
        assert!(all_needed(&groups) && groups[0].is_needed());
        groups[0].select_all_but(Keep::Oldest);
        assert_eq!(groups[0].selected(), 0);
    }

    #[test]
    fn other_collections_are_recognised_without_knowing_their_formats() {
        let dir = TempDir::new();
        for site in ["Site 1", "Site 2"] {
            let own: Vec<String> = (0..4).map(|n| format!("images/{site}-{n}.jpg")).collect();
            fill(
                &dir,
                site,
                &own.iter().map(String::as_str).collect::<Vec<_>>(),
            );
            fill(&dir, site, &["images/logo.png"]);
        }
        let groups = search(&dir);
        assert_eq!(groups.len(), 1);
        assert!(all_needed(&groups));
    }

    #[test]
    fn a_folder_copied_in_full_is_still_a_duplicate() {
        let dir = TempDir::new();
        for pack in ["Pack", "Pack - Copie"] {
            fill(&dir, pack, &["Presets/Basse.fxp", "Sons/Kick.wav", "a.pdf"]);
        }
        let groups = search(&dir);
        assert_eq!(groups.len(), 3);
        assert!(groups.iter().all(|g| g.wasted() == g.size));
    }

    #[test]
    fn ordinary_copies_are_still_duplicates() {
        let dir = TempDir::new();
        // Une photo rangée à deux endroits, au milieu d'autres.
        fill(&dir, "Vacances", &["plage.jpg", "mer.jpg", "port.jpg"]);
        fill(&dir, "À trier", &["plage.jpg", "chat.jpg", "chien.jpg"]);
        // Deux fois dans le même dossier : un pack n'en demande qu'un.
        let sound = [3u8; 9 * KIB];
        dir.file("Pack A/Kick.wav", &sound);
        dir.file("Pack A/Kick - Copie.wav", &sound);
        let groups = search(&dir);
        assert_eq!(groups.len(), 2);
        assert!(groups.iter().all(|g| g.wasted() == g.size));
    }

    fn ticked(group: &mut Group) -> Vec<String> {
        group.select_all_but(Keep::Best);
        let files = group.files.iter().filter(|f| f.selected);
        files
            .map(|f| f.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn a_video_used_by_a_project_stays_with_it() {
        let dir = TempDir::new();
        fill(&dir, "Films", &["plage.mp4", "mer.mp4", "port.mp4"]);
        fill(&dir, "Montage", &["montage.projet", "Rushes/plage.mp4"]);
        let mut groups = search(&dir);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].files[1].role, Role::Unsure);
        assert!(ticked(&mut groups[0]).is_empty() && !groups[0].is_needed());
        // Une copie de plus, hors du projet, est bien en trop.
        fill(&dir, "Divers", &["plage.mp4"]);
        let mut groups = search(&dir);
        assert_eq!(ticked(&mut groups[0]).len(), 1);
        assert_eq!(groups[0].files[2].role, Role::Unsure);
    }

    #[test]
    fn a_project_saved_under_another_name_is_not_taken_apart() {
        let dir = TempDir::new();
        for project in ["Chanson", "Chanson finale"] {
            fill(
                &dir,
                project,
                &["a.projet", "Sons/Kick.wav", "pochette.jpg"],
            );
        }
        let mut groups = search(&dir);
        assert_eq!(groups.len(), 3);
        assert!(groups.iter_mut().all(|g| ticked(g).is_empty()));
    }

    #[test]
    fn two_names_side_by_side_may_both_be_expected() {
        let dir = TempDir::new();
        let sound = [3u8; 9 * KIB];
        dir.file("Pack/Caisse 1.wav", &sound);
        dir.file("Pack/Caisse forte.wav", &sound);
        // Sans avis possible, rien n'est coché non plus.
        dir.file("Pages/a.json", &[4u8; KIB]);
        dir.file("Pages/b.json", &[4u8; KIB]);
        let mut groups = search(&dir);
        assert_eq!(groups.len(), 2);
        assert!(groups.iter_mut().all(|g| ticked(g).is_empty()));
    }

    #[test]
    fn the_original_is_kept_rather_than_its_copy() {
        let dir = TempDir::new();
        // Windows garde la date du fichier copié : seul le nom les distingue.
        for name in ["plage.jpg", "plage - Copie.jpg", "plage (1).jpg"] {
            let file = dir.file(&format!("Photos/{name}"), &[5u8; KIB]);
            let file = std::fs::File::options().write(true).open(file).unwrap();
            file.set_modified(std::time::SystemTime::UNIX_EPOCH)
                .unwrap();
        }
        let mut groups = search(&dir);
        assert_eq!(
            ticked(&mut groups[0]),
            ["plage (1).jpg", "plage - Copie.jpg"]
        );
    }

    #[test]
    fn names_of_copies_are_recognised() {
        let copied = |name: &str| looks_copied(name.as_ref());
        for name in [
            "a - Copie.jpg",
            "a - Copie (2).jpg",
            "a - Copy.jpg",
            "a (1).pdf",
            "Copie de a.docx",
            r"Pack - Copie\a.wav",
        ] {
            assert!(copied(name), "{name}");
        }
        for name in [
            "Été (2023).jpg",
            "Mentions - copyright.pdf",
            "photocopie.pdf",
            "a.jpg",
            "Copie.pdf",
        ] {
            assert!(!copied(name), "{name}");
        }
    }

    #[test]
    fn files_are_sorted_by_kind() {
        for (name, kind, software) in [
            ("a.JPG", Kind::Image, false),
            ("a.mkv", Kind::Video, false),
            ("a.mp3", Kind::Audio, false),
            ("a.wav", Kind::Audio, true),
            ("a.pdf", Kind::Document, false),
            ("a.zip", Kind::Archive, false),
            ("a.json", Kind::Other, false),
            ("a.nxs", Kind::Other, true),
            ("sans extension", Kind::Other, true),
            (".nomedia", Kind::Other, false),
        ] {
            let path = name.as_ref();
            assert_eq!(
                (Kind::of(path), is_for_software(path)),
                (kind, software),
                "{name}"
            );
        }
    }
}
