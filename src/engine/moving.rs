//! Déplace un gros dossier vers un autre disque, et laisse un lien à son ancienne place :
//! les logiciels qui l'y cherchent le trouvent toujours.
//!
//! L'original n'est effacé qu'une fois la copie relue, et le lien posé. Un carnet garde la
//! trace de chaque déplacement, pour l'annuler, ou pour réparer une coupure de courant.

use super::scan::Scan;
use super::task::Progress;
use super::util::{self, env_path, is_inside};
use super::winapi;
use crate::msg;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Copie pas encore vérifiée.
const DRAFT: &str = ".balai-en-cours";
/// Original mis de côté, sur le point d'être effacé.
const OLD: &str = ".balai-ancien";
/// En dessous, déplacer un dossier ne change pas grand-chose.
const WORTH_MOVING: u64 = 1 << 30;
/// Place à laisser libre sur le disque d'arrivée.
const MARGIN: u64 = 1 << 30;

const CHANGED: &str =
    msg!("Ce dossier a changé pendant la copie. Rien n'a été déplacé : réessayez.");
const IN_USE: &str = msg!(
    "Un logiciel utilise ce dossier. Fermez-le, ainsi que les fenêtres ouvertes sur ce dossier, \
     puis réessayez. Rien n'a été déplacé."
);
const COPY_FAILED: &str = msg!("Un fichier n'a pas pu être copié. Rien n'a été déplacé.");
const LINK_FAILED: &str = msg!("Windows a refusé de créer le lien. Rien n'a été déplacé.");

/// Disque où le dossier peut aller.
#[derive(Clone, PartialEq, Debug)]
pub struct Destination {
    pub root: PathBuf,
    pub free: u64,
}

impl Destination {
    pub fn has_room_for(&self, size: u64) -> bool {
        self.free >= size.saturating_add(MARGIN)
    }
}

/// Un dossier que l'on envisage de déplacer.
pub struct Plan {
    pub source: PathBuf,
    /// Pourquoi Balai ne le déplacera pas.
    pub refusal: Option<&'static str>,
    pub size: u64,
    pub files: u64,
    pub destinations: Vec<Destination>,
}

