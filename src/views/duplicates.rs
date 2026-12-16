use super::disk::recycle_summary;
use super::{Headline, Refused};
use crate::engine::duplicates::{self, Group, Keep, Options, Role};
use crate::engine::places;
use crate::engine::task::{Task, take_finished};
use crate::engine::util::{count_of, format_age, format_size};
use crate::engine::winapi::{self, RecycleReport};
use crate::tr;
use crate::ui::{self, color, icon, muted};
use eframe::egui::{self, Context, RichText, ScrollArea, Ui};
use std::collections::HashSet;
use std::path::PathBuf;

const KIB: u64 = 1 << 10;
const MIB: u64 = 1 << 20;

/// Réglages du mode simple : rien qui appartienne à un logiciel.
const SAFE_OPTIONS: Options = Options {
    min_size: MIB,
    skip_technical: true,
};

pub struct DuplicatesView {
    /// Dossier où chercher ; `None` pour tous les disques.
    root: Option<PathBuf>,
    drives: Vec<PathBuf>,
    options: Options,
    searching: Option<Task<Option<Vec<Group>>>>,
    recycling: Option<Task<RecycleReport>>,
    /// `None` tant qu'aucune recherche n'a abouti.
    groups: Option<Vec<Group>>,
    /// Lignes affichées, dans l'ordre : un en-tête puis les copies de chaque groupe.
    rows: Vec<Row>,
    /// Montre aussi les fichiers sans doute utiles à chaque endroit.
    show_needed: bool,
    keep: Keep,
    confirming: Option<Vec<PathBuf>>,
    message: Option<String>,
    pub refused: Refused,
    advanced: bool,
}

#[derive(Clone, Copy)]
enum Row {
    Header(usize),
    File(usize, usize),
}

impl Default for DuplicatesView {
    fn default() -> Self {
        Self {
            root: None,
            drives: winapi::drives(),
            options: SAFE_OPTIONS,
            searching: None,
            recycling: None,
            groups: None,
            rows: Vec::new(),
            show_needed: false,
            keep: Keep::Oldest,
            confirming: None,
            message: None,
            refused: Refused::default(),
            advanced: false,
        }
    }
}

impl DuplicatesView {
    pub fn set_advanced(&mut self, advanced: bool) {
        self.advanced = advanced;
        if !advanced {
            // Oublie les réglages risqués, et les résultats qu'ils ont pu donner.
            if !self.options.skip_technical {
                self.cancel_search();
                self.groups = None;
                self.rows.clear();
                self.confirming = None;
            }
            self.options = SAFE_OPTIONS;
            self.keep = Keep::Oldest;
        }
    }

    pub fn busy(&self) -> bool {
        self.searching.is_some() || self.recycling.is_some()
    }

    pub fn cancel_search(&self) {
        if let Some(task) = &self.searching {
            task.progress.cancel();
        }
    }

    pub fn headline(&self) -> Option<Headline> {
        let groups = self.groups.as_ref()?;
        let wasted = groups.iter().map(Group::wasted).sum();
        let useful = wasted > 0;
        Some(Headline {
            title: if useful {
                tr!("{} de fichiers en double", format_size(wasted))
            } else {
                tr!("Aucun doublon inutile").into()
            },
            detail: tr!("Les mêmes fichiers, enregistrés plusieurs fois.").into(),
            useful,
            gain: wasted,
        })
    }

    /// Cherche dans l'endroit choisi ; par défaut, sur tous les disques.
    pub fn search(&mut self, ctx: &Context) {
        if self.busy() {
            return;
        }
        let roots = match &self.root {
            Some(root) => vec![root.clone()],
            None => self.drives.clone(),
        };
        let options = self.options;
        self.message = None;
        self.refused = Refused::default();
        self.searching = Some(ui::spawn(ctx, move |progress| {
            duplicates::find(&roots, options, progress)
        }));
    }

