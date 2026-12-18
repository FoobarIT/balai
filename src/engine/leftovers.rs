//! Logiciels mal désinstallés : leur dossier a disparu, mais Windows en garde des
//! traces (liste des logiciels, démarrage, raccourcis, réglages).
//!
//! Accuser à tort un logiciel installé serait pire que d'en oublier un. Une trace
//! ne compte donc que si la disparition du dossier est certaine : un accès refusé
//! ou un disque débranché ne prouvent rien.

use super::task::Progress;
use super::util::{self, env_path, is_inside, is_protected};
use super::{startup, winapi};
use crate::msg;
use std::collections::BTreeMap;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE};

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";

const FIREWALL: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules";
const APP_PATHS: &str = r"Software\Microsoft\Windows\CurrentVersion\App Paths";

/// Au-delà, on renonce à explorer un dossier : il est considéré comme utilisé.
const MAX_EXPLORED: usize = 50_000;

/// Un logiciel disparu, avec tout ce qu'il a laissé.
#[derive(Clone)]
pub struct Leftover {
    pub name: String,
    /// Dossier du logiciel ; vide s'il est inconnu.
    pub folder: PathBuf,
    /// Pourquoi ce logiciel est considéré comme disparu.
    pub proof: Proof,
    /// Dossier du logiciel, s'il a survécu à la désinstallation, avec sa taille.
    pub program: Option<(PathBuf, u64)>,
    pub traces: Vec<Trace>,
    /// Dossiers de réglages, avec leur taille : peuvent contenir des sauvegardes.
    pub data: Vec<(PathBuf, u64)>,
    /// Clés de réglages dans le registre ; `true` pour tous les comptes.
    pub data_keys: Vec<(String, bool)>,
    /// Éléments éparpillés qui semblent liés au logiciel : à vérifier un par un.
    pub related: Vec<Related>,
    /// Pilotes installés par le logiciel : seul son désinstalleur doit y toucher.
    pub drivers: Vec<String>,
    pub publisher: String,
}

#[derive(Clone)]
pub struct Related {
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Clone)]
pub enum Proof {
    /// Son dossier n'existe plus.
    FolderGone,
    /// Il n'est plus dans la liste des logiciels : on vient de le désinstaller.
    Unregistered { key: String, all_users: bool },
    /// Son désinstalleur ne marche pas, et l'utilisateur veut s'en passer.
    Forced,
    /// Son désinstalleur n'existe plus, et l'utilisateur veut le retirer.
    Missing(PathBuf),
}

