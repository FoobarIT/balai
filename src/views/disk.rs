use super::map::{self, Detail, MapOptions, Move, Scene, Tint};
use super::{Headline, Refused};
use crate::engine::alerts::{self, Alert, Settings};
use crate::engine::history::{self, Change, Growth, History};
use crate::engine::places::{self, Action, Place};
use crate::engine::scan::{self, Link, LinkState, Node, Scan};
use crate::engine::task::{Task, take_finished};
use crate::engine::util::{
    self, belongs_to_software, count_of, format_age, format_ago, format_size, is_protected, reveal,
};
use crate::engine::winapi::{self, RecycleReport};
use crate::lang;
use crate::tr;
use crate::ui::{self, color, icon, muted};
use eframe::egui::{
    self, Align, Align2, Context, CornerRadius, FontId, Frame, Layout, PopupCloseBehavior, Rect,
    RichText, ScrollArea, Sense, Slider, Ui, ViewportCommand,
    containers::menu::{MenuButton, MenuConfig},
    pos2, vec2,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// Largeur de la liste des liens, à droite de la carte.
const LINKS_WIDTH: f32 = 270.0;

const CHANGES_SHOWN: usize = 25;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Places,
    Growth,
    Alerts,
    Folders,
    Files,
}

/// Une analyse terminée, et son repère pour les prochaines.
struct Scanned {
    scan: Scan,
    taken: u64,
    saved: bool,
}

pub struct DiskView {
    drives: Vec<PathBuf>,
    /// Disques qu'un administrateur analyserait bien plus vite. Vide si Balai l'est déjà.
    slowed: Vec<PathBuf>,
    /// Une autre page travaille : ce n'est pas le moment de relancer Balai.
    pub must_stay_open: bool,
    scanning: Option<Task<Option<Scanned>>>,
    /// Endroit de l'analyse en cours.
    scanned_root: PathBuf,
    recycling: Option<Task<RecycleReport>>,
    scan: Option<Scan>,
    /// Date de l'analyse affichée, en secondes.
    taken: u64,
    /// L'analyse affichée servira de repère la prochaine fois.
    saved: bool,
    /// `None` si Windows n'indique pas où ranger les repères.
    pub history: Option<History>,
    /// Repères auxquels l'analyse peut être comparée.
    points: Vec<u64>,
    growth: Option<Growth>,
    settings: Settings,
    alerts: Vec<Alert>,
    places: Vec<Place>,
    /// Positions, dans `big_files`, des fichiers personnels.
    personal_files: Vec<usize>,
    advanced: bool,
    tab: Tab,
    /// Dossier affiché : noms successifs depuis la racine.
    location: Vec<String>,
    pub map: MapOptions,
    /// Liens du trait cliqué sur la carte.
    shown_links: Vec<Link>,
    selected: HashSet<PathBuf>,
    confirming: bool,
    message: Option<String>,
    pub refused: Refused,
    /// L'utilisateur veut aller désinstaller des logiciels.
    wants_uninstall: bool,
}

impl Default for DiskView {
    fn default() -> Self {
        let drives = winapi::drives();
        let slowed = if winapi::is_admin() {
            Vec::new()
        } else {
            let readable = drives.iter().filter(|d| winapi::supports_links(d));
            readable.cloned().collect()
        };
        Self {
            drives,
            slowed,
            must_stay_open: false,
            scanning: None,
            scanned_root: PathBuf::new(),
            recycling: None,
            scan: None,
            taken: 0,
            saved: true,
            history: History::open(),
            points: Vec::new(),
            growth: None,
            settings: Settings::default(),
            alerts: Vec::new(),
            places: Vec::new(),
            personal_files: Vec::new(),
            advanced: false,
            tab: Tab::Places,
            location: Vec::new(),
            map: MapOptions::default(),
            shown_links: Vec::new(),
            selected: HashSet::new(),
            confirming: false,
            message: None,
            refused: Refused::default(),
            wants_uninstall: false,
        }
    }
}

impl DiskView {
    /// Analyse ce dossier ; un chemin vide désigne tous les disques.
    pub fn start(&mut self, ctx: &Context, root: PathBuf) {
        if let Some(previous) = &self.scanning {
            previous.progress.cancel();
        }
        self.message = None;
        self.refused = Refused::default();
        let drives = self.drives.clone();
        let history = self.history.clone();
        self.scanned_root = root.clone();
        self.scanning = Some(ui::spawn(ctx, move |progress| {
            let scan = if root.as_os_str().is_empty() {
                scan::scan_all(&drives, progress)
            } else {
                scan::scan(&root, progress)
            }?;
            let taken = history::seconds(SystemTime::now());
            let saved = history.is_some_and(|h| h.save(&scan, taken).is_ok());
            Some(Scanned { scan, taken, saved })
        }));
    }

    /// Analyse demandée juste avant le passage en administrateur.
    pub fn resume(&mut self, ctx: &Context, root: PathBuf) {
        let known = self.drives.contains(&root);
        self.start(ctx, if known { root } else { PathBuf::new() });
    }

    /// Vrai si l'un de ces disques est lent dès qu'on lit plusieurs fichiers à la fois.
    pub fn has_slow_drive(&self) -> bool {
        let mut drives = self.drives.iter();
        drives.any(|drive| {
            let letter = drive.to_string_lossy();
            let disk = winapi::disk_of(letter.trim_end_matches('\\'));
            disk.is_some_and(|(_, fast)| !fast)
        })
    }