#[derive(PartialEq, Debug)]
pub enum Outcome {
    /// `leftover` : ancien dossier que Windows n'a pas laissé effacer en entier.
    Done {
        leftover: Option<PathBuf>,
    },
    Cancelled,
    /// Tout est resté comme avant.
    Failed(&'static str),
}

/// Arrêt avant la fin : annulé, ou raison de l'échec.
enum Stop {
    Cancelled,
    Failed(&'static str),
}

impl From<Result<Option<PathBuf>, Stop>> for Outcome {
    fn from(result: Result<Option<PathBuf>, Stop>) -> Self {
        match result {
            Ok(leftover) => Self::Done { leftover },
            Err(Stop::Cancelled) => Self::Cancelled,
            Err(Stop::Failed(reason)) => Self::Failed(reason),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Working,
    /// Le disque d'arrivée n'est pas branché, ou le dossier n'y est plus.
    Missing,
    /// L'ancien dossier prend encore de la place.
    Unfinished,
}

/// Un déplacement inscrit dans le carnet.
#[derive(Clone, PartialEq, Debug)]
pub struct Moved {
    pub source: PathBuf,
    pub target: PathBuf,
    pub state: State,
}

/// Pourquoi ce dossier ne doit pas être déplacé.
pub fn refusal(source: &Path) -> Option<&'static str> {
    let Ok(meta) = std::fs::symlink_metadata(source) else {
        return Some(msg!(
            "Ce dossier n'existe plus, ou Windows en refuse l'accès."
        ));
    };
    if meta.is_symlink() {
        return Some(msg!("Ce dossier est déjà un lien vers un autre endroit."));
    }
    if !meta.is_dir() {
        return Some(msg!(
            "C'est un fichier : choisissez le dossier qui le contient."
        ));
    }
    place_refusal(source)
}

fn place_refusal(source: &Path) -> Option<&'static str> {
    if util::is_protected(source) {
        return Some(msg!(
            "Windows ou un logiciel installé gère ce dossier. Pour un jeu, utilisez plutôt le \
             déplacement prévu dans Steam, Epic Games ou l'appli Xbox."
        ));
    }
    if util::deletion_refusal(source).is_some() {
        return Some(msg!(
            "Ce dossier est trop important pour être déplacé. Choisissez plutôt un dossier qui \
             s'y trouve."
        ));
    }
    // Les dossiers d'essai des tests sont dans AppData.
    let is_test = cfg!(test) && is_inside(source, &std::env::temp_dir());
    let data = std::env::home_dir().map(|home| home.join("AppData"));
    if !is_test && data.is_some_and(|data| is_inside(source, &data)) {
        return Some(msg!(
            "Ce dossier contient les réglages d'un logiciel, qui pourrait ne plus marcher."
        ));
    }
    if env_path("OneDrive").is_some_and(|cloud| is_inside(source, &cloud)) {
        return Some(msg!(
            "OneDrive surveille ce dossier : le déplacer le retirerait du nuage."
        ));
    }
    None
}

/// Mesure un dossier, et cherche où il pourrait aller. `None` en cas d'annulation.
pub fn plan(source: &Path, drives: &[PathBuf], progress: &Progress) -> Option<Plan> {
    progress.begin_stage(msg!("Mesure du dossier"), 0);
    let mut refusal = refusal(source);
    let mut items = Vec::new();
    if refusal.is_none() {
        match list(source, progress) {
            Ok(found) => items = found,
            Err(Stop::Cancelled) => return None,
            Err(Stop::Failed(reason)) => refusal = Some(reason),
        }
    }
    let destinations = drives
        .iter()
        .filter(|root| !is_inside(source, root) && winapi::supports_links(root))
        .filter_map(|root| {
            Some(Destination {
                root: root.clone(),
                free: winapi::free_space(root)?,
            })
        })
        .collect();
    Some(Plan {
        source: source.to_path_buf(),
        refusal,
        size: items.iter().filter_map(|item| item.size).sum(),
        files: items.iter().filter(|item| item.size.is_some()).count() as u64,
        destinations,
    })
}

/// Les plus gros dossiers que Balai accepterait de déplacer.
pub fn suggestions(scan: &Scan, journal: Option<&Journal>) -> Vec<(PathBuf, u64)> {
    const SHOWN: usize = 6;
    let mut found = Vec::new();
    let records = journal.map(Journal::records).unwrap_or_default();
    let mut waiting = vec![(scan.root.clone(), &scan.tree)];
    while let Some((folder, node)) = waiting.pop() {
        for child in node.children.iter().filter(|c| c.size >= WORTH_MOVING) {
            let path = folder.join(&child.name);
            if util::is_protected(&path) {
                continue;
            }
            if refusal(&path).is_none() && !is_known(&records, &path) {
                found.push((path, child.size));
            } else {
                waiting.push((path, child));
            }
        }
    }
    found.sort_by_key(|(_, size)| std::cmp::Reverse(*size));
    found.truncate(SHOWN);
    found
}

/// Où ira ce dossier : « D:\Balai\Films », ou « Films (2) » si le nom est pris.
pub fn target_on(root: &Path, source: &Path) -> PathBuf {
    let name = source.file_name().unwrap_or_default().to_string_lossy();
    let folder = root.join("Balai");
    (1..)
        .map(|n| match n {
            1 => folder.join(&*name),
            _ => folder.join(format!("{name} ({n})")),
        })
        .find(|path| {
            ["", OLD, DRAFT]
                .iter()
                .all(|end| !exists(&with_suffix(path, end)))
        })
        .unwrap_or_else(|| folder.clone())
}

/// Élément d'un dossier. `size` manque pour un sous-dossier.
#[derive(PartialEq)]
struct Item {
    path: PathBuf,
    size: Option<u64>,
    modified: Option<SystemTime>,
}

/// Tout ce que contient ce dossier, les sous-dossiers avant leur contenu.
fn list(root: &Path, progress: &Progress) -> Result<Vec<Item>, Stop> {
    let mut items = Vec::new();
    let mut waiting = vec![PathBuf::new()];
    let unreadable = |_| {
        Stop::Failed(msg!(
            "Windows refuse de lire une partie de ce dossier : il ne peut pas être déplacé."
        ))
    };
    while let Some(folder) = waiting.pop() {
        for entry in std::fs::read_dir(root.join(&folder)).map_err(unreadable)? {
            if progress.cancelled() {
                return Err(Stop::Cancelled);
            }
            let entry = entry.map_err(unreadable)?;
            let meta = entry.metadata().map_err(unreadable)?;
            let path = folder.join(entry.file_name());
            if meta.is_symlink() {
                return Err(Stop::Failed(msg!(
                    "Ce dossier contient des liens vers d'autres endroits : ils ne survivraient \
                     pas au déplacement."
                )));
            }
            if util::is_cloud_only(&meta) {
                return Err(Stop::Failed(msg!(
                    "Ce dossier contient des fichiers qui sont seulement en ligne."
                )));
            }
            if meta.is_dir() {
                waiting.push(path.clone());
                items.push(Item {
                    path,
                    size: None,
                    modified: None,
                });
            } else {
                progress.add(1, meta.len());
                items.push(Item {
                    path,
                    size: Some(meta.len()),
                    modified: meta.modified().ok(),
                });
            }
        }
    }
    Ok(items)
}

/// Copie un dossier, puis relit tout pour vérifier. En cas d'arrêt, rien n'en reste.
fn copy(source: &Path, draft: &Path, progress: &Progress) -> Result<Vec<Item>, Stop> {
    progress.begin_stage(msg!("Mesure du dossier"), 0);
    let items = list(source, progress)?;
    let result = copy_items(&items, source, draft, progress);
    if result.is_err() {
        let _ = std::fs::remove_dir_all(draft);
    }
    result.map(|()| items)
}

fn copy_items(
    items: &[Item],
    source: &Path,
    draft: &Path,
    progress: &Progress,
) -> Result<(), Stop> {
    let failed = |_| Stop::Failed(COPY_FAILED);
    let total = items.iter().filter_map(|item| item.size).sum();
    // Seule une copie interrompue porte ce nom.
    if exists(draft) {
        std::fs::remove_dir_all(draft).map_err(failed)?;
    }
    std::fs::create_dir_all(draft).map_err(failed)?;
    progress.begin_stage(msg!("Copie des fichiers"), total);
    for item in items {
        let to = draft.join(&item.path);
        let copied = if item.size.is_some() {
            winapi::copy_file(&source.join(&item.path), &to, progress).and_then(|()| flush(&to))
        } else {
            std::fs::create_dir(&to)
        };
        if progress.cancelled() {
            return Err(Stop::Cancelled);
        }
        copied.map_err(failed)?;
    }
    progress.begin_stage(msg!("Vérification de la copie"), total);
    for item in items.iter().filter(|item| item.size.is_some()) {
        let (from, to) = (source.join(&item.path), draft.join(&item.path));
        let same = same_content(&from, &to, progress).map_err(failed)?;
        if progress.cancelled() {
            return Err(Stop::Cancelled);
        }
        if !same {
            return Err(Stop::Failed(CHANGED));
        }
    }
    Ok(())
}

/// Attend que le disque ait vraiment écrit : l'original va être effacé.
fn flush(path: &Path) -> std::io::Result<()> {
    let permissions = std::fs::metadata(path)?.permissions();
    let read_only = permissions.readonly();
    if read_only {
        let mut open = permissions.clone();
        #[allow(clippy::permissions_set_readonly_false)]
        open.set_readonly(false);
        std::fs::set_permissions(path, open)?;
    }
    File::options().write(true).open(path)?.sync_all()?;
    if read_only {
        std::fs::set_permissions(path, permissions)?;
    }
    Ok(())
}

fn same_content(a: &Path, b: &Path, progress: &Progress) -> std::io::Result<bool> {
    const BLOCK: u64 = 1 << 20;
    let (mut a, mut b) = (File::open(a)?, File::open(b)?);
    let (mut left, mut right) = (Vec::new(), Vec::new());
    while !progress.cancelled() {
        left.clear();
        right.clear();
        (&mut a).take(BLOCK).read_to_end(&mut left)?;
        (&mut b).take(BLOCK).read_to_end(&mut right)?;
        if left != right {
            return Ok(false);
        }
        if left.is_empty() {
            return Ok(true);
        }
        progress.add(0, left.len() as u64);
    }
    Ok(false)
}

fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

fn is_link(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_symlink())
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    name.into()
}

fn is_known(records: &[(PathBuf, PathBuf)], folder: &Path) -> bool {
    let mut targets = records.iter().map(|(_, target)| target);
    targets.any(|target| is_inside(folder, target) || is_inside(target, folder))
}

/// Attend que le nouveau nom soit écrit sur le disque : la suite peut effacer l'autre copie.
fn rename(from: &Path, to: &Path) -> std::io::Result<()> {
    winapi::rename_and_flush(from, to)
}

/// Le carnet est un simple fichier, que n'importe quel programme du compte peut modifier : la
/// réparation ne touche donc jamais à un dossier important.
fn is_allowed(path: &Path) -> bool {
    util::deletion_refusal(path).is_none()
}

/// Chaque fichier de `copy` est aussi dans `folder`, avec la même taille et la même date.
fn is_repeated_in(copy: &Path, folder: &Path) -> bool {
    let progress = Progress::default();
    copy.is_dir()
        && list(copy, &progress).is_ok_and(|items| {
            let mut files = items.iter().filter(|item| item.size.is_some());
            files.all(|item| {
                let meta = std::fs::symlink_metadata(folder.join(&item.path));
                meta.is_ok_and(|m| Some(m.len()) == item.size && m.modified().ok() == item.modified)
            })
        })
}

fn link(source: &Path, target: &Path) -> std::io::Result<()> {
    std::fs::create_dir(source)?;
    winapi::make_junction(source, target).inspect_err(|_| {
        let _ = std::fs::remove_dir(source);
    })
}

/// Efface un dossier devenu inutile. Le renvoie s'il en reste quelque chose.
fn erase(folder: PathBuf, progress: &Progress) -> Option<PathBuf> {
    progress.begin_stage(msg!("Libération de la place"), 0);
    std::fs::remove_dir_all(&folder).is_err().then_some(folder)
}

/// Le carnet des déplacements : un petit fichier pour chacun.
#[derive(Clone)]
pub struct Journal {
    folder: PathBuf,
}

impl Journal {
    pub fn open() -> Option<Self> {
        // Les tests n'écrivent pas dans les données de l'utilisateur.
        if cfg!(test) {
            return None;
        }
        Some(Self::in_folder(
            env_path("LOCALAPPDATA")?.join(r"Balai\Deplacements"),
        ))
    }

