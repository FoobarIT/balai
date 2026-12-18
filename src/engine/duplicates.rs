//! Recherche de fichiers strictement identiques.
//!
//! Quatre filtres, du moins cher au plus cher : même taille, même début de
//! fichier, mêmes extraits pour les gros, puis même empreinte BLAKE3 du contenu complet.
//!
//! Un SSD lit plusieurs fichiers à la fois ; un disque à plateaux, un seul, sinon son
//! bras passe son temps à se déplacer. Les disques avancent tous en même temps.

use super::collections::{self, Content, Kind};
use super::task::Progress;
use super::{places, uninstall, util, winapi};
use crate::msg;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

const HEAD_LEN: u64 = 16 * 1024;
/// En dessous, lire tout le fichier coûte à peine plus que d'en lire des extraits.
const SAMPLED_FROM: u64 = 16 << 20;
const SAMPLE_LEN: u64 = 64 * 1024;

/// Ce qui est lu de chaque fichier pour le comparer aux autres.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Head,
    /// Le milieu et la fin : deux vidéos différentes se ressemblent souvent au début.
    Samples,
    Whole,
}

/// Disque physique où se trouvent des fichiers à comparer.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Disk {
    /// `None` si Windows ne le dit pas.
    number: Option<u32>,
    /// Lit vite plusieurs fichiers à la fois.
    fast: bool,
}

#[derive(Clone, Copy)]
pub struct Options {
    pub min_size: u64,
    /// Ignore les dossiers techniques (AppData, .git…) et les morceaux de programmes.
    pub skip_technical: bool,
}

#[derive(Clone)]
pub struct DupFile {
    pub path: PathBuf,
    pub modified: SystemTime,
    pub selected: bool,
    pub role: Role,
    /// Plus ce nombre est grand, moins le fichier a l'air d'être l'original : nom de copie,
    /// Téléchargements, Bureau.
    untidy: u8,
}

/// À quoi sert sans doute une copie. Seules les simples copies sont à récupérer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Copy,
    /// Sur un autre disque, ou dans un dossier de sauvegarde : copie sans doute voulue.
    Backup,
    /// Fait partie d'un ensemble qui en a besoin, comme un pack de sons ou un projet.
    Needed,
    /// Rien ne dit qu'elle est de trop : à l'utilisateur de voir.
    Unsure,
}

#[derive(Clone)]
pub struct Group {
    /// Taille d'une copie.
    pub size: u64,
    pub kind: Kind,
    pub files: Vec<DupFile>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Keep {
    /// L'original plutôt que « Copie de… », le fichier rangé plutôt que le téléchargement.
    Best,
    Oldest,
    Newest,
    ShortestPath,
}

struct Candidate {
    size: u64,
    path: PathBuf,
    modified: SystemTime,
    disk: Disk,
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
        folders: Mutex::default(),
        progress,
    };
    let mut files: Vec<Candidate> = roots
        .par_iter()
        .flat_map_iter(|root| search.collect(root, disk_of(root)))
        .collect();

    // Presque tous les fichiers ont une taille unique : les oublier tôt épargne la mémoire.
    let mut sizes: HashMap<u64, u32> = HashMap::new();
    for file in &files {
        *sizes.entry(file.size).or_default() += 1;
    }
    files.retain(|file| sizes[&file.size] > 1);
    drop(sizes);
    let candidates = regroup(files.into_iter().map(|f| (f.size, f)));
    progress.begin_stage(msg!("Première comparaison"), 0);
    let candidates = regroup_by_hash(candidates, Part::Head, progress);
    let (sampled, mut candidates): (Vec<_>, Vec<_>) = candidates
        .into_iter()
        .partition(|g| g[0].size >= SAMPLED_FROM);
    candidates.extend(regroup_by_hash(sampled, Part::Samples, progress));

