//! Recherche approfondie de tout ce qui se rattache à un logiciel, quel qu'il soit.
//!
//! Deux niveaux de confiance :
//! - **certain** : un réglage de Windows qui désigne le dossier du logiciel ;
//! - **à vérifier** : un fichier ou un dossier, n'importe où, qui porte le nom du
//!   logiciel ou la signature de son éditeur. Jamais coché d'avance.

use super::leftovers::{self, Kind, Leftover, Related, Sources, Trace};
use super::task::Progress;
use super::util::{is_inside, is_program_part};
use super::{startup, winapi};
use crate::msg;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const MAX_ENTRIES: usize = 400_000;
const MAX_DEPTH: usize = 7;

/// Trop répandus pour désigner un logiciel en particulier.
const VAGUE: [&str; 24] = [
    "microsoft",
    "windows",
    "google",
    "intel",
    "nvidia",
    "amd",
    "common files",
    "common",
    "programs",
    "packages",
    "package cache",
    "temp",
    "cache",
    "data",
    "plugins",
    "setup",
    "installer",
    "update",
    "updater",
    "launcher",
    "classes",
    "clients",
    "policies",
    "application",
];

/// Ce qui permet de reconnaître les affaires d'un logiciel.
pub struct Identity {
    /// Noms simplifiés, sans version.
    names: HashSet<String>,
    /// Éditeur simplifié, seulement s'il n'a pas d'autre logiciel installé.
    publisher: Option<String>,
}

impl Identity {
    /// `others` : nom et éditeur des autres logiciels installés.
    pub fn new(names: &[String], publisher: &str, others: &[(String, String)]) -> Self {
        let usable = |text: &String| text.chars().count() >= 4 && !VAGUE.contains(&text.as_str());
        let taken: HashSet<String> = others.iter().map(|(name, _)| simplify(name)).collect();
        let names = names
            .iter()
            .map(|name| simplify(name))
            .filter(|name| usable(name) && !taken.contains(name))
            .collect();
        let publisher = Some(simplify_publisher(publisher))
            .filter(usable)
            .filter(|p| !others.iter().any(|(_, o)| simplify_publisher(o) == *p));
        Self { names, publisher }
    }

    fn is_name(&self, text: &str) -> bool {
        self.names.contains(&simplify(text))
    }

    fn is_publisher(&self, text: &str) -> bool {
        self.publisher.as_deref() == Some(simplify_publisher(text).as_str())
    }

    fn is_empty(&self) -> bool {
        self.names.is_empty() && self.publisher.is_none()
    }
}

/// « Dessin-Pro 2.1 (x64) » → « dessin pro ». Le premier mot est toujours gardé,
/// pour ne pas réduire « 7-Zip » à « zip ».
fn simplify(text: &str) -> String {
    const NOISE: [&str; 7] = ["x64", "x86", "64bit", "32bit", "bit", "version", "edition"];
    let lower = text.to_lowercase();
    let words = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty());
    let kept: Vec<&str> = words
        .enumerate()
        .filter(|(index, word)| {
            let number = word.starts_with(|c: char| c.is_ascii_digit());
            *index == 0 || !(number || NOISE.contains(word))
        })
        .map(|(_, word)| word)
        .collect();
    kept.join(" ")
}

/// Retire aussi la forme juridique : « Studio SAS » → « studio ».
fn simplify_publisher(text: &str) -> String {
    const LEGAL: [&str; 18] = [
        "inc",
        "ltd",
        "llc",
        "gmbh",
        "corp",
        "corporation",
        "co",
        "sas",
        "sarl",
        "sa",
        "srl",
        "ag",
        "ab",
        "bv",
        "limited",
        "the",
        "s",
        "r",
    ];
    let plain = simplify(text);
    let words: Vec<&str> = plain.split(' ').filter(|w| !LEGAL.contains(w)).collect();
    words.join(" ")
}