    /// Vrai si passer en administrateur accélérerait l'analyse de cet endroit.
    pub fn can_go_faster(&self, root: &Path) -> bool {
        let everything = root.as_os_str().is_empty();
        let slowed = self.slowed.iter().any(|d| everything || d == root);
        slowed && !self.must_stay_open && self.recycling.is_none()
    }

    /// Tous les disques internes, réunis sur la même carte.
    pub fn start_all(&mut self, ctx: &Context) {
        self.start(ctx, PathBuf::new());
    }

    /// Remplace l'analyse par un exemple.
    #[cfg(test)]
    pub fn set_scan(&mut self, tree: Node) {
        self.scan = Some(Scan {
            root: PathBuf::new(),
            tree,
            big_files: Vec::new(),
            denied: 0,
            links: vec![Link {
                path: r"C:\Users\Saved games".into(),
                target: r"D:\Games".into(),
                state: LinkState::Active,
                system: false,
            }],
        });
        self.taken = history::seconds(SystemTime::now());
        self.refresh_alerts();
        self.refresh_growth(None);
    }

    #[cfg(test)]
    pub fn set_drives(&mut self, drives: Vec<PathBuf>) {
        self.drives = drives;
    }

    #[cfg(test)]
    pub fn set_slowed(&mut self, drives: Vec<PathBuf>) {
        self.slowed = drives;
    }

    pub fn set_advanced(&mut self, advanced: bool) {
        self.advanced = advanced;
        // Un fichier coché puis masqué ne doit pas partir à la Corbeille.
        self.selected.clear();
        self.confirming = false;
        if !advanced && matches!(self.tab, Tab::Alerts | Tab::Folders) {
            self.tab = Tab::Places;
        }
    }

    /// Vrai une seule fois après un clic sur « Désinstaller des logiciels ».
    pub fn take_uninstall_request(&mut self) -> bool {
        std::mem::take(&mut self.wants_uninstall)
    }

    pub fn busy(&self) -> bool {
        self.scanning.is_some() || self.recycling.is_some()
    }

    pub fn cancel_search(&self) {
        if let Some(task) = &self.scanning {
            task.progress.cancel();
        }
    }

    pub fn headline(&self) -> Option<Headline> {
        let scan = self.scan.as_ref()?;
        let biggest = self.places.first()?;
        let files: u64 = self
            .personal_files
            .iter()
            .map(|&i| scan.big_files[i].size)
            .sum();
        Some(Headline {
            title: tr!(
                "« {} » prend le plus de place : {}",
                lang::text(&biggest.label),
                format_size(biggest.size)
            ),
            detail: if let Some(growth) = self.growth.as_ref().filter(|g| g.total >= GIB as i64)
                && let Some(first) = growth.grown.first()
            {
                tr!(
                    "{} de plus qu'{}, surtout dans : {}",
                    format_size(growth.total.unsigned_abs()),
                    format_ago(growth.since),
                    place_name(&first.path)
                )
            } else if files > 0 {
                tr!(
                    "Vos plus gros fichiers pèsent {} au total.",
                    format_size(files)
                )
            } else {
                tr!("Aucun gros fichier personnel à signaler.").into()
            },
            useful: true,
            gain: 0,
        })
    }

    #[cfg(test)]
    pub fn set_alert_min_size(&mut self, min_size: u64) {
        self.settings.min_size = min_size;
        self.refresh_alerts();
    }

    pub fn poll(&mut self) {
        match take_finished(&mut self.scanning) {
            Some(Some(Some(result))) => {
                self.scan = Some(result.scan);
                self.taken = result.taken;
                self.saved = result.saved;
                self.location.clear();
                self.selected.clear();
                self.refresh_alerts();
                self.refresh_growth(None);
            }
            Some(None) => {
                self.message = Some(tr!("Une erreur interne a interrompu l'analyse.").into());
            }
            // Rien de fini, ou analyse annulée.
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

    fn recycled(&mut self, report: RecycleReport) {
        self.message = Some(recycle_summary(&report));
        self.refused = Refused::new(report.failed);
        self.selected.clear();
        if let Some(scan) = &mut self.scan {
            scan.forget_files(&report.deleted);
        }
        self.refresh_alerts();
        self.refresh_growth(self.growth.as_ref().map(|g| g.since));
    }

    /// Compare l'analyse avec ce repère, ou avec le plus utile.
    fn refresh_growth(&mut self, since: Option<u64>) {
        let (Some(scan), Some(history)) = (&self.scan, &self.history) else {
            return;
        };
        let (points, advised) = history.choices(scan, self.taken);
        let since = since.filter(|s| points.contains(s)).or(advised);
        self.points = points;
        self.growth = since.map(|since| history.compare(scan, since));
    }

    pub fn scan(&self) -> Option<&Scan> {
        self.scan.as_ref()
    }

    pub fn has_history(&self) -> bool {
        self.history.as_ref().is_some_and(|h| !h.is_empty())
    }

    /// Oublie les analyses passées.
    pub fn clear_history(&mut self) {
        if let Some(history) = &self.history {
            history.clear();
        }
        self.points.clear();
        self.growth = None;
        self.saved = false;
    }

    fn refresh_alerts(&mut self) {
        let Some(scan) = &self.scan else { return };
        self.alerts = alerts::find(&scan.root, &scan.tree, self.settings);
        self.places = places::breakdown(scan, self.settings);
        self.personal_files = (0..scan.big_files.len())
            .filter(|&i| !belongs_to_software(&scan.big_files[i].path))
            .collect();
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui::title(
            ui,
            tr!("Espace utilisé"),
            tr!("Où est passée la place, et ce que vous pouvez y faire."),
        );

        self.source_bar(ui, false);
        let Some(scan) = &self.scan else {
            return;
        };

        if self.advanced && scan.denied > 0 {
            ui.label(
                muted(tr!(
                    "Non compté, car illisible sans droits d'administrateur : {}.",
                    count_of(scan.denied, "dossier")
                ))
                .small(),
            );
        }
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tab, Tab::Places, tr!("Vue d'ensemble"));
            ui.selectable_value(&mut self.tab, Tab::Growth, tr!("Ce qui a grossi"));
            ui.selectable_value(&mut self.tab, Tab::Files, tr!("Gros fichiers"));
            if self.advanced {
                let alerts = tr!("Alertes ({})", self.alerts.len());
                ui.selectable_value(&mut self.tab, Tab::Alerts, alerts);
                ui.selectable_value(&mut self.tab, Tab::Folders, tr!("Dossiers"));
            }
        });
        ui.add_space(4.0);

