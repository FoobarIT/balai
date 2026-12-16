//! Recherche de fichiers strictement identiques.
//!
//! Trois filtres, du moins cher au plus cher : même taille, même début de
//! fichier, puis même empreinte BLAKE3 du contenu complet.

use super::task::Progress;
use super::{places, uninstall, util, winapi};
use crate::msg;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const HEAD_LEN: u64 = 16 * 1024;

#[derive(Clone, Copy)]
pub struct Options {
    pub min_size: u64,
    /// Ignore les dossiers techniques (AppData, .git…) et les morceaux de programmes.
    pub skip_technical: bool,
}

pub struct DupFile {
    pub path: PathBuf,
    pub modified: SystemTime,
    pub selected: bool,
    /// Sur un autre disque, ou dans un dossier de sauvegarde : copie sans doute voulue.
    pub backup: bool,
}

pub struct Group {
    /// Taille d'une copie.
    pub size: u64,
    pub files: Vec<DupFile>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Keep {
    Oldest,
    Newest,
    ShortestPath,
}

struct Candidate {
    size: u64,
    path: PathBuf,
    modified: SystemTime,
}

/// Cherche dans tous ces dossiers à la fois : deux copies peuvent être sur deux
/// disques. Groupes triés par espace récupérable, ou `None` en cas d'annulation.
pub fn find(roots: &[PathBuf], options: Options, progress: &Progress) -> Option<Vec<Group>> {
    progress.begin_stage(msg!("Recherche des fichiers"), 0);
    let mut personal: HashSet<String> = places::personal_folders()
        .iter()
        .map(|(_, path)| lower(path))
        .collect();
    personal.extend(std::env::home_dir().map(|home| lower(&home)));
    personal.extend(roots.iter().map(|root| lower(root)));
    let installed = if options.skip_technical {
        uninstall::folders()
            .iter()
            .map(|path| lower(path))
            .collect()
    } else {
        HashSet::new()
    };
    let search = Search {
        options,
        personal,
        installed,
        progress,
    };
    let files: Vec<Candidate> = roots.iter().flat_map(|root| search.collect(root)).collect();

    let candidates = regroup(files.into_iter().map(|f| (f.size, f)));
    progress.begin_stage(msg!("Première comparaison"), 0);
    let candidates = regroup_by_hash(candidates, HEAD_LEN, progress);

    // Les petits fichiers ont déjà été lus en entier.
    let (small, large): (Vec<_>, Vec<_>) =
        candidates.into_iter().partition(|g| g[0].size <= HEAD_LEN);
    let total = large.iter().flatten().map(|f| f.size).sum();
    progress.begin_stage(msg!("Comparaison du contenu"), total);
    let mut identical = regroup_by_hash(large, u64::MAX, progress);
    identical.extend(small);

    if progress.cancelled() {
        return None;
    }

    let mut groups: Vec<Group> = identical
        .into_iter()
        .map(|files| Group {
            size: files[0].size,
            files: without_hard_links(files),
        })
        .filter(|g| g.files.len() > 1)
        .collect();
    groups.sort_by_key(|g| std::cmp::Reverse(g.wasted()));
    Some(groups)
}

fn lower(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

struct Search<'a> {
    options: Options,
    /// Dossiers choisis ou personnels : jamais pris pour ceux d'un logiciel.
    personal: HashSet<String>,
    /// Dossiers des logiciels installés.
    installed: HashSet<String>,
    progress: &'a Progress,
}

impl Search<'_> {
    fn collect(&self, dir: &Path) -> Vec<Candidate> {
        if self.progress.cancelled() || util::is_protected(dir) {
            return Vec::new();
        }
        let key = lower(dir);
        let personal = self.personal.contains(&key);
        if !personal && self.installed.contains(&key) {
            return Vec::new();
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        let entries: Vec<_> = entries.flatten().collect();
        let skip = self.options.skip_technical;
        if skip && !personal {
            let names: Vec<String> = entries
                .iter()
                .map(|e| e.file_name().to_string_lossy().to_lowercase())
                .collect();
            if util::is_program_folder(&names) {
                return Vec::new();
            }
        }
        let mut files = Vec::new();
        let mut subdirs = Vec::new();
        for entry in entries {
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_symlink() {
                continue;
            }
            let path = entry.path();
            if meta.is_dir() {
                if !(skip && util::is_technical(&entry.file_name().to_string_lossy())) {
                    subdirs.push(path);
                }
            } else if meta.len() >= self.options.min_size.max(1)
                && !util::is_cloud_only(&meta)
                && !util::is_protected(&path)
                && !(skip && util::is_program_part(&path))
            {
                files.push(Candidate {
                    size: meta.len(),
                    path,
                    modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                });
            }
        }
        let bytes = files.iter().map(|f| f.size).sum();
        self.progress.add(files.len() as u64, bytes);
        files.par_extend(subdirs.into_par_iter().flat_map_iter(|d| self.collect(&d)));
        files
    }
}

/// Rassemble les fichiers de même clé, et oublie ceux qui restent seuls.
fn regroup<K: std::hash::Hash + Eq>(
    items: impl Iterator<Item = (K, Candidate)>,
) -> Vec<Vec<Candidate>> {
    let mut map: HashMap<K, Vec<Candidate>> = HashMap::new();
    for (key, file) in items {
        map.entry(key).or_default().push(file);
    }
    map.into_values().filter(|g| g.len() > 1).collect()
}

fn regroup_by_hash(
    groups: Vec<Vec<Candidate>>,
    limit: u64,
    progress: &Progress,
) -> Vec<Vec<Candidate>> {
    let hashed: Vec<_> = groups
        .into_par_iter()
        .flatten()
        .filter_map(|file| {
            // Illisible ou verrouillé : on ne peut rien affirmer, donc on l'écarte.
            let hash = hash(&file.path, limit, progress)?;
            progress.add(1, 0);
            Some(((file.size, hash), file))
        })
        .collect();
    regroup(hashed.into_iter())
}

fn hash(path: &Path, limit: u64, progress: &Progress) -> Option<blake3::Hash> {
    let mut reader = File::open(path).ok()?.take(limit);
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0; limit.min(256 * 1024) as usize];
    loop {
        if progress.cancelled() {
            return None;
        }
        match reader.read(&mut buffer).ok()? {
            0 => return Some(hasher.finalize()),
            n => {
                hasher.update(&buffer[..n]);
                progress.add(0, n as u64);
            }
        }
    }
}

