//! Traduit les chemins Windows en endroits que tout le monde connaît.

use super::alerts::Settings;
use super::scan::Scan;
use super::util::{env_path, is_inside, is_protected};
use super::winapi;
use crate::lang::{self, Lang};
use crate::{msg, tr};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const FOLDERS_SHOWN: usize = 15;

/// Ce que l'utilisateur peut faire d'un endroit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Open,
    Uninstall,
    Nothing,
}

pub struct Place {
    pub label: String,
    pub advice: &'static str,
    pub action: Action,
    pub path: PathBuf,
    pub size: u64,
    /// Pèse beaucoup plus que les autres endroits.
    pub unusual: bool,
}

/// Dossiers personnels, avec leur nom courant. Windows permet de les déplacer :
/// on lui demande donc leur emplacement réel.
pub fn personal_folders() -> &'static [(&'static str, PathBuf)] {
    static FOLDERS: OnceLock<Vec<(&str, PathBuf)>> = OnceLock::new();
    FOLDERS.get_or_init(winapi::personal_folders)
}

/// Entre deux dossiers ; la flèche suit le sens de lecture.
pub fn separator() -> &'static str {
    if lang::current() == Lang::Arabic {
        " ‹ "
    } else {
        " › "
    }
}

/// Chemin lisible : « Téléchargements › Vacances » plutôt que « C:\Users\… ».
pub fn friendly(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        return tr!("Tous mes disques").into();
    }
    let home = std::env::home_dir().map(|home| (msg!("Dossier personnel"), home));
    let base = personal_folders()
        .iter()
        .cloned()
        .chain(home)
        .find(|(_, base)| is_inside(path, base));
    let (mut text, skipped) = match base {
        Some((label, base)) => (lang::text(label).to_owned(), base.components().count()),
        None => (String::new(), 0),
    };
    for part in path.components().skip(skipped) {
        // La racine « \ » n'apporte rien après « C: ».
        if part == std::path::Component::RootDir {
            continue;
        }
        text += if text.is_empty() {
            tr!("Disque ")
        } else {
            separator()
        };
        text += &part.as_os_str().to_string_lossy();
    }
    text
}

/// Nom d'un élément de l'arbre : un disque y est écrit « D:\ ».
pub fn folder_name(name: &str) -> String {
    if name.contains('\\') {
        friendly(Path::new(name))
    } else {
        name.to_owned()
    }
}

/// Répartition de l'espace analysé, du plus gros au plus petit.
pub fn breakdown(scan: &Scan, settings: Settings) -> Vec<Place> {
    let has_home = std::env::home_dir().is_some_and(|home| is_inside(&home, &scan.root));
    let mut places = if has_home {
        let mut places = familiar_places(scan);
        places.extend(other_drives(scan, &places));
        places
    } else {
        top_folders(scan)
    };
    places.retain(|p| p.size > 0);
    mark_unusual(&mut places, settings);

    let counted: u64 = places.iter().map(|p| p.size).sum();
    let rest = scan.tree.size.saturating_sub(counted);
    if rest > 0 {
        places.push(Place {
            label: msg!("Autres fichiers").into(),
            advice: if has_home {
                msg!("Fichiers rangés ailleurs, et réserves que Windows garde pour fonctionner.")
            } else {
                msg!("Tout ce qui n'entre pas dans les autres lignes.")
            },
            // Inutile d'envoyer quelqu'un à la racine du disque de Windows.
            action: if has_home {
                Action::Nothing
            } else {
                Action::Open
            },
            path: scan.root.clone(),
            size: rest,
            unusual: false,
        });
    }
    places.sort_by_key(|p| std::cmp::Reverse(p.size));
    places
}

