//! Une page de l'interface par module.

use crate::tr;
use eframe::egui::Ui;
use std::path::PathBuf;

pub mod blocked;
pub mod clean;
pub mod devices;
pub mod disk;
pub mod drives;
pub mod duplicates;
pub mod home;
pub mod leftovers;
pub mod map;
pub mod moving;
pub mod options;
pub mod startup;
pub mod uninstall;

/// Ce que Windows a refusé de supprimer, avec un bouton pour insister.
#[derive(Default)]
pub struct Refused {
    pub paths: Vec<PathBuf>,
    wanted: bool,
}

impl Refused {
    pub fn new(paths: Vec<PathBuf>) -> Self {
        Self {
            paths,
            wanted: false,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        if !self.paths.is_empty() && ui.button(tr!("Forcer la suppression")).clicked() {
            self.wanted = true;
        }
    }

    /// Renvoie les éléments une seule fois, après un clic sur le bouton.
    pub fn take(&mut self) -> Option<Vec<PathBuf>> {
        self.wanted.then(|| std::mem::take(self).paths)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    Clean,
    Disk,
    Map,
    Drives,
    Duplicates,
    Blocked,
    Moving,
    Startup,
    Devices,
    Uninstall,
    Leftovers,
    Options,
}

/// Résultat d'une page, résumé en une phrase pour l'accueil.
pub struct Headline {
    pub title: String,
    pub detail: String,
    /// Y a-t-il quelque chose à faire ?
    pub useful: bool,
    /// Octets à gagner : l'accueil montre le plus utile en premier.
    pub gain: u64,
}
