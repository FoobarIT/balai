//! Logiciels lancés à l'ouverture de Windows.
//!
//! Désactiver ne supprime rien : comme le Gestionnaire des tâches, on note
//! seulement « désactivé » dans la clé `StartupApproved`.

use super::winapi;
use crate::msg;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use windows_registry::{CURRENT_USER, Key, LOCAL_MACHINE, Type};

const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
pub(super) const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub(super) const RUN_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";

pub struct Entry {
    pub title: String,
    pub program: Option<PathBuf>,
    pub enabled: bool,
    /// Le programme n'existe plus : cette ligne est sans effet.
    pub missing: bool,
    /// Concerne tous les comptes du PC : il faut être administrateur.
    pub all_users: bool,
    /// Protection du PC : la désactivation n'est jamais proposée.
    pub security: bool,
    /// Nom exact dans le registre.
    name: String,
    /// Sous-clé de `StartupApproved` : Run, Run32 ou StartupFolder.
    section: &'static str,
}

pub fn list() -> Vec<Entry> {
    let mut entries = Vec::new();
    for (root, all_users, run, section) in [
        (CURRENT_USER, false, RUN, "Run"),
        (LOCAL_MACHINE, true, RUN, "Run"),
        (LOCAL_MACHINE, true, RUN_32, "Run32"),
    ] {
        let Ok(key) = root.open(run) else { continue };
        let approved = root.open(format!(r"{APPROVED}\{section}")).ok();
        entries.extend(read_run_key(&key, approved.as_ref(), all_users, section));
    }
    for (folder, all_users) in winapi::startup_folders() {
        let root = if all_users {
            LOCAL_MACHINE
        } else {
            CURRENT_USER
        };
        let approved = root.open(format!(r"{APPROVED}\StartupFolder")).ok();
        entries.extend(read_folder(&folder, approved.as_ref(), all_users));
    }
    // Les logiciels actifs d'abord, puis par ordre alphabétique.
    entries.sort_by_key(|e| (!e.is_active(), e.title.to_lowercase()));
    entries
}

impl Entry {
    /// S'ouvre réellement avec Windows.
    pub fn is_active(&self) -> bool {
        self.enabled && !self.missing
    }

    pub fn set_enabled(&mut self, enabled: bool) -> windows_registry::Result<()> {
        let root = if self.all_users {
            LOCAL_MACHINE
        } else {
            CURRENT_USER
        };
        let path = format!(r"{APPROVED}\{}", self.section);
        let key = root.options().read().write().create().open(path)?;
        write_state(&key, &self.name, enabled)?;
        self.enabled = read_state(Some(&key), &self.name);
        Ok(())
    }
}

fn read_run_key(
    key: &Key,
    approved: Option<&Key>,
    all_users: bool,
    section: &'static str,
) -> Vec<Entry> {
    let Ok(values) = key.values() else {
        return Vec::new();
    };
    values
        .filter_map(|(name, value)| {
            let command = String::try_from(value).ok()?;
            let program = program_of(&command);
            let description = program.as_deref().and_then(winapi::file_description);
            let title = readable_name(&name, description.as_deref());
            Some(Entry {
                missing: program
                    .as_ref()
                    .is_some_and(|p| p.is_absolute() && !p.exists()),
                enabled: read_state(approved, &name),
                security: name.eq_ignore_ascii_case("SecurityHealth"),
                title,
                program,
                all_users,
                name,
                section,
            })
        })
        .collect()
}

fn read_folder(folder: &Path, approved: Option<&Key>, all_users: bool) -> Vec<Entry> {
    let Ok(files) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    files
        .flatten()
        .map(|file| file.path())
        .filter(|path| path.file_name().is_some_and(|n| n != "desktop.ini"))
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            Some(Entry {
                title: path.file_stem()?.to_string_lossy().into_owned(),
                missing: false,
                enabled: read_state(approved, &name),
                all_users,
                security: false,
                program: Some(path),
                name,
                section: "StartupFolder",
            })
        })
        .collect()
}

/// Le premier octet est pair quand le logiciel est actif. Sans valeur, il l'est.
fn read_state(approved: Option<&Key>, name: &str) -> bool {
    approved
        .and_then(|key| key.get_value(name).ok())
        .and_then(|value| value.first().copied())
        .is_none_or(|state| state % 2 == 0)
}

fn write_state(key: &Key, name: &str, enabled: bool) -> windows_registry::Result<()> {
    let mut state = [0u8; 12];
    if enabled {
        state[0] = 2;
    } else {
        state[0] = 3;
        // Date de désactivation, en unités de 100 ns depuis 1601.
        const SECONDS_1601_TO_1970: u64 = 11_644_473_600;
        let since_1970 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let ticks = (since_1970.as_secs() + SECONDS_1601_TO_1970) * 10_000_000;
        state[4..].copy_from_slice(&ticks.to_le_bytes());
    }
    key.set_bytes(name, Type::Bytes, &state)
}

