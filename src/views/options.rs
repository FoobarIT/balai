//! Réglages du logiciel, retrouvés d'un lancement à l'autre.

use crate::engine::task::{self, Task};
use crate::engine::update::{self, Outcome};
use crate::engine::util::open_folder;
use crate::engine::{context_menu, leftovers, winapi};
use crate::lang::{self, Lang};
use crate::tr;
use crate::ui::{self, color, muted, semibold};
use eframe::egui::{Button, Context, OpenUrl, RichText, ScrollArea, ThemePreference, Ui};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Language {
    /// Celle de Windows.
    Automatic,
    French,
    English,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Options {
    pub language: Language,
    pub theme: ThemePreference,
    /// Agrandissement de toute l'interface, en pour cent.
    pub zoom: u32,
    /// Affiche les réglages techniques.
    pub advanced: bool,
}

/// Analyses passées, vues depuis cette page.
pub struct History {
    pub kept: bool,
    pub forget: bool,
}

/// Recherche d'une version plus récente, au lancement ou au clic.
#[derive(Default)]
pub struct Updates {
    task: Option<Task<Outcome>>,
    outcome: Option<Outcome>,
}

impl Updates {
    pub fn poll(&mut self) {
        if let Some(result) = task::take_finished(&mut self.task) {
            self.outcome = Some(result.unwrap_or(Outcome::Unreachable));
        }
    }

    /// Demande le numéro de la dernière version, sans bloquer la fenêtre.
    pub fn check(&mut self, ctx: &Context) {
        self.task = Some(ui::spawn(ctx, |_| update::check()));
    }

    /// Numéro de la version plus récente, s'il y en a une.
    pub fn newer(&self) -> Option<&str> {
        match &self.outcome {
            Some(Outcome::Newer(version)) => Some(version),
            _ => None,
        }
    }

    #[cfg(test)]
    pub fn set_outcome(&mut self, outcome: Outcome) {
        self.outcome = Some(outcome);
    }

    fn ui(&mut self, ui: &mut Ui) {
        ui::card(ui, |ui| {
            heading(ui, tr!("Mises à jour"));
            ui.label(tr!("Vous avez la version {}.", env!("CARGO_PKG_VERSION")));
            match &self.outcome {
                _ if self.task.is_some() => {}
                None => {
                    ui.label(muted(tr!(
                        "À chaque lancement, le logiciel demande à GitHub le numéro de la dernière \
                         version. Rien n'est installé sans vous."
                    )));
                }
                Some(Outcome::UpToDate) => {
                    ui.colored_label(color::success(), tr!("C'est la plus récente."));
                }
                Some(Outcome::Newer(version)) => {
                    let text = tr!("La version {} est disponible.", version);
                    ui.colored_label(color::accent(), text);
                    ui.label(muted(tr!(
                        "Téléchargez l'installateur, puis lancez-le : il remplace votre version \
                         et garde vos réglages."
                    )));
                }
                Some(Outcome::Unreachable) => {
                    let text = tr!("Impossible de vérifier. Êtes-vous connecté à Internet ?");
                    ui.colored_label(color::warning(), text);
                }
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if self.task.is_some() {
                    ui.spinner();
                    ui.label(tr!("Vérification…"));
                } else if matches!(self.outcome, Some(Outcome::Newer(_))) {
                    let button = ui::primary(tr!("Ouvrir la page de téléchargement"));
                    if ui.add(button).clicked() {
                        ui.open_url(OpenUrl::new_tab(update::DOWNLOAD_PAGE));
                    }
                } else if ui.button(tr!("Vérifier les mises à jour")).clicked() {
                    self.check(ui.ctx());
                }
            });
        });
    }
}

const LANGUAGE_KEY: &str = "langue";
const THEME_KEY: &str = "theme";
const ZOOM_KEY: &str = "taille-du-texte";
const ADVANCED_KEY: &str = "mode-avance";

const LANGUAGES: [(Language, &str); 3] = [
    (Language::Automatic, "auto"),
    (Language::French, "fr"),
    (Language::English, "en"),
];
const THEMES: [(ThemePreference, &str); 3] = [
    (ThemePreference::Dark, "sombre"),
    (ThemePreference::Light, "clair"),
    (ThemePreference::System, "windows"),
];
const ZOOMS: [u32; 4] = [90, 100, 115, 130];

impl Default for Options {
    fn default() -> Self {
        Self {
            language: Language::Automatic,
            theme: ThemePreference::Dark,
            zoom: 100,
            advanced: false,
        }
    }
}

impl Options {
    /// Une valeur absente ou inconnue reprend sa valeur d'origine.
    pub fn load(storage: &dyn eframe::Storage) -> Self {
        let default = Self::default();
        let text = |key| storage.get_string(key).unwrap_or_default();
        let (language, theme) = (text(LANGUAGE_KEY), text(THEME_KEY));
        let zoom = text(ZOOM_KEY).parse().ok();
        Self {
            language: LANGUAGES
                .iter()
                .find(|(_, code)| *code == language)
                .map_or(default.language, |(value, _)| *value),
            theme: THEMES
                .iter()
                .find(|(_, code)| *code == theme)
                .map_or(default.theme, |(value, _)| *value),
            zoom: zoom.filter(|z| ZOOMS.contains(z)).unwrap_or(default.zoom),
            advanced: text(ADVANCED_KEY) == "oui",
        }
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        for (value, code) in LANGUAGES {
            if value == self.language {
                storage.set_string(LANGUAGE_KEY, code.into());
            }
        }
        for (value, code) in THEMES {
            if value == self.theme {
                storage.set_string(THEME_KEY, code.into());
            }
        }
        storage.set_string(ZOOM_KEY, self.zoom.to_string());
        let advanced = if self.advanced { "oui" } else { "non" };
        storage.set_string(ADVANCED_KEY, advanced.into());
    }