    pub fn in_folder(folder: PathBuf) -> Self {
        Self { folder }
    }

    fn page(&self, source: &Path) -> PathBuf {
        let key = source.to_string_lossy().to_lowercase();
        let key = &blake3::hash(key.as_bytes()).to_hex()[..16];
        self.folder.join(format!("{key}.txt"))
    }

    fn write(&self, source: &Path, target: &Path) -> Option<()> {
        // Un nom illisible en Unicode ne pourrait pas être relu.
        let text = format!("{}\n{}\n", source.to_str()?, target.to_str()?);
        let mut file = File::create(self.page(source)).ok()?;
        std::io::Write::write_all(&mut file, text.as_bytes()).ok()?;
        file.sync_all().ok()
    }

    fn forget(&self, source: &Path) {
        let _ = std::fs::remove_file(self.page(source));
    }

    /// Un seul Balai à la fois déplace ou répare. Le verrou dure tant que ce fichier reste ouvert.
    fn lock(&self) -> Option<File> {
        std::fs::create_dir_all(&self.folder).ok()?;
        let mut options = File::options();
        options.write(true).create(true).truncate(false);
        let alone = options.share_mode(0);
        alone.open(self.folder.join("verrou")).ok()
    }

    fn busy(&self) -> Result<File, Stop> {
        self.lock().ok_or(Stop::Failed(msg!(
            "Un autre déplacement est en cours. Attendez qu'il finisse."
        )))
    }