        match self.tab {
            Tab::Places => self.places_tab(ui),
            Tab::Growth => self.growth_tab(ui),
            Tab::Alerts => self.alerts_tab(ui),
            Tab::Folders => self.folders_tab(ui),
            Tab::Files => self.files_tab(ui),
        }
    }

    /// Choix de l'endroit analysé, commun aux pages Espace utilisé et Carte.
    fn source_bar(&mut self, ui: &mut Ui, on_map: bool) {
        let ctx = ui.ctx().clone();
        if self.scan.is_none() && !self.busy() {
            if let Some(message) = &self.message {
                ui::notice(ui, color::accent(), message);
            }
            self.first_choice(ui, on_map);
            return;
        }
        let idle = !self.busy();
        let current = self.scan.as_ref().map(|s| s.root.clone());
        let (mut start, mut again, mut faster) = (None, false, None);
        let shown = current
            .clone()
            .filter(|root| idle && self.can_go_faster(root));
        ui.add_enabled_ui(idle, |ui| {
            ui::row(
                ui,
                |ui| {
                    again = current.is_some() && ui.button(tr!("Refaire l'analyse")).clicked();
                    if shown.is_some() && quick_button(ui) {
                        faster = shown;
                    }
                },
                |ui| {
                    let root = current.as_deref().unwrap_or(Path::new(""));
                    start = ui::place_choice(ui, "disk-root", root, &self.drives);
                    // Trop peu de place : mieux vaut rien que quelques lettres.
                    if let Some(scan) = &self.scan
                        && ui.available_width() > 90.0
                    {
                        let files = count_of(scan.tree.files, "fichier");
                        let summary = format!("{}, {files}", format_size(scan.tree.size));
                        ui.add(egui::Label::new(muted(summary)).truncate());
                    }
                },
            );
        });
        if let Some(root) = start.or(current.filter(|_| again)) {
            self.start(&ctx, root);
        }
        ui.add_space(8.0);

        if let Some(task) = &self.scanning {
            ui::progress(ui, &task.progress);
            if self.can_go_faster(&self.scanned_root) {
                ui.horizontal(|ui| {
                    ui.label(muted(tr!("Trop long ?")));
                    if quick_button(ui) {
                        faster = Some(self.scanned_root.clone());
                    }
                });
            }
        }
        if let Some(root) = faster {
            go_faster(&ctx, &root, page_name(on_map));
        }
        if let Some(task) = &self.recycling {
            ui::progress(ui, &task.progress);
        }
        if let Some(message) = &self.message {
            ui::notice(ui, color::accent(), message);
            self.refused.ui(ui);
        }
    }

    /// Avant la première analyse : un seul grand bouton, au centre.
    fn first_choice(&mut self, ui: &mut Ui, on_map: bool) {
        let ctx = ui.ctx().clone();
        let title = tr!("Rien n'est encore analysé");
        let text = tr!(
            "Balai mesure vos dossiers pour montrer ce qui prend de la place. Rien n'est supprimé."
        );
        let can_go_faster = self.can_go_faster(Path::new(""));
        let (mut all, mut other, mut faster) = (false, false, false);
        ui::empty_page(ui, icon::DISK, title, text, |ui| {
            let button = ui::primary_large(tr!("Analyser tous mes disques"));
            all = ui.add_sized(vec2(260.0, 44.0), button).clicked();
            if can_go_faster {
                faster = quick_button(ui);
            }
            other = ui.button(tr!("Choisir un autre endroit…")).clicked();
        });
        if faster {
            go_faster(&ctx, Path::new(""), page_name(on_map));
        } else if all {
            self.start_all(&ctx);
        } else if other && let Some(root) = ui::pick_folder() {
            self.start(&ctx, root);
        }
    }

    fn places_tab(&mut self, ui: &mut Ui) {
        let Some(scan) = &self.scan else { return };
        let mut uninstall = false;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for place in &self.places {
                // Le dossier anormalement gros qui explique le poids de cet endroit.
                let culprit = self.alerts.iter().find(|a| {
                    place.action == Action::Open
                        && place.path != scan.root
                        && a.path != place.path
                        && a.path.starts_with(&place.path)
                });
                uninstall |= place_card(ui, place, culprit, scan.tree.size);
            }
        });
        self.wants_uninstall |= uninstall;
    }

    fn growth_tab(&mut self, ui: &mut Ui) {
        let Some(growth) = &self.growth else {
            let text = if self.saved {
                tr!(
                    "C'est la première analyse de cet endroit. Refaites-en une dans quelques \
                     jours : vous verrez ici ce qui a grossi entre-temps."
                )
            } else {
                tr!("Aucune analyse passée n'a été gardée. Refaites l'analyse pour en garder une.")
            };
            ui::notice(ui, color::accent(), text);
            return;
        };
        let mut since = growth.since;
        ui.horizontal(|ui| {
            ui.set_min_height(32.0);
            ui.label(muted(tr!("Comparer avec l'analyse faite")));
            egui::ComboBox::from_id_salt("growth-since")
                .selected_text(format_ago(since))
                .width(150.0)
                .show_ui(ui, |ui| {
                    for &point in &self.points {
                        ui.selectable_value(&mut since, point, format_ago(point));
                    }
                });
        });
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            growth_summary(ui, growth);
            for (title, changes) in [
                (tr!("Ce qui a grossi"), &growth.grown),
                (tr!("Ce qui a diminué"), &growth.shrunk),
            ] {
                if changes.is_empty() {
                    continue;
                }
                ui.add_space(8.0);
                ui::section(ui, title);
                for change in changes.iter().take(CHANGES_SHOWN) {
                    change_card(ui, change);
                }
            }
        });
        if since != growth.since {
            self.refresh_growth(Some(since));
        }
    }

    fn alerts_tab(&mut self, ui: &mut Ui) {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("Signaler un dossier qui pèse au moins"));
            changed |= ui
                .add(
                    Slider::new(&mut self.settings.factor, 2.0..=30.0)
                        .step_by(1.0)
                        .suffix(" ×"),
                )
                .changed();
            ui.label(tr!("la moyenne de ses voisins, et plus de"));
            changed |= ui::size_choice(
                ui,
                "alert-min",
                &mut self.settings.min_size,
                &[100 * MIB, 500 * MIB, GIB, 5 * GIB, 10 * GIB, 50 * GIB],
            );
        });
        if changed {
            self.refresh_alerts();
        }
        ui.add_space(4.0);
        if self.alerts.is_empty() {
            ui::notice(
                ui,
                color::accent(),
                tr!("Aucun dossier disproportionné avec ces réglages."),
            );
            return;
        }

        let mut explore = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for alert in &self.alerts {
                if alert_card(ui, alert) {
                    explore = Some(alert.path.clone());
                }
            }
        });
        if let (Some(path), Some(scan)) = (explore, &self.scan)
            && let Some(location) = scan.locate(&path)
        {
            self.location = location;
            self.tab = Tab::Folders;
        }
    }

    /// Page « Carte » : les dossiers en bulles, et les liens entre eux.
    pub fn map_ui(&mut self, ui: &mut Ui) {
        ui::title(
            ui,
            tr!("Carte"),
            tr!("Vos dossiers en un coup d'œil. Cliquez sur une bulle pour y entrer."),
        );
        self.source_bar(ui, true);
        let Some(scan) = &self.scan else { return };

        let (node, path) = current_folder(scan, &mut self.location);
        let options = &mut self.map;
        // Ceux que Windows crée pour les vieux logiciels n'intéressent pas grand monde.
        let advanced = self.advanced;
        let links: Vec<&Link> = scan
            .links
            .iter()
            .filter(|l| advanced || !l.system)
            .filter(|l| util::is_inside(&l.path, &path) || util::is_inside(&l.target, &path))
            .collect();
        // La fiche ne garde que les liens de la carte affichée.
        self.shown_links.retain(|l| links.contains(&l));
        let mut go_to = None;
        ui::row(
            ui,
            |ui| {
                let button = MenuButton::new(tr!("Affichage"));
                let stay = PopupCloseBehavior::CloseOnClickOutside;
                button
                    .config(MenuConfig::new().close_behavior(stay))
                    .ui(ui, |ui| map_options(ui, options));
                let label = tr!("Liste des liens ({})", links.len());
                ui.toggle_value(&mut options.list, label);
            },
            |ui| go_to = breadcrumb(ui, scan, &self.location, &path),
        );

        if go_to.is_none() && !self.location.is_empty() && ui::wants_back(ui) {
            go_to = Some(self.location.len() - 1);
        }
        let title = match self.location.last() {
            Some(name) => places::folder_name(name),
            None => match scan.root.file_name() {
                Some(name) => name.to_string_lossy().into_owned(),
                None => places::friendly(&scan.root),
            },
        };
        let space = ui.available_rect_before_wrap();
        let mut map_space = space;
        let (mut pointed, mut open) = (None, None);
        if options.list {
            map_space.max.x -= LINKS_WIDTH + 12.0;
            let list_space = space.with_min_x(space.right() - LINKS_WIDTH);
            ui::place(ui, list_space, Layout::top_down(Align::LEFT), |ui| {
                (pointed, open) = link_list(ui, scan, &links);
            });
        }
        let mut moved = None;
        ui::place(ui, map_space, Layout::top_down(Align::LEFT), |ui| {
            let scene = Scene {
                node,
                title: &title,
                path: &path,
                can_go_up: !self.location.is_empty(),
                options: *options,
                links: &links,
                focus: match &pointed {
                    Some(link) => std::slice::from_ref(link),
                    None => &self.shown_links,
                },
            };
            moved = map::show(ui, &scene);
        });
        if options.links && !self.shown_links.is_empty() {
            let corner = map_space.left_top() + vec2(0.0, 8.0);
            let (location, close) = link_sheet(ui, scan, &self.shown_links, corner);
            open = open.or(location);
            if close {
                self.shown_links.clear();
            }
        }

        if let Some(depth) = go_to {
            self.location.truncate(depth);
        }
        match moved {
            Some(Move::Enter(names)) => self.location.extend(names),
            Some(Move::Up) => {
                self.location.pop();
            }
            Some(Move::Links(links)) => self.shown_links = links,
            None => {}
        }
        if let Some(location) = open {
            self.location = location;
        }
    }

    fn folders_tab(&mut self, ui: &mut Ui) {
        let Some(scan) = &self.scan else { return };

        let (node, path) = current_folder(scan, &mut self.location);
        let go_to = breadcrumb(ui, scan, &self.location, &path);

        // Un dossier est signalé s'il est en alerte, ou s'il en contient un.
        let leads_to_alert = |dir: &Path| self.alerts.iter().any(|a| a.path.starts_with(dir));
        let has_files = node.own_size > 0;
        let rows = node.children.len() + usize::from(has_files);
        if rows == 0 {
            ui.label(muted(tr!("Dossier vide ou illisible.")));
        }
        let mut enter = None;
        ScrollArea::vertical()
            .auto_shrink(false)
            .id_salt(&path)
            .show_rows(ui, ui::ROW_HEIGHT, rows, |ui, range| {
                for index in range {
                    match node.children.get(index) {
                        Some(child) => {
                            let alert = leads_to_alert(&path.join(&child.name));
                            if folder_row(ui, child, node.size, alert) {
                                enter = Some(child.name.clone());
                            }
                        }
                        None => {
                            share_row(
                                ui,
                                tr!("Fichiers placés directement ici"),
                                None,
                                node.own_size,
                                node.size,
                                color::muted(),
                                Sense::hover(),
                            );
                        }
                    }
                }
            });

        if let Some(depth) = go_to {
            self.location.truncate(depth);
        }
        self.location.extend(enter);
    }

    fn files_tab(&mut self, ui: &mut Ui) {
        let Some(scan) = &self.scan else { return };
        let shown: Vec<usize> = if self.advanced {
            (0..scan.big_files.len()).collect()
        } else {
            self.personal_files.clone()
        };
        if shown.is_empty() {
            ui::notice(ui, color::accent(), tr!("Aucun gros fichier à signaler."));
            return;
        }
        let total: u64 = scan
            .big_files
            .iter()
            .filter(|f| self.selected.contains(&f.path))
            .map(|f| f.size)
            .sum();
        let busy = self.recycling.is_some() || self.scanning.is_some();
        ui.label(muted(tr!(
            "Cochez ceux dont vous n'avez plus besoin. À droite : leur âge et leur taille."
        )));
        let count = self.selected.len() as u64;
        ui::action_bar(ui, &ui::chosen(count, "fichier"), |ui| {
            let label = tr!("Mettre à la Corbeille ({})", format_size(total));
            let ready = !busy && count > 0;
            if ui.add_enabled(ready, ui::primary(&label)).clicked() {
                self.confirming = true;
            }
        });

        ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            ui::ROW_HEIGHT,
            shown.len(),
            |ui, range| {
                for &index in &shown[range] {
                    let file = &scan.big_files[index];
                    let mut selected = self.selected.contains(&file.path);
                    let choice = (!busy && !is_protected(&file.path)).then_some(&mut selected);
                    let age = format_age(file.modified);
                    if ui::file_row(ui, choice, &file.path, muted(age), file.size) {
                        if selected {
                            self.selected.insert(file.path.clone());
                        } else {
                            self.selected.remove(&file.path);
                        }
                    }
                }
            },
        );

        if self.confirming {
            let body = tr!(
                "{} ({}) à jeter. En cas d'erreur, vous pourrez les récupérer dans la Corbeille de Windows.",
                count_of(self.selected.len() as u64, "fichier"),
                format_size(total)
            );
            let ctx = ui.ctx().clone();
            if let Some(accepted) = ui::confirm(
                &ctx,
                tr!("Mettre à la Corbeille ?"),
                &body,
                tr!("Mettre à la Corbeille"),
                ui::Effect::CanUndo,
            ) {
                self.confirming = false;
                if accepted {
                    let paths = self.selected.iter().cloned().collect();
                    self.recycling = Some(ui::spawn(&ctx, move |p| winapi::recycle(paths, p)));
                }
            }
        }
    }
}

