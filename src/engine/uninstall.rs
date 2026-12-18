//! Désinstallation complète : lance le désinstalleur fourni par l'éditeur, attend
//! la fin, puis cherche ce qu'il a oublié.
//!
//! Le désinstalleur de l'éditeur reste indispensable : lui seul sait retirer ses
//! services, ses pilotes et ses composants partagés. Effacer les fichiers à sa
//! place laisserait des réglages de Windows pointer dans le vide.

use super::leftovers::{self, Kind, Leftover, Proof, Sources, Trace};
use super::task::Progress;
use super::util::{self, env_path, is_inside, is_protected};
use super::{deep, places, startup, store, winapi};
use crate::msg;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows_registry::Key;

#[derive(Clone)]
pub struct Software {
    pub name: String,
    pub publisher: String,
    pub version: String,
    /// Taille annoncée par l'éditeur, quand il la donne.
    pub size: Option<u64>,
    /// Sert à d'autres logiciels, ou au matériel : à ne pas retirer à la légère.
    pub component: bool,
    pub removal: Removal,
    location: Option<PathBuf>,
    icon: Option<(PathBuf, i32)>,
    /// Image d'une application du Store.
    pub logo: Option<PathBuf>,
    key: String,
    all_users: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Removal {
    /// Programme de l'éditeur et ses options.
    Command(PathBuf, String),
    /// Le désinstalleur a disparu : il faut retirer le logiciel nous-mêmes.
    Missing(PathBuf),
    /// Application que Windows retire lui-même ; vient-elle du Microsoft Store ?
    Package { from_store: bool },
}

/// Étape pendant laquelle la fenêtre du désinstalleur est ouverte.
pub const WAITING: &str = msg!("Désinstallation en cours");

pub enum Outcome {
    /// Désinstallé ; `None` s'il n'en reste rien.
    Done(Option<Box<Leftover>>),
    /// Toujours présent : annulé par l'utilisateur, ou pas encore fini.
    StillThere,
    /// Le désinstalleur ne s'est pas ouvert.
    NotStarted,
    /// Windows n'a pas voulu retirer cette application.
    Refused,
}

/// Logiciels classiques et applications du Store, par ordre alphabétique.
pub fn everything() -> Vec<Software> {
    let mut all = list();
    all.extend(store::list().into_iter().map(from_package));
    all.sort_by_key(|s| s.name.to_lowercase());
    all
}

fn from_package(app: store::App) -> Software {
    Software {
        name: app.name,
        publisher: app.publisher,
        version: app.version,
        size: app.size,
        component: app.component,
        removal: Removal::Package {
            from_store: app.from_store,
        },
        location: None,
        icon: None,
        logo: app.logo,
        key: app.id,
        all_users: false,
    }
}

/// Logiciels classiques, par ordre alphabétique.
pub fn list() -> Vec<Software> {
    list_in(&Sources::of_this_pc())
}

/// Dossiers des logiciels installés, sur tous les disques.
pub fn folders() -> Vec<PathBuf> {
    let sources = Sources::of_this_pc();
    folders_of(&list_in(&sources), &sources)
}

pub(super) fn folders_of(list: &[Software], sources: &Sources) -> Vec<PathBuf> {
    list.iter()
        .filter_map(|software| own_folder(software, &sources.containers))
        .collect()
}

fn list_in(sources: &Sources) -> Vec<Software> {
    let mut found = Vec::new();
    for (path, all_users) in &sources.uninstall {
        let Ok(list) = leftovers::root(*all_users).open(path) else {
            continue;
        };
        let Ok(names) = list.keys() else { continue };
        for name in names {
            if let Ok(entry) = list.open(&name) {
                let key = format!(r"{path}\{name}");
                found.extend(read(&entry, &name, key, *all_users));
            }
        }
    }
    found.sort_by_key(|s| s.name.to_lowercase());
    found
}

fn read(entry: &Key, id: &str, key: String, all_users: bool) -> Option<Software> {
    let text = |name| {
        let value = entry.get_string(name).unwrap_or_default();
        value.trim().to_owned()
    };
    let flag = |name| entry.get_u32(name).is_ok_and(|v| v == 1);
    let name = text("DisplayName");
    // Morceaux de Windows, mises à jour et modules rattachés à un autre logiciel.
    if name.is_empty()
        || flag("SystemComponent")
        || flag("NoRemove")
        || !text("ParentKeyName").is_empty()
    {
        return None;
    }

    let folder = text("InstallLocation");
    let folder = PathBuf::from(startup::expand_variables(folder.trim_matches('"')));
    let location = folder.is_absolute().then(|| util::real_path(&folder));

    let removal = if flag("WindowsInstaller") && is_product_code(id) {
        // Logiciel au format MSI : Windows Installer est son désinstalleur.
        // L'utilisateur a déjà confirmé ici, d'où /passive.
        let options = format!("/x {id} /passive /norestart");
        Removal::Command(system_program("msiexec.exe")?, options)
    } else {
        let (program, options) = split_command(&text("UninstallString"))?;
        if leftovers::missing_folder(&program).is_some() {
            // Plus rien sur le disque : c'est l'affaire de la page des restes.
            if location
                .as_ref()
                .is_none_or(|l| leftovers::missing_folder(l).is_some())
            {
                return None;
            }
            Removal::Missing(program)
        } else {
            Removal::Command(program, options)
        }
    };
    Some(Software {
        publisher: text("Publisher"),
        version: text("DisplayVersion"),
        size: entry
            .get_u32("EstimatedSize")
            .ok()
            .filter(|&kib| kib > 0)
            .map(|kib| u64::from(kib) * 1024),
        component: is_component(&name),
        removal,
        location,
        icon: split_icon(&text("DisplayIcon")),
        logo: None,
        name,
        key,
        all_users,
    })
}

/// « {8 chiffres-4-4-4-12} ». Ce texte finit dans une commande : rien d'autre n'est accepté.
fn is_product_code(id: &str) -> bool {
    let inside = id.strip_prefix('{').and_then(|id| id.strip_suffix('}'));
    inside.is_some_and(|id| {
        let parts: Vec<&str> = id.split('-').collect();
        let hexadecimal = |c: char| c.is_ascii_hexdigit();
        parts.iter().map(|part| part.len()).eq([8, 4, 4, 4, 12])
            && parts.iter().all(|part| part.chars().all(hexadecimal))
    })
}

fn system_program(name: &str) -> Option<PathBuf> {
    Some(env_path("SystemRoot")?.join("System32").join(name))
}

/// Sépare le programme de ses options. Beaucoup d'éditeurs oublient les
/// guillemets, même quand le chemin contient des espaces.
fn split_command(command: &str) -> Option<(PathBuf, String)> {
    let command = startup::expand_variables(command.trim());
    let (program, options) = match command.strip_prefix('"') {
        Some(rest) => rest.split_once('"')?,
        None => {
            let lower = command.to_ascii_lowercase();
            let ends: Vec<usize> = lower
                .match_indices(".exe")
                .map(|(start, _)| start + 4)
                .filter(|&end| command[end..].is_empty() || command[end..].starts_with(' '))
                .collect();
            let exists = |end: &&usize| Path::new(&command[..**end]).is_file();
            let end = *ends.iter().find(exists).or(ends.first())?;
            command.split_at(end)
        }
    };
    let path = PathBuf::from(program);
    let path = if path.is_absolute() {
        path
    } else {
        // « rundll32.exe » : seuls les programmes de Windows sont admis sans chemin.
        let path = system_program(path.file_name()?.to_str()?)?;
        path.is_file().then_some(path)?
    };
    Some((path, options.trim().to_owned()))
}

/// `C:\x.exe,-3` : fichier, puis numéro de l'icône.
fn split_icon(text: &str) -> Option<(PathBuf, i32)> {
    let text = startup::expand_variables(text);
    let (path, index) = match text.rsplit_once(',') {
        Some((path, index)) if index.trim().parse::<i32>().is_ok() => {
            (path, index.trim().parse().unwrap_or(0))
        }
        _ => (text.as_str(), 0),
    };
    let path = PathBuf::from(path.trim().trim_matches('"'));
    path.is_absolute().then_some((path, index))
}

fn is_component(name: &str) -> bool {
    const PARTS: [&str; 12] = [
        "visual c++",
        "redistributable",
        "microsoft .net",
        "microsoft asp.net",
        "windows desktop runtime",
        "webview2",
        "windows sdk",
        "windows software development kit",
        "driver",
        "pilote",
        "chipset",
        "physx",
    ];
    let name = name.to_lowercase();
    PARTS.iter().any(|part| name.contains(part))
}

impl Software {
    #[cfg(test)]
    pub fn example(name: &str) -> Self {
        Self {
            name: name.into(),
            publisher: "Studio Exemple".into(),
            version: "2.1".into(),
            size: Some(name.len() as u64 * (30 << 20)),
            component: false,
            removal: Removal::Command(r"C:\absent\u.exe".into(), String::new()),
            location: None,
            icon: None,
            logo: None,
            key: String::new(),
            all_users: false,
        }
    }