/// Complète la fiche d'un logiciel disparu ou en cours de retrait.
pub(super) fn complete(
    left: &mut Leftover,
    identity: &Identity,
    others: &[PathBuf],
    sources: &Sources,
    progress: &Progress,
) {
    progress.begin_stage(msg!("Recherche approfondie"), 0);
    if !left.folder.as_os_str().is_empty() {
        for trace in references(&left.folder, sources, &mut left.drivers) {
            if !left.traces.contains(&trace) {
                left.traces.push(trace);
            }
        }
    }
    if identity.is_empty() {
        return;
    }
    left.data_keys = settings_keys(identity, &sources.software);
    let skipped: HashSet<String> = others
        .iter()
        .chain([&left.folder])
        .filter(|p| !p.as_os_str().is_empty())
        .chain(left.data.iter().map(|(path, _)| path))
        .map(|path| key_of(path))
        .collect();
    let parents = skipped.iter().flat_map(|key| Path::new(key).ancestors());
    let mut walk = Walk {
        identity,
        above: parents.map(|p| p.to_string_lossy().into_owned()).collect(),
        skipped,
        found: Vec::new(),
        entries: 0,
        progress,
    };
    for place in &sources.programs {
        walk.visit(place, 0);
    }
    walk.found.sort_by(|a, b| a.path.cmp(&b.path));
    walk.found.dedup_by(|a, b| is_inside(&a.path, &b.path));
    left.related = walk.found;
}

// ------------------------------------------------------ Réglages de Windows

/// Tout réglage de Windows qui désigne un programme de ce dossier.
fn references(folder: &Path, sources: &Sources, drivers: &mut Vec<String>) -> Vec<Trace> {
    let mut found = services(folder, sources, drivers);
    found.extend(firewall(folder, sources));
    if sources.tasks {
        for (path, xml) in winapi::tasks() {
            if task_programs(&xml).iter().any(|p| is_inside(p, folder)) {
                found.push(Trace {
                    kind: Kind::Task(path),
                    all_users: true,
                });
            }
        }
    }
    for (base, all_users) in &sources.classes {
        for (key, program) in class_programs(base, *all_users) {
            if is_inside(&program, folder) {
                found.push(Trace {
                    kind: Kind::Key(key),
                    all_users: *all_users,
                });
            }
        }
    }
    found
}