fn map_options(ui: &mut Ui, options: &mut MapOptions) {
    ui.set_min_width(330.0);
    ui.spacing_mut().button_padding = vec2(14.0, 7.0);
    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
    ui::section(ui, tr!("Détail"));
    ui.horizontal(|ui| {
        for (detail, label) in [
            (Detail::Simple, tr!("Simple")),
            (Detail::Normal, tr!("Normal")),
            (Detail::Full, tr!("Complet")),
        ] {
            ui.selectable_value(&mut options.detail, detail, label);
        }
    });
    ui.add_space(6.0);
    ui::section(ui, tr!("Couleurs"));
    ui.horizontal(|ui| {
        ui.selectable_value(&mut options.tint, Tint::Folder, tr!("Par dossier"));
        ui.selectable_value(&mut options.tint, Tint::Weight, tr!("Par poids"))
            .on_hover_text(tr!("Du violet au rouge, selon la place occupée"));
    });
    ui.add_space(6.0);
    ui::checkbox(ui, &mut options.names, tr!("Petits noms"))
        .on_hover_text(tr!("Écrit aussi le nom des petites bulles"));
    ui.scope(|ui| {
        ui::checkbox(ui, &mut options.links, tr!("Liens entre dossiers")).on_hover_text(tr!(
            "Trait pointillé : un dossier qui renvoie vers un autre. Point rouge : un lien \
                 cassé."
        ));
    });
    ui::checkbox(ui, &mut options.animated, tr!("Animations"))
        .on_hover_text(tr!("Décochez pour une carte fixe, qui consomme moins"));
}