impl Proof {
    /// Vérifiée avant chaque retrait : le logiciel a pu être réinstallé.
    pub fn holds(&self, folder: &Path) -> bool {
        match self {
            Self::FolderGone => missing_folder(folder).is_some(),
            Self::Forced => true,
            Self::Missing(program) => missing_folder(program).is_some(),
            Self::Unregistered { key, all_users } => {
                const NOT_FOUND: u32 = 0x8007_0002;
                let error = root(*all_users).open(key).err();
                error.is_some_and(|e| e.code().0 as u32 == NOT_FOUND)
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Trace {
    pub kind: Kind,
    /// Concerne tous les comptes du PC : il faut être administrateur.
    pub all_users: bool,
}

#[derive(Clone, PartialEq)]
pub enum Kind {
    /// Ligne dans la liste des logiciels installés.
    Listed {
        title: String,
        key: String,
    },
    /// Ligne dans les logiciels lancés au démarrage.
    Startup {
        key: String,
        value: String,
    },
    Shortcut(PathBuf),
    /// Programme qui tourne en arrière-plan.
    Service {
        title: String,
        key: String,
        name: String,
    },
    /// Tâche planifiée.
    Task(String),
    /// Autorisation du pare-feu.
    Firewall {
        key: String,
        value: String,
    },
    /// Type de fichier ou composant déclaré à Windows.
    Key(String),
}

pub struct Report {
    pub cleaned: Vec<String>,
    pub failed: Vec<String>,
    /// Fichiers et dossiers que Windows a refusé de supprimer.
    pub refused: Vec<PathBuf>,
}

impl Leftover {
    pub fn needs_admin(&self) -> bool {
        // Pour les raccourcis, Windows demande lui-même l'accord d'un administrateur.
        let registry = |t: &Trace| !matches!(t.kind, Kind::Shortcut(_));
        self.traces.iter().any(|t| t.all_users && registry(t))
            || self.data_keys.iter().any(|(_, all_users)| *all_users)
    }

    pub fn empty(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            folder: PathBuf::new(),
            proof: Proof::FolderGone,
            program: None,
            traces: Vec::new(),
            data: Vec::new(),
            data_keys: Vec::new(),
            related: Vec::new(),
            drivers: Vec::new(),
            publisher: String::new(),
        }
    }

    /// Oublie les réglages : ils resteront en place.
    pub fn keep_settings(&mut self) {
        self.data.clear();
        self.data_keys.clear();
    }

    pub fn has_settings(&self) -> bool {
        !self.data.is_empty() || !self.data_keys.is_empty()
    }

    pub fn is_empty(&self) -> bool {
        self.traces.is_empty()
            && self.program.is_none()
            && self.related.is_empty()
            && !self.has_settings()
    }

    pub fn data_size(&self) -> u64 {
        self.data.iter().map(|(_, size)| size).sum()
    }
}

/// Endroits où chercher. `true` : commun à tous les comptes.
#[derive(Default)]
pub(super) struct Sources {
    pub uninstall: Vec<(String, bool)>,
    pub run: Vec<(String, bool)>,
    pub shortcuts: Vec<(PathBuf, bool)>,
    pub data: Vec<PathBuf>,
    /// Dossiers qui regroupent des logiciels sans lien entre eux.
    pub containers: Vec<PathBuf>,
    /// Le reste ne sert qu'à la recherche approfondie.
    pub services: Option<(String, bool)>,
    pub firewall: Option<(String, bool)>,
    pub tasks: bool,
    pub classes: Vec<(String, bool)>,
    pub software: Vec<(String, bool)>,
    pub programs: Vec<PathBuf>,
}

impl Sources {
    pub fn of_this_pc() -> Self {
        let folders = |names: &[&str]| -> Vec<PathBuf> {
            names.iter().filter_map(|name| env_path(name)).collect()
        };
        let mut containers = folders(&[
            "LOCALAPPDATA",
            "APPDATA",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramData",
            "USERPROFILE",
        ]);
        containers.extend(env_path("LOCALAPPDATA").map(|p| p.join("Programs")));
        let mut programs = folders(&[
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramData",
            "LOCALAPPDATA",
            "APPDATA",
        ]);
        // Beaucoup de gens installent leurs logiciels sur un second disque.
        for drive in winapi::drives() {
            for name in ["Program Files", "Program Files (x86)"] {
                let folder = drive.join(name);
                if folder.is_dir() && !programs.iter().any(|p| lower(p) == lower(&folder)) {
                    programs.push(folder);
                }
            }
        }
        Self {
            uninstall: vec![
                (UNINSTALL.into(), false),
                (UNINSTALL.into(), true),
                (UNINSTALL_32.into(), true),
            ],
            run: vec![
                (startup::RUN.into(), false),
                (startup::RUN.into(), true),
                (startup::RUN_32.into(), true),
            ],
            shortcuts: winapi::shortcut_folders(),
            data: folders(&["LOCALAPPDATA", "APPDATA"]),
            containers,
            services: Some((r"SYSTEM\CurrentControlSet\Services".into(), true)),
            firewall: Some((FIREWALL.into(), true)),
            tasks: true,
            classes: vec![
                (r"Software\Classes".into(), false),
                (r"Software\Classes".into(), true),
                (APP_PATHS.into(), false),
                (APP_PATHS.into(), true),
            ],
            software: vec![
                ("Software".into(), false),
                ("Software".into(), true),
                (r"Software\WOW6432Node".into(), true),
            ],
            programs,
        }
    }
}

/// Cherche les traces, sans rien modifier.
pub fn find(progress: &Progress) -> Vec<Leftover> {
    find_in(&Sources::of_this_pc(), progress)
}

fn find_in(sources: &Sources, progress: &Progress) -> Vec<Leftover> {
    progress.begin_stage(msg!("Recherche des logiciels mal désinstallés"), 0);
    let mut groups = Groups {
        containers: &sources.containers,
        found: BTreeMap::new(),
    };
    for (path, all_users) in &sources.uninstall {
        read_uninstall(&mut groups, path, *all_users, progress);
    }
    for (path, all_users) in &sources.run {
        read_run(&mut groups, path, *all_users);
    }
    read_shortcuts(&mut groups, &sources.shortcuts, progress);

    let mut found: Vec<Leftover> = groups.found.into_values().map(Group::finish).collect();
    for leftover in &mut found {
        leftover.data = data_folders(leftover, &sources.data);
    }
    found.sort_by_key(|l| l.name.to_lowercase());
    found
}

/// Traces rassemblées par dossier disparu.
struct Groups<'a> {
    containers: &'a [PathBuf],
    found: BTreeMap<String, Group>,
}

struct Group {
    folder: PathBuf,
    traces: Vec<Trace>,
    /// Noms possibles ; le plus petit rang est le plus sûr.
    names: Vec<(u8, String)>,
    publisher: String,
}

/// Windows ne distingue pas les majuscules dans les chemins.
fn lower(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

impl Groups<'_> {
    fn add(&mut self, folder: PathBuf, kind: Kind, all_users: bool, name: (u8, String)) {
        let group = self.found.entry(lower(&folder)).or_insert_with(|| Group {
            folder,
            traces: Vec::new(),
            names: Vec::new(),
            publisher: String::new(),
        });
        group.traces.push(Trace { kind, all_users });
        group.names.push(name);
    }

    /// Dossier disparu de ce programme, s'il y a de quoi conclure à une
    /// désinstallation. Après une mise à jour, l'ancien dossier d'un logiciel
    /// bien installé disparaît aussi : on vérifie qu'il ne reste pas de programme.
    fn abandoned_folder(&self, program: &Path) -> Option<PathBuf> {
        let folder = missing_folder(program)?;
        let parent = folder.parent()?;
        if folder == program {
            return None;
        }
        let known = self.found.contains_key(&lower(&folder));
        let shared =
            parent.parent().is_none() || self.containers.iter().any(|c| lower(c) == lower(parent));
        let deserted = || survey(parent).is_some_and(|s| !s.has_program);
        (known || shared || deserted()).then_some(folder)
    }
}

impl Group {
    fn finish(mut self) -> Leftover {
        self.names
            .sort_by_key(|(rank, name)| (*rank, name.chars().count()));
        let listed = self
            .traces
            .iter()
            .filter(|t| matches!(t.kind, Kind::Listed { .. }))
            .count();
        let folder_name = self.folder.file_name().unwrap_or_default();
        let name = match self.names.first() {
            Some((_, name)) if listed <= 1 => name.clone(),
            // Plusieurs logiciels du même éditeur, dans le même dossier.
            _ => folder_name.to_string_lossy().into_owned(),
        };
        Leftover {
            folder: self.folder,
            traces: self.traces,
            publisher: self.publisher,
            ..Leftover::empty(&name)
        }
    }
}

/// Le plus haut dossier disparu sur le chemin de `path` (ou `path` lui-même).
/// `None` s'il existe encore, ou au moindre doute.
pub(super) fn missing_folder(path: &Path) -> Option<PathBuf> {
    // Retire un éventuel « \ » final, qui ferait passer un dossier pour un autre.
    let path: &Path = &path.components().collect::<PathBuf>();
    let root = path.ancestors().last()?;
    if !path.is_absolute() || !winapi::is_fixed_drive(root) {
        return None;
    }
    let mut parts: Vec<&Path> = path.ancestors().collect();
    parts.reverse();
    for part in parts {
        match std::fs::symlink_metadata(part) {
            // Lien dont la cible est absente : peut-être un disque débranché.
            Ok(meta) if meta.is_symlink() && std::fs::metadata(part).is_err() => return None,
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return (part != root).then(|| part.to_path_buf());
            }
            Err(_) => return None,
        }
    }
    None
}

#[derive(Default)]
pub(super) struct Survey {
    pub size: u64,
    has_program: bool,
}

/// Parcourt un dossier sans suivre les liens. `None` s'il est trop grand ou illisible.
pub(super) fn survey(folder: &Path) -> Option<Survey> {
    let mut result = Survey::default();
    let mut pending = vec![folder.to_path_buf()];
    let mut explored = 0;
    while let Some(folder) = pending.pop() {
        for entry in std::fs::read_dir(folder).ok()? {
            explored += 1;
            if explored > MAX_EXPLORED {
                return None;
            }
            let entry = entry.ok()?;
            let meta = entry.metadata().ok()?;
            if meta.is_dir() {
                pending.push(entry.path());
            } else if meta.is_file() {
                result.size += meta.len();
                result.has_program |= has_extension(&entry.path(), "exe");
            }
        }
    }
    Some(result)
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

pub(super) fn root(all_users: bool) -> &'static Key {
    if all_users {
        LOCAL_MACHINE
    } else {
        CURRENT_USER
    }
}

fn read_uninstall(groups: &mut Groups, path: &str, all_users: bool, progress: &Progress) {
    let Ok(list) = root(all_users).open(path) else {
        return;
    };
    let Ok(names) = list.keys() else { return };
    for name in names {
        if progress.cancelled() {
            return;
        }
        let Ok(entry) = list.open(&name) else {
            continue;
        };
        if let Some((title, folder)) = read_entry(groups, &entry) {
            let place = lower(&folder);
            let key = format!(r"{path}\{name}");
            let name = (0, title.clone());
            groups.add(folder, Kind::Listed { title, key }, all_users, name);
            if let Some(group) = groups.found.get_mut(&place) {
                group.publisher = entry.get_string("Publisher").unwrap_or_default();
            }
        }
    }
}

/// Titre et dossier disparu d'un logiciel de la liste, s'il n'en reste rien.
fn read_entry(groups: &Groups, entry: &Key) -> Option<(String, PathBuf)> {
    let text = |name| {
        let value = entry.get_string(name).ok()?;
        let value = value.trim().to_owned();
        (!value.is_empty()).then_some(value)
    };
    let flag = |name| entry.get_u32(name).is_ok_and(|v| v == 1);
    let title = text("DisplayName")?;
    let command = text("UninstallString")?;
    // Windows Installer gère lui-même ces logiciels, sans désinstalleur visible.
    let by_windows = command
        .trim_start_matches('"')
        .to_lowercase()
        .starts_with("msiexec");
    if by_windows || flag("WindowsInstaller") || flag("SystemComponent") {
        return None;
    }

    // Un programme de Windows, ou le cache des installateurs (souvent vidé), ne
    // disent rien de la présence du logiciel.
    let neutral = [
        env_path("SystemRoot"),
        env_path("ProgramData").map(|p| p.join("Package Cache")),
    ];
    let telling =
        |p: &PathBuf| p.is_absolute() && !neutral.iter().flatten().any(|n| is_inside(p, n));
    let location = text("InstallLocation")
        .map(|t| PathBuf::from(startup::expand_variables(t.trim_matches('"'))))
        .filter(telling);
    let uninstaller = startup::program_of(&command).filter(telling);
    let icon = text("DisplayIcon")
        .and_then(|t| startup::program_of(&t))
        .filter(telling);

    // Un seul élément encore là, ou incertain, et le logiciel est hors de cause.
    let clues = [&location, &uninstaller, &icon];
    if clues
        .iter()
        .copied()
        .flatten()
        .any(|clue| missing_folder(clue).is_none())
    {
        return None;
    }
    let folder = match &location {
        Some(location) => missing_folder(location)?,
        None => groups.abandoned_folder(&uninstaller?)?,
    };
    Some((title, folder))
}

fn read_run(groups: &mut Groups, path: &str, all_users: bool) {
    let Ok(run) = root(all_users).open(path) else {
        return;
    };
    let Ok(values) = run.values() else { return };
    for (value, command) in values {
        let Ok(command) = String::try_from(command) else {
            continue;
        };
        let program = startup::program_of(&command);
        if let Some(folder) = program.and_then(|p| groups.abandoned_folder(&p)) {
            let name = (2, value.clone());
            let key = path.to_owned();
            groups.add(folder, Kind::Startup { key, value }, all_users, name);
        }
    }
}

pub(super) struct Link {
    pub path: PathBuf,
    pub target: PathBuf,
    opens_program: bool,
    pub all_users: bool,
}

/// Raccourcis de ces dossiers, avec ce qu'ils ouvrent.
pub(super) fn read_links(places: &[(PathBuf, bool)]) -> Vec<Link> {
    let mut files = Vec::new();
    for (folder, all_users) in places {
        list_shortcuts(folder, 0, &mut |path| files.push((path, *all_users)));
    }
    let paths: Vec<PathBuf> = files.iter().map(|(path, _)| path.clone()).collect();
    let targets = winapi::shortcut_targets(&paths);
    files
        .into_iter()
        .zip(targets)
        .filter_map(|((path, all_users), target)| {
            let target = PathBuf::from(startup::expand_variables(&target?));
            Some(Link {
                opens_program: has_extension(&target, "exe"),
                path,
                target,
                all_users,
            })
        })
        .collect()
}

fn read_shortcuts(groups: &mut Groups, places: &[(PathBuf, bool)], progress: &Progress) {
    let mut links = read_links(places);
    progress.add(links.len() as u64, 0);
    // Les programmes d'abord : un raccourci vers un document (mode d'emploi…) ne
    // prouve rien à lui seul, mais peut rejoindre un logiciel déjà reconnu.
    links.sort_by_key(|link| !link.opens_program);
    for link in links {
        let folder = if link.opens_program {
            groups.abandoned_folder(&link.target)
        } else {
            missing_folder(&link.target).filter(|f| groups.found.contains_key(&lower(f)))
        };
        let Some(folder) = folder else { continue };
        let stem = link.path.file_stem().unwrap_or_default().to_string_lossy();
        let name = stem.to_lowercase();
        // « Uninstall » ou « Manuel » ne nomment pas un logiciel.
        let is_name = link.opens_program && !name.contains("install");
        let name = (if is_name { 1 } else { 3 }, stem.into_owned());
        groups.add(folder, Kind::Shortcut(link.path), link.all_users, name);
    }
}

/// Raccourcis d'un dossier, sans suivre les liens de dossiers.
fn list_shortcuts(folder: &Path, depth: u8, found: &mut impl FnMut(PathBuf)) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        match entry.file_type() {
            Ok(kind) if kind.is_dir() && depth < 4 => list_shortcuts(&path, depth + 1, found),
            Ok(kind) if kind.is_file() && has_extension(&path, "lnk") => found(path),
            _ => {}
        }
    }
}