    fn records(&self) -> Vec<(PathBuf, PathBuf)> {
        let entries = std::fs::read_dir(&self.folder).into_iter().flatten();
        let pages = entries.flatten().map(|entry| entry.path());
        pages
            .filter(|path| path.extension().is_some_and(|e| e == "txt"))
            .filter_map(|path| {
                let text = std::fs::read_to_string(path).ok()?;
                let mut lines = text.lines().map(PathBuf::from);
                let (source, target) = (lines.next()?, lines.next()?);
                (source.is_absolute() && target.is_absolute()).then_some((source, target))
            })
            .collect()
    }

    /// Un dossier déjà rangé par Balai ne se déplace pas une seconde fois : son lien casserait.
    pub fn refusal(&self, source: &Path) -> Option<&'static str> {
        is_known(&self.records(), source).then_some(msg!(
            "Balai a déjà déplacé ce dossier ici. Remettez-le d'abord à sa place."
        ))
    }

    /// Les dossiers déplacés, par ordre alphabétique.
    pub fn list(&self) -> Vec<Moved> {
        let leads_to = |source: &Path, target: &Path| {
            std::fs::read_link(source)
                .is_ok_and(|seen| is_inside(&seen, target) && is_inside(target, &seen))
        };
        let records = self.records().into_iter();
        let mut moved: Vec<Moved> = records
            .filter(|(source, target)| leads_to(source, target))
            .map(|(source, target)| {
                let state = if !target.is_dir() {
                    State::Missing
                } else if exists(&with_suffix(&source, OLD)) {
                    State::Unfinished
                } else {
                    State::Working
                };
                Moved {
                    source,
                    target,
                    state,
                }
            })
            .collect();
        moved.sort_by(|a, b| a.source.cmp(&b.source));
        moved
    }

