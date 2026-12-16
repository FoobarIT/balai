//! Trouve les programmes qui utilisent un fichier, un dossier ou un disque, et
//! empêchent de le supprimer, de le déplacer ou de l'éjecter.

use super::task::Progress;
use super::util::{self, is_windows_folder};
use super::winapi::{self, FileUse};
use crate::msg;
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Interroger Windows prend quelques dizaines de millisecondes par élément. Au-delà,
/// seuls les éléments qu'un essai rapide trouve verrouillés sont vérifiés.
const CHECKED_FULLY: usize = 1000;

/// Temps laissé à un logiciel pour se fermer, par exemple pour enregistrer.
const CLOSING_TIME: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    App,
    /// L'Explorateur : seules ses fenêtres peuvent être fermées, car il est aussi le bureau.
    Explorer,
    /// Fait partie de Windows : l'arrêter de force serait dangereux.
    Windows,
    /// Windows refuse de dire de quel programme il s'agit sans droits d'administrateur.
    Unknown,
    Ourselves,
}

#[derive(Clone)]
pub struct Blocker {
    pub pid: u32,
    /// Avec `pid`, désigne ce programme et aucun autre.
    pub started: u64,
    pub name: String,
    pub kind: Kind,
    /// A une fenêtre à laquelle demander de se fermer.
    pub has_window: bool,
    /// Ce qu'il utilise dans l'endroit demandé.
    pub files: Vec<PathBuf>,
}

#[derive(Default)]
pub struct Found {
    /// Pourquoi Balai ne supprimera pas cet élément ; il n'a alors rien cherché.
    pub refusal: Option<&'static str>,
    pub missing: bool,
    pub blockers: Vec<Blocker>,
    /// Éléments que l'utilisateur n'a pas le droit de modifier.
    pub denied: u64,
    /// Windows refusera la suppression tant que rien n'est fermé.
    pub locked: bool,
    /// Trop d'éléments pour les vérifier un par un.
    pub quick: bool,
}

#[derive(Default)]
struct Walk {
    all: Mutex<Vec<PathBuf>>,
    locked: Mutex<Vec<PathBuf>>,
    denied: AtomicU64,
}

/// Renvoie `None` si la recherche a été annulée.
pub fn find(target: &Path, progress: &Progress) -> Option<Found> {
    progress.begin_stage(msg!("Recherche du logiciel responsable"), 0);
    let Ok(meta) = std::fs::symlink_metadata(target) else {
        return Some(Found {
            missing: true,
            ..Found::default()
        });
    };
    let refusal = util::deletion_refusal(target);
    if refusal.is_some() {
        return Some(Found {
            refusal,
            ..Found::default()
        });
    }
    let walk = Walk::default();
    let is_folder = meta.is_dir();
    walk.add(target);
    if is_folder {
        walk.folder(target, progress);
    }
    if progress.cancelled() {
        return None;
    }

    let locked_items = walk.locked.into_inner().unwrap();
    let mut locked = !locked_items.is_empty();
    let all = walk.all.into_inner().unwrap();
    let quick = all.len() > CHECKED_FULLY;
    let mut checked = all;
    if quick {
        checked = locked_items;
        checked.truncate(CHECKED_FULLY);
        checked.push(target.to_path_buf());
    }
    let users: Vec<(u32, PathBuf)> = checked
        .into_par_iter()
        .filter(|_| !progress.cancelled())
        .flat_map_iter(|path| {
            let pids = winapi::file_users(&path);
            pids.into_iter().map(move |pid| (pid, path.clone()))
        })
        .collect();
    let mut by_program: BTreeMap<u32, Vec<PathBuf>> = BTreeMap::new();
    for (pid, path) in users {
        by_program.entry(pid).or_default().push(path);
    }
    if is_folder {
        // Les programmes lancés depuis ce dossier, et ceux qui y ont pris un composant.
        for (pid, path) in winapi::loaded_from(target) {
            by_program.entry(pid).or_default().push(path);
            locked = true;
        }
    }
    if progress.cancelled() {
        return None;
    }

    let names: BTreeMap<u32, String> = winapi::processes()
        .into_iter()
        .map(|p| (p.pid, p.name))
        .collect();
    let mut blockers: Vec<Blocker> = by_program
        .into_iter()
        // Fermé depuis : il ne bloque plus rien.
        .filter_map(|(pid, files)| Some(describe(pid, names.get(&pid)?, files)))
        .collect();
    blockers.sort_by_key(|b| std::cmp::Reverse(b.files.len()));
    Some(Found {
        refusal: None,
        missing: false,
        blockers,
        denied: walk.denied.into_inner(),
        locked,
        quick,
    })
}