fn quick_button(ui: &mut Ui) -> bool {
    ui.button(tr!("Analyse rapide"))
        .on_hover_text(tr!(
            "Lit directement la liste des fichiers du disque, en quelques secondes. Windows \
             demandera votre accord, puis Balai se rouvrira en administrateur."
        ))
        .clicked()
}

/// Laisse la place à un Balai administrateur, qui refera cette analyse.
pub fn go_faster(ctx: &Context, root: &Path, page: &str) {
    if winapi::restart_to_scan(root, page) {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn page_name(on_map: bool) -> &'static str {
    if on_map {
        winapi::MAP_PAGE
    } else {
        winapi::DISK_PAGE
    }
}

/// Renvoie le lien survolé, et l'endroit où l'utilisateur veut aller.
fn link_list(ui: &mut Ui, scan: &Scan, links: &[&Link]) -> (Option<Link>, Option<Vec<String>>) {
    /// Deux lignes de texte et une ligne de boutons.
    const CARD: f32 = 92.0;
    let (mut pointed, mut open) = (None, None);
    ui.label(
        muted(tr!(
            "Un lien renvoie vers un autre dossier. Il ne prend pas de place."
        ))
        .small(),
    );
    if links.is_empty() {
        ui.label(tr!("Aucun lien dans ce dossier."));
    }
    let scroll = ScrollArea::vertical().auto_shrink(false).id_salt("links");
    scroll.show_rows(ui, CARD, links.len(), |ui, range| {
        for link in &links[range] {
            let size = vec2(ui.available_width(), CARD);
            let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
            let fill = if response.contains_pointer() {
                pointed = Some((*link).clone());
                color::card_hover()
            } else {
                color::card()
            };
            ui.painter().rect_filled(rect, 10, fill);
            let inner = rect.shrink2(vec2(12.0, 10.0));
            ui::place(ui, inner, Layout::top_down(Align::LEFT), |ui| {
                if let Some(location) = link_card(ui, scan, link) {
                    open = Some(location);
                }
            });
        }
    });
    (pointed, open)
}

/// Fiche des liens cliqués. Renvoie l'endroit où aller, et s'il faut la fermer.
fn link_sheet(
    ui: &Ui,
    scan: &Scan,
    links: &[Link],
    corner: egui::Pos2,
) -> (Option<Vec<String>>, bool) {
    const SHOWN: usize = 30;
    let (mut open, mut close) = (None, false);
    let area = egui::Area::new(egui::Id::unique("link-sheet")).fixed_pos(corner);
    area.show(ui.ctx(), |ui| {
        let frame = Frame::new()
            .fill(color::card())
            .stroke(egui::Stroke::new(1.0, color::link()))
            .corner_radius(12)
            .inner_margin(16);
        frame.show(ui, |ui| {
            ui.set_width(380.0);
            ui::row(
                ui,
                |ui| close = ui.button(tr!("Fermer")).clicked(),
                |ui| {
                    let title = RichText::new(tr!("Lien entre dossiers")).size(16.0);
                    ui.label(title.family(ui::semibold()));
                },
            );
            ui.label(tr!(
                "C'est un raccourci créé dans Windows : l'ouvrir revient à ouvrir le vrai dossier."
            ));
            ui.label(muted(tr!(
                "Les fichiers n'existent qu'une fois. Si vous supprimez le vrai dossier, le lien ne marchera plus."
            )));
            let scroll = ScrollArea::vertical()
.max_height(230.0)
.min_scrolled_height(230.0);
            scroll.show(ui, |ui| {
                for link in links.iter().take(SHOWN) {
                    ui.separator();
                    if let Some(parent) = link.path.parent() {
                        let place = tr!("Rangé dans {}", places::friendly(parent));
                        ui.label(muted(place).small());
                    }
                    if let Some(location) = link_card(ui, scan, link) {
                        open = Some(location);
                    }
                }
            });
            let more = links.len().saturating_sub(SHOWN);
            if more > 0 {
                ui.label(muted(tr!("Et {} de plus dans la liste des liens", more)));
            }
        });
    });
    (open, close)
}

/// Renvoie l'endroit de la carte où l'utilisateur veut aller.
fn link_card(ui: &mut Ui, scan: &Scan, link: &Link) -> Option<Vec<String>> {
    let mut open = None;
    ui.spacing_mut().item_spacing.y = 3.0;
    let (state, tint) = match link.state {
        LinkState::Active => (tr!("Actif"), color::success()),
        LinkState::Broken => (tr!("Cassé"), color::danger()),
        LinkState::Unchecked => (tr!("Réseau, non vérifié"), color::warning()),
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(state).small().color(tint));
        let name = link.path.file_name().unwrap_or_default().to_string_lossy();
        let name = RichText::new(name).family(ui::semibold());
        ui.add(egui::Label::new(name).truncate())
            .on_hover_text(link.path.display().to_string());
    });
    let target = muted(format!("→ {}", places::friendly(&link.target))).small();
    ui.add(egui::Label::new(target).truncate())
        .on_hover_text(link.target.display().to_string());
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let holder = link.path.parent().and_then(|p| scan.locate(p));
        let button = egui::Button::new(tr!("Où il est")).small();
        if ui
            .add_enabled(holder.is_some(), button)
            .on_hover_text(tr!("Montre le dossier qui contient ce lien"))
            .on_disabled_hover_text(tr!("Ce dossier n'est pas sur la carte"))
            .clicked()
        {
            open = holder;
        }
        let target = scan.locate(&link.target);
        let reachable = link.state == LinkState::Active && target.is_some();
        let button = egui::Button::new(tr!("Où il mène")).small();
        if ui
            .add_enabled(reachable, button)
            .on_disabled_hover_text(tr!("Ce dossier n'est pas sur la carte"))
            .clicked()
        {
            open = target;
        }
    });
    open
}