    pub fn picture(&self) -> Option<winapi::Picture> {
        let (path, index) = self.icon.as_ref()?;
        winapi::icon(path, *index)
    }

    /// Installé pour tous les comptes : il faut être administrateur pour en retirer
    /// toutes les traces. Autant le demander une seule fois, au début.
    pub fn needs_admin(&self) -> bool {
        self.all_users
    }

    /// Désigne ce logiciel d'un lancement à l'autre.
    pub fn id(&self) -> String {
        let account = if self.all_users { "pc" } else { "compte" };
        format!("{account}:{}", self.key)
    }

    /// Chemins qui prouvent qu'un dossier sert à ce logiciel.
    fn paths(&self) -> impl Iterator<Item = &Path> {
        let program = match &self.removal {
            Removal::Command(path, _) | Removal::Missing(path) => Some(path.as_path()),
            Removal::Package { .. } => None,
        };
        let icon = self.icon.as_ref().map(|(path, _)| path.as_path());
        let location = self.location.as_deref();
        location.into_iter().chain(icon).chain(program)
    }
}

/// Lance la désinstallation et attend la fin. `progress.cancel()` arrête
/// seulement l'attente : on vérifie alors tout de suite.
///
/// Avec `forced`, se passe du désinstalleur : utile quand il est abîmé.
pub fn uninstall(software: &Software, forced: bool, progress: &Progress) -> Outcome {
    if let Removal::Package { .. } = software.removal {
        progress.begin_stage(msg!("Désinstallation par Windows"), 0);
        return if store::remove(&software.key) {
            Outcome::Done(None)
        } else {
            Outcome::Refused
        };
    }
    uninstall_in(software, forced, &Sources::of_this_pc(), progress)
}

fn uninstall_in(
    software: &Software,
    forced: bool,
    sources: &Sources,
    progress: &Progress,
) -> Outcome {
    progress.begin_stage(msg!("Préparation"), 0);
    // À relever avant : ensuite, plus rien ne relie ces traces au logiciel.
    let before = footprint(software, forced, sources);
    if let Removal::Command(program, options) = &software.removal
        && !forced
    {
        let Some(launched) = winapi::launch(program, options) else {
            return Outcome::NotStarted;
        };
        progress.begin_stage(WAITING, 0);
        wait(&launched, &before.proof, progress);
        progress.resume();
    }
    finish(before, software, sources, progress)
}

/// Cherche les restes d'un logiciel dont on avait relevé l'empreinte.
fn finish(
    before: Leftover,
    software: &Software,
    sources: &Sources,
    progress: &Progress,
) -> Outcome {
    if !before.proof.holds(&before.folder) {
        return Outcome::StillThere;
    }
    let mut installed = list_in(sources);
    installed.retain(|s| s.id() != software.id());
    let folder = before.folder.clone();
    let mut rest = remaining(before, &installed, &sources.data);
    if rest.program.is_none() && folder.exists() {
        // Dossier partagé, ou trop gros pour être vérifié : ce qui le désigne peut
        // appartenir à un autre logiciel.
        rest.folder = PathBuf::new();
    }
    let others: Vec<(String, String)> = installed
        .iter()
        .map(|s| (s.name.clone(), s.publisher.clone()))
        .collect();
    let mut names = vec![software.name.clone()];
    // Le nom du dossier est souvent plus court : « Dessin Pro Édition 2024 ».
    if shares_a_word(&folder, &software.name) {
        let name = folder.file_name().unwrap_or_default();
        names.push(name.to_string_lossy().into_owned());
    }
    let identity = deep::Identity::new(&names, &software.publisher, &others);
    let mut folders = folders_of(&installed, sources);
    if rest.folder.as_os_str().is_empty() && folder.exists() {
        folders.push(folder);
    }
    deep::complete(&mut rest, &identity, &folders, sources, progress);
    Outcome::Done((!rest.is_empty()).then(|| Box::new(rest)))
}

/// Attend le désinstalleur et les programmes qu'il a ouverts : la plupart se
/// recopient dans un dossier temporaire, puis rendent la main aussitôt.
fn wait(launched: &winapi::Launched, proof: &Proof, progress: &Progress) {
    const STEP: Duration = Duration::from_millis(300);
    const CALM: Duration = Duration::from_secs(2);
    /// Certains ouvrent une page Internet en partant, et restent ouverts derrière.
    const UNREGISTERED: Duration = Duration::from_secs(10);
    let mut family = HashSet::from([launched.pid()]);
    let mut last_alive = Instant::now();
    let mut gone_since = None;
    while !progress.cancelled() {
        std::thread::sleep(STEP);
        let processes = winapi::processes();
        // Les enfants peuvent être listés avant leur parent.
        loop {
            let before = family.len();
            for process in &processes {
                if family.contains(&process.parent) {
                    family.insert(process.pid);
                }
            }
            if family.len() == before {
                break;
            }
        }
        if launched.is_running() || processes.iter().any(|p| family.contains(&p.pid)) {
            last_alive = Instant::now();
        }
        if proof.holds(Path::new("")) {
            let since = *gone_since.get_or_insert_with(Instant::now);
            if since.elapsed() > UNREGISTERED {
                return;
            }
        }
        if last_alive.elapsed() > CALM {
            return;
        }
    }
}

/// Tout ce qui se rattache au logiciel, tant qu'il est encore installé.
fn footprint(software: &Software, forced: bool, sources: &Sources) -> Leftover {
    let folder = own_folder(software, &sources.containers);
    let mut traces = Vec::new();
    if let Some(folder) = &folder {
        for (key, all_users) in &sources.run {
            let Ok(run) = leftovers::root(*all_users).open(key) else {
                continue;
            };
            let Ok(values) = run.values() else { continue };
            for (value, command) in values {
                let program = String::try_from(command)
                    .ok()
                    .and_then(|c| startup::program_of(&c));
                if program.is_some_and(|p| is_inside(&p, folder)) {
                    let key = key.clone();
                    traces.push(Trace {
                        kind: Kind::Startup { key, value },
                        all_users: *all_users,
                    });
                }
            }
        }
        for link in leftovers::read_links(&sources.shortcuts) {
            if is_inside(&link.target, folder) {
                traces.push(Trace {
                    kind: Kind::Shortcut(link.path),
                    all_users: link.all_users,
                });
            }
        }
    }
    let proof = match &software.removal {
        Removal::Command(..) if !forced => Proof::Unregistered {
            key: software.key.clone(),
            all_users: software.all_users,
        },
        removal => {
            traces.push(Trace {
                kind: Kind::Listed {
                    title: software.name.clone(),
                    key: software.key.clone(),
                },
                all_users: software.all_users,
            });
            match removal {
                Removal::Missing(program) => Proof::Missing(program.clone()),
                Removal::Command(..) | Removal::Package { .. } => Proof::Forced,
            }
        }
    };
    Leftover {
        program: folder.clone().map(|f| (f, 0)),
        folder: folder.unwrap_or_default(),
        proof,
        traces,
        publisher: software.publisher.clone(),
        ..Leftover::empty(&software.name)
    }
}

/// Dossier propre au logiciel. Un éditeur peut annoncer n'importe quoi, par
/// exemple « Téléchargements » : au moindre doute, on ne propose aucun dossier.
fn own_folder(software: &Software, containers: &[PathBuf]) -> Option<PathBuf> {
    let parent_of = |path: &Path| path.parent().map(Path::to_path_buf);
    let icon = software.icon.as_ref().map(|(path, _)| path.as_path());
    let program = match &software.removal {
        Removal::Command(path, _) | Removal::Missing(path) => Some(path.as_path()),
        Removal::Package { .. } => None,
    };
    let candidates = [
        software.location.clone(),
        icon.and_then(parent_of),
        program.and_then(parent_of),
    ];
    let shared: Vec<PathBuf> = [
        env_path("SystemRoot"),
        env_path("CommonProgramFiles"),
        env_path("CommonProgramFiles(x86)"),
        env_path("ProgramData").map(|p| p.join("Package Cache")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let personal = places::personal_folders();
    candidates.into_iter().flatten().find_map(|path| {
        // Retire le « \ » final.
        let path: PathBuf = util::real_path(&path).components().collect();
        let root = path.ancestors().last()?;
        let real_folder = std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_dir());
        let own = path.is_absolute()
            && real_folder
            && winapi::is_fixed_drive(root)
            && path != root
            && !shared.iter().any(|s| is_inside(&path, s))
            && !containers.iter().any(|c| is_inside(c, &path))
            && !personal.iter().any(|(_, p)| is_inside(p, &path));
        // Hors des endroits réservés aux logiciels, le nom doit correspondre.
        let reserved = is_protected(&path)
            || containers
                .iter()
                .any(|c| path.parent() == Some(c) && !is_home(c));
        (own && (reserved || shares_a_word(&path, &software.name))).then_some(path)
    })
}

fn is_home(path: &Path) -> bool {
    std::env::home_dir().is_some_and(|home| home == path)
}

/// Le nom du dossier et celui du logiciel ont-ils un vrai mot en commun ?
fn shares_a_word(folder: &Path, name: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| word.chars().count() >= 3)
            .map(str::to_owned)
            .collect()
    };
    let folder = words(&folder.file_name().unwrap_or_default().to_string_lossy());
    words(name).iter().any(|word| folder.contains(word))
}