fn services(folder: &Path, sources: &Sources, drivers: &mut Vec<String>) -> Vec<Trace> {
    let mut found = Vec::new();
    let Some((base, all_users)) = &sources.services else {
        return found;
    };
    for_each_key(base, *all_users, |name, key| {
        let Ok(path) = key.get_string("ImagePath") else {
            return;
        };
        let path = path.trim_start_matches(r"\??\");
        // Les pilotes n'ont pas toujours l'extension .exe.
        let program = startup::program_of(path).unwrap_or_else(|| PathBuf::from(path));
        if !is_inside(&program, folder) {
            return;
        }
        // Retirer un pilote à la main peut bloquer un clavier ou un disque.
        const DRIVER: u32 = 0b11;
        if key.get_u32("Type").is_ok_and(|kind| kind & DRIVER != 0) {
            drivers.push(name.to_owned());
            return;
        }
        let title = key.get_string("DisplayName").unwrap_or_default();
        let readable = !title.is_empty() && !title.starts_with('@');
        found.push(Trace {
            kind: Kind::Service {
                title: if readable { title } else { name.to_owned() },
                key: format!(r"{base}\{name}"),
                name: name.to_owned(),
            },
            all_users: true,
        });
    });
    found
}

fn firewall(folder: &Path, sources: &Sources) -> Vec<Trace> {
    let mut found = Vec::new();
    let Some((base, all_users)) = &sources.firewall else {
        return found;
    };
    let Ok(rules) = leftovers::root(*all_users).open(base) else {
        return found;
    };
    let Ok(values) = rules.values() else {
        return found;
    };
    for (value, rule) in values {
        let Ok(rule) = String::try_from(rule) else {
            continue;
        };
        // « v2.31|Action=Allow|App=C:\x\y.exe|Name=… »
        let program = rule.split('|').find_map(|part| part.strip_prefix("App="));
        let program = program.map(|p| PathBuf::from(startup::expand_variables(p)));
        if program.is_some_and(|p| is_inside(&p, folder)) {
            found.push(Trace {
                kind: Kind::Firewall {
                    key: base.clone(),
                    value,
                },
                all_users: *all_users,
            });
        }
    }
    found
}

/// Programmes lancés par une tâche planifiée.
fn task_programs(xml: &str) -> Vec<PathBuf> {
    xml.split("<Command>")
        .skip(1)
        .filter_map(|rest| rest.split("</Command>").next())
        .map(|text| {
            let text = text.replace("&amp;", "&").replace("&quot;", "\"");
            PathBuf::from(startup::expand_variables(text.trim().trim_matches('"')))
        })
        .collect()
}

/// Types de fichiers, composants et raccourcis de commande, avec leur programme.
fn class_programs(base: &str, all_users: bool) -> Vec<(String, PathBuf)> {
    // Communs à tous les logiciels : y toucher casserait l'ouverture des fichiers.
    const SHARED: [&str; 12] = [
        "http",
        "https",
        "ftp",
        "file",
        "mailto",
        "directory",
        "folder",
        "drive",
        "*",
        "applications",
        "clsid",
        "unknown",
    ];
    let mut found = Vec::new();
    let mut look = |base: String, parts: &[&str]| {
        for_each_key(&base, all_users, |name, key| {
            let lower = name.to_lowercase();
            if lower.starts_with('.') || lower.ends_with("file") || SHARED.contains(&lower.as_str())
            {
                return;
            }
            for part in parts {
                let value = if part.is_empty() {
                    key.get_string("")
                } else {
                    key.open(part).and_then(|k| k.get_string(""))
                };
                let Ok(value) = value else { continue };
                let program = startup::program_of(&value).unwrap_or_else(|| {
                    let path = startup::expand_variables(&value);
                    PathBuf::from(path.trim_matches('"'))
                });
                if program.is_absolute() {
                    found.push((format!(r"{base}\{name}"), program));
                    return;
                }
            }
        });
    };
    if base.ends_with("App Paths") {
        look(base.to_owned(), &[""]);
    } else {
        look(base.to_owned(), &[r"shell\open\command"]);
        look(format!(r"{base}\Applications"), &[r"shell\open\command"]);
        let servers = ["InprocServer32", "LocalServer32"];
        look(format!(r"{base}\CLSID"), &servers);
        look(format!(r"{base}\WOW6432Node\CLSID"), &servers);
    }
    found
}

/// Clés de réglages au nom du logiciel : `Software\Éditeur\Logiciel`.
fn settings_keys(identity: &Identity, bases: &[(String, bool)]) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    for (base, all_users) in bases {
        for_each_key(base, *all_users, |name, key| {
            let path = format!(r"{base}\{name}");
            if identity.is_name(name) || identity.is_publisher(name) {
                found.push((path, *all_users));
                return;
            }
            // Éditeur de plusieurs logiciels : seule la partie de celui-ci compte.
            if VAGUE.contains(&name.to_lowercase().as_str()) {
                return;
            }
            let children = key.keys().into_iter().flatten();
            for child in children.filter(|c| identity.is_name(c)) {
                found.push((format!(r"{path}\{child}"), *all_users));
            }
        });
    }
    found
}

fn for_each_key(base: &str, all_users: bool, mut work: impl FnMut(&str, &windows_registry::Key)) {
    let Ok(list) = leftovers::root(all_users).open(base) else {
        return;
    };
    let Ok(names) = list.keys() else { return };
    for name in names {
        if let Ok(key) = list.open(&name) {
            work(&name, &key);
        }
    }
}

// ------------------------------------------------------ Fichiers éparpillés

struct Walk<'a> {
    identity: &'a Identity,
    /// Dossiers des autres logiciels, et ceux déjà trouvés ; voir [`key_of`].
    skipped: HashSet<String>,
    /// Ces mêmes dossiers, et tous ceux qui les contiennent.
    above: HashSet<String>,
    found: Vec<Related>,
    entries: usize,
    progress: &'a Progress,
}