/// Retrouve le dossier affiché ; s'arrête au dernier qui existe encore.
fn current_folder<'a>(scan: &'a Scan, location: &mut Vec<String>) -> (&'a Node, PathBuf) {
    let mut node = &scan.tree;
    let mut path = scan.root.clone();
    let mut depth = 0;
    for name in location.iter() {
        let Some(child) = node.children.iter().find(|c| c.name == *name) else {
            break;
        };
        node = child;
        path.push(name);
        depth += 1;
    }
    location.truncate(depth);
    (node, path)
}

/// Chemin du dossier affiché. Renvoie la profondeur où l'utilisateur veut remonter.
fn breadcrumb(ui: &mut Ui, scan: &Scan, location: &[String], path: &Path) -> Option<usize> {
    let mut go_to = None;
    ui.horizontal_wrapped(|ui| {
        if ui.link(places::friendly(&scan.root)).clicked() {
            go_to = Some(0);
        }
        for (index, name) in location.iter().enumerate() {
            ui.label(muted("›"));
            if ui.link(places::folder_name(name)).clicked() {
                go_to = Some(index + 1);
            }
        }
        // « Tous mes disques » n'est pas un vrai dossier.
        let real = !path.as_os_str().is_empty();
        if real && ui.small_button(tr!("Ouvrir")).clicked() {
            reveal(path);
        }
    });
    go_to
}