/// Dossiers de réglages portant exactement le nom du logiciel disparu. Ceux qui
/// contiennent un programme sont laissés de côté : il sert peut-être encore.
pub(super) fn data_folders(leftover: &Leftover, places: &[PathBuf]) -> Vec<(PathBuf, u64)> {
    const COMMON: [&str; 8] = [
        "microsoft",
        "windows",
        "programs",
        "packages",
        "temp",
        "google",
        "common",
        "application",
    ];
    let folder = leftover.folder.file_name().unwrap_or_default();
    let mut names = vec![leftover.name.clone(), folder.to_string_lossy().into_owned()];
    names.extend(leftover.traces.iter().filter_map(|t| match &t.kind {
        Kind::Listed { title, .. } => Some(title.clone()),
        Kind::Startup { value, .. } => Some(value.clone()),
        _ => None,
    }));
    let names: Vec<String> = names
        .iter()
        .map(|n| n.trim().to_lowercase())
        .filter(|n| n.chars().count() >= 4 && !COMMON.contains(&n.as_str()))
        .collect();
    let mut found = Vec::new();
    for place in places {
        let Ok(entries) = std::fs::read_dir(place) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if names.contains(&name)
                && entry.file_type().is_ok_and(|t| t.is_dir())
                && let Some(survey) = survey(&entry.path())
                && !survey.has_program
            {
                found.push((entry.path(), survey.size));
            }
        }
    }
    found
}