    // Les petits fichiers ont déjà été lus en entier.
    let (small, large): (Vec<_>, Vec<_>) =
        candidates.into_iter().partition(|g| g[0].size <= HEAD_LEN);
    let total = large.iter().flatten().map(|f| f.size).sum();
    progress.begin_stage(msg!("Comparaison du contenu"), total);
    let mut identical = regroup_by_hash(large, Part::Whole, progress);
    identical.extend(small);

    if progress.cancelled() {
        return None;
    }

    let mut groups: Vec<Group> = identical
        .into_iter()
        .map(|files| Group {
            size: files[0].size,
            kind: Kind::of(&files[0].path),
            files: to_files(files),
        })
        .collect();
    let folders = search.folders.into_inner().unwrap();
    let personal = |path: &Path| search.personal.contains(&lower(path));
    collections::mark_needed(&mut groups, &folders, personal, progress);
    if progress.cancelled() {
        return None;
    }
    groups.sort_by_key(|g| std::cmp::Reverse((g.wasted(), g.size)));
    Some(groups)
}

fn disk_of(path: &Path) -> Disk {
    let known = drive(path).and_then(|letter| winapi::disk_of(&letter));
    Disk {
        number: known.map(|(number, _)| number),
        fast: known.is_some_and(|(_, fast)| fast),
    }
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
    /// Contenu direct de chaque dossier parcouru.
    folders: Mutex<HashMap<PathBuf, Content>>,
    progress: &'a Progress,
}

impl Search<'_> {
    fn collect(&self, dir: &Path, disk: Disk) -> Vec<Candidate> {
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
        let mut content = Content::default();
        // Le dossier est déjà vérifié : seuls des fichiers comme « pagefile.sys », à la racine
        // d'un disque, peuvent encore être protégés.
        let at_root = dir.parent().is_none();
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
                continue;
            }
            content.files += 1;
            content.bytes += meta.len();
            content.parts += u64::from(collections::is_for_software(&path));
            if meta.len() >= self.options.min_size.max(1)
                && !util::is_cloud_only(&meta)
                && !(at_root && util::is_protected(&path))
                && !(skip && util::is_program_part(&path))
            {
                files.push(Candidate {
                    size: meta.len(),
                    path,
                    modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    disk,
                });
            }
        }
        content.compared = files.len() as u64;
        if content.files > 0 {
            let mut folders = self.folders.lock().unwrap();
            folders.insert(dir.to_path_buf(), content);
        }
        let bytes = files.iter().map(|f| f.size).sum();
        self.progress.add(files.len() as u64, bytes);
        files.par_extend(
            subdirs
                .into_par_iter()
                .flat_map_iter(|d| self.collect(&d, disk)),
        );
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
    part: Part,
    progress: &Progress,
) -> Vec<Vec<Candidate>> {
    let mut disks: HashMap<Disk, Vec<Candidate>> = HashMap::new();
    for file in groups.into_iter().flatten() {
        disks.entry(file.disk).or_default().push(file);
    }
    // Deux liens physiques partagent les mêmes octets : en supprimer un ne libère rien.
    // Le premier lu est gardé, les autres sont écartés avant d'être lus en entier.
    let seen = Mutex::new(HashSet::new());
    let read = |file: Candidate| {
        if progress.cancelled() {
            return None;
        }
        // Illisible ou verrouillé : on ne peut rien affirmer, donc on l'écarte.
        let mut reader = open(&file.path, part)?;
        if part == Part::Head
            && let Some(id) = winapi::file_id(&reader)
            && !seen.lock().unwrap().insert(id)
        {
            return None;
        }
        let hash = hash(&mut reader, file.size, part, progress)?;
        progress.add(1, 0);
        Some(((file.size, hash), file))
    };
    let hashed: Vec<_> = disks
        .into_par_iter()
        .flat_map(|(disk, mut files)| -> Vec<_> {
            if disk.fast {
                return files.into_par_iter().filter_map(read).collect();
            }
            // Les fichiers d'un même dossier sont souvent voisins sur le disque.
            files.sort_by(|a, b| a.path.cmp(&b.path));
            files.into_iter().filter_map(read).collect()
        })
        .collect();
    regroup(hashed.into_iter())
}