/// Deux liens physiques partagent les mêmes octets : en supprimer un ne libère rien.
fn without_hard_links(files: Vec<Candidate>) -> Vec<DupFile> {
    let mut seen = HashSet::new();
    let mut files: Vec<DupFile> = files
        .into_iter()
        .filter(|f| winapi::file_id(&f.path).is_none_or(|id| seen.insert(id)))
        .map(|f| DupFile {
            path: f.path,
            modified: f.modified,
            selected: false,
            backup: false,
        })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let home = std::env::home_dir();
    mark_backups(&mut files, home.as_deref().and_then(drive));
    files
}

fn drive(path: &Path) -> Option<String> {
    let first = path.components().next()?;
    Some(first.as_os_str().to_string_lossy().to_lowercase())
}

/// Le contenu ne dit pas si une copie est voulue ; l'endroit donne un bon indice.
/// `home` : disque des dossiers personnels, où se trouve en général l'original.
fn mark_backups(files: &mut [DupFile], home: Option<String>) {
    let at_home = files.iter().any(|f| drive(&f.path) == home);
    let main = if at_home {
        home
    } else {
        files.first().and_then(|f| drive(&f.path))
    };
    for file in files {
        file.backup = drive(&file.path) != main || in_backup_folder(&file.path);
    }
}

fn in_backup_folder(path: &Path) -> bool {
    const WORDS: [&str; 5] = ["sauvegarde", "backup", "back-up", "archive", "filehistory"];
    path.parent().is_some_and(|folder| {
        folder.components().any(|part| {
            let name = part.as_os_str().to_string_lossy().to_lowercase();
            WORDS.iter().any(|word| name.contains(word))
        })
    })
}

impl Group {
    /// Espace perdu par rapport à une copie unique, sans compter les sauvegardes.
    pub fn wasted(&self) -> u64 {
        let copies = self.files.iter().filter(|f| !f.backup).count() as u64;
        self.size * copies.saturating_sub(1)
    }

    pub fn selected(&self) -> usize {
        self.files.iter().filter(|f| f.selected).count()
    }

    /// Coche toutes les copies sauf une, et sauf les sauvegardes probables.
    pub fn select_all_but(&mut self, keep: Keep) {
        let files = &self.files;
        let indices = (0..files.len()).filter(|&i| !files[i].backup);
        let kept = match keep {
            Keep::Oldest => indices.min_by_key(|&i| files[i].modified),
            Keep::Newest => indices.max_by_key(|&i| files[i].modified),
            Keep::ShortestPath => indices.min_by_key(|&i| files[i].path.as_os_str().len()),
        };
        for (i, file) in self.files.iter_mut().enumerate() {
            file.selected = !file.backup && Some(i) != kept;
        }
    }