/// Cherche tout ce qui se rattache encore à ce logiciel disparu.
pub fn deepen(mut leftover: Leftover, progress: &Progress) -> Leftover {
    let sources = Sources::of_this_pc();
    let installed = super::uninstall::list();
    let mut names = vec![leftover.name.clone()];
    names.extend(leftover.traces.iter().filter_map(|t| match &t.kind {
        Kind::Listed { title, .. } => Some(title.clone()),
        _ => None,
    }));
    let others: Vec<(String, String)> = installed
        .iter()
        .map(|s| (s.name.clone(), s.publisher.clone()))
        .collect();
    let identity = super::deep::Identity::new(&names, &leftover.publisher, &others);
    let folders = super::uninstall::folders_of(&installed, &sources);
    super::deep::complete(&mut leftover, &identity, &folders, &sources, progress);
    leftover
}

/// Dossier des sauvegardes faites avant chaque retrait.
pub fn backup_folder() -> Option<PathBuf> {
    Some(env_path("LOCALAPPDATA")?.join(r"Balai\Sauvegardes"))
}

/// Retire les traces de ces logiciels, après sauvegarde. Les raccourcis et les
/// dossiers restés dans `data` partent à la Corbeille.
pub fn remove(chosen: Vec<Leftover>, progress: &Progress) -> Report {
    let backups = backup_folder();
    remove_with(chosen, backups.as_deref(), progress)
}