pub enum Deletion {
    Done,
    /// Rien n'a été tenté : des programmes sont encore ouverts, ou l'endroit est protégé.
    Blocked(Found),
    /// Windows a refusé.
    Refused(Found),
}

/// Demande à ces programmes de se fermer, tous à la fois.
pub fn close_all(programs: &[Blocker], progress: &Progress) {
    progress.begin_stage(msg!("Fermeture des logiciels"), 0);
    programs.par_iter().for_each(|b| b.close(progress));
}

/// Met l'élément à la Corbeille, si plus rien ne le bloque. Renvoie `None` si
/// l'utilisateur a annulé.
pub fn delete(target: &Path, progress: &Progress) -> Option<Deletion> {
    let found = find(target, progress)?;
    if found.missing {
        return Some(Deletion::Done);
    }
    // Essayer quand même pourrait ne vider le dossier qu'à moitié.
    if found.locked || found.refusal.is_some() {
        return Some(Deletion::Blocked(found));
    }
    winapi::recycle_shared(vec![target.to_path_buf()], progress);
    if std::fs::symlink_metadata(target).is_err() {
        return Some(Deletion::Done);
    }
    find(target, progress).map(Deletion::Refused)
}

impl Walk {
    fn add(&self, path: &Path) {
        self.all.lock().unwrap().push(path.to_path_buf());
        match winapi::file_use(path) {
            FileUse::Free => {}
            FileUse::Locked => self.locked.lock().unwrap().push(path.to_path_buf()),
            FileUse::Denied => {
                self.denied.fetch_add(1, Relaxed);
            }
        }
    }

    fn folder(&self, folder: &Path, progress: &Progress) {
        if progress.cancelled() {
            return;
        }
        let Ok(entries) = std::fs::read_dir(folder) else {
            self.denied.fetch_add(1, Relaxed);
            return;
        };
        let entries: Vec<_> = entries.flatten().collect();
        entries.into_par_iter().for_each(|entry| {
            let Ok(meta) = entry.metadata() else { return };
            let path = entry.path();
            self.add(&path);
            // Un lien mène ailleurs : ce qui s'y passe ne bloque pas ce dossier.
            if meta.is_dir() && !meta.is_symlink() {
                self.folder(&path, progress);
            } else {
                progress.add(1, meta.len());
            }
        });
    }
}

fn describe(pid: u32, exe_name: &str, mut files: Vec<PathBuf>) -> Blocker {
    files.sort();
    files.dedup();
    let details = winapi::process_details(pid);
    let exe = details.as_ref().map(|d| d.exe.as_path());
    let kind = match exe {
        _ if pid == std::process::id() => Kind::Ourselves,
        // Le noyau de Windows.
        _ if pid <= 4 => Kind::Windows,
        None => Kind::Unknown,
        Some(exe) if is_explorer(exe) => Kind::Explorer,
        Some(exe) if is_windows_folder(exe) => Kind::Windows,
        Some(_) => Kind::App,
    };
    let description = exe.and_then(winapi::file_description);
    Blocker {
        pid,
        started: details.map_or(0, |d| d.started),
        name: description.unwrap_or_else(|| exe_name.to_owned()),
        kind,
        has_window: !winapi::windows_of(pid, kind == Kind::Explorer).is_empty(),
        files,
    }
}

