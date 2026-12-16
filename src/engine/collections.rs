//! Deux copies identiques peuvent être utiles toutes les deux : plusieurs packs de sons,
//! projets ou jeux contiennent souvent les mêmes fichiers, et chacun a besoin des siens.
//!
//! Le contenu ne le dit pas ; les dossiers, si. Deux ensembles différents ne partagent
//! qu'une partie de leurs fichiers, alors qu'un dossier copié les partage presque tous.

use super::duplicates::{Group, Role};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Formats que l'on crée, échange ou ouvre soi-même, et petits fichiers qui les suivent.
/// Les autres sont lus par un logiciel, qui les attend à leur place. Les sons bruts
/// (.wav, .aif) n'y sont pas : ce sont surtout des morceaux de packs et de projets.
const COMMON: &[&str] = &[
    "3gp", "7z", "aac", "aae", "ai", "arw", "avi", "bak", "bmp", "cr2", "cr3", "csv", "cue", "db",
    "dng", "doc", "docx", "eml", "epub", "exe", "flac", "flv", "gif", "gz", "heic", "heif", "htm",
    "html", "img", "ini", "iso", "jpeg", "jpg", "json", "lnk", "log", "m2ts", "m3u", "m4a", "m4v",
    "md", "mkv", "mobi", "mov", "mp3", "mp4", "mpeg", "mpg", "msi", "msix", "mts", "nef", "nfo",
    "odp", "ods", "odt", "ogg", "opus", "orf", "pdf", "png", "ppt", "pptx", "psd", "pst", "rar",
    "raw", "rtf", "rw2", "srt", "stl", "svg", "tar", "thm", "tif", "tiff", "torrent", "ts", "txt",
    "url", "vhd", "vhdx", "vob", "webm", "webp", "wma", "wmv", "xls", "xlsx", "xml", "xmp", "zip",
];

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
    /// Rangées de la même façon ensuite : « Pack A\Sons\x » et « Pack B\Sons\x ».
    same_place: bool,
}

pub fn is_for_software(path: &Path) -> bool {
    path.extension().is_none_or(|extension| {
        let extension = extension.to_string_lossy().to_lowercase();
        !COMMON.contains(&extension.as_str())
    })
}

/// Repère les copies sans doute utiles à leur place. `folders` : contenu direct de chaque
/// dossier parcouru. `personal` : dossiers comme Téléchargements, jamais pris pour un pack.
pub fn mark_needed(
    groups: &mut [Group],
    folders: &HashMap<PathBuf, Content>,
    personal: impl Fn(&Path) -> bool,
) {
    // Fichiers partagés par chaque paire de dossiers.
    let mut shared: HashMap<[PathBuf; 2], u64> = HashMap::new();
    for group in &*groups {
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

    let verdict = |a: &Path, b: &Path| {
        if a.parent() == b.parent() {
            return Verdict::Extra;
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
        if same_content && (!part || named_as_copy(&fork.tops)) {
            return Verdict::Extra;
        }
        let packs = !fork.tops.iter().any(|top| personal(top))
            && (x.is_for_software() && y.is_for_software()
                || fork.same_place && shared * 2 < smallest);
        if packs { Verdict::Needed } else { unsure }
    };
    let needed: Vec<Vec<usize>> = groups
        .iter()
        .map(|group| {
            let is_needed = |&(i, a): &(usize, &Path)| {
                let others = copies(group).filter(|&(j, _)| j != i);
                let mut needed = false;
                for (_, b) in others {
                    match verdict(a, b) {
                        Verdict::Extra => return false,
                        Verdict::Needed => needed = true,
                        Verdict::Unknown => {}
                    }
                }
                needed
            };
            copies(group).filter(is_needed).map(|(i, _)| i).collect()
        })
        .collect();
    for (group, needed) in groups.iter_mut().zip(needed) {
        // Au-delà de la limite, la prudence : tout suit l'avis donné aux premières.
        let all = group.files.len() > COMPARED && needed.len() * 2 > COMPARED;
        for (i, file) in group.files.iter_mut().enumerate() {
            if file.role == Role::Copy && (all || needed.contains(&i)) {
                file.role = Role::Needed;
            }
        }
    }
}

fn same_name(a: &Path, b: &Path) -> bool {
    let name = |path: &Path| path.file_name().map(|n| n.to_string_lossy().to_lowercase());
    name(a) == name(b)
}

/// « Pack » et « Pack - Copie », ou « Pack » et « Pack (1) ».
fn named_as_copy(tops: &[PathBuf; 2]) -> bool {
    let name = |path: &Path| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase()
    };
    let (a, b) = (name(&tops[0]), name(&tops[1]));
    let end = a.strip_prefix(&b).or_else(|| b.strip_prefix(&a));
    end.is_some_and(|end| {
        let end = end.trim_start_matches([' ', '-', '_']);
        let number = end.strip_prefix('(').and_then(|n| n.strip_suffix(')'));
        end.starts_with("copie")
            || end.starts_with("copy")
            || number.is_some_and(|n| n.parse::<u32>().is_ok())
    })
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
            group.select_all_but(Keep::Oldest);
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
}