impl Walk<'_> {
    fn visit(&mut self, dir: &Path, depth: usize) {
        if depth > MAX_DEPTH || self.entries > MAX_ENTRIES || self.progress.cancelled() {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            self.entries += 1;
            let Ok(meta) = entry.metadata() else { continue };
            let path = entry.path();
            // On descend depuis le haut : ce qui est dans un dossier ignoré n'est jamais visité.
            if meta.is_symlink() || self.skipped.contains(&key_of(&path)) {
                continue;
            }
            if meta.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let contains_skipped = self.above.contains(&key_of(&path));
                let ours = self.identity.is_name(&name) || self.identity.is_publisher(&name);
                if ours && !contains_skipped {
                    if let Some(survey) = leftovers::survey(&path) {
                        self.found.push(Related {
                            path,
                            size: survey.size,
                        });
                    }
                } else if !is_windows_part(&name) {
                    self.visit(&path, depth + 1);
                }
            } else if is_binary(&path) {
                self.progress.add(1, 0);
                if self.is_ours(&path) {
                    self.found.push(Related {
                        path,
                        size: meta.len(),
                    });
                }
            }
        }
    }

    /// Lit la signature du programme, comme le ferait l'onglet « Détails ».
    fn is_ours(&self, path: &Path) -> bool {
        let company = winapi::version_text(path, "CompanyName");
        if company.is_some_and(|c| self.identity.is_publisher(&c)) {
            return true;
        }
        let product = winapi::version_text(path, "ProductName");
        product.is_some_and(|p| self.identity.is_name(&p))
    }
}

/// En minuscules et sans « \ » final, comme Windows compare les chemins.
fn key_of(path: &Path) -> String {
    let path: PathBuf = path.components().collect();
    path.to_string_lossy().to_lowercase()
}

fn is_windows_part(name: &str) -> bool {
    let name = name.to_lowercase();
    name.starts_with("microsoft") || name.starts_with("windows") || name == "package cache"
}