fn is_explorer(exe: &Path) -> bool {
    let explorer = util::env_path("SystemRoot").map(|w| w.join("explorer.exe"));
    explorer.is_some_and(|e| util::is_inside(exe, &e))
}

impl Blocker {
    /// Demander poliment : le logiciel peut proposer d'enregistrer, ou refuser.
    pub fn can_close(&self) -> bool {
        self.has_window && !matches!(self.kind, Kind::Ourselves | Kind::Unknown)
    }

    pub fn can_force(&self) -> bool {
        self.kind == Kind::App
    }

    /// C'est bien le même programme, pas un autre qui aurait repris son numéro.
    fn is_running(&self) -> bool {
        winapi::process_details(self.pid).is_some_and(|d| d.started == self.started)
    }

    /// Demande au logiciel de se fermer, et lui laisse un peu de temps.
    pub fn close(&self, progress: &Progress) {
        if !self.can_close() || !self.is_running() {
            return;
        }
        let explorer = self.kind == Kind::Explorer;
        for window in winapi::windows_of(self.pid, explorer) {
            winapi::close_window(window);
        }
        let start = Instant::now();
        while start.elapsed() < CLOSING_TIME && !progress.cancelled() && self.is_running() {
            if explorer && winapi::windows_of(self.pid, true).is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Arrête le programme sans lui laisser le temps d'enregistrer.
    pub fn force(&self) {
        if self.can_force() {
            winapi::stop_process(self.pid, self.started);
        }
    }

    pub fn is_same(&self, other: &Self) -> bool {
        (self.pid, self.started) == (other.pid, other.started)
    }
}

#[cfg(test)]
pub mod testing {
    use crate::engine::util::{env_path, testing::TempDir};
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command, Stdio};

    /// Vrai programme, sans fenêtre, lancé depuis `Outil` et installé dans `Travail`.
    pub struct Busy(pub Child);

    impl Busy {
        pub fn in_folder(dir: &TempDir) -> Self {
            const NO_WINDOW: u32 = 0x0800_0000;
            let work = dir.file("Travail/notes.txt", b"x");
            let exe = dir.file("Outil/occupe.exe", b"");
            let ping = env_path("SystemRoot").unwrap().join(r"System32\ping.exe");
            std::fs::copy(ping, &exe).unwrap();
            let child = Command::new(&exe)
                .args(["-n", "120", "127.0.0.1"])
                .current_dir(work.parent().unwrap())
                .stdout(Stdio::null())
                .creation_flags(NO_WINDOW)
                .spawn()
                .unwrap();
            std::thread::sleep(std::time::Duration::from_millis(300));
            Self(child)
        }
    }

    impl Drop for Busy {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::Busy;
    use super::*;
    use crate::engine::util::testing::TempDir;
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;

    fn search(path: &Path) -> Found {
        find(path, &Progress::default()).unwrap()
    }

    #[test]
    fn an_open_file_is_blamed_on_its_program() {
        let dir = TempDir::new();
        let file = dir.file("a/rapport.txt", b"x");
        dir.file("a/autre.txt", b"x");
        assert!(search(&file).blockers.is_empty());

        // Même ouvert en exclusivité, donc impossible à lire.
        let open = OpenOptions::new()
            .write(true)
            .share_mode(0)
            .open(&file)
            .unwrap();
        assert_eq!(winapi::file_use(&file), FileUse::Locked);
        for target in [&file, &dir.0] {
            let found = search(target);
            assert_eq!(found.blockers.len(), 1);
            let blocker = &found.blockers[0];
            assert_eq!(blocker.pid, std::process::id());
            assert_eq!(blocker.kind, Kind::Ourselves);
            assert_eq!(blocker.files, std::slice::from_ref(&file));
            assert!(!blocker.can_close() && !blocker.can_force());
        }
        drop(open);
        assert_eq!(winapi::file_use(&file), FileUse::Free);
        assert!(search(&dir.0).blockers.is_empty());
        assert_eq!(std::fs::read(&file).unwrap(), b"x");
    }

    #[test]
    fn a_big_folder_is_checked_quickly() {
        let dir = TempDir::new();
        for i in 0..CHECKED_FULLY {
            dir.file(&format!("{}/{i}.txt", i % 7), b"");
        }
        let file = dir.file("3/rapport.txt", b"x");
        let open = OpenOptions::new()
            .write(true)
            .share_mode(1)
            .open(&file)
            .unwrap();
        let found = search(&dir.0);
        assert!(found.quick);
        assert_eq!(found.blockers.len(), 1);
        assert_eq!(found.blockers[0].files, [file]);
        drop(open);
    }

    #[test]
    fn a_running_program_is_found_then_stopped() {
        let dir = TempDir::new();
        let mut busy = Busy::in_folder(&dir);
        let pid = busy.0.id();

        // Son dossier de travail suffit à le bloquer.
        let found = search(&dir.0.join("Travail"));
        assert_eq!(found.blockers.len(), 1);
        assert_eq!(found.blockers[0].pid, pid);

        let found = search(&dir.0);
        let [blocker] = &found.blockers[..] else {
            panic!("{} programmes trouvés", found.blockers.len());
        };
        assert_eq!((blocker.pid, blocker.kind), (pid, Kind::App));
        assert!(blocker.files.contains(&dir.0.join(r"Outil\occupe.exe")));
        assert!(!blocker.can_close() && blocker.can_force());

        // Un numéro repris par un autre programme ne doit tromper personne.
        let mut other = blocker.clone();
        other.started += 1;
        other.force();
        assert!(busy.0.try_wait().unwrap().is_none());

        blocker.force();
        busy.0.wait().unwrap();
        assert!(search(&dir.0).blockers.is_empty());
    }

    #[test]
    fn deletion_waits_until_nothing_blocks() {
        let dir = TempDir::new();
        let _busy = Busy::in_folder(&dir);
        let outside = dir.file("dehors.txt", b"x");
        let tool = dir.0.join("Outil");
        let delete = |path: &Path| delete(path, &Progress::default()).unwrap();
        let Deletion::Blocked(found) = delete(&tool) else {
            panic!("un programme ouvert aurait dû bloquer");
        };
        assert_eq!(found.blockers.len(), 1);
        assert!(tool.join("occupe.exe").exists());

        found.blockers[0].force();
        assert!(matches!(delete(&tool), Deletion::Done));
        assert!(!tool.exists() && outside.exists());
    }

    /// Ouvre une vraie fenêtre un court instant.
    #[test]
    #[ignore]
    fn a_window_is_closed_politely() {
        let dir = TempDir::new();
        let script = "Add-Type -A System.Windows.Forms; \
                      [void][Windows.Forms.Application]::Run((New-Object Windows.Forms.Form))";
        let mut child = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .current_dir(&dir.0)
            .spawn()
            .unwrap();
        let start = Instant::now();
        while winapi::windows_of(child.id(), false).is_empty() {
            assert!(start.elapsed() < Duration::from_secs(30), "fenêtre absente");
            std::thread::sleep(Duration::from_millis(100));
        }
        let found = search(&dir.0);
        let mut blockers = found.blockers.iter();
        let blocker = blockers.find(|b| b.pid == child.id()).unwrap();
        assert_eq!(blocker.kind, Kind::Windows);
        assert!(blocker.can_close() && !blocker.can_force());
        blocker.close(&Progress::default());
        assert!(child.try_wait().unwrap().is_some());
        assert!(search(&dir.0).blockers.is_empty());
    }

    #[test]
    fn windows_itself_is_never_stopped() {
        let kernel = describe(4, "System", Vec::new());
        assert_eq!(kernel.kind, Kind::Windows);
        assert!(!kernel.can_force() && !kernel.can_close());
    }
}