/// Ce qui est encore là, sans toucher à ce qu'un autre logiciel utilise.
fn remaining(mut left: Leftover, installed: &[Software], data: &[PathBuf]) -> Leftover {
    let own_key = left.traces.iter().find_map(|t| match &t.kind {
        Kind::Listed { key, .. } => Some(key.clone()),
        _ => None,
    });
    let others: Vec<&Software> = installed
        .iter()
        .filter(|s| own_key.as_ref() != Some(&s.key))
        .collect();

    let folder = left.folder.clone();
    let used = others.iter().any(|other| {
        let inside = other.paths().any(|path| is_inside(path, &folder));
        let location = other.location.as_ref();
        inside || location.is_some_and(|l| is_inside(&folder, l) && l.components().count() > 3)
    });
    if used {
        left.program = None;
        // Ces raccourcis peuvent ouvrir l'autre logiciel.
        left.traces
            .retain(|t| matches!(t.kind, Kind::Listed { .. }));
    }
    left.traces.retain(|trace| match &trace.kind {
        Kind::Shortcut(path) => std::fs::symlink_metadata(path).is_ok(),
        Kind::Startup { key, value } => leftovers::root(trace.all_users)
            .open(key)
            .is_ok_and(|key| key.get_value(value).is_ok()),
        _ => true,
    });
    left.program = left
        .program
        .and_then(|(path, _)| leftovers::survey(&path).map(|s| (path, s.size)));

    let taken: HashSet<String> = others
        .iter()
        .flat_map(|o| {
            let folder = o.location.as_ref().and_then(|l| l.file_name());
            let folder = folder.map(|f| f.to_string_lossy().to_lowercase());
            [Some(o.name.to_lowercase()), folder]
        })
        .flatten()
        .collect();
    left.data = leftovers::data_folders(&left, data);
    left.data.retain(|(path, _)| {
        let name = path.file_name().unwrap_or_default();
        let program = left.program.as_ref();
        !taken.contains(&name.to_string_lossy().to_lowercase())
            && program.is_none_or(|(p, _)| !is_inside(path, p) && !is_inside(p, path))
    });
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::{TempDir, TestKey};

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

        fn sources(&self) -> Sources {
            Sources {
                uninstall: vec![(format!(r"{}\Uninstall", self.key.0), false)],
                run: vec![(format!(r"{}\Run", self.key.0), false)],
                shortcuts: vec![(self.dir.0.join("Bureau"), false)],
                data: vec![self.dir.0.join("Reglages")],
                containers: vec![self.dir.0.join("Programmes")],
                programs: vec![self.dir.0.join("Programmes")],
                ..Sources::default()
            }
        }

        /// Logiciel d'essai complet : dossier, raccourci, démarrage et réglages.
        fn install(&self, name: &str, uninstaller: &str) -> PathBuf {
            let program = self
                .dir
                .file(&format!("Programmes/{name}/{name}.exe"), b"balai-test");
            self.dir
                .file(&format!("Reglages/{name}/r.ini"), b"balai-test");
            let shortcut = self.dir.0.join(format!(r"Bureau\{name}.lnk"));
            winapi::create_shortcut(&shortcut, &program);
            let run = self.key.1.create("Run").unwrap();
            run.set_string(name, program.display().to_string()).unwrap();
            let entry = self.key.1.create(format!(r"Uninstall\{name}")).unwrap();
            let folder = program.parent().unwrap().to_path_buf();
            for (key, value) in [
                ("DisplayName", name),
                ("UninstallString", uninstaller),
                ("InstallLocation", &folder.display().to_string()),
            ] {
                entry.set_string(key, value).unwrap();
            }
            folder
        }

        /// Désinstalleur négligent : il n'efface que sa ligne dans la liste.
        fn careless(&self, name: &str) -> String {
            let key = format!(r"HKCU\{}\Uninstall\{name}", self.key.0);
            format!(r"reg.exe delete {key} /f")
        }

        fn only(&self) -> Software {
            let mut list = list_in(&self.sources());
            assert_eq!(list.len(), 1);
            list.remove(0)
        }
    }

    fn rest(outcome: Outcome) -> Leftover {
        match outcome {
            Outcome::Done(Some(left)) => *left,
            Outcome::Done(None) => panic!("aucun reste trouvé"),
            Outcome::StillThere => panic!("toujours installé"),
            Outcome::NotStarted | Outcome::Refused => panic!("désinstalleur pas lancé"),
        }
    }

    #[test]
    fn uninstalling_finds_what_the_publisher_forgot() {
        let pc = FakePc::new();
        let folder = pc.install("Dessin", &pc.careless("Dessin"));
        let progress = Progress::default();
        let left = rest(uninstall_in(&pc.only(), false, &pc.sources(), &progress));
        assert_eq!(left.traces.len(), 2, "raccourci et démarrage");
        assert_eq!(left.program, Some((folder.clone(), 10)));
        assert_eq!(left.data.len(), 1);
        assert!(folder.exists(), "rien n'est retiré sans accord");

        let backups = pc.dir.0.join("Sauvegardes");
        let report = leftovers::remove_with(vec![left], Some(&backups), &progress);
        assert!(report.failed.is_empty());
        assert!(!folder.exists() && !pc.dir.0.join(r"Bureau\Dessin.lnk").exists());
        assert!(!pc.dir.0.join(r"Reglages\Dessin").exists());
        assert!(pc.dir.0.join("Programmes").exists());
    }

    #[test]
    fn a_cancelled_uninstallation_removes_nothing() {
        let pc = FakePc::new();
        // « whoami » se ferme aussitôt sans rien désinstaller.
        pc.install("Jeu", "whoami.exe /user");
        let outcome = uninstall_in(&pc.only(), false, &pc.sources(), &Progress::default());
        assert!(matches!(outcome, Outcome::StillThere));
        assert_eq!(list_in(&pc.sources()).len(), 1);
    }

    #[test]
    fn a_lost_uninstaller_is_replaced() {
        let pc = FakePc::new();
        let lost = pc.dir.0.join(r"Programmes\Photo\unins.exe");
        let folder = pc.install("Photo", &lost.display().to_string());
        let software = pc.only();
        assert_eq!(software.removal, Removal::Missing(lost));
        let progress = Progress::default();
        let left = rest(uninstall_in(&software, false, &pc.sources(), &progress));
        assert_eq!(left.traces.len(), 3);
        let backups = pc.dir.0.join("Sauvegardes");
        let report = leftovers::remove_with(vec![left], Some(&backups), &progress);
        assert!(report.failed.is_empty());
        assert!(!folder.exists() && list_in(&pc.sources()).is_empty());
    }

    #[test]
    fn a_broken_uninstaller_can_be_bypassed() {
        let pc = FakePc::new();
        // Se ferme sans rien faire : le logiciel reste là.
        let folder = pc.install("Cassé", "whoami.exe /user");
        pc.dir.file("Programmes/Commun/Cassé/module.bin", b"x");
        let progress = Progress::default();
        let left = rest(uninstall_in(&pc.only(), true, &pc.sources(), &progress));
        assert!(
            left.traces
                .iter()
                .any(|t| matches!(t.kind, Kind::Listed { .. }))
        );
        assert_eq!(left.program.as_ref().unwrap().0, folder);
        assert_eq!(left.related.len(), 1, "module rangé ailleurs");
        let backups = pc.dir.0.join("Sauvegardes");
        let report = leftovers::remove_with(vec![left], Some(&backups), &progress);
        assert!(report.failed.is_empty());
        assert!(!folder.exists() && list_in(&pc.sources()).is_empty());
    }

    #[test]
    fn folders_used_by_another_software_are_kept() {
        let pc = FakePc::new();
        pc.install("Suite", &pc.careless("Suite"));
        // Un module installé dans le dossier de la suite.
        let module = pc.dir.file("Programmes/Suite/module/m.exe", b"x");
        let entry = pc.key.1.create(r"Uninstall\Module").unwrap();
        entry.set_string("DisplayName", "Module").unwrap();
        entry
            .set_string("UninstallString", module.display().to_string())
            .unwrap();
        let suite = list_in(&pc.sources())
            .into_iter()
            .find(|s| s.name == "Suite")
            .unwrap();
        let left = rest(uninstall_in(
            &suite,
            false,
            &pc.sources(),
            &Progress::default(),
        ));
        assert!(left.program.is_none() && left.traces.is_empty());
        assert!(module.exists());
    }

    #[test]
    fn shared_folders_are_never_taken_for_a_software() {
        let pc = FakePc::new();
        pc.install("Outil", &pc.careless("Outil"));
        let mut software = pc.only();
        let home = std::env::home_dir().unwrap();
        let sources = Sources::of_this_pc();
        software.icon = None;
        for folder in [
            home.clone(),
            home.join("AppData"),
            env_path("ProgramFiles").unwrap(),
            env_path("SystemRoot").unwrap().join("System32"),
            PathBuf::from(r"C:\"),
            // Dossier quelconque, sans rapport avec le nom.
            pc.dir.0.join("Bureau"),
        ] {
            software.location = Some(folder.clone());
            assert_eq!(
                own_folder(&software, &sources.containers),
                None,
                "{folder:?}"
            );
        }
    }

    #[test]
    fn commands_are_split_like_windows_does() {
        let (program, options) = split_command(r#""C:\a b\u.exe" /S _?=C:\a b"#).unwrap();
        assert_eq!(program, Path::new(r"C:\a b\u.exe"));
        assert_eq!(options, r"/S _?=C:\a b");
        let (program, options) = split_command(r"C:\a b\u.exe --uninstall").unwrap();
        assert_eq!(program, Path::new(r"C:\a b\u.exe"));
        assert_eq!(options, "--uninstall");
        assert!(split_command("inconnu-au-bataillon.exe /x").is_none());
        assert_eq!(split_icon(r"C:\x.exe,-3"), Some((r"C:\x.exe".into(), -3)));
        assert_eq!(split_icon(r#""C:\x.ico""#), Some((r"C:\x.ico".into(), 0)));
    }

    #[test]
    fn icons_are_readable() {
        let explorer = env_path("SystemRoot").unwrap().join("explorer.exe");
        let picture = winapi::icon(&explorer, 0).unwrap();
        assert_eq!(picture.rgba.len(), picture.side * picture.side * 4);
        assert!(picture.rgba.iter().any(|&b| b != 0));
        assert!(winapi::icon(Path::new(r"C:\absent.exe"), 0).is_none());
    }

    #[test]
    fn only_real_product_codes_reach_the_command() {
        assert!(is_product_code("{90160000-008C-0000-1000-0000000FF1CE}"));
        for id in [
            "{90160000-008C-0000-1000-0000000FF1CE} TRANSFORMS=x.mst",
            "{90160000-008C-0000-1000-0000000FF1CG}",
            "{}",
            "Logiciel",
        ] {
            assert!(!is_product_code(id), "{id}");
        }
    }
}