    /// Remet en place ce qu'une coupure a laissé à moitié fait. Renvoie ces dossiers.
    pub fn repair(&self) -> Vec<PathBuf> {
        if !self.folder.is_dir() {
            return Vec::new();
        }
        let Some(lock) = self.lock() else {
            return Vec::new();
        };
        let records = self.records().into_iter();
        let mut useless = Vec::new();
        let repaired = records
            .filter(|(source, target)| is_allowed(source) && is_allowed(target))
            .filter(|(source, target)| self.repair_one(source, target, &mut useless))
            .map(|(source, _)| source)
            .collect();
        // Effacer des milliers de fichiers prend du temps : la fenêtre s'ouvre sans attendre.
        let journal = self.clone();
        let clean = move || {
            for (source, copies) in useless {
                for copy in copies {
                    let _ = std::fs::remove_dir_all(copy);
                }
                journal.forget(&source);
            }
            drop(lock);
        };
        if cfg!(test) {
            clean();
        } else {
            std::thread::spawn(clean);
        }
        repaired
    }

    /// Renvoie `true` si ce dossier vient d'être remis en place. Ajoute à `useless` les
    /// copies qui ne servent plus.
    fn repair_one(
        &self,
        source: &Path,
        target: &Path,
        useless: &mut Vec<(PathBuf, Vec<PathBuf>)>,
    ) -> bool {
        let (old, old_target) = (with_suffix(source, OLD), with_suffix(target, OLD));
        let draft = with_suffix(target, DRAFT);
        let has_link = is_link(source);
        if has_link && !exists(target) && exists(&draft) {
            // Le lien n'est posé qu'après vérification de la copie : seul son nom n'a pas eu
            // le temps d'être écrit sur le disque.
            return rename(&draft, target).is_ok();
        }
        if (has_link || !exists(source)) && !exists(target) && exists(&old_target) {
            // Retour interrompu : la bonne copie est encore celle du disque d'arrivée.
            return rename(&old_target, target).is_ok()
                && (has_link || link(source, target).is_ok());
        }
        if has_link {
            return false;
        }
        if exists(&old) {
            // Aller interrompu avant le lien. `remove_dir` n'enlève qu'un dossier vide.
            let _ = std::fs::remove_dir(source);
            if exists(source) || rename(&old, source).is_err() {
                return false;
            }
            useless.push((source.into(), vec![draft, target.into()]));
            return true;
        }
        let plugged = target.ancestors().last().is_some_and(exists);
        if exists(source) && plugged {
            // Coupure pendant la copie, ou à la fin d'un retour. Une copie complète n'est
            // effacée que si chacun de ses fichiers est aussi à sa place.
            let copies = [target.to_path_buf(), old_target];
            let mut copies: Vec<PathBuf> = copies
                .into_iter()
                .filter(|copy| is_repeated_in(copy, source))
                .collect();
            copies.push(draft);
            useless.push((source.into(), copies));
        }
        false
    }

    /// Déplace `source` vers `target`, sur un autre disque.
    pub fn send(&self, source: &Path, target: &Path, progress: &Progress) -> Outcome {
        self.try_send(source, target, progress).into()
    }

    fn try_send(
        &self,
        source: &Path,
        target: &Path,
        progress: &Progress,
    ) -> Result<Option<PathBuf>, Stop> {
        let _lock = self.busy()?;
        if let Some(reason) = refusal(source).or_else(|| self.refusal(source)) {
            return Err(Stop::Failed(reason));
        }
        let (draft, old) = (with_suffix(target, DRAFT), with_suffix(source, OLD));
        if exists(target) || exists(&old) {
            return Err(Stop::Failed(COPY_FAILED));
        }
        // Avant la copie : après une coupure, `repair` saura quoi effacer.
        if self.write(source, target).is_none() {
            self.forget(source);
            return Err(Stop::Failed(COPY_FAILED));
        }
        let items = copy(source, &draft, progress).inspect_err(|_| self.forget(source))?;
        progress.begin_stage(msg!("Mise en place du lien"), 0);
        // `copy` : où se trouve la copie à ce moment-là.
        let undo_copy = |copy: &Path, reason| {
            let _ = std::fs::remove_dir_all(copy);
            self.forget(source);
            Stop::Failed(reason)
        };
        // Échoue si quelqu'un a créé ce dossier pendant la copie : on n'y touche pas.
        if exists(target) || rename(&draft, target).is_err() {
            return Err(undo_copy(&draft, COPY_FAILED));
        }
        // Windows refuse de renommer un dossier dont un fichier est ouvert.
        if rename(source, &old).is_err() {
            return Err(undo_copy(target, IN_USE));
        }
        let problem = if !is_unchanged(&old, &items) {
            Some(CHANGED)
        } else if link(source, target).is_err() {
            Some(LINK_FAILED)
        } else {
            None
        };
        if let Some(reason) = problem {
            // Si l'original ne revient pas à sa place, la copie reste, et `repair` s'en charge.
            return Err(match rename(&old, source) {
                Ok(()) => undo_copy(target, reason),
                Err(_) => Stop::Failed(msg!(
                    "Windows a interrompu le déplacement. Vos fichiers sont intacts : rouvrez \
                     Balai pour les remettre à leur place."
                )),
            });
        }
        // Disque débranché à l'instant ? Alors l'original est la seule copie accessible.
        if !target.is_dir() {
            return Ok(Some(old));
        }
        Ok(erase(old, progress))
    }

