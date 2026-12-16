//! Parcours d'un dossier et calcul de l'espace occupé.

use super::task::Progress;
use super::util;
use crate::msg;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::SystemTime;

const BIG_FILES_KEPT: usize = 300;
const BIG_FILE_MIN: u64 = 10 * 1024 * 1024;

#[derive(Default)]
pub struct Node {
    pub name: String,
    /// Taille totale, sous-dossiers compris.
    pub size: u64,
    /// Taille des fichiers placés directement dans ce dossier.
    pub own_size: u64,
    pub files: u64,
    /// Sous-dossiers, du plus gros au plus petit.
    pub children: Vec<Node>,
    /// Windows a refusé l'accès : la taille est inconnue.
    pub unreadable: bool,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BigFile {
    pub size: u64,
    pub path: PathBuf,
    pub modified: SystemTime,
}

/// Dossier qui renvoie vers un autre : lien symbolique ou jonction. Il ne prend pas
/// de place, et son contenu n'est jamais compté ici.
#[derive(Clone, PartialEq, Debug)]
pub struct Link {
    pub path: PathBuf,
    pub target: PathBuf,
    pub state: LinkState,
    /// Créé par Windows pour les vieux logiciels : sans intérêt pour l'utilisateur.
    pub system: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LinkState {
    Active,
    /// Le dossier visé n'existe plus.
    Broken,
    /// Sur le réseau : vérifier pourrait bloquer longtemps.
    Unchecked,
}

pub struct Scan {
    /// Vide quand tous les disques sont analysés ensemble : les enfants de `tree` sont
    /// alors les disques, et leur nom est un chemin complet.
    pub root: PathBuf,
    pub tree: Node,
    /// Les plus gros fichiers, par taille décroissante.
    pub big_files: Vec<BigFile>,
    /// Nombre de dossiers illisibles (droits insuffisants).
    pub denied: u64,
    /// Liens entre dossiers, par ordre alphabétique.
    pub links: Vec<Link>,
}

struct Shared<'a> {
    progress: &'a Progress,
    denied: AtomicU64,
    big: Mutex<BinaryHeap<Reverse<BigFile>>>,
    /// Taille à atteindre pour entrer dans `big`, lue sans verrou.
    big_min: AtomicU64,
    links: Mutex<Vec<Link>>,
}

/// Renvoie `None` si l'analyse a été annulée.
pub fn scan(root: &Path, progress: &Progress) -> Option<Scan> {
    run(root, progress, |shared| {
        walk(root, root.display().to_string(), shared)
    })
}

/// Analyse plusieurs disques à la fois, réunis dans un seul arbre.
pub fn scan_all(drives: &[PathBuf], progress: &Progress) -> Option<Scan> {
    run(Path::new(""), progress, |shared| {
        let mut children: Vec<Node> = drives
            .par_iter()
            .map(|drive| walk(drive, drive.display().to_string(), shared))
            .collect();
        children.sort_by_key(|c| Reverse(c.size));
        Node {
            name: String::new(),
            size: children.iter().map(|c| c.size).sum(),
            own_size: 0,
            files: children.iter().map(|c| c.files).sum(),
            children,
            unreadable: false,
        }
    })
}

fn run(root: &Path, progress: &Progress, work: impl FnOnce(&Shared) -> Node) -> Option<Scan> {
    progress.begin_stage(msg!("Analyse des dossiers"), 0);
    let shared = Shared {
        progress,
        denied: AtomicU64::new(0),
        big: Mutex::default(),
        big_min: AtomicU64::new(BIG_FILE_MIN),
        links: Mutex::default(),
    };
    let tree = work(&shared);
    if progress.cancelled() {
        return None;
    }
    // L'ordre croissant de `Reverse` donne les plus gros en premier.
    let big = shared.big.into_inner().unwrap().into_sorted_vec();
    let mut links = shared.links.into_inner().unwrap();
    links.sort_by(|a, b| a.path.cmp(&b.path));
    Some(Scan {
        links,
        root: root.to_path_buf(),
        tree,
        big_files: big.into_iter().map(|r| r.0).collect(),
        denied: shared.denied.into_inner(),
    })
}

fn walk(path: &Path, name: String, shared: &Shared) -> Node {
    let mut node = Node {
        name,
        ..Node::default()
    };
    if shared.progress.cancelled() {
        return node;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        shared.denied.fetch_add(1, Relaxed);
        node.unreadable = true;
        return node;
    };

    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        // Liens et jonctions : les suivre compterait deux fois, ou bouclerait.
        if meta.is_symlink() {
            if let Some(link) = read_link(&entry.path(), &meta) {
                shared.links.lock().unwrap().push(link);
            }
            continue;
        }
        if meta.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            subdirs.push((entry.path(), name));
            continue;
        }
        node.files += 1;
        if util::is_cloud_only(&meta) {
            continue;
        }
        node.own_size += meta.len();
        if meta.len() >= shared.big_min.load(Relaxed) {
            shared.remember_big(BigFile {
                size: meta.len(),
                path: entry.path(),
                modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            });
        }
    }
    shared.progress.add(node.files, node.own_size);

    node.children = subdirs
        .into_par_iter()
        .map(|(path, name)| walk(&path, name, shared))
        .collect();
    node.size = node.own_size + node.children.iter().map(|c| c.size).sum::<u64>();
    node.files += node.children.iter().map(|c| c.files).sum::<u64>();
    node.children.sort_by_key(|c| Reverse(c.size));
    node
}