    #[cfg(test)]
    pub fn set_root(&mut self, root: PathBuf) {
        self.root = Some(root);
    }

    pub fn poll(&mut self) {
        match take_finished(&mut self.searching) {
            Some(Some(Some(groups))) => self.set_groups(groups),
            Some(None) => {
                self.message = Some(tr!("Une erreur interne a interrompu la recherche.").into());
            }
            // Rien de fini, ou recherche annulée.
            None | Some(Some(None)) => {}
        }
        match take_finished(&mut self.recycling) {
            Some(Some(report)) => self.recycled(report),
            Some(None) => {
                self.message = Some(tr!("Une erreur interne a interrompu la suppression.").into());
            }
            None => {}
        }
    }

    fn set_groups(&mut self, groups: Vec<Group>) {
        self.groups = Some(groups);
        self.list_rows();
    }

    fn list_rows(&mut self) {
        let groups = self.groups.iter().flatten().enumerate();
        self.rows = groups
            .filter(|(_, group)| self.show_needed || !group.is_needed())
            .flat_map(|(g, group)| {
                let files = (0..group.files.len()).map(move |f| Row::File(g, f));
                std::iter::once(Row::Header(g)).chain(files)
            })
            .collect();
    }

    fn recycled(&mut self, report: RecycleReport) {
        self.message = Some(recycle_summary(&report));
        self.refused = Refused::new(report.failed);
        let deleted: HashSet<PathBuf> = report.deleted.into_iter().collect();
        let mut groups = self.groups.take().unwrap_or_default();
        for group in &mut groups {
            group.files.retain(|f| !deleted.contains(&f.path));
        }
        groups.retain(|g| g.files.len() > 1);
        self.set_groups(groups);
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui::title(
            ui,
            tr!("Fichiers en double"),
            tr!("Les mêmes photos, vidéos ou documents, enregistrés plusieurs fois."),
        );
        let idle = self.searching.is_none() && self.recycling.is_none();

        ui.add_enabled_ui(idle, |ui| self.search_options(ui, &ctx));
        ui.add_space(8.0);

        if let Some(task) = &self.searching {
            ui::progress(ui, &task.progress);
        }
        if let Some(task) = &self.recycling {
            ui::progress(ui, &task.progress);
        }
        if let Some(message) = &self.message {
            ui::notice(ui, color::accent(), message);
            self.refused.ui(ui);
        }

        match &self.groups {
            Some(groups) if groups.is_empty() => {
                ui::notice(
                    ui,
                    color::accent(),
                    tr!("Aucun fichier en double ici. Tout est en ordre !"),
                );
            }
            Some(_) => {
                ui.add_enabled_ui(idle, |ui| self.results(ui));
            }
            None if idle => {
                let title = tr!("Où chercher des doublons ?");
                let text = tr!(
                    "Choisissez un endroit en haut, puis cliquez sur « Rechercher ». Rien n'est \
                     supprimé : vous verrez d'abord la liste."
                );
                ui::empty_page(ui, icon::COPIES, title, text, |_| {});
            }
            None => {}
        }

        if let Some(paths) = &self.confirming {
            let body = tr!(
                "{} à jeter. Un exemplaire de chaque fichier est gardé. \
                 En cas d'erreur, vous pourrez récupérer les autres dans la Corbeille de Windows.",
                count_of(paths.len() as u64, "copie")
            );
            if let Some(accepted) = ui::confirm(
                &ctx,
                tr!("Jeter les copies en trop ?"),
                &body,
                tr!("Mettre à la Corbeille"),
                ui::Effect::CanUndo,
            ) {
                let paths = self.confirming.take().unwrap_or_default();
                if accepted {
                    self.recycling = Some(ui::spawn(&ctx, move |p| winapi::recycle(paths, p)));
                }
            }
        }
    }