    /// Ramène un dossier déplacé à sa place d'origine.
    pub fn bring_back(&self, moved: &Moved, progress: &Progress) -> Outcome {
        self.try_bring_back(moved, progress).into()
    }

    fn try_bring_back(&self, moved: &Moved, progress: &Progress) -> Result<Option<PathBuf>, Stop> {
        let (source, target) = (&moved.source, &moved.target);
        let _lock = self.busy()?;
        let (draft, old) = (with_suffix(source, DRAFT), with_suffix(target, OLD));
        if !is_link(source) || !target.is_dir() || exists(&old) {
            return Err(Stop::Failed(COPY_FAILED));
        }
        progress.begin_stage(msg!("Mesure du dossier"), 0);
        let size = list(target, progress)?.iter().filter_map(|i| i.size).sum();
        let room = Destination {
            root: source.clone(),
            free: source.parent().and_then(winapi::free_space).unwrap_or(0),
        };
        if !room.has_room_for(size) {
            return Err(Stop::Failed(msg!(
                "Il n'y a pas assez de place sur le disque d'origine."
            )));
        }
        let items = copy(target, &draft, progress)?;
        progress.begin_stage(msg!("Mise en place du dossier"), 0);
        let undo = |reason| {
            let _ = std::fs::remove_dir_all(&draft);
            Stop::Failed(reason)
        };
        if rename(target, &old).is_err() {
            return Err(undo(IN_USE));
        }
        let problem = if !is_unchanged(&old, &items) {
            Some(CHANGED)
        } else if std::fs::remove_dir(source).is_err() {
            Some(IN_USE)
        } else if rename(&draft, source).is_err() {
            let _ = link(source, target);
            Some(COPY_FAILED)
        } else {
            None
        };
        if let Some(reason) = problem {
            let _ = rename(&old, target);
            return Err(undo(reason));
        }
        self.forget(source);
        let leftover = erase(old, progress);
        // Le dossier commun, s'il est devenu vide.
        let _ = target.parent().map(std::fs::remove_dir);
        Ok(leftover)
    }

    /// Finit d'effacer l'ancien dossier d'un déplacement réussi.
    pub fn finish(&self, moved: &Moved, progress: &Progress) -> Outcome {
        let finish = || {
            let _lock = self.busy()?;
            if !is_link(&moved.source) || !moved.target.is_dir() {
                return Err(Stop::Failed(COPY_FAILED));
            }
            Ok(erase(with_suffix(&moved.source, OLD), progress))
        };
        finish().into()
    }
}