fn read_link(path: &Path, meta: &std::fs::Metadata) -> Option<Link> {
    const DIRECTORY: u32 = 0x10;
    const HIDDEN_AND_SYSTEM: u32 = 0x6;
    let attributes = meta.file_attributes();
    if attributes & DIRECTORY == 0 {
        return None;
    }
    let target = std::fs::read_link(path).ok()?;
    let text = target.to_string_lossy().into_owned();
    let target = match text.strip_prefix(r"\\?\") {
        Some(rest) if rest.starts_with(r"UNC\") => PathBuf::from(format!(r"\\{}", &rest[4..])),
        Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
        // Disque sans lettre : il n'a pas d'écriture plus courte.
        Some(_) => target,
        // Un lien peut être relatif à son propre dossier.
        None => std::path::absolute(path.parent()?.join(&target)).ok()?,
    };
    let text = target.to_string_lossy();
    let network = text.starts_with(r"\\") && !text.starts_with(r"\\?\");
    let state = if network {
        LinkState::Unchecked
    } else if target.exists() {
        LinkState::Active
    } else {
        LinkState::Broken
    };
    Some(Link {
        path: path.to_path_buf(),
        target,
        state,
        system: attributes & HIDDEN_AND_SYSTEM == HIDDEN_AND_SYSTEM,
    })
}

impl Shared<'_> {
    fn remember_big(&self, file: BigFile) {
        let mut heap = self.big.lock().unwrap();
        heap.push(Reverse(file));
        if heap.len() > BIG_FILES_KEPT {
            heap.pop();
            if let Some(Reverse(smallest)) = heap.peek() {
                self.big_min.store(smallest.size, Relaxed);
            }
        }
    }
}

impl Scan {
    /// Noms à suivre depuis la racine pour atteindre ce chemin, existant ou non.
    fn names(&self, path: &Path) -> Option<Vec<String>> {
        let mut names = Vec::new();
        let mut base = self.root.as_path();
        if base.as_os_str().is_empty() {
            let mut drives = self.tree.children.iter();
            let drive = drives.find(|d| util::is_inside(path, Path::new(&d.name)))?;
            names.push(drive.name.clone());
            base = Path::new(&drive.name);
        } else if !util::is_inside(path, base) {
            return None;
        }
        let rest = path.components().skip(base.components().count());
        names.extend(rest.map(|part| part.as_os_str().to_string_lossy().into_owned()));
        Some(names)
    }

    /// Suit ces noms sans tenir compte de la casse, jusqu'au dernier dossier connu.
    fn follow(&self, names: &[String]) -> (Vec<String>, &Node) {
        let mut found = Vec::new();
        let mut node = &self.tree;
        for name in names {
            let name = name.to_lowercase();
            let Some(child) = node.children.iter().find(|c| c.name.to_lowercase() == name) else {
                break;
            };
            found.push(child.name.clone());
            node = child;
        }
        (found, node)
    }

    /// Dossier analysé correspondant à ce chemin.
    pub fn find(&self, path: &Path) -> Option<&Node> {
        let names = self.names(path)?;
        let (found, node) = self.follow(&names);
        (found.len() == names.len()).then_some(node)
    }

    /// Place d'un dossier dans l'arbre : noms successifs depuis la racine. S'arrête
    /// au dernier dossier connu ; `None` s'il est en dehors de l'analyse.
    pub fn locate(&self, path: &Path) -> Option<Vec<String>> {
        Some(self.follow(&self.names(path)?).0)
    }

    /// Répercute la suppression de gros fichiers sans refaire toute l'analyse.
    pub fn forget_files(&mut self, deleted: &[PathBuf]) {
        let deleted: HashSet<&PathBuf> = deleted.iter().collect();
        let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.big_files)
            .into_iter()
            .partition(|f| deleted.contains(&f.path));
        self.big_files = kept;
        for file in gone {
            if let Some(names) = self.names(&file.path) {
                self.tree.forget(&names, file.size);
            }
        }
    }
}