fn familiar_places(scan: &Scan) -> Vec<Place> {
    let mut definitions: Vec<(&str, &'static str, Action, Vec<PathBuf>)> = personal_folders()
        .iter()
        .map(|(label, path)| {
            let advice = match *label {
                "Téléchargements" => {
                    msg!("Souvent rempli de fichiers oubliés : un bon endroit où trier.")
                }
                _ => msg!("Vos fichiers personnels. À vous de choisir ce que vous gardez."),
            };
            (*label, advice, Action::Open, vec![path.clone()])
        })
        .collect();
    definitions.push((
        msg!("Logiciels et jeux"),
        msg!("Pour gagner de la place, désinstallez ceux que vous n'utilisez plus."),
        Action::Uninstall,
        ["ProgramFiles", "ProgramFiles(x86)"]
            .iter()
            .filter_map(|var| env_path(var))
            .collect(),
    ));
    definitions.push((
        msg!("Données de vos logiciels"),
        msg!("Réglages et fichiers de travail de vos logiciels. La page Nettoyer enlève ce qui est inutile."),
        Action::Nothing,
        std::env::home_dir()
            .map(|home| home.join("AppData"))
            .into_iter()
            .chain(env_path("ProgramData"))
            .collect(),
    ));
    definitions.push((
        msg!("Windows"),
        msg!("Indispensable au fonctionnement du PC. N'y touchez pas."),
        Action::Nothing,
        env_path("SystemRoot").into_iter().collect(),
    ));

    // Un dossier placé dans un autre serait compté deux fois.
    let all: Vec<PathBuf> = definitions.iter().flat_map(|d| d.3.clone()).collect();
    let nested = |path: &PathBuf| all.iter().any(|o| o != path && is_inside(path, o));

    definitions
        .into_iter()
        .filter_map(|(label, advice, action, paths)| {
            let found: Vec<(PathBuf, u64)> = paths
                .into_iter()
                .filter(|p| !nested(p))
                .filter_map(|p| scan.find(&p).map(|node| (p, node.size)))
                .collect();
            let size = found.iter().map(|(_, size)| size).sum();
            let (path, _) = found.into_iter().max_by_key(|(_, size)| *size)?;
            Some(Place {
                label: label.to_owned(),
                advice,
                action,
                path,
                size,
                unusual: false,
            })
        })
        .collect()
}

/// Les disques sans Windows, quand tous sont analysés ensemble. Ce qui a déjà sa
/// propre ligne (un dossier Vidéos déplacé…) n'est pas compté deux fois.
fn other_drives(scan: &Scan, known: &[Place]) -> Vec<Place> {
    if !scan.root.as_os_str().is_empty() {
        return Vec::new();
    }
    let home = std::env::home_dir().unwrap_or_default();
    let drives = scan.tree.children.iter();
    drives
        .filter(|drive| !is_inside(&home, Path::new(&drive.name)))
        .map(|drive| {
            let path = PathBuf::from(&drive.name);
            let inside = known.iter().filter(|p| is_inside(&p.path, &path));
            let counted: u64 = inside.map(|p| p.size).sum();
            Place {
                label: friendly(&path),
                advice: msg!("Tout ce que contient ce disque. La page Carte montre le détail."),
                action: Action::Open,
                path,
                size: drive.size.saturating_sub(counted),
                unusual: false,
            }
        })
        .collect()
}

/// Ailleurs que sur le disque de Windows : simplement les plus gros dossiers.
fn top_folders(scan: &Scan) -> Vec<Place> {
    scan.tree
        .children
        .iter()
        .map(|child| (scan.root.join(&child.name), child))
        .filter(|(path, _)| !is_protected(path))
        .take(FOLDERS_SHOWN)
        .map(|(path, child)| Place {
            label: child.name.clone(),
            advice: "",
            action: Action::Open,
            path,
            size: child.size,
            unusual: false,
        })
        .collect()
}

fn mark_unusual(places: &mut [Place], settings: Settings) {
    if places.len() < 3 {
        return;
    }
    let total: u64 = places.iter().map(|p| p.size).sum();
    let others = places.len() as f64 - 1.0;
    for place in places {
        let mean = (total - place.size) as f64 / others;
        place.unusual = place.action != Action::Nothing
            && place.size >= settings.min_size
            && place.size as f64 >= mean * settings.factor;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{scan, task::Progress, util::testing::TempDir};

    #[test]
    fn paths_are_readable() {
        let home = std::env::home_dir().unwrap();
        let path = home.join("Projets perso").join("a.txt");
        assert_eq!(friendly(&path), "Dossier personnel › Projets perso › a.txt");
        assert_eq!(
            friendly(Path::new(r"Z:\Films\été")),
            "Disque Z: › Films › été"
        );
        for (label, folder) in personal_folders() {
            assert_eq!(friendly(folder), *label);
        }
    }

    #[test]
    fn breakdown_adds_up_and_marks_the_giant() {
        let dir = TempDir::new();
        dir.file("Films/a.mkv", &[0; 90_000]);
        dir.file("Photos/a.jpg", &[0; 1000]);
        dir.file("Textes/a.txt", &[0; 500]);
        dir.file("seul.txt", &[0; 100]);
        let scan = scan::scan(&dir.0, &Progress::default()).unwrap();
        let settings = Settings {
            min_size: 1000,
            factor: 5.0,
        };
        let places = breakdown(&scan, settings);
        let labels: Vec<_> = places.iter().map(|p| p.label.as_str()).collect();
        assert_eq!(labels, ["Films", "Photos", "Textes", "Autres fichiers"]);
        assert_eq!(places.iter().map(|p| p.size).sum::<u64>(), scan.tree.size);
        let unusual: Vec<_> = places.iter().map(|p| p.unusual).collect();
        assert_eq!(unusual, [true, false, false, false]);
    }
}