pub(super) fn remove_with(
    chosen: Vec<Leftover>,
    backups: Option<&Path>,
    progress: &Progress,
) -> Report {
    let mut report = Report {
        cleaned: Vec::new(),
        failed: Vec::new(),
        refused: Vec::new(),
    };
    for leftover in chosen {
        if progress.cancelled() {
            break;
        }
        // Réinstallé depuis la recherche ? Alors on ne touche à rien.
        let gone = leftover.proof.holds(&leftover.folder);
        let registry_done =
            gone && backups.is_some_and(|folder| remove_registry(&leftover, folder).is_ok());
        let refused = if registry_done {
            recycle_files(&leftover, progress)
        } else {
            Vec::new()
        };
        let done = registry_done && refused.is_empty();
        report.refused.extend(refused);
        if done {
            report.cleaned.push(leftover.name);
        } else {
            report.failed.push(leftover.name);
        }
    }
    report
}

/// Renvoie ce que Windows a refusé de supprimer.
fn recycle_files(leftover: &Leftover, progress: &Progress) -> Vec<PathBuf> {
    let shortcuts = leftover.traces.iter().filter_map(|t| match &t.kind {
        Kind::Shortcut(path) => Some(path),
        _ => None,
    });
    let folders = leftover.program.iter().chain(&leftover.data);
    let folders = folders.map(|(path, _)| path);
    let related = leftover.related.iter().map(|r| &r.path);
    // Dernier contrôle : ces dossiers viennent de ce que les logiciels ont déclaré.
    let (folders, refused): (Vec<&PathBuf>, Vec<&PathBuf>) =
        folders.partition(|path| util::deletion_refusal(path).is_none());
    let files: Vec<PathBuf> = shortcuts.chain(folders).chain(related).cloned().collect();
    let shared =
        leftover.traces.iter().any(|t| t.all_users) || files.iter().any(|path| is_protected(path));
    let report = if shared {
        winapi::recycle_shared(files, progress)
    } else {
        winapi::recycle(files, progress)
    };
    let mut failed = report.failed;
    failed.extend(refused.into_iter().cloned());
    failed
}