    /// Copies cochées qu'il est sûr de supprimer maintenant : il doit rester une
    /// copie non cochée, et aucune ne doit avoir changé depuis la recherche.
    pub fn safe_to_delete(&self) -> Vec<PathBuf> {
        let unchanged = |f: &DupFile| {
            std::fs::metadata(&f.path)
                .is_ok_and(|m| m.len() == self.size && m.modified().is_ok_and(|t| t == f.modified))
        };
        if !self.files.iter().any(|f| !f.selected && unchanged(f)) {
            return Vec::new();
        }
        self.files
            .iter()
            .filter(|f| f.selected && unchanged(f))
            .map(|f| f.path.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::TempDir;

    fn search(dir: &TempDir) -> Vec<Group> {
        let options = Options {
            min_size: 1,
            skip_technical: true,
        };
        find(std::slice::from_ref(&dir.0), options, &Progress::default()).unwrap()
    }

    fn names(group: &Group) -> Vec<String> {
        let name = |f: &DupFile| f.path.file_name().unwrap().to_string_lossy().into_owned();
        group.files.iter().map(name).collect()
    }

    #[test]
    fn finds_only_identical_content() {
        let dir = TempDir::new();
        let big = vec![7u8; 100_000];
        let mut same_head = big.clone();
        *same_head.last_mut().unwrap() = 8;
        dir.file("a.bin", &big);
        dir.file("sub/b.bin", &big);
        dir.file("piege.bin", &same_head); // même taille, même début
        dir.file("c.txt", b"petit");
        dir.file("d.txt", b"petit");
        dir.file("e.txt", b"autre"); // même taille
        dir.file("node_modules/f.bin", &big); // dossier ignoré
        dir.file("app1/commun.dll", &big); // morceaux de programmes ignorés
        dir.file("app2/commun.DLL", &big);
        dir.file("vide1", b"");
        dir.file("vide2", b"");

        let groups = search(&dir);
        assert_eq!(groups.len(), 2);
        assert_eq!(names(&groups[0]), ["a.bin", "b.bin"]);
        assert_eq!(groups[0].wasted(), 100_000);
        assert_eq!(names(&groups[1]), ["c.txt", "d.txt"]);
    }

    #[test]
    fn hard_links_are_not_duplicates() {
        let dir = TempDir::new();
        let original = dir.file("a.bin", b"contenu");
        std::fs::hard_link(&original, dir.0.join("lien.bin")).unwrap();
        assert!(search(&dir).is_empty());
    }

    #[test]
    fn never_deletes_the_last_copy_or_a_changed_file() {
        let dir = TempDir::new();
        let a = dir.file("a.bin", b"contenu");
        let b = dir.file("bb.bin", b"contenu");
        let mut group = search(&dir).remove(0);

        group.select_all_but(Keep::ShortestPath);
        assert_eq!(group.safe_to_delete(), std::slice::from_ref(&b));

        // Tout coché : refus.
        group.files.iter_mut().for_each(|f| f.selected = true);
        assert!(group.safe_to_delete().is_empty());

        // La copie à garder a disparu depuis la recherche : refus.
        group.select_all_but(Keep::ShortestPath);
        std::fs::remove_file(&a).unwrap();
        assert!(group.safe_to_delete().is_empty());

        // La copie à supprimer a été modifiée : refus.
        dir.file("a.bin", b"contenu");
        let mut group = search(&dir).remove(0);
        group.select_all_but(Keep::ShortestPath);
        std::fs::write(&b, b"modification").unwrap();
        assert!(group.safe_to_delete().is_empty());
    }

    #[test]
    fn probable_backups_are_never_ticked_for_the_user() {
        let marks = |paths: &[&str]| {
            let file = |path: &&str| DupFile {
                path: path.into(),
                modified: SystemTime::UNIX_EPOCH,
                selected: false,
                backup: false,
            };
            let mut files: Vec<DupFile> = paths.iter().map(file).collect();
            mark_backups(&mut files, Some("c:".into()));
            let mut group = Group { size: 10, files };
            group.select_all_but(Keep::Oldest);
            let ticked: Vec<bool> = group.files.iter().map(|f| f.selected).collect();
            (ticked, group.wasted())
        };
        // L'original et sa copie sur un second disque : on ne touche à rien.
        let (ticked, wasted) = marks(&[r"C:\Moi\a.jpg", r"D:\Photos\a.jpg"]);
        assert_eq!((ticked, wasted), (vec![false, false], 0));
        // Deux copies sur le même disque, plus une sauvegarde.
        let (ticked, wasted) = marks(&[
            r"C:\Moi\a.jpg",
            r"C:\Moi\copie\a.jpg",
            r"C:\Moi\Sauvegardes 2024\a.jpg",
        ]);
        assert_eq!((ticked, wasted), (vec![false, true, false], 10));
        // Rien sur le disque principal : ce ne sont pas des sauvegardes.
        let (ticked, _) = marks(&[r"D:\a.jpg", r"D:\b\a.jpg"]);
        assert_eq!(ticked, [false, true]);
    }

    #[test]
    fn copies_on_several_places_are_found_but_games_are_left_alone() {
        let dir = TempDir::new();
        let content = vec![7u8; 200_000];
        let first = dir.file("disque1/photo.jpg", &content);
        let second = dir.file("disque2/sauvegarde/photo.jpg", &content);
        // Deux jeux qui embarquent le même fichier.
        for game in ["jeu1", "jeu2"] {
            dir.file(&format!("disque2/{game}/jeu.exe"), b"x");
            dir.file(&format!("disque2/{game}/moteur.dll"), b"x");
            dir.file(&format!("disque2/{game}/sons/musique.ogg"), &content);
        }
        let roots = [dir.0.join("disque1"), dir.0.join("disque2")];
        let options = Options {
            min_size: 1,
            skip_technical: true,
        };
        let groups = find(&roots, options, &Progress::default()).unwrap();
        assert_eq!(groups.len(), 1);
        let paths: Vec<_> = groups[0].files.iter().map(|f| f.path.clone()).collect();
        assert_eq!(paths, [first, second]);
    }
}