/// Comme `friendly`, mais la Corbeille de Windows porte son vrai nom.
fn place_name(path: &Path) -> String {
    let mut parts = path.components();
    if is_recycle_bin(path) {
        let drive = parts.next().map(|d| d.as_os_str().to_string_lossy());
        return tr!("Corbeille du disque {}", drive.unwrap_or_default());
    }
    places::friendly(path)
}

fn is_recycle_bin(path: &Path) -> bool {
    path.components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("$recycle.bin"))
}

fn growth_summary(ui: &mut Ui, growth: &Growth) {
    let ago = format_ago(growth.since);
    let size = format_size(growth.total.unsigned_abs());
    let text = if growth.total.unsigned_abs() < 100 * MIB {
        tr!("Presque aussi rempli qu'{}", ago)
    } else if growth.total > 0 {
        tr!("{} de plus qu'{}", size, ago)
    } else {
        tr!("{} de moins qu'{}", size, ago)
    };
    ui::card(ui, |ui| {
        ui.label(RichText::new(text).size(20.0).family(ui::semibold()));
        ui.label(muted(tr!(
            "Seuls les changements de plus de 100 Mo sont détaillés."
        )));
        if !growth.missing.is_empty() {
            let names: Vec<_> = growth.missing.iter().map(|p| place_name(p)).collect();
            ui.label(muted(tr!("Pas analysé ce jour-là : {}", names.join(", "))));
        }
    });
}

fn change_card(ui: &mut Ui, change: &Change) {
    let grown = change.delta > 0;
    let (sign, tint) = if grown {
        ("+", color::warning())
    } else {
        ("−", color::success())
    };
    let full = place_name(&change.path);
    let (parent, name) = match full.rsplit_once(" › ") {
        Some((parent, name)) => (Some(parent), name),
        None => (None, full.as_str()),
    };
    ui::card(ui, |ui| {
        ui::row(
            ui,
            |ui| {
                let size = format!("{sign} {}", format_size(change.delta.unsigned_abs()));
                let size = RichText::new(size).size(18.0).family(ui::semibold());
                ui.label(size.color(tint));
                let can_open = change.size.is_some() && !is_recycle_bin(&change.path);
                if can_open && ui.button(tr!("Ouvrir")).clicked() {
                    util::open_folder(&change.path);
                }
            },
            |ui| {
                // Le dossier d'abord : c'est la fin d'un long chemin qui compte.
                let name = RichText::new(name).size(16.0).family(ui::semibold());
                ui.add(egui::Label::new(name).truncate())
                    .on_hover_text(change.path.display().to_string());
            },
        );
        if let Some(parent) = parent {
            let parent = muted(tr!("Dans : {}", parent));
            ui.add(egui::Label::new(parent).truncate())
                .on_hover_text(change.path.display().to_string());
        }
        let mut detail = match change.size {
            None => tr!("Ce dossier n'existe plus.").to_owned(),
            Some(size) => tr!("Pèse maintenant {} en tout.", format_size(size)),
        };
        if change.rest {
            detail = format!("{} {detail}", tr!("Sans compter les autres lignes."));
        }
        ui.label(muted(detail));
        if let Some(file) = &change.recent {
            let name = file.path.file_name().unwrap_or_default().to_string_lossy();
            let text = tr!(
                "Gros fichier récent : {} ({})",
                name,
                format_size(file.size)
            );
            ui.add(egui::Label::new(text).truncate())
                .on_hover_text(file.path.display().to_string());
        }
        if grown && is_recycle_bin(&change.path) {
            ui.label(tr!("Vous pouvez la vider depuis la page Nettoyer."));
        } else if grown && util::is_windows_folder(&change.path) {
            ui.label(tr!(
                "Géré par Windows, souvent à cause de ses mises à jour. N'y touchez pas."
            ));
        }
    });
}