    /// Met en place la langue, les couleurs et la taille.
    pub fn apply(&self, ctx: &Context) {
        lang::set(match self.language {
            Language::French => Lang::French,
            Language::English => Lang::English,
            // Les tests cherchent des textes français, quel que soit le PC.
            Language::Automatic if cfg!(test) || winapi::windows_speaks_french() => Lang::French,
            Language::Automatic => Lang::English,
        });
        ctx.set_theme(self.theme);
        ctx.set_zoom_factor(self.zoom as f32 / 100.0);
    }

    /// Renvoie `true` si un réglage vient de changer.
    /// `history` indique s'il y a des analyses passées à oublier, et reçoit la demande.
    pub fn ui(&mut self, ui: &mut Ui, history: &mut History, updates: &mut Updates) -> bool {
        let before = *self;
        ui::title(
            ui,
            tr!("Options"),
            tr!("Vos choix sont gardés pour la prochaine fois."),
        );
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            updates.ui(ui);

            let labels = [
                (Language::Automatic, tr!("Comme Windows")),
                // Chaque langue se présente dans sa propre langue.
                (Language::French, "Français"),
                (Language::English, "English"),
            ];
            choice(ui, tr!("Langue"), "", &mut self.language, &labels);

            let labels = [
                (ThemePreference::Dark, tr!("Sombres")),
                (ThemePreference::Light, tr!("Claires")),
                (ThemePreference::System, tr!("Comme Windows")),
            ];
            choice(ui, tr!("Couleurs"), "", &mut self.theme, &labels);

            let labels = [
                (90, tr!("Petit")),
                (100, tr!("Normal")),
                (115, tr!("Grand")),
                (130, tr!("Très grand")),
            ];
            choice(ui, tr!("Taille du texte"), "", &mut self.zoom, &labels);

            let help = tr!("Pour les connaisseurs. Le logiciel ajoute alors :\n\
                 •  Nettoyer : fichiers techniques de Windows et caches de développement\n\
                 •  Espace utilisé : alertes réglables, liste des dossiers, fichiers de logiciels\n\
                 •  Fichiers en double : taille minimale, copie à garder, fichiers de logiciels\n\
                 •  Désinstaller : composants utiles à d'autres logiciels\n\
                 Vous n'en avez pas besoin pour un usage courant.");
            let labels = [(false, tr!("Désactivé")), (true, tr!("Activé"))];
            choice(ui, tr!("Mode avancé"), help, &mut self.advanced, &labels);

            ui::card(ui, |ui| {
                heading(ui, tr!("Clic droit de Windows"));
                ui.label(muted(tr!(
                    "Ajoute « Supprimer avec Balai » au clic droit sur un fichier ou un dossier. \
                     Sous Windows 11, il se trouve dans « Afficher plus d'options »."
                )));
                ui.add_space(4.0);
                let installed = context_menu::is_installed();
                let mut wanted = installed;
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut wanted, false, tr!("Sans"));
                    ui.selectable_value(&mut wanted, true, tr!("Avec"));
                });
                if wanted != installed {
                    context_menu::set_installed(wanted, tr!("Supprimer avec Balai"));
                }
            });
            ui::card(ui, |ui| {
                heading(ui, tr!("Sauvegardes"));
                ui.label(muted(tr!(
                    "Avant de modifier le registre, le logiciel garde une copie de ce qu'il \
                     retire. Double-cliquez sur une sauvegarde pour tout remettre."
                )));
                ui.add_space(4.0);
                let folder = leftovers::backup_folder().filter(|f| f.is_dir());
                match folder {
                    Some(folder) => {
                        if ui.button(tr!("Voir les sauvegardes")).clicked() {
                            open_folder(&folder);
                        }
                    }
                    None => {
                        ui.label(tr!("Aucune sauvegarde pour l'instant."));
                    }
                }
            });
            ui::card(ui, |ui| {
                heading(ui, tr!("Analyses passées"));
                ui.label(muted(tr!(
                    "Pour montrer ce qui a grossi, le logiciel retient le nom et la taille de \
                     vos dossiers, sur ce PC uniquement."
                )));
                ui.add_space(4.0);
                let button = Button::new(tr!("Oublier les analyses passées"));
                history.forget = ui.add_enabled(history.kept, button).clicked();
            });
            ui::card(ui, |ui| {
                heading(ui, tr!("À propos"));
                ui.label(tr!("Balai, version {}", env!("CARGO_PKG_VERSION")));
                ui.label(muted(tr!(
                    "Tout se passe sur votre PC. Le logiciel ne va sur Internet que pour demander à \
                     GitHub s'il existe une version plus récente, et ne dit rien de vos fichiers."
                )));
                ui.label(
                    muted(tr!(
                        "Police Inter, libre, sous licence SIL Open Font License."
                    ))
                    .small(),
                );
            });
        });
        before != *self
    }
}

fn heading(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(16.0).family(semibold()));
}

fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    title: &str,
    help: &str,
    value: &mut T,
    labels: &[(T, &str)],
) {
    ui::card(ui, |ui| {
        heading(ui, title);
        if !help.is_empty() {
            ui.label(muted(help));
            ui.add_space(4.0);
        }
        ui.horizontal_wrapped(|ui| {
            for (candidate, label) in labels {
                ui.selectable_value(value, *candidate, *label);
            }
        });
    });
}
