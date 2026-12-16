//! Détection des dossiers anormalement gros par rapport à leurs voisins.

use super::scan::Node;
use crate::msg;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    /// En dessous de cette taille, un dossier n'est jamais signalé.
    pub min_size: u64,
    /// Combien de fois la moyenne de ses voisins un dossier doit peser.
    pub factor: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            min_size: 1 << 30,
            factor: 5.0,
        }
    }
}

pub struct Alert {
    /// Dossier où l'espace est réellement concentré.
    pub path: PathBuf,
    pub size: u64,
    /// Dossier qui déséquilibre son parent (`path`, ou un de ses ancêtres).
    pub flagged: String,
    /// Taille de `flagged` divisée par la moyenne de ses voisins.
    pub ratio: f64,
    pub neighbours: usize,
    /// Part du total analysé, de 0 à 1.
    pub share: f64,
    pub hint: Option<&'static str>,
}

impl Alert {
    pub fn is_critical(&self) -> bool {
        self.share >= 0.25
    }
}

/// Alertes triées par taille décroissante.
pub fn find(root: &Path, tree: &Node, settings: Settings) -> Vec<Alert> {
    let mut finder = Finder {
        total: tree.size,
        settings,
        seen: HashSet::new(),
        alerts: Vec::new(),
    };
    if root.as_os_str().is_empty() {
        for drive in &tree.children {
            finder.visit(Path::new(&drive.name), drive);
        }
    } else {
        finder.visit(root, tree);
    }
    finder.alerts.sort_by_key(|a| std::cmp::Reverse(a.size));
    finder.alerts
}

struct Finder {
    total: u64,
    settings: Settings,
    seen: HashSet<PathBuf>,
    alerts: Vec<Alert>,
}

impl Finder {
    fn visit(&mut self, path: &Path, node: &Node) {
        let children_size: u64 = node.children.iter().map(|c| c.size).sum();
        for child in &node.children {
            // Triés par taille : les suivants, et leurs descendants, sont trop petits.
            if child.size < self.settings.min_size.max(1) {
                break;
            }
            let child_path = path.join(&child.name);
            let neighbours = node.children.len() - 1;
            // Avec un seul voisin, « la moyenne des autres » ne veut rien dire.
            if neighbours >= 2 {
                let mean = (children_size - child.size) as f64 / neighbours as f64;
                let ratio = child.size as f64 / mean.max(1.0);
                if ratio >= self.settings.factor {
                    self.report(&child_path, child, ratio, neighbours);
                }
            }
            self.visit(&child_path, child);
        }
    }

    fn report(&mut self, path: &Path, flagged: &Node, ratio: f64, neighbours: usize) {
        let (path, culprit) = culprit(path.to_path_buf(), flagged);
        if self.seen.insert(path.clone()) {
            self.alerts.push(Alert {
                path,
                size: culprit.size,
                flagged: flagged.name.clone(),
                ratio,
                neighbours,
                share: culprit.size as f64 / self.total.max(1) as f64,
                hint: hint(&culprit.name),
            });
        }
    }
}

/// Descend tant qu'un seul sous-dossier concentre l'essentiel de la taille, pour
/// désigner le vrai responsable plutôt que toute la chaîne de ses parents.
fn culprit(mut path: PathBuf, mut node: &Node) -> (PathBuf, &Node) {
    while let Some(biggest) = node.children.first() {
        if (biggest.size as f64) < node.size as f64 * 0.8 {
            break;
        }
        path.push(&biggest.name);
        node = biggest;
    }
    (path, node)
}

fn hint(name: &str) -> Option<&'static str> {
    Some(match name.to_lowercase().as_str() {
        "node_modules" => msg!("Dépendances JavaScript : se régénèrent avec npm install."),
        "target" => msg!("Probablement une compilation Rust : se nettoie avec cargo clean."),
        "downloads" | "téléchargements" => msg!("Souvent des installateurs oubliés."),
        "winsxs" => msg!("Composants de Windows : ne pas supprimer à la main."),
        "softwaredistribution" => msg!("Cache de Windows Update : voir la page Nettoyer."),
        "installer" => msg!("Peut servir aux désinstallations : ne pas supprimer à la main."),
        "temp" | "tmp" => msg!("Fichiers temporaires : voir la page Nettoyer."),
        "cache" | "caches" | ".cache" => msg!("Cache : généralement recréé automatiquement."),
        "steamapps" | "common" => {
            msg!("Probablement des jeux : à désinstaller depuis leur lanceur.")
        }
        ".git" => msg!("Historique Git : contient vos versions, ne pas supprimer."),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str, mut children: Vec<Node>, own_size: u64) -> Node {
        children.sort_by_key(|c| std::cmp::Reverse(c.size));
        Node {
            name: name.into(),
            size: own_size + children.iter().map(|c| c.size).sum::<u64>(),
            own_size,
            files: 1,
            children,
            unreadable: false,
        }
    }

    fn leaf(name: &str, size: u64) -> Node {
        dir(name, vec![], size)
    }

    fn flagged_paths(children: Vec<Node>) -> Vec<String> {
        let settings = Settings {
            min_size: 100,
            factor: 5.0,
        };
        find(Path::new("R"), &dir("R", children, 0), settings)
            .iter()
            .map(|a| a.path.display().to_string().replace('\\', "/"))
            .collect()
    }

    #[test]
    fn flags_only_the_outlier() {
        let found = flagged_paths(vec![leaf("gros", 1000), leaf("a", 50), leaf("b", 70)]);
        assert_eq!(found, ["R/gros"]);
    }

    #[test]
    fn balanced_or_small_folders_are_ignored() {
        assert!(flagged_paths(vec![leaf("a", 900), leaf("b", 1000), leaf("c", 950)]).is_empty());
        assert!(flagged_paths(vec![leaf("a", 90), leaf("b", 1), leaf("c", 1)]).is_empty());
    }

    #[test]
    fn names_the_deepest_culprit_once() {
        let y = dir("y", vec![leaf("z", 1000), leaf("z2", 1), leaf("z3", 1)], 0);
        let found = flagged_paths(vec![dir("x", vec![y], 0), leaf("a", 10), leaf("b", 10)]);
        assert_eq!(found, ["R/x/y/z"]);
    }

    #[test]
    fn two_giants_are_both_flagged() {
        let mut children: Vec<_> = (0..8).map(|i| leaf(&format!("s{i}"), 1)).collect();
        children.push(leaf("g1", 1000));
        children.push(leaf("g2", 900));
        assert_eq!(flagged_paths(children), ["R/g1", "R/g2"]);
    }
}