    fn search_options(&mut self, ui: &mut Ui, ctx: &Context) {
        let (mut browse, mut search) = (false, false);
        // Les boutons d'abord : un long nom de dossier ne doit pas les chasser.
        ui::row(
            ui,
            |ui| {
                search = ui.add(ui::primary(tr!("Rechercher"))).clicked();
                browse = ui.button(tr!("Autre dossier…")).clicked();
            },
            |ui| {
                ui.label(tr!("Chercher dans"));
                let current = self.root.as_deref().map(places::friendly);
                egui::ComboBox::from_id_salt("duplicates-root")
                    .selected_text(current.unwrap_or_else(|| tr!("Tous mes disques").into()))
                    .width(260.0)
                    .truncate()
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.root, None, tr!("Tous mes disques"));
                        let drives = self.drives.iter().cloned();
                        let home = std::env::home_dir().into_iter();
                        let folders = places::personal_folders().iter().map(|(_, p)| p.clone());
                        for folder in drives.chain(home).chain(folders) {
                            let label = places::friendly(&folder);
                            ui.selectable_value(&mut self.root, Some(folder), label);
                        }
                    });
            },
        );
        if browse && let Some(root) = ui::pick_folder() {
            self.root = Some(root);
        }
        if search {
            self.search(ctx);
        }
        if self.advanced {
            self.advanced_options(ui);
        }
    }

    fn advanced_options(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("Taille minimale"));
            ui::size_choice(
                ui,
                "duplicates-min",
                &mut self.options.min_size,
                &[KIB, 100 * KIB, MIB, 10 * MIB, 100 * MIB],
            );
            ui::checkbox(
                ui,
                &mut self.options.skip_technical,
                tr!("Ignorer les fichiers de logiciels (recommandé)"),
            )
            .on_hover_text(tr!(
                "AppData, .git, node_modules, .cargo…, et les .dll, .lib, .sys partout"
            ));
        });
        if !self.options.skip_technical {
            ui::notice(
                ui,
                color::danger(),
                tr!(
                    "Attention : chaque logiciel a besoin de sa propre copie de certains fichiers. \
                 Supprimer ces doublons peut empêcher des logiciels de fonctionner."
                ),
            );
        }
    }

    /// Dit ce qui a été laissé de côté, et permet de le voir.
    fn needed_notice(&mut self, ui: &mut Ui) {
        let groups = self.groups.iter().flatten();
        let needed = groups.filter(|g| g.is_needed()).count();
        if needed == 0 {
            return;
        }
        if needed == self.groups.iter().flatten().count() {
            ui.label(RichText::new(tr!("Aucun doublon inutile")).size(16.0));
        }
        ui.label(muted(tr!(
            "{} en plusieurs exemplaires, mais sans doute utiles là où ils sont : plusieurs packs \
             de sons, projets ou jeux partagent souvent les mêmes fichiers.",
            count_of(needed as u64, "fichier")
        )));
        let label = if self.show_needed {
            tr!("Les masquer")
        } else {
            tr!("Les afficher")
        };
        if ui.button(label).clicked() {
            self.show_needed ^= true;
            if !self.show_needed {
                // Rien de coché ne doit rester hors de vue.
                let groups = self.groups.iter_mut().flatten();
                for group in groups.filter(|g| g.is_needed()) {
                    group.files.iter_mut().for_each(|f| f.selected = false);
                }
            }
            self.list_rows();
        }
        ui.add_space(8.0);
    }

    fn results(&mut self, ui: &mut Ui) {
        self.needed_notice(ui);
        let Some(groups) = &mut self.groups else {
            return;
        };
        if self.rows.is_empty() {
            return;
        }
        let wasted: u64 = groups.iter().map(Group::wasted).sum();
        let useful = groups.iter().filter(|g| !g.is_needed()).count();
        let selected: usize = groups.iter().map(Group::selected).sum();
        let selected_size: u64 = groups.iter().map(|g| g.size * g.selected() as u64).sum();

        ui.label(
            RichText::new(tr!(
                "{} à récupérer : {} en plusieurs exemplaires",
                format_size(wasted),
                count_of(useful as u64, "fichier")
            ))
            .size(16.0)
            .family(ui::semibold()),
        );
        ui.horizontal_wrapped(|ui| {
            if self.advanced {
                ui.label(tr!("Garder"));
                egui::ComboBox::from_id_salt("keep")
                    .selected_text(keep_label(self.keep))
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for keep in [Keep::Oldest, Keep::Newest, Keep::ShortestPath] {
                            ui.selectable_value(&mut self.keep, keep, keep_label(keep));
                        }
                    });
            }
            if ui
                .button(tr!("Cocher les copies en trop"))
                .on_hover_text(tr!("Un exemplaire de chaque fichier reste décoché, ainsi que les copies qui semblent utiles")).clicked() {
                groups.iter_mut().for_each(|g| g.select_all_but(self.keep));
            }
            if ui.button(tr!("Tout décocher")).clicked() {
                let files = groups.iter_mut().flat_map(|g| &mut g.files);
                files.for_each(|f| f.selected = false);
            }
        });
        let mut asked = false;
        ui::action_bar(ui, &ui::chosen(selected as u64, "copie"), |ui| {
            let label = tr!("Mettre à la Corbeille ({})", format_size(selected_size));
            asked = ui.add_enabled(selected > 0, ui::primary(&label)).clicked();
        });
        if asked {
            let paths: Vec<_> = groups.iter().flat_map(Group::safe_to_delete).collect();
            let refused = selected - paths.len();
            self.message = (refused > 0).then(|| {
                tr!(
                    "Par sécurité, {} laissée en place : un fichier a changé depuis la recherche.",
                    count_of(refused as u64, "copie")
                )
            });
            self.confirming = (!paths.is_empty()).then_some(paths);
        }
        ui.label(muted(tr!(
            "Le logiciel voit que ces fichiers sont identiques, pas s'ils vous sont utiles. \
             Dans le doute, gardez-les."
        )));
        ui.add_space(4.0);

        let rows = &self.rows;
        ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            ui::ROW_HEIGHT,
            rows.len(),
            |ui, range| {
                for row in &rows[range] {
                    match *row {
                        Row::Header(g) => header_row(ui, &groups[g]),
                        Row::File(g, f) => {
                            let group = &mut groups[g];
                            let size = group.size;
                            let file = &mut group.files[f];
                            let age = match file.role {
                                Role::Copy => format_age(file.modified),
                                Role::Backup => tr!("Sauvegarde ?").to_owned(),
                                Role::Needed => tr!("Utile ici ?").to_owned(),
                            };
                            ui::file_row(ui, Some(&mut file.selected), &file.path, age, size);
                            // Toujours garder au moins un exemplaire.
                            if group.selected() == group.files.len() {
                                group.files[f].selected = false;
                                self.message = Some(
                                    tr!("Il faut garder au moins un exemplaire de chaque fichier.")
                                        .into(),
                                );
                            }
                        }
                    }
                }
            },
        );
    }
}

fn header_row(ui: &mut Ui, group: &Group) {
    ui::row(
        ui,
        |_| {},
        |ui| {
            ui.label(
                RichText::new(tr!("Le même fichier, {} fois", group.files.len()))
                    .family(ui::semibold())
                    .color(color::accent()),
            );
            ui.label(muted(match group.wasted() {
                0 if group.is_needed() => tr!("sans doute utile à chaque endroit").to_owned(),
                0 => tr!("sans doute une copie de sauvegarde").to_owned(),
                wasted => tr!("{} à récupérer", format_size(wasted)),
            }));
        },
    );
}

fn keep_label(keep: Keep) -> &'static str {
    match keep {
        Keep::Oldest => tr!("le plus ancien"),
        Keep::Newest => tr!("le plus récent"),
        Keep::ShortestPath => tr!("le chemin le plus court"),
    }
}