fn open(path: &Path, part: Part) -> Option<File> {
    // Windows prépare la suite du fichier pendant que l'on en compare le début.
    const FILE_FLAG_SEQUENTIAL_SCAN: u32 = 0x0800_0000;
    let mut options = File::options();
    options.read(true);
    if part == Part::Whole {
        options.custom_flags(FILE_FLAG_SEQUENTIAL_SCAN);
    }
    options.open(path).ok()
}

fn hash(file: &mut File, size: u64, part: Part, progress: &Progress) -> Option<blake3::Hash> {
    let mut hasher = blake3::Hasher::new();
    let mut add = |start: u64, length: u64| {
        if start > 0 {
            file.seek(SeekFrom::Start(start)).ok()?;
        }
        let mut reader = file.take(length);
        let mut buffer = vec![0; length.min(size).min(1 << 20) as usize];
        loop {
            if progress.cancelled() {
                return None;
            }
            match reader.read(&mut buffer).ok()? {
                0 => return Some(()),
                n => {
                    hasher.update(&buffer[..n]);
                    progress.add(0, n as u64);
                }
            }
        }
    };
    match part {
        Part::Head => add(0, HEAD_LEN)?,
        Part::Samples => {
            add(size / 2, SAMPLE_LEN)?;
            add(size.saturating_sub(SAMPLE_LEN), SAMPLE_LEN)?;
        }
        // Sans limite : un fichier qui vient de grossir n'est plus identique.
        Part::Whole => add(0, u64::MAX)?,
    }
    Some(hasher.finalize())
}

fn to_files(files: Vec<Candidate>) -> Vec<DupFile> {
    let mut files: Vec<DupFile> = files
        .into_iter()
        .map(|f| DupFile {
            untidy: untidy(&f.path),
            path: f.path,
            modified: f.modified,
            selected: false,
            role: Role::Copy,
        })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let home = std::env::home_dir();
    mark_backups(&mut files, home.as_deref().and_then(drive));
    files
}

