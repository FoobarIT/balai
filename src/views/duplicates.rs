use super::disk::recycle_summary;
use super::{Headline, Refused};
use crate::engine::collections::Kind;
use crate::engine::duplicates::{self, Group, Keep, Options, Role};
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
    /// Donne aussi le nombre de copies laissées en place par sécurité.
    recycling: Option<Task<(RecycleReport, usize)>>,
    /// `None` tant qu'aucune recherche n'a abouti.
    groups: Option<Vec<Group>>,
    /// Lignes affichées, dans l'ordre : un en-tête puis les copies de chaque groupe.
    rows: Vec<Row>,
    /// Nombre de fichiers affichables de chaque type.
    kinds: Vec<(Kind, usize)>,
    /// Seul type affiché ; `None` pour tous.
    kind: Option<Kind>,
    /// Montre aussi les fichiers sans doute utiles à chaque endroit.
    show_needed: bool,
    keep: Keep,
    confirming: bool,
    totals: Totals,
    message: Option<String>,
    pub refused: Refused,
    advanced: bool,
}

/// Sommes affichées. Les refaire à chaque image ralentirait les très longues listes.
#[derive(Default)]
struct Totals {
    /// Place à récupérer, tous types confondus.
    all_wasted: u64,
    /// Fichiers sans doute utiles partout, tous types confondus.
    needed: usize,
    /// Pour le type affiché : place à récupérer, fichiers concernés, fichiers à vérifier.
    wasted: u64,
    useful: usize,
    unsure: usize,
    selected: usize,
    selected_size: u64,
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
            kinds: Vec::new(),
            kind: None,
            show_needed: false,
            keep: Keep::Best,
            confirming: false,
            totals: Totals::default(),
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
                self.confirming = false;
            }
            self.options = SAFE_OPTIONS;
            self.keep = Keep::Best;
        }
    }

    /// Change quelque chose sur le PC en ce moment : fermer Balai couperait ce travail.
    pub fn is_changing(&self) -> bool {
        self.recycling.is_some()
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
        let wasted = if groups.is_empty() {
            0
        } else {
            self.totals.all_wasted
        };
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
            Some(Some((report, left))) => self.recycled(report, left),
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
        let count = |kind| {
            let groups = self.groups.iter().flatten();
            let visible = groups.filter(|g| self.show_needed || !g.is_needed());
            visible.filter(|g| g.kind == kind).count()
        };
        let mut kinds = Kind::ALL.map(|kind| (kind, count(kind))).to_vec();
        kinds.retain(|&(_, count)| count > 0);
        self.kinds = kinds;
        // Plus rien de ce type : mieux vaut tout montrer qu'une page vide.
        let kind = self.kind;
        if !self.kinds.iter().any(|&(k, _)| Some(k) == kind) {
            self.kind = None;
        }
        let shown = |group: &Group| {
            (self.show_needed || !group.is_needed()) && self.kind.is_none_or(|k| k == group.kind)
        };
        // Rien de coché ne doit rester hors de vue.
        for group in self.groups.iter_mut().flatten().filter(|g| !shown(g)) {
            group.files.iter_mut().for_each(|f| f.selected = false);
        }
        let groups = || self.groups.iter().flatten();
        let in_kind = || groups().filter(|g| self.kind.is_none_or(|k| k == g.kind));
        self.totals = Totals {
            all_wasted: groups().map(Group::wasted).sum(),
            needed: groups().filter(|g| g.is_needed()).count(),
            wasted: in_kind().map(Group::wasted).sum(),
            useful: in_kind().filter(|g| g.wasted() > 0).count(),
            unsure: in_kind()
                .filter(|g| g.wasted() == 0 && !g.is_needed())
                .count(),
            ..Totals::default()
        };
        let groups = groups().enumerate();
        self.rows = groups
            .filter(|(_, group)| shown(group))
            .flat_map(|(g, group)| {
                let files = (0..group.files.len()).map(move |f| Row::File(g, f));
                std::iter::once(Row::Header(g)).chain(files)
            })
            .collect();
        self.count_selected();
    }

    /// À refaire dès qu'une case change.
    fn count_selected(&mut self) {
        let groups = || self.groups.iter().flatten();
        let selected = groups().map(Group::selected).sum();
        let selected_size = groups().map(|g| g.size * g.selected() as u64).sum();
        self.totals.selected = selected;
        self.totals.selected_size = selected_size;
    }

    fn recycled(&mut self, report: RecycleReport, left: usize) {
        let mut message = String::new();
        if left > 0 {
            message = tr!(
                "Par sécurité, {} laissée en place : un fichier a changé depuis la recherche.",
                count_of(left as u64, "copie")
            );
        }
        if left == 0 || !report.deleted.is_empty() || !report.failed.is_empty() {
            message = format!("{} {message}", recycle_summary(&report));
        }
        self.message = Some(message.trim_end().to_owned());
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

        if self.confirming {
            let body = tr!(
                "{} à jeter. Un exemplaire de chaque fichier est gardé. \
                 En cas d'erreur, vous pourrez récupérer les autres dans la Corbeille de Windows.",
                count_of(self.totals.selected as u64, "copie")
            );
            if let Some(accepted) = ui::confirm(
                &ctx,
                tr!("Jeter les copies en trop ?"),
                &body,
                tr!("Mettre à la Corbeille"),
                ui::Effect::CanUndo,
            ) {
                self.confirming = false;
                if accepted {
                    let groups = self.groups.iter().flatten();
                    let chosen: Vec<Group> = groups.filter(|g| g.selected() > 0).cloned().collect();
                    self.recycling = Some(ui::spawn(&ctx, move |progress| {
                        let wanted: usize = chosen.iter().map(Group::selected).sum();
                        let paths: Vec<_> = chosen.iter().flat_map(Group::safe_to_delete).collect();
                        let left = wanted - paths.len();
                        (winapi::recycle(paths, progress), left)
                    }));
                }
            }
        }
    }

    fn search_options(&mut self, ui: &mut Ui, ctx: &Context) {
        let mut search = false;
        // Les boutons d'abord : un long nom de dossier ne doit pas les chasser.
        ui::row(
            ui,
            |ui| {
                search = ui.add(ui::primary(tr!("Rechercher"))).clicked();
            },
            |ui| {
                ui.label(tr!("Chercher dans"));
                let current = self.root.clone().unwrap_or_default();
                if let Some(root) = ui::place_choice(ui, "duplicates-root", &current, &self.drives)
                {
                    self.root = (!root.as_os_str().is_empty()).then_some(root);
                }
            },
        );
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
        let needed = self.totals.needed;
        if needed == 0 {
            return;
        }
        if needed == self.groups.as_ref().map_or(0, Vec::len) {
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
            self.list_rows();
        }
        ui.add_space(8.0);
    }

    /// Boutons « Images », « Vidéos »… pour ne voir qu'un type de fichier.
    fn kind_choice(&mut self, ui: &mut Ui) {
        if self.kinds.len() < 2 {
            return;
        }
        let before = self.kind;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.kind, None, tr!("Tout"));
            for &(kind, count) in &self.kinds {
                let label = crate::lang::oriented(&format!("{} ({count})", kind_label(kind)));
                ui.selectable_value(&mut self.kind, Some(kind), label);
            }
        });
        ui.add_space(4.0);
        if self.kind != before {
            self.list_rows();
        }
    }

    fn results(&mut self, ui: &mut Ui) {
        self.needed_notice(ui);
        self.kind_choice(ui);
        let Some(groups) = &mut self.groups else {
            return;
        };
        if self.rows.is_empty() {
            return;
        }
        let kind = self.kind;
        let in_kind = |g: &Group| kind.is_none_or(|k| k == g.kind);
        let Totals {
            wasted,
            useful,
            unsure,
            selected,
            selected_size,
            ..
        } = self.totals;
        let mut changed = false;

        if wasted > 0 {
            let title = tr!(
                "{} à récupérer : {} en plusieurs exemplaires",
                format_size(wasted),
                count_of(useful as u64, "fichier")
            );
            ui.label(RichText::new(title).size(16.0).family(ui::semibold()));
        }
        if unsure > 0 {
            ui.label(muted(tr!(
                "{} à vérifier vous-même : rien ne dit qu'une copie est de trop. Balai ne coche \
                 jamais ces cas.",
                count_of(unsure as u64, "fichier")
            )));
        }
        ui.horizontal_wrapped(|ui| {
            if self.advanced {
                ui.label(tr!("Garder"));
                egui::ComboBox::from_id_salt("keep")
                    .selected_text(keep_label(self.keep))
                    .width(180.0)
                    .show_ui(ui, |ui| {
                        for keep in [Keep::Best, Keep::Oldest, Keep::Newest, Keep::ShortestPath] {
                            ui.selectable_value(&mut self.keep, keep, keep_label(keep));
                        }
                    });
            }
            if ui
                .button(tr!("Cocher les copies en trop"))
                .on_hover_text(tr!("Un exemplaire de chaque fichier reste décoché, ainsi que les copies qui semblent utiles")).clicked() {
                let groups = groups.iter_mut().filter(|g| in_kind(g));
                groups.for_each(|g| g.select_all_but(self.keep));
                changed = true;
            }
            if ui.button(tr!("Tout décocher")).clicked() {
                let files = groups.iter_mut().flat_map(|g| &mut g.files);
                files.for_each(|f| f.selected = false);
                changed = true;
            }
        });
        let mut asked = false;
        ui::action_bar(ui, &ui::chosen(selected as u64, "copie"), |ui| {
            let label = tr!("Mettre à la Corbeille ({})", format_size(selected_size));
            asked = ui.add_enabled(selected > 0, ui::primary(&label)).clicked();
        });
        if asked {
            self.confirming = true;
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
                            let choosing = group.selected() > 0;
                            let file = &mut group.files[f];
                            let note = match file.role {
                                Role::Copy if choosing && !file.selected => {
                                    RichText::new(tr!("Gardé")).color(color::success())
                                }
                                Role::Copy => muted(format_age(file.modified)),
                                Role::Backup => muted(tr!("Sauvegarde ?")),
                                Role::Needed => muted(tr!("Utile ici ?")),
                                Role::Unsure => muted(tr!("À vérifier")),
                            };
                            changed |=
                                ui::file_row(ui, Some(&mut file.selected), &file.path, note, size);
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
        if changed {
            self.count_selected();
        }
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
                0 if group.files.iter().any(|f| f.role == Role::Unsure) => {
                    tr!("à vérifier vous-même").to_owned()
                }
                0 => tr!("sans doute une copie de sauvegarde").to_owned(),
                wasted => tr!("{} à récupérer", format_size(wasted)),
            }));
        },
    );
}

fn keep_label(keep: Keep) -> &'static str {
    match keep {
        Keep::Best => tr!("le mieux rangé"),
        Keep::Oldest => tr!("le plus ancien"),
        Keep::Newest => tr!("le plus récent"),
        Keep::ShortestPath => tr!("le chemin le plus court"),
    }
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Image => tr!("Images"),
        Kind::Video => tr!("Vidéos"),
        Kind::Audio => tr!("Audio"),
        Kind::Document => tr!("Documents"),
        Kind::Archive => tr!("Archives et installateurs"),
        Kind::Other => tr!("Autres"),
    }
}