/// Rien n'est retiré du registre tant que la sauvegarde n'est pas écrite.
fn remove_registry(leftover: &Leftover, backups: &Path) -> io::Result<()> {
    let mut saved = String::new();
    for trace in &leftover.traces {
        match &trace.kind {
            Kind::Listed { key, .. } | Kind::Key(key) | Kind::Service { key, .. } => {
                export_key(&mut saved, trace.all_users, key)?;
            }
            Kind::Startup { key, value } | Kind::Firewall { key, value } => {
                let content = root(trace.all_users).open(key)?.get_value(value)?;
                export_header(&mut saved, trace.all_users, key)?;
                export_value(&mut saved, value, u32::from(content.ty()), &content)?;
            }
            Kind::Task(_) | Kind::Shortcut(_) => {}
        }
    }
    for (key, all_users) in &leftover.data_keys {
        export_key(&mut saved, *all_users, key)?;
    }
    if !saved.is_empty() {
        let text = format!("Windows Registry Editor Version 5.00\r\n{saved}");
        write_backup(backups, &leftover.name, "reg", &text)?;
    }

    // Un refus n'empêche pas de retirer le reste, mais il est signalé.
    let mut refused = None;
    let mut note = |result: io::Result<()>| refused = result.err().or(refused.take());
    let remove_key = |all_users, key: &String| match root(all_users).open(key) {
        Ok(_) => root(all_users).remove_tree(key).map_err(io::Error::from),
        // Déjà parti avec une clé qui le contenait.
        Err(_) => Ok(()),
    };
    for trace in &leftover.traces {
        note(match &trace.kind {
            Kind::Listed { key, .. } | Kind::Key(key) => remove_key(trace.all_users, key),
            Kind::Startup { key, value } | Kind::Firewall { key, value } => {
                let access = root(trace.all_users).options().read().write().open(key);
                access
                    .and_then(|key| key.remove_value(value))
                    .map_err(io::Error::from)
            }
            Kind::Service { name, .. } => winapi::delete_service(name),
            Kind::Task(path) => remove_task(path, backups, &leftover.name),
            Kind::Shortcut(_) => Ok(()),
        });
    }
    for (key, all_users) in &leftover.data_keys {
        note(remove_key(*all_users, key));
    }
    refused.map_or(Ok(()), Err)
}

fn remove_task(path: &str, backups: &Path, name: &str) -> io::Result<()> {
    let task = winapi::tasks().into_iter().find(|(p, _)| p == path);
    if let Some((_, xml)) = task {
        write_backup(backups, name, "xml", &xml)?;
        if !winapi::delete_task(path) {
            return Err(io::Error::other("tâche conservée par Windows"));
        }
    }
    Ok(())
}

/// Un nom avec un saut de ligne fausserait le fichier de sauvegarde.
fn single_line(text: &str) -> io::Result<&str> {
    if text.chars().any(char::is_control) {
        return Err(io::Error::other("nom impossible à sauvegarder"));
    }
    Ok(text)
}

fn export_header(out: &mut String, all_users: bool, path: &str) -> io::Result<()> {
    let root = if all_users {
        "HKEY_LOCAL_MACHINE"
    } else {
        "HKEY_CURRENT_USER"
    };
    *out += &format!("\r\n[{root}\\{}]\r\n", single_line(path)?);
    Ok(())
}

/// Écrit la valeur octet par octet, ce qui convient à tous les types.
fn export_value(out: &mut String, name: &str, kind: u32, content: &[u8]) -> io::Result<()> {
    let name = single_line(name)?.replace('\\', r"\\").replace('"', "\\\"");
    let name = if name.is_empty() {
        "@".into()
    } else {
        format!("\"{name}\"")
    };
    let bytes: Vec<String> = content.iter().map(|b| format!("{b:02x}")).collect();
    *out += &format!("{name}=hex({kind:x}):{}\r\n", bytes.join(","));
    Ok(())
}

fn export_key(out: &mut String, all_users: bool, path: &str) -> io::Result<()> {
    let key = root(all_users).open(path)?;
    export_header(out, all_users, path)?;
    for (name, value) in key.values()? {
        export_value(out, &name, u32::from(value.ty()), &value)?;
    }
    for child in key.keys()? {
        export_key(out, all_users, &format!(r"{path}\{child}"))?;
    }
    Ok(())
}