/// Extrait le programme d'une commande comme `"C:\a b\x.exe" --option`.
pub(super) fn program_of(command: &str) -> Option<PathBuf> {
    let command = expand_variables(command.trim());
    let path = match command.strip_prefix('"') {
        Some(rest) => rest.split('"').next()?,
        None => {
            let end = command.to_ascii_lowercase().find(".exe")? + 4;
            &command[..end]
        }
    };
    Some(PathBuf::from(path))
}

/// Remplace `%VARIABLE%` par sa valeur.
pub(super) fn expand_variables(text: &str) -> String {
    let parts: Vec<&str> = text.split('%').collect();
    let mut out = parts[0].to_owned();
    let mut index = 1;
    while index < parts.len() {
        // Une variable est forcément suivie d'un second « % ».
        match std::env::var(parts[index]) {
            Ok(value) if index + 1 < parts.len() => {
                out += &value;
                out += parts[index + 1];
                index += 2;
            }
            _ => {
                out.push('%');
                out += parts[index];
                index += 1;
            }
        }
    }
    out
}

/// Titre compréhensible, à partir du nom technique et de la description de l'éditeur.
fn readable_name(name: &str, description: Option<&str>) -> String {
    if name.eq_ignore_ascii_case("SecurityHealth") {
        return msg!("Sécurité Windows").into();
    }
    // « Update » ou « Starter Module » n'apprend rien ; « Realtek HD Audio
    // Universal Service » est plus clair que « RtkAudUService ».
    if let Some(text) = description.filter(|d| d.split_whitespace().count() >= 3) {
        return text.to_owned();
    }
    // « MicrosoftEdgeAutoLaunch_5C846F11… » : retire le code final.
    match name.rsplit_once('_') {
        Some((start, code)) if code.len() >= 8 && code.chars().all(|c| c.is_ascii_hexdigit()) => {
            description.unwrap_or(start).to_owned()
        }
        _ => name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::TestKey;

    #[test]
    fn disabling_is_reversible_and_keeps_the_command() {
        let test = TestKey::new();
        let run = test.1.create("Run").unwrap();
        let approved = test.1.create("Approved").unwrap();
        run.set_string("Jeu", r#""C:\Jeux\jeu.exe" -silent"#)
            .unwrap();
        let read = || read_run_key(&run, Some(&approved), false, "Run").remove(0);

        assert!(read().enabled, "actif par défaut");
        write_state(&approved, "Jeu", false).unwrap();
        assert!(!read().enabled);
        assert_eq!(approved.get_value("Jeu").unwrap().len(), 12);
        write_state(&approved, "Jeu", true).unwrap();
        assert!(read().enabled);
        assert_eq!(read().program.unwrap(), Path::new(r"C:\Jeux\jeu.exe"));
        assert!(read().missing && !read().is_active());
        assert_eq!(
            run.get_string("Jeu").unwrap(),
            r#""C:\Jeux\jeu.exe" -silent"#
        );
    }

    #[test]
    fn programs_are_found_in_commands() {
        let program = |c| program_of(c).map(|p| p.display().to_string());
        assert_eq!(
            program(r"L:\Riot Games\Riot.EXE --fond").unwrap(),
            r"L:\Riot Games\Riot.EXE"
        );
        let windows = std::env::var("SystemRoot").unwrap();
        assert_eq!(
            program(r"%SystemRoot%\a.exe").unwrap(),
            format!(r"{windows}\a.exe")
        );
        assert_eq!(expand_variables("100% sûr"), "100% sûr");
        assert!(program("rien").is_none());
    }

    #[test]
    fn names_are_readable() {
        assert_eq!(readable_name("Steam", Some("Steam Client")), "Steam");
        assert_eq!(
            readable_name("EdgeAutoLaunch_5C846F11", Some("Microsoft Edge")),
            "Microsoft Edge"
        );
        assert_eq!(readable_name("mon_outil", None), "mon_outil");
        assert_eq!(
            readable_name("RtkAud", Some("Realtek HD Audio")),
            "Realtek HD Audio"
        );
    }

    #[test]
    fn descriptions_come_from_the_program() {
        let windows = std::env::var("SystemRoot").unwrap();
        let explorer = Path::new(&windows).join("explorer.exe");
        assert!(winapi::file_description(&explorer).is_some_and(|d| !d.is_empty()));
        assert!(winapi::file_description(Path::new(r"C:\absent.exe")).is_none());
    }
}
