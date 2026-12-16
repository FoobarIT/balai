//! Une page de l'interface par module.

pub mod clean;
pub mod disk;
pub mod duplicates;
pub mod home;
pub mod leftovers;
pub mod map;
pub mod options;
pub mod startup;
pub mod uninstall;

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Home,
    Clean,
    Disk,
    Map,
    Duplicates,
    Startup,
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
}