/// Un double-clic sur un fichier `.reg` suffit pour tout remettre. Une tâche, en
/// `.xml`, s'importe depuis le Planificateur de tâches.
fn write_backup(folder: &Path, name: &str, kind: &str, content: &str) -> io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let name: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .take(60)
        .collect();
    let text = format!("\u{feff}{content}");
    let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    for number in 1..1000 {
        let path = folder.join(format!("{} {number}.{kind}", name.trim()));
        // Jamais par-dessus une ancienne sauvegarde.
        match std::fs::File::create_new(&path) {
            Ok(mut file) => {
                file.write_all(&bytes)?;
                return file.sync_all();
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("trop de sauvegardes"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::{TempDir, TestKey, junction};

    /// Faux PC : registre, raccourcis et dossiers d'essai uniquement.
    struct FakePc {
        dir: TempDir,
        key: TestKey,
    }

    impl FakePc {
        fn new() -> Self {
            let dir = TempDir::new();
            for folder in ["Programmes", "Bureau", "Reglages"] {
                std::fs::create_dir(dir.0.join(folder)).unwrap();
            }
            let key = TestKey::new();
            key.1.create("Uninstall").unwrap();
            key.1.create("Run").unwrap();
            Self { dir, key }
        }

        fn path(&self, relative: &str) -> PathBuf {
            self.dir.0.join(relative)
        }

        fn text(&self, relative: &str) -> String {
            self.path(relative).display().to_string()
        }

        fn list(&self, title: &str, uninstaller: &str, location: Option<&str>) -> Key {
            let entry = self.key.1.create(format!(r"Uninstall\{title}")).unwrap();
            entry.set_string("DisplayName", title).unwrap();
            entry.set_string("UninstallString", uninstaller).unwrap();
            if let Some(location) = location {
                entry.set_string("InstallLocation", location).unwrap();
            }
            entry
        }

        fn shortcut(&self, name: &str, target: &str) -> PathBuf {
            let path = self.path(&format!(r"Bureau\{name}.lnk"));
            winapi::create_shortcut(&path, &self.path(target));
            path
        }

        fn find(&self) -> Vec<Leftover> {
            let sources = Sources {
                uninstall: vec![(format!(r"{}\Uninstall", self.key.0), false)],
                run: vec![(format!(r"{}\Run", self.key.0), false)],
                shortcuts: vec![(self.path("Bureau"), false)],
                data: vec![self.path("Reglages")],
                containers: vec![self.path("Programmes")],
                ..Sources::default()
            };
            find_in(&sources, &Progress::default())
        }

        fn remove(&self, chosen: Vec<Leftover>) -> Report {
            let backups = self.path("Sauvegardes");
            remove_with(chosen, Some(&backups), &Progress::default())
        }
    }

    #[test]
    fn traces_are_grouped_removed_and_restorable() {
        let pc = FakePc::new();
        let uninstaller = format!("\"{}\" /S", pc.text(r"Programmes\Dessin\unins.exe"));
        let location = pc.text(r"Programmes\Dessin\");
        let entry = pc.list("Dessin Pro", &uninstaller, Some(&location));
        let (note, long) = ("Notes \"à\\part\"", "é".repeat(3000));
        entry.set_u32("EstimatedSize", 42).unwrap();
        entry.set_string(note, &long).unwrap();
        let options = entry.create("Options").unwrap();
        options.set_expand_string("", "%TEMP%").unwrap();
        let run = pc.key.1.create("Run").unwrap();
        run.set_string("DessinAgent", pc.text(r"Programmes\Dessin\agent.exe"))
            .unwrap();
        run.set_string("Autre", r"C:\Windows\explorer.exe").unwrap();
        let shortcut = pc.shortcut("Dessin", r"Programmes\Dessin\dessin.exe");
        let manual = pc.shortcut("Manuel", r"Programmes\Dessin\manuel.pdf");
        let settings = pc.dir.file("Reglages/Dessin Pro/r.ini", b"balai-test");

        let mut found = pc.find();
        assert_eq!(found.len(), 1);
        let mut dessin = found.remove(0);
        assert_eq!(dessin.name, "Dessin Pro");
        assert_eq!(dessin.folder, pc.path(r"Programmes\Dessin"));
        assert_eq!(dessin.traces.len(), 4);
        assert_eq!(dessin.data_size(), 10);
        assert!(!dessin.needs_admin());

        // Comme dans l'interface : les réglages ne partent que si on le demande.
        dessin.data.clear();
        let report = pc.remove(vec![dessin]);
        assert!(report.failed.is_empty() && report.cleaned == ["Dessin Pro"]);
        assert!(!shortcut.exists() && !manual.exists() && settings.exists());
        assert!(pc.find().is_empty());
        assert!(run.get_string("DessinAgent").is_err());
        assert!(run.get_string("Autre").is_ok());

        // Windows sait relire la sauvegarde, et tout revient à l'identique.
        let import = std::process::Command::new("reg")
            .arg("import")
            .arg(pc.path(r"Sauvegardes\Dessin Pro 1.reg"))
            .output()
            .unwrap();
        assert!(import.status.success());
        assert!(run.get_string("DessinAgent").is_ok());
        let entry = pc.key.1.open(r"Uninstall\Dessin Pro").unwrap();
        assert_eq!(entry.get_string("UninstallString").unwrap(), uninstaller);
        assert_eq!(entry.get_u32("EstimatedSize").unwrap(), 42);
        assert_eq!(entry.get_string(note).unwrap(), long);
        let default = entry.open("Options").unwrap().get_type("").unwrap();
        assert_eq!(default, windows_registry::Type::ExpandString);
    }

    #[test]
    fn installed_software_is_never_accused() {
        let pc = FakePc::new();
        pc.dir.file("Programmes/Jeu/2.0/jeu.exe", b"x");
        let absent = pc.text(r"Programmes\Absent\unins.exe");
        // Désinstalleur perdu, mais logiciel présent.
        let lost = pc.text(r"Programmes\Jeu\unins.exe");
        pc.list("Jeu", &lost, Some(&pc.text(r"Programmes\Jeu")));
        // Gérés par Windows Installer.
        pc.list("Msi", "MsiExec.exe /X{1}", Some(&absent));
        let marked = pc.list("Msi marqué", &absent, None);
        marked.set_u32("WindowsInstaller", 1).unwrap();
        // Une pièce de Windows, pas un logiciel.
        let component = pc.list("Composant", &absent, None);
        component.set_u32("SystemComponent", 1).unwrap();
        // Cache des installateurs vidé : ne dit rien.
        let cache = env_path("ProgramData").unwrap();
        let cache = cache.join(r"Package Cache\balai\x.exe");
        pc.list("Cache", &cache.display().to_string(), None);
        // Lecteur absent : peut-être débranché.
        let unplugged = ('D'..='Z')
            .map(|letter| format!(r"{letter}:\"))
            .find(|root| !winapi::is_fixed_drive(Path::new(root)));
        if let Some(root) = unplugged {
            pc.list("Externe", &format!("{root}App\\unins.exe"), None);
        }
        // Raccourci vers l'ancienne version d'un logiciel mis à jour.
        pc.shortcut("Jeu", r"Programmes\Jeu\1.0\jeu.exe");
        // Document disparu : pas un logiciel.
        pc.shortcut("Lettre", r"Programmes\Vieux\lettre.docx");

        let names: Vec<String> = pc.find().into_iter().map(|l| l.name).collect();
        assert!(names.is_empty(), "accusés à tort : {names:?}");

        // Contre-épreuve : la même trace, sans excuse, est bien détectée.
        pc.list("Vrai reste", &absent, None);
        assert_eq!(pc.find().len(), 1);
    }

    #[test]
    fn software_of_one_publisher_share_a_line() {
        let pc = FakePc::new();
        for title in ["Son A", "Son B"] {
            let folder = pc.text(&format!(r"Programmes\Studio\{title}"));
            pc.list(title, &format!(r"{folder}\unins000.exe"), Some(&folder));
        }
        let found = pc.find();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Studio");
        assert_eq!(found[0].traces.len(), 2);
    }

    #[test]
    fn settings_with_a_program_inside_are_left_alone() {
        let pc = FakePc::new();
        pc.shortcut("Musique", r"Programmes\Musique\m.exe");
        pc.dir.file("Reglages/Musique/outil.EXE", b"x");
        let found = pc.find();
        assert_eq!(found[0].name, "Musique");
        assert!(found[0].data.is_empty());
    }

    #[test]
    fn reinstalled_software_is_not_touched() {
        let pc = FakePc::new();
        let shortcut = pc.shortcut("Retour", r"Programmes\Retour\r.exe");
        let found = pc.find();
        pc.dir.file("Programmes/Retour/r.exe", b"x");
        assert_eq!(pc.remove(found).failed, ["Retour"]);
        assert!(shortcut.exists());
    }

    #[test]
    fn nothing_is_removed_without_a_backup() {
        let pc = FakePc::new();
        pc.list("Perdu", &pc.text(r"Programmes\Perdu\unins.exe"), None);
        // Un fichier occupe la place du dossier de sauvegarde.
        pc.dir.file("Sauvegardes", b"x");
        assert_eq!(pc.remove(pc.find()).failed, ["Perdu"]);
        assert_eq!(pc.find().len(), 1);
    }

    #[test]
    fn doubt_is_not_a_proof() {
        let dir = TempDir::new();
        assert_eq!(missing_folder(&dir.0), None);
        let missing = missing_folder(&dir.0.join(r"a\b\c.exe"));
        assert_eq!(missing, Some(dir.0.join("a")));
        assert_eq!(missing_folder(Path::new(r"relatif\a.exe")), None);
        assert_eq!(missing_folder(Path::new(r"\\serveur\partage\a.exe")), None);
        // Jonction vers un dossier disparu.
        let target = dir.0.join("cible");
        std::fs::create_dir(&target).unwrap();
        junction(&dir.0.join("lien"), &target);
        std::fs::remove_dir(&target).unwrap();
        assert_eq!(missing_folder(&dir.0.join(r"lien\a.exe")), None);
    }
}