fn is_unchanged(folder: &Path, items: &[Item]) -> bool {
    list(folder, &Progress::default()).is_ok_and(|now| now == items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::{TempDir, junction};

    struct Desk {
        dir: TempDir,
        journal: Journal,
        source: PathBuf,
        target: PathBuf,
    }

    /// Un dossier à déplacer, et un autre « disque ».
    fn desk() -> Desk {
        let dir = TempDir::new();
        dir.file("C/Sons/Basse/a.wav", &[1; 3_000_000]);
        dir.file("C/Sons/b.wav", b"court");
        dir.file("C/Sons/vide.txt", b"");
        let read_only = dir.file("C/Sons/protégé.txt", b"lecture seule");
        let mut permissions = std::fs::metadata(&read_only).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&read_only, permissions).unwrap();
        std::fs::create_dir_all(dir.0.join("C/Sons/Dossier vide")).unwrap();
        std::fs::create_dir_all(dir.0.join("D")).unwrap();
        let source = dir.0.join("C").join("Sons");
        Desk {
            journal: Journal::in_folder(dir.0.join("carnet")),
            target: target_on(&dir.0.join("D"), &source),
            source,
            dir,
        }
    }

    fn assert_complete(folder: &Path) {
        let read = |name: &str| std::fs::read(folder.join(name)).unwrap();
        assert!(read(r"Basse\a.wav") == [1; 3_000_000]);
        assert_eq!(read("b.wav"), b"court");
        assert_eq!(read("vide.txt"), b"");
        assert_eq!(read("protégé.txt"), b"lecture seule");
        let meta = std::fs::metadata(folder.join("protégé.txt")).unwrap();
        assert!(meta.permissions().readonly());
        assert!(folder.join("Dossier vide").is_dir());
        assert_eq!(names(folder).len(), 5);
    }

    fn names(folder: &Path) -> Vec<String> {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        entries
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    }

    const DONE: Outcome = Outcome::Done { leftover: None };

    #[test]
    fn a_folder_goes_to_another_drive_and_comes_back() {
        let d = desk();
        let time = |folder: &Path| {
            let meta = std::fs::metadata(folder.join("b.wav")).unwrap();
            meta.modified().unwrap()
        };
        let before = time(&d.source);
        let progress = Progress::default();
        let plan = plan(&d.source, &[d.dir.0.join("D")], &progress).unwrap();
        assert_eq!((plan.refusal, plan.files), (None, 4));
        assert_eq!(plan.destinations.len(), 1);

        assert_eq!(d.journal.send(&d.source, &d.target, &progress), DONE);
        assert!(is_link(&d.source));
        assert_complete(&d.source);
        assert_complete(&d.target);
        assert_eq!(time(&d.target), before);
        assert_eq!(names(&d.dir.0.join("C")), ["Sons"]);
        assert_eq!(names(&d.dir.0.join("D/Balai")), ["Sons"]);
        let moved = d.journal.list();
        assert_eq!(moved.len(), 1);
        assert_eq!(
            (&moved[0].target, moved[0].state),
            (&d.target, State::Working)
        );
        assert!(refusal(&d.source).is_some(), "déjà déplacé");
        assert!(d.journal.refusal(&d.target).is_some());
        assert!(d.journal.refusal(&d.dir.0.join("autre")).is_none());

        assert_eq!(d.journal.bring_back(&moved[0], &progress), DONE);
        assert!(!is_link(&d.source));
        assert_complete(&d.source);
        assert_eq!(names(&d.dir.0.join("C")), ["Sons"]);
        assert!(names(&d.dir.0.join("D")).is_empty());
        assert!(d.journal.list().is_empty());
    }

    #[test]
    fn a_folder_in_use_does_not_move() {
        let d = desk();
        let open = File::open(d.source.join("b.wav")).unwrap();
        let outcome = d.journal.send(&d.source, &d.target, &Progress::default());
        assert_eq!(outcome, Outcome::Failed(IN_USE));
        drop(open);
        assert!(!is_link(&d.source) && !exists(&d.target));
        assert_complete(&d.source);
        assert!(names(&d.dir.0.join("D/Balai")).is_empty());
        assert!(d.journal.list().is_empty());
    }

    #[test]
    fn cancelling_leaves_no_trace() {
        let d = desk();
        let progress = Progress::default();
        progress.cancel();
        let outcome = d.journal.send(&d.source, &d.target, &progress);
        assert_eq!(outcome, Outcome::Cancelled);
        assert_complete(&d.source);
        assert!(names(&d.dir.0.join("D/Balai")).is_empty());
    }

    #[test]
    fn a_power_cut_never_loses_the_folder() {
        let d = desk();
        let progress = Progress::default();
        let old = with_suffix(&d.source, OLD);
        drop(d.journal.lock().unwrap());
        // Coupure juste avant le lien : le dossier manque à sa place.
        for half_made in [false, true] {
            std::fs::rename(&d.source, &old).unwrap();
            if half_made {
                std::fs::create_dir(&d.source).unwrap();
            }
            d.journal.write(&d.source, &d.target).unwrap();
            assert_eq!(d.journal.repair(), std::slice::from_ref(&d.source));
            assert_complete(&d.source);
            assert!(!exists(&old) && d.journal.records().is_empty());
        }

        // Coupure pendant l'effacement de l'original : le lien marche déjà.
        assert_eq!(d.journal.send(&d.source, &d.target, &progress), DONE);
        std::fs::create_dir(&old).unwrap();
        assert!(d.journal.repair().is_empty());
        let moved = d.journal.list().remove(0);
        assert_eq!(moved.state, State::Unfinished);
        assert_eq!(d.journal.finish(&moved, &progress), DONE);
        assert_eq!(d.journal.list()[0].state, State::Working);

        // Coupure pendant le retour, avant puis après le retrait du lien.
        for link_removed in [false, true] {
            std::fs::rename(&d.target, with_suffix(&d.target, OLD)).unwrap();
            if link_removed {
                std::fs::remove_dir(&d.source).unwrap();
            }
            assert_eq!(d.journal.repair(), std::slice::from_ref(&d.source));
            assert_complete(&d.source);
            assert_eq!(d.journal.list()[0].state, State::Working);
        }
    }

    #[test]
    fn an_interrupted_copy_is_removed() {
        let d = desk();
        drop(d.journal.lock().unwrap());
        let draft = with_suffix(&d.target, DRAFT);
        d.dir.file("D/Balai/Sons.balai-en-cours/b.wav", b"cou");
        d.journal.write(&d.source, &d.target).unwrap();
        assert!(d.journal.repair().is_empty(), "le dossier n'a pas bougé");
        assert_complete(&d.source);
        assert!(!exists(&draft) && d.journal.records().is_empty());

        // Une copie entière et inutile est effacée, sauf si elle contient un fichier absent ailleurs.
        for extra in [false, true] {
            copy(&d.source, &d.target, &Progress::default())
                .ok()
                .unwrap();
            if extra {
                d.dir.file("D/Balai/Sons/nouveau.txt", b"x");
            }
            d.journal.write(&d.source, &d.target).unwrap();
            d.journal.repair();
            assert_complete(&d.source);
            assert_eq!(exists(&d.target), extra);
        }
    }

    /// Le lien est en place, mais le disque d'arrivée n'a pas retenu le dernier renommage.
    #[test]
    fn a_verified_copy_gets_its_name_back() {
        let d = desk();
        assert_eq!(
            d.journal.send(&d.source, &d.target, &Progress::default()),
            DONE
        );
        std::fs::rename(&d.target, with_suffix(&d.target, DRAFT)).unwrap();
        assert_ne!(
            target_on(&d.dir.0.join("D"), &d.source),
            d.target,
            "nom réservé"
        );
        assert_eq!(d.journal.repair(), std::slice::from_ref(&d.source));
        assert_complete(&d.source);
    }

    #[test]
    fn a_folder_already_there_is_left_alone() {
        let d = desk();
        let file = d.dir.file("D/Balai/Sons/à moi.txt", b"x");
        let outcome = d.journal.send(&d.source, &d.target, &Progress::default());
        assert!(matches!(outcome, Outcome::Failed(_)));
        assert!(file.is_file());
        assert_complete(&d.source);
    }

    #[test]
    fn repair_never_touches_important_places() {
        let d = desk();
        drop(d.journal.lock().unwrap());
        let source = env_path("ProgramFiles")
            .unwrap()
            .join("Common Files")
            .join("balai-absent");
        assert!(!is_allowed(&source));
        d.journal.write(&source, &d.target).unwrap();
        std::fs::create_dir_all(with_suffix(&d.target, OLD)).unwrap();
        assert!(d.journal.repair().is_empty());
        assert!(!exists(&d.target));
    }

    #[test]
    fn a_second_balai_waits() {
        let d = desk();
        let lock = d.journal.lock().unwrap();
        let outcome = d.journal.send(&d.source, &d.target, &Progress::default());
        assert!(matches!(outcome, Outcome::Failed(_)));
        assert!(d.journal.repair().is_empty());
        drop(lock);
        assert_complete(&d.source);
    }

    #[test]
    fn risky_folders_are_refused() {
        let home = std::env::home_dir().unwrap();
        for path in [
            PathBuf::from(r"C:\"),
            home.clone(),
            home.join("AppData").join("Roaming").join("Logiciel"),
            env_path("ProgramFiles").unwrap().join("Jeu"),
            env_path("SystemRoot").unwrap(),
        ] {
            assert!(place_refusal(&path).is_some(), "{}", path.display());
        }
        for (_, folder) in crate::engine::places::personal_folders() {
            assert!(place_refusal(folder).is_some(), "{}", folder.display());
        }
        assert!(place_refusal(Path::new(r"Q:\Sons")).is_none());

        // Un lien à l'intérieur serait perdu.
        let d = desk();
        std::fs::create_dir(d.dir.0.join("ailleurs")).unwrap();
        junction(&d.source.join("lien"), &d.dir.0.join("ailleurs"));
        let found = plan(&d.source, &[], &Progress::default()).unwrap();
        assert!(found.refusal.is_some());
        let outcome = d.journal.send(&d.source, &d.target, &Progress::default());
        assert!(matches!(outcome, Outcome::Failed(_)));
        assert!(d.source.join("b.wav").is_file());
    }
}