impl Node {
    fn forget(&mut self, parts: &[String], size: u64) {
        self.size = self.size.saturating_sub(size);
        self.files = self.files.saturating_sub(1);
        match parts {
            [dir, rest @ ..] if !rest.is_empty() => {
                if let Some(child) = self.children.iter_mut().find(|c| c.name == *dir) {
                    child.forget(rest, size);
                }
                self.children.sort_by_key(|c| Reverse(c.size));
            }
            _ => self.own_size = self.own_size.saturating_sub(size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::{TempDir, junction};

    #[test]
    fn sums_sizes_and_ignores_junctions() {
        let dir = TempDir::new();
        dir.file("a/one.bin", &[0; 1000]);
        dir.file("a/deep/two.bin", &[0; 500]);
        dir.file("b/three.bin", &[0; 200]);
        dir.file("root.bin", &[0; 10]);
        junction(&dir.0.join("loop"), &dir.0);

        let scan = scan(&dir.0, &Progress::default()).unwrap();
        assert_eq!(scan.tree.size, 1710);
        assert_eq!(scan.tree.own_size, 10);
        assert_eq!(scan.tree.files, 4);
        let names: Vec<_> = scan.tree.children.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
    }

    #[test]
    fn links_are_listed_with_their_state() {
        let dir = TempDir::new();
        let file = dir.file("Vrai/Photos/a.bin", &[0; 10]);
        let real = file.parent().unwrap().to_path_buf();
        junction(&dir.0.join("vers-photos"), &real);
        let gone = dir.0.join("parti");
        std::fs::create_dir(&gone).unwrap();
        junction(&dir.0.join("perdu"), &gone);
        std::fs::remove_dir(&gone).unwrap();

        let scan = scan(&dir.0, &Progress::default()).unwrap();
        let found: Vec<_> = scan.links.iter().map(|l| (&l.target, l.state)).collect();
        let expected = [(&gone, LinkState::Broken), (&real, LinkState::Active)];
        assert_eq!(found, expected);
        assert!(scan.links.iter().all(|l| !l.system));
        assert_eq!(scan.locate(&real).unwrap(), ["Vrai", "Photos"]);
        let upper = PathBuf::from(real.to_string_lossy().to_uppercase());
        assert_eq!(scan.locate(&upper).unwrap(), ["Vrai", "Photos"]);
        assert!(scan.locate(Path::new(r"Q:\ailleurs")).is_none());
    }

    #[test]
    fn big_files_are_sorted_and_can_be_forgotten() {
        let dir = TempDir::new();
        let big = dir.file("x/big.bin", &vec![0; 12 << 20]);
        let bigger = dir.file("y/bigger.bin", &vec![0; 14 << 20]);
        let mut scan = scan(&dir.0, &Progress::default()).unwrap();
        let paths: Vec<_> = scan.big_files.iter().map(|f| f.path.clone()).collect();
        assert_eq!(paths, [bigger.clone(), big]);

        scan.forget_files(&[bigger]);
        assert_eq!(scan.tree.size, 12 << 20);
        assert_eq!(scan.tree.children[0].name, "x");
        assert_eq!(scan.big_files.len(), 1);
    }

    #[test]
    fn several_drives_share_one_tree() {
        let (first, second) = (TempDir::new(), TempDir::new());
        first.file("Photos/a.bin", &[0; 100]);
        let film = second.file("Films/film.bin", &vec![0; 12 << 20]);
        let drives = [first.0.clone(), second.0.clone()];
        let mut scan = scan_all(&drives, &Progress::default()).unwrap();
        assert_eq!(scan.tree.size, 100 + (12 << 20));
        assert_eq!(scan.tree.children.len(), 2);
        assert_eq!(scan.tree.children[0].name, second.0.display().to_string());

        let folder = first.0.join("photos");
        assert_eq!(scan.find(&folder).unwrap().size, 100);
        let names = scan.locate(&folder).unwrap();
        assert_eq!(names, [first.0.display().to_string(), "Photos".into()]);
        assert!(scan.find(Path::new(r"Q:\ailleurs")).is_none());
        // Les noms bout à bout redonnent le vrai chemin.
        assert!(names.iter().collect::<PathBuf>().is_dir());

        scan.forget_files(&[film]);
        assert_eq!(scan.tree.size, 100);
    }

    #[test]
    fn cancelled_scan_returns_nothing() {
        let dir = TempDir::new();
        let progress = Progress::default();
        progress.cancel();
        assert!(scan(&dir.0, &progress).is_none());
    }
}