/// Renvoie `true` si l'utilisateur veut désinstaller des logiciels.
fn place_card(ui: &mut Ui, place: &Place, culprit: Option<&Alert>, total: u64) -> bool {
    let mut uninstall = false;
    let tint = if place.unusual {
        color::warning()
    } else {
        color::accent()
    };
    let share = place.size as f32 / total.max(1) as f32;
    ui::card(ui, |ui| {
        ui::row(
            ui,
            |ui| {
                ui.label(
                    RichText::new(format_size(place.size))
                        .size(18.0)
                        .family(ui::semibold()),
                );
                match place.action {
                    Action::Open => {
                        if ui.button(tr!("Ouvrir")).clicked() {
                            util::open_folder(&place.path);
                        }
                    }
                    Action::Uninstall => {
                        uninstall = ui.button(tr!("Désinstaller des logiciels")).clicked();
                    }
                    Action::Nothing => {}
                }
            },
            |ui| {
                ui.label(
                    RichText::new(lang::text(&place.label))
                        .size(17.0)
                        .family(ui::semibold()),
                );
                if place.unusual {
                    ui.label(
                        RichText::new(tr!("bien plus gros que le reste")).color(color::warning()),
                    );
                }
            },
        );
        ui::bar(ui, ui.available_width(), share, tint);
        if !place.advice.is_empty() {
            ui.label(muted(lang::text(place.advice)));
        }
        if let Some(alert) = culprit {
            ui.label(tr!(
                "Surtout dans : {} ({})",
                places::friendly(&alert.path),
                format_size(alert.size)
            ));
        }
    });
    uninstall
}

/// Renvoie `true` si l'utilisateur veut explorer ce dossier.
fn alert_card(ui: &mut Ui, alert: &Alert) -> bool {
    let tint = if alert.is_critical() {
        color::danger()
    } else {
        color::warning()
    };
    let mut explore = false;
    let response = Frame::new()
        .fill(color::card())
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui::row(
                ui,
                |ui| {
                    if ui.button(tr!("Explorer")).clicked() {
                        explore = true;
                    }
                    ui.label(RichText::new(format_size(alert.size)).size(18.0).family(ui::semibold()).color(tint));
                },
                |ui| {
                    let path = alert.path.display().to_string();
                    ui.add(egui::Label::new(RichText::new(&path).family(ui::semibold())).truncate())
                        .on_hover_text(&path);
                },
            );
            ui.label(muted(tr!("« {} » pèse {} × la moyenne de ses {} voisins. Ce dossier occupe {} % de l'espace analysé.", alert.flagged, ratio_text(alert.ratio), alert.neighbours, format!("{:.0}", alert.share * 100.0))));
            if is_protected(&alert.path) {
                ui.label(RichText::new(tr!("Dossier système : ne pas le supprimer à la main.")).color(color::warning()));
            } else if let Some(hint) = alert.hint {
                ui.label(lang::text(hint));
            }
        })
        .response;
    // Liseré de gravité.
    let strip = Rect::from_min_size(response.rect.min, vec2(4.0, response.rect.height()));
    let radius = CornerRadius {
        nw: 8,
        sw: 8,
        ne: 0,
        se: 0,
    };
    ui.painter().rect_filled(strip, radius, tint);
    explore
}

fn ratio_text(ratio: f64) -> String {
    if ratio >= 1000.0 {
        tr!("plus de 1000").into()
    } else {
        format!("{ratio:.0}")
    }
}

fn folder_row(ui: &mut Ui, node: &Node, parent_size: u64, alert: bool) -> bool {
    let tint = if alert {
        color::warning()
    } else {
        color::accent()
    };
    let files = Some(node.files);
    share_row(
        ui,
        &node.name,
        files,
        node.size,
        parent_size,
        tint,
        Sense::click(),
    )
}

/// Ligne peinte à la main : nom, part du parent, nombre de fichiers, taille.
/// Renvoie `true` si la ligne a été cliquée.
fn share_row(
    ui: &mut Ui,
    name: &str,
    files: Option<u64>,
    size: u64,
    parent_size: u64,
    tint: egui::Color32,
    sense: Sense,
) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ui::ROW_HEIGHT), sense);
    if response.hovered() && sense.senses_click() {
        ui.painter().rect_filled(rect, 6, color::card());
    }
    let y = rect.center().y;
    let share = size as f32 / parent_size.max(1) as f32;
    let font = FontId::proportional(14.0);
    let right = rect.right() - 10.0;
    let text = |x: f32, anchor: Align2, text: String, color| {
        ui.painter()
            .text(pos2(x, y), anchor, text, font.clone(), color);
    };
    text(
        right,
        Align2::RIGHT_CENTER,
        format_size(size),
        color::text(),
    );
    if let Some(files) = files {
        let label = count_of(files, "fichier");
        text(right - 90.0, Align2::RIGHT_CENTER, label, color::muted());
    }
    text(
        right - 220.0,
        Align2::RIGHT_CENTER,
        format!("{:.0} %", share * 100.0),
        color::muted(),
    );
    let bar = Rect::from_min_size(pos2(right - 440.0, y - 4.0), vec2(170.0, 8.0));
    ui::paint_bar(ui, bar, share, tint);

    let name_area = Rect::from_min_max(rect.min, pos2(bar.left() - 12.0, rect.bottom()));
    ui.painter()
        .with_clip_rect(name_area.intersect(ui.clip_rect()))
        .text(
            pos2(rect.left() + 8.0, y),
            Align2::LEFT_CENTER,
            name,
            font.clone(),
            color::text(),
        );
    response.on_hover_text(name).clicked()
}

pub fn recycle_summary(report: &RecycleReport) -> String {
    let mut text = tr!(
        "C'est fait ! {} dans la Corbeille. Pour libérer la place, videz-la depuis la page Nettoyer.",
        count_of(report.deleted.len() as u64, "fichier")
    );
    if let Some(first) = report.failed.first() {
        text += &tr!(
            " Échec pour {}, dont {}.",
            count_of(report.failed.len() as u64, "fichier"),
            first.display()
        );
    }
    text
}