fn untidy(path: &Path) -> u8 {
    let passing = places::personal_folders().iter().any(|(label, folder)| {
        ["Téléchargements", "Bureau"].contains(label) && util::is_inside(path, folder)
    });
    2 * u8::from(collections::looks_copied(path)) + u8::from(passing)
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
        if drive(&file.path) != main || in_backup_folder(&file.path) {
            file.role = Role::Backup;
        }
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
    /// Espace perdu par rapport à une copie unique, sans compter les copies sans doute utiles.
    pub fn wasted(&self) -> u64 {
        let copies = self.files.iter().filter(|f| f.role == Role::Copy).count() as u64;
        self.size * copies.saturating_sub(1)
    }

    /// Rien à récupérer, car chaque copie sert là où elle est.
    pub fn is_needed(&self) -> bool {
        self.wasted() == 0 && self.files.iter().any(|f| f.role == Role::Needed)
    }

    pub fn selected(&self) -> usize {
        self.files.iter().filter(|f| f.selected).count()
    }

    /// Coche toutes les copies sauf une, et sauf celles qui sont sans doute utiles.
    pub fn select_all_but(&mut self, keep: Keep) {
        let files = &self.files;
        let indices = (0..files.len()).filter(|&i| files[i].role == Role::Copy);
        let kept = match keep {
            Keep::Best => indices.min_by_key(|&i| {
                let file = &files[i];
                (file.untidy, file.modified, file.path.as_os_str().len())
            }),
            Keep::Oldest => indices.min_by_key(|&i| files[i].modified),
            Keep::Newest => indices.max_by_key(|&i| files[i].modified),
            Keep::ShortestPath => indices.min_by_key(|&i| files[i].path.as_os_str().len()),
        };
        for (i, file) in self.files.iter_mut().enumerate() {
            file.selected = file.role == Role::Copy && Some(i) != kept;
        }
    }

    /// Copies cochées qu'il est sûr de supprimer maintenant : il doit rester une
    /// copie non cochée, et aucune ne doit avoir changé depuis la recherche.
    pub fn safe_to_delete(&self) -> Vec<PathBuf> {
        if self.selected() == 0 {
            return Vec::new();
        }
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
        dir.file("a.mp4", &big);
        dir.file("sub/b.mp4", &big);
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
        assert_eq!(names(&groups[0]), ["a.mp4", "b.mp4"]);
        assert_eq!(groups[0].wasted(), 100_000);
        assert_eq!(groups[0].kind, Kind::Video);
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
    fn big_files_are_read_in_full_only_if_their_samples_match() {
        let dir = TempDir::new();
        let content = vec![7u8; SAMPLED_FROM as usize + 5];
        let size = content.len() as u64;
        let read = || {
            let progress = Progress::default();
            let options = Options {
                min_size: 1,
                skip_technical: true,
            };
            let groups = find(std::slice::from_ref(&dir.0), options, &progress).unwrap();
            let total = progress
                .total_bytes
                .load(std::sync::atomic::Ordering::Relaxed);
            (groups.iter().map(names).collect::<Vec<_>>(), total)
        };
        let a = dir.file("a.bin", &content);
        let mut other_end = content.clone();
        *other_end.last_mut().unwrap() = 8;
        dir.file("fin.bin", &other_end);
        // Un lien physique ne compte pas pour une copie, et n'est pas relu.
        std::fs::hard_link(&a, dir.0.join("lien.bin")).unwrap();
        assert_eq!(read(), (vec![], 0));

        // Différent là où aucun extrait n'est pris : seule la lecture complète le voit.
        let mut hidden = content.clone();
        hidden[SAMPLED_FROM as usize / 4] = 8;
        dir.file("piege.bin", &hidden);
        assert_eq!(read(), (vec![], 2 * size));

        std::fs::remove_file(dir.0.join("lien.bin")).unwrap();
        dir.file("b.bin", &content);
        let same = vec!["a.bin".to_owned(), "b.bin".to_owned()];
        assert_eq!(read(), (vec![same], 3 * size));
    }

    /// Un disque à plateaux est lu fichier par fichier : le résultat doit être le même.
    #[test]
    fn slow_and_fast_disks_give_the_same_groups() {
        let dir = TempDir::new();
        let disk = |number, fast| Disk {
            number: Some(number),
            fast,
        };
        let files = |disks: [Disk; 2]| -> Vec<Vec<Candidate>> {
            let file = |(i, content): (usize, &[u8; 5])| Candidate {
                size: 5,
                path: dir.file(&format!("{i}.txt"), content),
                modified: SystemTime::UNIX_EPOCH,
                disk: disks[i % 2],
            };
            let contents = [b"aaaaa", b"aaaaa", b"bbbbb", b"ccccc", b"bbbbb"];
            vec![contents.into_iter().enumerate().map(file).collect()]
        };
        for disks in [
            [disk(0, true), disk(0, true)],
            [disk(0, false), disk(0, false)],
            [disk(0, true), disk(1, false)],
        ] {
            let groups = regroup_by_hash(files(disks), Part::Head, &Progress::default());
            let mut found: Vec<Vec<String>> = groups
                .into_iter()
                .map(|files| {
                    let files = to_files(files);
                    names(&Group {
                        size: 5,
                        kind: Kind::Other,
                        files,
                    })
                })
                .collect();
            found.sort();
            assert_eq!(found, [["0.txt", "1.txt"], ["2.txt", "4.txt"]]);
        }
    }

    #[test]
    fn never_deletes_the_last_copy_or_a_changed_file() {
        let dir = TempDir::new();
        let a = dir.file("a.jpg", b"contenu");
        let b = dir.file("bb.jpg", b"contenu");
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
        dir.file("a.jpg", b"contenu");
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
                role: Role::Copy,
                untidy: 0,
            };
            let mut files: Vec<DupFile> = paths.iter().map(file).collect();
            mark_backups(&mut files, Some("c:".into()));
            let mut group = Group {
                size: 10,
                kind: Kind::Image,
                files,
            };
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