/// Programme ou module : le seul genre de fichier qui porte une signature.
fn is_binary(path: &Path) -> bool {
    let extension = path.extension().unwrap_or_default().to_string_lossy();
    let extension = extension.to_lowercase();
    let silent = ["lib", "pdb", "mui", "sys"].contains(&extension.as_str());
    extension == "exe" || (is_program_part(path) && !silent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::{TempDir, TestKey};

    fn identity(name: &str, publisher: &str, others: &[(&str, &str)]) -> Identity {
        let own = |(a, b): &(&str, &str)| (a.to_string(), b.to_string());
        let others: Vec<_> = others.iter().map(own).collect();
        Identity::new(&[name.to_owned()], publisher, &others)
    }

    #[test]
    fn names_are_compared_without_versions() {
        assert_eq!(simplify("Dessin-Pro 2.1 (x64)"), "dessin pro");
        assert_eq!(simplify("7-Zip 24.01"), "7 zip");
        assert_eq!(simplify_publisher("Studio Exemple, Inc."), "studio exemple");
        let id = identity("Dessin Pro 2", "Studio", &[("Autre", "Studio GmbH")]);
        assert!(id.is_name("dessin_pro") && !id.is_name("Dessin"));
        assert!(!id.is_publisher("Studio"), "un autre logiciel est de lui");
        // Deux versions du même logiciel : impossible de les distinguer.
        assert!(identity("Python 3.11", "", &[("Python 3.12", "")]).is_empty());
        assert!(identity("Setup", "Microsoft", &[]).is_empty());
    }

    #[test]
    fn windows_references_to_the_folder_are_found() {
        let dir = TempDir::new();
        let key = TestKey::new();
        let folder = dir.0.join("Photo");
        let program = folder.join("photo.exe").display().to_string();
        let set = |path: &str, name: &str, value: &str| {
            key.1.create(path).unwrap().set_string(name, value).unwrap();
        };
        set(
            r"S\PhotoSvc",
            "ImagePath",
            &format!("\"{program}\" -service"),
        );
        set(r"S\PhotoSvc", "DisplayName", "Service Photo");
        set(
            r"S\PhotoDrv",
            "ImagePath",
            &format!(r"\??\{}\p.sys", folder.display()),
        );
        key.1
            .create(r"S\PhotoDrv")
            .unwrap()
            .set_u32("Type", 1)
            .unwrap();
        set(
            r"S\Autre",
            "ImagePath",
            r"C:\Windows\System32\svchost.exe -k x",
        );
        set(
            "F",
            "{1}",
            &format!("v2.31|Action=Allow|App={program}|Name=P|"),
        );
        set("F", "{2}", r"v2.31|App=C:\autre.exe|");
        set(
            r"C\Photo.Image\shell\open\command",
            "",
            &format!("\"{program}\" \"%1\""),
        );
        set(
            r"C\http\shell\open\command",
            "",
            &format!("\"{program}\" \"%1\""),
        );
        set(
            r"C\CLSID\{3}\InprocServer32",
            "",
            &format!(r"{}\m.dll", folder.display()),
        );
        set(r"Soft\Studio\Photo 3", "x", "y");
        set(r"Soft\Studio\Autre", "x", "y");

        let at = |part: &str| (format!(r"{}\{part}", key.0), false);
        let sources = Sources {
            services: Some(at("S")),
            firewall: Some(at("F")),
            classes: vec![at("C")],
            software: vec![at("Soft")],
            ..Sources::default()
        };
        let mut drivers = Vec::new();
        let traces = references(&folder, &sources, &mut drivers);
        assert_eq!(drivers, ["PhotoDrv"], "un pilote est signalé, pas retiré");
        let count = |test: fn(&Kind) -> bool| traces.iter().filter(|t| test(&t.kind)).count();
        assert_eq!(
            count(|k| matches!(k, Kind::Service { name, .. } if name == "PhotoSvc")),
            1
        );
        assert_eq!(
            count(|k| matches!(k, Kind::Firewall { value, .. } if value == "{1}")),
            1
        );
        assert_eq!(count(|k| matches!(k, Kind::Key(_))), 2, "type et composant");
        assert_eq!(traces.len(), 4);

        let keys = settings_keys(&identity("Photo", "", &[]), &sources.software);
        assert_eq!(keys.len(), 1);
        assert!(keys[0].0.ends_with(r"Soft\Studio\Photo 3"));
    }

    #[test]
    fn scattered_files_are_found_by_name_and_signature() {
        let dir = TempDir::new();
        dir.file("Commun/Extensions/Dessin Pro/filtre.bin", b"12345");
        dir.file("Commun/Autre/dessin.txt", b"x");
        dir.file("Installe/Dessin Pro/x.bin", b"x");
        // Un vrai programme signé, rangé n'importe où.
        let windows = std::env::var("SystemRoot").unwrap();
        let signed = std::fs::read(format!(r"{windows}\System32\whoami.exe")).unwrap();
        let module = dir.file("Commun/Extensions/module.dll", &signed);
        let product = winapi::version_text(&module, "ProductName").unwrap();

        let sources = Sources {
            programs: vec![dir.0.clone()],
            ..Sources::default()
        };
        let names = ["Dessin Pro".to_owned(), product];
        let id = Identity::new(&names, "", &[]);
        let mut left = Leftover::empty("Dessin Pro");
        let others = [dir.0.join("Installe")];
        complete(&mut left, &id, &others, &sources, &Progress::default());
        let paths: Vec<_> = left.related.iter().map(|r| r.path.clone()).collect();
        let folder = dir.0.join(r"Commun\Extensions\Dessin Pro");
        assert_eq!(paths, [folder, module]);
        assert_eq!(left.related[0].size, 5);
    }

    #[test]
    fn scheduled_tasks_are_read() {
        let xml = r#"<Exec><Command>"C:\a &amp; b\x.exe"</Command></Exec>"#;
        assert_eq!(task_programs(xml), [PathBuf::from(r"C:\a & b\x.exe")]);
        let name = format!("balai-test-{}", std::process::id());
        winapi::create_test_task(&name, r"C:\balai-absent\x.exe");
        let find = || {
            winapi::tasks()
                .into_iter()
                .find(|(p, _)| p.ends_with(&name))
        };
        let (path, xml) = find().expect("tâche créée");
        assert_eq!(
            task_programs(&xml),
            [PathBuf::from(r"C:\balai-absent\x.exe")]
        );
        assert!(winapi::delete_task(&path));
        assert!(find().is_none());
    }
}
