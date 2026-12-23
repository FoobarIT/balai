//! Fenêtre principale : navigation et aiguillage vers les pages.

use crate::engine::{moving, update, winapi};
use crate::lang::{self, Lang};
use crate::ui::{self, color, icon, semibold};
use crate::views::Page;
use crate::views::blocked::BlockedView;
use crate::views::clean::CleanView;
use crate::views::devices::DevicesView;
use crate::views::disk::{self, DiskView};
use crate::views::drives::DrivesView;
use crate::views::duplicates::DuplicatesView;
use crate::views::home::{Card, HomeAction, HomeView};
use crate::views::leftovers::LeftoversView;
use crate::views::map::MapOptions;
use crate::views::moving::MovingView;
use crate::views::options::{History, Options, Updates};
use crate::views::startup::StartupView;
use crate::views::uninstall::UninstallView;
use crate::{rtl, tr};
use eframe::egui::{
    self, Align, ColorImage, Context, Frame, Layout, Margin, Panel, RichText, ScrollArea,
    TextureHandle, TextureOptions, Ui, vec2,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::path::{Path, PathBuf};

pub struct App {
    /// Chargé au premier affichage.
    logo: Option<TextureHandle>,
    page: Page,
    options: Options,
    updates: Updates,
    /// Les doublons attendent la fin de la mesure de l'espace : un disque lent ferait mal
    /// les deux à la fois.
    duplicates_waiting: bool,
    /// L'utilisateur a voulu fermer la fenêtre pendant un travail.
    closing: bool,
    /// Il a accepté que Balai se ferme tout seul à la fin.
    close_after: bool,
    /// Balai change quelque chose sur le PC : déplacement, suppression…
    working: bool,
    /// Une longue tâche était en cours à l'image précédente.
    was_busy: bool,
    /// Thème déjà appliqué à la barre de titre.
    title_bar: Option<bool>,
    home: HomeView,
    clean: CleanView,
    disk: DiskView,
    drives: DrivesView,
    duplicates: DuplicatesView,
    blocked: BlockedView,
    moving: MovingView,
    startup: StartupView,
    devices: DevicesView,
    uninstall: UninstallView,
    leftovers: LeftoversView,
}

impl App {
    pub fn new(ctx: &Context, storage: Option<&dyn eframe::Storage>) -> Self {
        ui::apply_theme(ctx);
        let mut app = Self {
            logo: None,
            page: Page::Home,
            options: storage.map(Options::load).unwrap_or_default(),
            updates: Updates::default(),
            duplicates_waiting: false,
            closing: false,
            close_after: false,
            working: false,
            was_busy: false,
            title_bar: None,
            home: HomeView::default(),
            clean: CleanView::default(),
            disk: DiskView::default(),
            drives: DrivesView::default(),
            duplicates: DuplicatesView::default(),
            blocked: BlockedView::default(),
            moving: MovingView::default(),
            startup: StartupView::default(),
            devices: DevicesView::default(),
            uninstall: UninstallView::default(),
            leftovers: LeftoversView::default(),
        };
        app.disk.map = storage.map(MapOptions::load).unwrap_or_default();
        app.apply_options(ctx);
        app
    }

    fn apply_options(&mut self, ctx: &Context) {
        self.options.apply(ctx);
        let advanced = self.options.advanced;
        self.clean.set_advanced(advanced);
        self.disk.set_advanced(advanced);
        self.duplicates.set_advanced(advanced);
        self.uninstall.set_advanced(advanced);
        self.devices.set_advanced(advanced);
    }

    /// Rouvre la confirmation de ce logiciel dès que la liste est lue.
    pub fn resume_uninstall(&mut self, ctx: &Context, id: String) {
        self.uninstall.resume(id);
        self.open(ctx, Page::Uninstall);
    }

    /// Commence l'analyse demandée avant de passer en administrateur.
    pub fn resume_scan(&mut self, ctx: &Context, root: PathBuf, page: &str) {
        if page == winapi::HOME_PAGE {
            self.open(ctx, Page::Home);
            self.home_action(ctx, HomeAction::AnalyzeAll);
            return;
        }
        self.disk.resume(ctx, root);
        let on_map = page == winapi::MAP_PAGE;
        self.open(ctx, if on_map { Page::Map } else { Page::Disk });
    }

    /// Vérifie la santé des disques en arrière-plan, pour prévenir dès l'accueil.
    pub fn check_drives(&mut self, ctx: &Context) {
        self.drives.check(ctx);
    }

    /// Cherche une version plus récente en arrière-plan, pour afficher le badge.
    pub fn check_updates(&mut self, ctx: &Context) {
        self.updates.check(ctx);
    }

    /// Répare un déplacement que Windows ou une panne a coupé, et le dit.
    pub fn repair_moves(&mut self, ctx: &Context) {
        if self.moving.repair() {
            self.open(ctx, Page::Moving);
        }
    }

    /// Ouvre la page demandée avant de passer en administrateur.
    pub fn open_named(&mut self, ctx: &Context, page: &str) {
        if page == winapi::DEVICES_PAGE {
            self.open(ctx, Page::Devices);
        }
    }

    /// Aide à supprimer ces éléments, sur la page dédiée.
    pub fn unblock(&mut self, ctx: &Context, targets: Vec<PathBuf>) {
        self.blocked.open(ctx, targets);
        self.open(ctx, Page::Blocked);
    }

    fn open(&mut self, ctx: &Context, page: Page) {
        self.page = page;
        match page {
            Page::Home => self.home.refresh(),
            Page::Startup => self.startup.refresh(),
            Page::Moving => {
                let journal = self.moving.journal.as_ref();
                let scan = self.disk.scan();
                self.moving.suggestions =
                    scan.map_or(Vec::new(), |scan| moving::suggestions(scan, journal));
                self.moving.refresh();
            }
            // Mesurer est rapide et sans danger : autant éviter un clic.
            Page::Clean if !self.clean.is_measured() => self.clean.measure(ctx),
            Page::Drives if !self.drives.is_checked() => self.drives.check(ctx),
            Page::Uninstall if !self.uninstall.is_listed() => self.uninstall.refresh(ctx),
            Page::Devices if !self.devices.is_listed() => self.devices.refresh(ctx),
            Page::Leftovers if !self.leftovers.is_searched() => self.leftovers.search(ctx),
            _ => {}
        }
    }

    fn navigation(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let logo = self.logo.get_or_insert_with(|| load_logo(ui.ctx()));
            ui.image((logo.id(), vec2(40.0, 40.0)));
            ui.label(RichText::new("Balai").size(20.0).family(semibold()));
        });
        if let Some(version) = self.updates.newer() {
            ui.add_space(6.0);
            let text = RichText::new(tr!("Version {} disponible", version))
                .size(13.0)
                .family(semibold())
                .color(color::accent());
            let badge = egui::Button::new(text)
                .fill(color::accent().gamma_multiply(0.16))
                .corner_radius(10);
            let badge = ui.add(badge);
            if badge
                .on_hover_text(tr!("Ouvrir la page de téléchargement"))
                .clicked()
            {
                ui.open_url(egui::OpenUrl::new_tab(update::DOWNLOAD_PAGE));
            }
        }
        ui.add_space(14.0);
        let ctx = ui.ctx().clone();
        // Le menu défile si la fenêtre est trop basse ; Options reste visible en bas.
        let space = ui.available_height() - 52.0;
        ScrollArea::vertical().max_height(space).show(ui, |ui| {
            for (section, pages) in [
                ("", &[(Page::Home, icon::HOME, tr!("Accueil"))][..]),
                (
                    tr!("Espace"),
                    &[
                        (Page::Clean, icon::CLEAN, tr!("Nettoyer")),
                        (Page::Disk, icon::DISK, tr!("Espace utilisé")),
                        (Page::Map, icon::MAP, tr!("Carte")),
                        (Page::Duplicates, icon::COPIES, tr!("Fichiers en double")),
                        (Page::Moving, icon::MOVE, tr!("Déplacer un dossier")),
                    ],
                ),
                (
                    tr!("Logiciels"),
                    &[
                        (Page::Uninstall, icon::UNINSTALL, tr!("Désinstaller")),
                        (Page::Startup, icon::POWER, tr!("Démarrage du PC")),
                    ],
                ),
                (
                    tr!("Outils"),
                    &[
                        (Page::Drives, icon::DRIVE, tr!("Santé des disques")),
                        (Page::Devices, icon::DEVICES, tr!("Pilotes")),
                        (Page::Blocked, icon::LOCKED, tr!("Forcer une suppression")),
                    ],
                ),
            ] {
                if !section.is_empty() {
                    ui.add_space(8.0);
                    ui::section(ui, section);
                }
                for &(page, icon, label) in pages {
                    // Les restes sont un onglet de « Désinstaller ».
                    let selected = self.page == page
                        || (page == Page::Uninstall && self.page == Page::Leftovers);
                    if ui::nav_button(ui, selected, icon, label).clicked() {
                        self.open(&ctx, page);
                    }
                }
            }
        });
        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            let selected = self.page == Page::Options;
            if ui::nav_button(ui, selected, icon::OPTIONS, tr!("Options")).clicked() {
                self.open(&ctx, Page::Options);
            }
        });
    }

    /// En-tête commun aux deux onglets de la page « Désinstaller ».
    fn uninstall_tabs(&mut self, ui: &mut Ui) {
        ui::title(
            ui,
            tr!("Désinstaller"),
            tr!("Retire un logiciel, puis cherche tout ce qu'il a oublié derrière lui."),
        );
        let mut page = self.page;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut page, Page::Uninstall, tr!("Logiciels installés"));
            let label = tr!("Logiciels mal désinstallés");
            ui.selectable_value(&mut page, Page::Leftovers, label);
        });
        ui.add_space(8.0);
        if page != self.page {
            self.open(&ui.ctx().clone(), page);
        }
    }

    fn cards(&self) -> Vec<Card> {
        vec![
            Card {
                page: Page::Clean,
                searching: tr!("Recherche des fichiers inutiles…"),
                icon: icon::CLEAN,
                button: tr!("Nettoyer"),
                busy: self.clean.busy(),
                headline: self.clean.headline(),
            },
            Card {
                page: Page::Duplicates,
                searching: tr!("Recherche des fichiers en double…"),
                icon: icon::COPIES,
                button: tr!("Trier"),
                busy: self.duplicates.busy() || self.duplicates_waiting,
                headline: self.duplicates.headline(),
            },
            Card {
                page: Page::Disk,
                searching: tr!("Mesure de l'espace utilisé…"),
                icon: icon::DISK,
                button: tr!("Voir"),
                busy: self.disk.busy(),
                headline: self.disk.headline(),
            },
            Card {
                page: Page::Drives,
                searching: tr!("Lecture de l'état des disques…"),
                icon: icon::DRIVE,
                button: tr!("Voir"),
                busy: self.drives.busy(),
                headline: self.drives.headline(),
            },
            Card {
                page: Page::Startup,
                searching: "",
                icon: icon::POWER,
                button: tr!("Choisir"),
                busy: false,
                headline: self.startup.headline(),
            },
            Card {
                page: Page::Leftovers,
                searching: tr!("Recherche des logiciels mal désinstallés…"),
                icon: icon::LEFTOVERS,
                button: tr!("Voir la liste"),
                busy: self.leftovers.busy(),
                headline: self.leftovers.headline(),
            },
        ]
    }

    fn home_action(&mut self, ctx: &Context, action: HomeAction) {
        match action {
            HomeAction::AnalyzeAll => {
                self.home.analyzed = true;
                self.startup.refresh();
                self.drives.check(ctx);
                self.leftovers.search(ctx);
                self.clean.measure(ctx);
                self.disk.start_all(ctx);
                self.duplicates_waiting = self.disk.has_slow_drive();
                if !self.duplicates_waiting {
                    self.duplicates.search(ctx);
                }
            }
            HomeAction::AnalyzeFaster => {
                disk::go_faster(ctx, Path::new(""), winapi::HOME_PAGE);
            }
            HomeAction::Stop => {
                self.duplicates_waiting = false;
                self.clean.cancel_search();
                self.duplicates.cancel_search();
                self.disk.cancel_search();
                self.leftovers.cancel_search();
            }
            HomeAction::Open(page) => self.open(ctx, page),
            HomeAction::Scan(root) => {
                self.disk.start(ctx, root);
                self.page = Page::Disk;
            }
        }
    }

    /// Fait clignoter l'icône de la barre des tâches si un travail finit hors de vue.
    fn announce_end(&mut self, ctx: &Context) {
        let busy = self.clean.busy()
            || self.disk.busy()
            || self.duplicates.busy()
            || self.duplicates_waiting
            || self.moving.is_changing();
        if self.was_busy && !busy && !ctx.input(|input| input.focused) {
            let attention = egui::UserAttentionType::Informational;
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(attention));
        }
        self.was_busy = busy;
    }

    /// Fermer pendant un travail le couperait en plein milieu : on demande d'abord.
    fn hold_window(&mut self, ctx: &Context) {
        if self.working && ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.closing = true;
        }
        if !self.working {
            self.closing = false;
            if std::mem::take(&mut self.close_after) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        if !self.closing {
            return;
        }
        let answer = ui::confirm(
            ctx,
            tr!("Fermer Balai à la fin ?"),
            tr!(
                "Balai travaille encore sur vos fichiers. Le couper maintenant laisserait ce \
                 travail à moitié fait. Il peut se fermer tout seul dès qu'il a fini."
            ),
            tr!("Fermer à la fin"),
            ui::Effect::CanUndo,
        );
        if let Some(yes) = answer {
            self.closing = false;
            self.close_after = yes;
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        color::follow(ui.ctx());
        Panel::left("navigation")
            .resizable(false)
            .exact_size(262.0)
            .frame(Frame::new().fill(color::sidebar()).inner_margin(12))
            .show(ui, |ui| self.navigation(ui));

        // Les tâches de toutes les pages avancent, même quand elles sont masquées.
        let ctx = ui.ctx().clone();
        self.clean.poll(&ctx);
        self.disk.poll();
        self.drives.poll();
        self.duplicates.poll();
        self.blocked.poll(&ctx);
        self.moving.poll();
        self.leftovers.poll(&ctx);
        self.uninstall.poll(&ctx);
        self.devices.poll(&ctx);
        self.updates.poll();
        if self.duplicates_waiting && !self.disk.busy() {
            self.duplicates_waiting = false;
            self.duplicates.search(&ctx);
        }
        self.announce_end(&ctx);
        let working = self.clean.is_changing()
            || self.duplicates.is_changing()
            || self.blocked.is_changing()
            || self.moving.is_changing()
            || self.leftovers.is_changing()
            || self.uninstall.is_changing()
            || self.devices.is_changing();
        if working != self.working {
            winapi::keep_awake(working);
        }
        self.working = working;
        self.disk.must_stay_open = working;
        ui::set_working(&ctx, working);
        self.hold_window(&ctx);
        if self.disk.take_uninstall_request() {
            self.open(&ctx, Page::Uninstall);
        }

        for refused in [
            self.disk.refused.take(),
            self.duplicates.refused.take(),
            self.uninstall.refused.take(),
            self.leftovers.refused.take(),
        ]
        .into_iter()
        .flatten()
        {
            self.unblock(&ctx, refused);
        }

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(color::background())
                    .inner_margin(Margin::symmetric(28, 22)),
            )
            .show(ui, |ui| match self.page {
                Page::Home => {
                    if let Some(alert) = self.drives.alert() {
                        ui::notice(ui, color::danger(), &alert);
                        if ui.button(tr!("Voir ce disque")).clicked() {
                            self.open(&ctx, Page::Drives);
                        }
                        ui.add_space(8.0);
                    }
                    self.home.can_go_faster = self.disk.can_go_faster(Path::new(""));
                    if let Some(action) = self.home.ui(ui, self.cards(), self.clean.freed()) {
                        self.home_action(&ctx, action);
                    }
                }
                Page::Clean => self.clean.ui(ui),
                Page::Disk => self.disk.ui(ui),
                Page::Map => self.disk.map_ui(ui),
                Page::Drives => self.drives.ui(ui),
                Page::Duplicates => self.duplicates.ui(ui),
                Page::Blocked => self.blocked.ui(ui),
                Page::Moving => self.moving.ui(ui),
                Page::Startup => self.startup.ui(ui),
                Page::Devices => self.devices.ui(ui),
                Page::Uninstall => {
                    self.uninstall_tabs(ui);
                    self.uninstall.ui(ui);
                }
                Page::Leftovers => {
                    self.uninstall_tabs(ui);
                    self.leftovers.ui(ui);
                }
                Page::Options => {
                    let mut history = History {
                        kept: self.disk.has_history(),
                        forget: false,
                    };
                    if self.options.ui(ui, &mut history, &mut self.updates) {
                        self.apply_options(&ctx);
                    }
                    if history.forget {
                        self.disk.clear_history();
                    }
                }
            });
        if lang::current() == Lang::Arabic {
            rtl::reorder(&ctx);
        }
    }
}

/// La barre de titre de Windows suit les couleurs du logiciel.
impl App {
    fn color_title_bar(&mut self, frame: &eframe::Frame) {
        let light = color::is_light();
        if self.title_bar == Some(light) {
            return;
        }
        self.title_bar = Some(light);
        if let Ok(handle) = frame.window_handle()
            && let RawWindowHandle::Win32(window) = handle.as_raw()
        {
            let [r, g, b, _] = color::sidebar().to_array();
            winapi::color_title_bar(window.hwnd.get(), [r, g, b], !light);
        }
    }
}

fn load_logo(ctx: &Context) -> TextureHandle {
    let logo = eframe::icon_data::from_png_bytes(include_bytes!("../assets/logo.png"))
        .expect("logo intégré au programme");
    let size = [logo.width as usize, logo.height as usize];
    let image = ColorImage::from_rgba_unmultiplied(size, &logo.rgba);
    ctx.load_texture("logo", image, TextureOptions::LINEAR)
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        self.show(ui);
        self.color_title_bar(frame);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.options.save(storage);
        self.disk.map.save(storage);
    }

    /// Seuls nos réglages et la fenêtre sont mémorisés, pas l'état des listes.
    fn persist_egui_memory(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::{TempDir, junction};
    use crate::views::map::{Detail, Tint};
    use eframe::egui::ThemePreference;
    use egui_kittest::{Harness, kittest::Queryable};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    type Window<'a> = Harness<'a, App>;

    fn open_app<'a>() -> Window<'a> {
        let mut harness = Harness::builder()
            // Comme le vrai logiciel : un nom de fichier peut contenir n'importe quoi.
            .allow_missing_glyphs()
            .with_size([1120.0, 740.0])
            .build_ui_state(
                // La police choisie n'est prête qu'à l'image suivante.
                |ui, app: &mut App| {
                    if ui::theme_ready(ui.ctx()) {
                        app.show(ui);
                    } else {
                        ui::apply_theme(ui.ctx());
                    }
                },
                App::new(&Context::default(), None),
            );
        // Comme eframe : les caractères absents de nos polices viennent de celles de Windows.
        let windows_fonts = egui_system_font_provider::SystemFontProvider::new();
        harness.ctx.add_font_provider(Arc::new(windows_fonts));
        harness.run_steps(3);
        harness
    }

    fn wait_until(harness: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
        let start = Instant::now();
        while !done(harness) {
            assert!(
                start.elapsed() < Duration::from_secs(180),
                "jamais arrivé : {what}"
            );
            std::thread::sleep(Duration::from_millis(20));
            harness.step();
        }
        harness.run_steps(3);
    }

    fn wait_for(harness: &mut Window, text: &str) {
        wait_until(harness, text, |h| {
            h.query_all_by_label_contains(text).count() > 0
        });
    }

    fn click(harness: &mut Window, label: &str) {
        harness.get_by_label(label).click();
        harness.run_steps(3);
    }

    fn toggle_advanced(harness: &mut Window) {
        let ctx = harness.ctx.clone();
        let app = harness.state_mut();
        app.options.advanced ^= true;
        app.apply_options(&ctx);
        harness.run_steps(3);
    }

    fn is_shown(harness: &Window, label: &str) -> bool {
        harness.query_all_by_label(label).count() > 0
    }

    /// Enregistre une capture si BALAI_CAPTURES désigne un dossier. À lancer avec
    /// `--test-threads=1` : le rendu GPU simultané de plusieurs tests plante.
    fn capture(harness: &mut Window, name: &str) {
        if let Some(dir) = std::env::var_os("BALAI_CAPTURES") {
            let image = harness.render().unwrap();
            image
                .save(std::path::Path::new(&dir).join(format!("{name}.png")))
                .unwrap();
        }
    }

    fn sample_folder() -> TempDir {
        let dir = TempDir::new();
        dir.file("Vidéos/Vacances/film.mkv", &vec![1; 120 << 20]);
        dir.file("Documents/notes.txt", &[1; 40_000]);
        dir.file("Photos/a.jpg", &[1; 3 << 20]);
        dir.file("liste.txt", &[1; 5000]);
        dir
    }

    #[test]
    fn advanced_alerts_lead_to_the_folder() {
        let dir = sample_folder();
        let mut harness = open_app();
        click(&mut harness, "Espace utilisé");
        let ctx = harness.ctx.clone();
        harness.state_mut().disk.start(&ctx, dir.0.clone());
        wait_for(&mut harness, "Vue d'ensemble");
        assert!(!is_shown(&harness, "Dossiers"), "réservé au mode avancé");

        toggle_advanced(&mut harness);
        harness.state_mut().disk.set_alert_min_size(100 << 20);
        harness.run_steps(3);
        click(&mut harness, "Alertes (1)");
        capture(&mut harness, "avance-alertes");
        click(&mut harness, "Explorer");
        assert!(is_shown(&harness, "Vacances"));

        // Le retour au mode simple masque l'onglet ouvert.
        toggle_advanced(&mut harness);
        assert!(!is_shown(&harness, "Vacances") && is_shown(&harness, "Photos"));
    }

    #[test]
    fn a_blocking_program_is_shown_then_stopped() {
        use crate::engine::blocked::testing::Busy;
        let dir = TempDir::new();
        let mut busy = Busy::in_folder(&dir);
        let mut harness = open_app();
        click(&mut harness, "Forcer une suppression");
        capture(&mut harness, "bloque-vide");
        let ctx = harness.ctx.clone();
        let tool = dir.0.join("Outil");
        harness.state_mut().unblock(&ctx, vec![tool.clone()]);
        wait_for(&mut harness, "Utilisé par");
        assert!(harness.query_by_label_contains("occupe.exe").is_some());
        capture(&mut harness, "bloque");

        // Rien ne s'arrête sans confirmation.
        click(&mut harness, "Forcer l'arrêt");
        capture(&mut harness, "bloque-confirmation");
        click(&mut harness, "Annuler");
        assert!(busy.0.try_wait().unwrap().is_none());
        click(&mut harness, "Forcer l'arrêt");
        let buttons = harness.get_all_by_label("Forcer l'arrêt");
        buttons.last().unwrap().click();
        wait_for(&mut harness, "Plus rien ne l'utilise");
        assert!(busy.0.try_wait().unwrap().is_some());
        assert!(tool.exists(), "rien n'est supprimé sans accord");
        capture(&mut harness, "bloque-libre");
        click(&mut harness, "Supprimer");
        capture(&mut harness, "bloque-suppression");
        harness.get_by_label("Mettre à la Corbeille").click();
        wait_for(&mut harness, "est dans la Corbeille");
        assert!(!tool.exists());
        capture(&mut harness, "bloque-fini");

        // Les endroits importants ne proposent pas de bouton.
        let home = std::env::home_dir().unwrap().join(r"AppData\Local\..");
        let file = dir.file("x.txt", b"x");
        harness.state_mut().unblock(&ctx, vec![file, home]);
        wait_for(&mut harness, "Plus rien ne l'utilise");
        click(&mut harness, "Vérifier à nouveau");
        wait_for(&mut harness, "Plus rien ne l'utilise");
        assert!(is_shown(&harness, "Supprimer"));
        wait_for(&mut harness, "Passer au suivant");
        click(&mut harness, "Passer au suivant");
        wait_for(&mut harness, "Windows en a besoin");
        assert!(!is_shown(&harness, "Supprimer"));
    }

    #[test]
    fn growth_is_shown_after_a_second_analysis() {
        use crate::engine::history;
        let (dir, saved) = (sample_folder(), TempDir::new());
        let mut harness = open_app();
        let ctx = harness.ctx.clone();
        let folder = saved.0.join("Historique");
        harness.state_mut().disk.history = Some(history::History::in_folder(folder.clone()));
        click(&mut harness, "Espace utilisé");
        harness.state_mut().disk.start(&ctx, dir.0.clone());
        wait_for(&mut harness, "Ce qui a grossi");
        click(&mut harness, "Ce qui a grossi");
        wait_for(&mut harness, "C'est la première analyse");

        // Vieillit le repère de trois jours.
        let point = std::fs::read_dir(&folder).unwrap().next().unwrap().unwrap();
        let name = point.file_name().into_string().unwrap();
        let (key, time) = name.trim_end_matches(".txt").split_once('-').unwrap();
        let time = time.parse::<u64>().unwrap() - 3 * 86_400;
        std::fs::rename(point.path(), folder.join(format!("{key}-{time}.txt"))).unwrap();

        dir.file("Vidéos/Mariage/mariage.mkv", &vec![1; 150 << 20]);
        std::fs::remove_dir_all(dir.0.join(r"Vidéos\Vacances")).unwrap();
        harness.state_mut().disk.start(&ctx, dir.0.clone());
        wait_for(&mut harness, "qu'il y a 3 jours");
        assert!(harness.query_by_label_contains("mariage.mkv").is_some());
        assert!(harness.query_by_label_contains("n'existe plus").is_some());
        capture(&mut harness, "grossi");

        click(&mut harness, "Options");
        harness
            .get_by_label("Oublier les analyses passées")
            .scroll_to_me();
        harness.run_steps(8);
        click(&mut harness, "Oublier les analyses passées");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    }

    #[test]
    fn simple_mode_never_offers_software_files() {
        // Sous AppData (dossier temporaire) : tout appartient à des logiciels.
        let dir = sample_folder();
        let mut harness = open_app();
        click(&mut harness, "Espace utilisé");
        let ctx = harness.ctx.clone();
        harness.state_mut().disk.start(&ctx, dir.0.clone());
        wait_for(&mut harness, "Gros fichiers");
        click(&mut harness, "Gros fichiers");
        assert!(!is_shown(&harness, "film.mkv"));
        toggle_advanced(&mut harness);
        assert!(is_shown(&harness, "film.mkv"));
    }

    #[test]
    fn a_folder_is_moved_then_brought_back() {
        use crate::engine::moving::Journal;
        let dir = TempDir::new();
        let file = dir.file("C/Banque de sons/a.wav", &vec![1; 3 << 20]);
        dir.file("D/autre.txt", b"x");
        let source = file.parent().unwrap().to_path_buf();
        let is_link = || {
            let meta = std::fs::symlink_metadata(&source).unwrap();
            meta.is_symlink()
        };
        let mut harness = open_app();
        let ctx = harness.ctx.clone();
        let app = harness.state_mut();
        app.moving.journal = Some(Journal::in_folder(dir.0.join("carnet")));
        app.moving
            .set_drives(vec![dir.0.join("C"), dir.0.join("D")]);
        click(&mut harness, "Déplacer un dossier");
        assert!(is_shown(&harness, "Glissez ici le dossier à déplacer"));
        let home = std::path::PathBuf::from(r"C:\Exemple");
        harness.state_mut().moving.suggestions = vec![
            (home.join("Films de vacances"), 96 << 30),
            (home.join("Banque de sons"), 41 << 30),
        ];
        harness.run_steps(2);
        capture(&mut harness, "deplacer-vide");

        harness.state_mut().moving.choose(&ctx, source.clone());
        wait_for(&mut harness, "Où l'envoyer ?");
        capture(&mut harness, "deplacer-choix");
        click(&mut harness, "Déplacer (3,0 Mo)");
        capture(&mut harness, "deplacer-confirmation");
        assert!(!is_link(), "rien ne bouge avant la confirmation");
        click(&mut harness, "Déplacer");
        wait_for(&mut harness, "C'est fait !");
        assert!(is_link() && file.is_file());
        assert!(is_shown(&harness, "Déjà déplacés"));
        capture(&mut harness, "deplacer-fini");

        harness.get_by_label("Remettre à sa place").scroll_to_me();
        harness.run_steps(8);
        click(&mut harness, "Remettre à sa place");
        let buttons = harness.query_all_by_label("Remettre à sa place");
        buttons.last().unwrap().click();
        harness.run_steps(3);
        wait_for(&mut harness, "est de retour à sa place");
        assert!(!is_link() && file.is_file());
    }

    /// Un dossier important : la page explique, et ne propose rien.
    #[test]
    fn a_folder_that_must_stay_is_explained() {
        let mut harness = open_app();
        let ctx = harness.ctx.clone();
        click(&mut harness, "Déplacer un dossier");
        let home = std::env::home_dir().unwrap();
        harness.state_mut().moving.choose(&ctx, home);
        wait_for(&mut harness, "trop important pour être déplacé");
        assert!(!is_shown(&harness, "Où l'envoyer ?"));
        capture(&mut harness, "deplacer-refus");
    }

    #[test]
    fn files_shared_by_several_packs_are_set_aside() {
        let dir = TempDir::new();
        let file = |name: &str, byte| dir.file(name, &vec![byte; 2 << 20]);
        for (pack, byte) in [("Pack A", 1), ("Pack B", 5)] {
            file(&format!("{pack}/Presets/Basse.fxp"), 0);
            file(&format!("{pack}/Presets/Piano.fxp"), byte);
            file(&format!("{pack}/Presets/Violon.fxp"), byte + 1);
        }
        let mut harness = open_app();
        let ctx = harness.ctx.clone();
        harness.state_mut().duplicates.set_root(dir.0.clone());
        click(&mut harness, "Fichiers en double");
        harness.state_mut().duplicates.search(&ctx);
        wait_for(&mut harness, "Les afficher");
        assert!(is_shown(&harness, "Aucun doublon inutile"));
        assert!(!is_shown(&harness, "Cocher les copies en trop"));
        capture(&mut harness, "packs-seuls");

        // Une vraie copie en trop s'affiche, elle.
        file("Photos/plage.jpg", 9);
        file("Photos/plage (1).jpg", 9);
        harness.state_mut().duplicates.search(&ctx);
        wait_for(&mut harness, "Cocher les copies en trop");
        assert!(harness.query_by_label_contains("Basse.fxp").is_none());
        click(&mut harness, "Les afficher");
        assert!(harness.query_all_by_label_contains("Basse.fxp").count() > 0);
        click(&mut harness, "Cocher les copies en trop");
        capture(&mut harness, "packs-affiches");
        assert!(is_shown(&harness, "Mettre à la Corbeille (2,0 Mo)"));
        click(&mut harness, "Les masquer");
        assert!(is_shown(&harness, "Mettre à la Corbeille (2,0 Mo)"));
    }

    #[test]
    fn duplicates_can_be_shown_by_kind() {
        let dir = TempDir::new();
        let file = |name: &str, byte| dir.file(name, &vec![byte; 2 << 20]);
        for (name, byte) in [("plage.jpg", 1), ("film.mp4", 2), ("facture.pdf", 3)] {
            file(&format!("Rangé/{name}"), byte);
            file(&format!("À trier/{name}"), byte);
        }
        // Utilisé par un projet : montré, mais jamais coché.
        file("Films/clip.mp4", 4);
        file("Montage/clip.mp4", 4);
        dir.file("Montage/montage.projet", b"x");
        let mut harness = open_app();
        let ctx = harness.ctx.clone();
        harness.state_mut().duplicates.set_root(dir.0.clone());
        click(&mut harness, "Fichiers en double");
        harness.state_mut().duplicates.search(&ctx);
        wait_for(&mut harness, "Cocher les copies en trop");
        click(&mut harness, "Cocher les copies en trop");
        assert!(is_shown(&harness, "Mettre à la Corbeille (6,0 Mo)"));
        assert!(is_shown(&harness, "À vérifier"));
        capture(&mut harness, "types-tout");

        // Ce qui n'est plus affiché n'est plus coché.
        click(&mut harness, "Vidéos (2)");
        assert!(harness.query_by_label_contains("plage.jpg").is_none());
        assert!(is_shown(&harness, "Mettre à la Corbeille (2,0 Mo)"));
        click(&mut harness, "Documents (1)");
        assert!(is_shown(&harness, "Mettre à la Corbeille (0 o)"));
        click(&mut harness, "Cocher les copies en trop");
        assert!(is_shown(&harness, "Mettre à la Corbeille (2,0 Mo)"));
        capture(&mut harness, "types-documents");
        click(&mut harness, "Tout");
        assert!(is_shown(&harness, "Mettre à la Corbeille (2,0 Mo)"));
    }

    #[test]
    fn duplicates_go_to_the_recycle_bin_after_confirmation() {
        let dir = TempDir::new();
        let content: Vec<u8> = (0..2_000_000u32).map(|i| (i % 251) as u8).collect();
        let first = dir.file("a.jpg", &content);
        let second = dir.file("copies/une copie.jpg", &content);
        dir.file("seul.bin", &vec![3; 2_000_000]);
        let remaining = || [&first, &second].iter().filter(|p| p.exists()).count();

        let mut harness = open_app();
        click(&mut harness, "Fichiers en double");
        harness.state_mut().duplicates.set_root(dir.0.clone());
        harness.run_steps(2);
        click(&mut harness, "Rechercher");
        wait_for(&mut harness, "1 fichier en plusieurs exemplaires");
        click(&mut harness, "Cocher les copies en trop");
        capture(&mut harness, "doublons");

        harness
            .get_by_label_contains("Mettre à la Corbeille (")
            .click();
        harness.run_steps(3);
        assert_eq!(remaining(), 2, "rien ne part avant la confirmation");
        capture(&mut harness, "confirmation");
        click(&mut harness, "Mettre à la Corbeille");
        wait_for(&mut harness, "1 fichier dans la Corbeille");
        assert_eq!(remaining(), 1);
    }

    #[test]
    fn cleaning_page_measures_by_itself_and_hides_technical_categories() {
        let mut harness = open_app();
        click(&mut harness, "Nettoyer");
        wait_until(&mut harness, "mesure", |h| h.state().clean.is_measured());
        assert!(is_shown(&harness, "Restes de vos logiciels"));
        assert!(!is_shown(&harness, "Caches de développement"));
        capture(&mut harness, "nettoyer");
        toggle_advanced(&mut harness);
        assert!(is_shown(&harness, "Caches de développement"));
    }

    #[test]
    fn a_click_anywhere_on_the_line_ticks_it() {
        let mut harness = open_app();
        click(&mut harness, "Nettoyer");
        wait_until(&mut harness, "mesure", |h| {
            h.state().clean.is_measured() && !h.state().clean.busy()
        });
        let ticked = |h: &Window| h.state().clean.ticked_for_test(0);
        let before = ticked(&harness);
        click(&mut harness, "Restes de vos logiciels");
        assert_eq!(ticked(&harness), !before);
        click(&mut harness, "Restes de vos logiciels");
        assert_eq!(ticked(&harness), before);
    }

    #[test]
    fn home_puts_the_biggest_gain_first() {
        use crate::views::Headline;
        let card = |page, gain, useful| Card {
            page,
            icon: icon::CLEAN,
            searching: "",
            button: "Voir",
            busy: false,
            headline: Some(Headline {
                title: String::new(),
                detail: String::new(),
                useful,
                gain,
            }),
        };
        let cards = vec![
            card(Page::Leftovers, 0, false),
            card(Page::Clean, 5, true),
            card(Page::Duplicates, 900, true),
        ];
        let pages = crate::views::home::by_gain(cards);
        let pages = pages.into_iter().map(|c| c.page);
        assert!(pages.eq([Page::Duplicates, Page::Clean, Page::Leftovers]));

        let mut harness = open_app();
        harness.state_mut().clean.set_freed(2 << 30);
        harness.run_steps(3);
        assert!(is_shown(&harness, "Vous avez libéré 2,0 Go"));
        capture(&mut harness, "accueil-libere");
    }

    #[test]
    fn every_page_is_in_the_menu() {
        let mut harness = open_app();
        let faster = "Analyse rapide";
        harness.state_mut().disk.set_slowed(Vec::new());
        harness.run_steps(3);
        assert!(!is_shown(&harness, faster), "rien à accélérer");
        harness.state_mut().disk.set_slowed(vec![r"C:\".into()]);
        harness.run_steps(3);
        assert!(is_shown(&harness, faster));
        capture(&mut harness, "accueil");
        harness.get_by_label(faster).hover();
        harness.run_steps(6);
        capture(&mut harness, "accueil-rapide");
        for label in [
            "Nettoyer",
            "Espace utilisé",
            "Fichiers en double",
            "Déplacer un dossier",
            "Forcer une suppression",
            "Démarrage du PC",
            "Options",
            "Accueil",
        ] {
            let before = harness.state().page;
            click(&mut harness, label);
            assert!(harness.state().page != before, "{label}");
        }
    }

    /// Lit les vrais réglages de ce PC, sans en changer aucun.
    #[test]
    fn startup_page_lists_programs() {
        let mut harness = open_app();
        click(&mut harness, "Démarrage du PC");
        assert!(harness.state().startup.headline().is_some());
        wait_for(&mut harness, "au démarrage");
        capture(&mut harness, "demarrage");
    }

    fn sample_devices() -> Vec<crate::engine::devices::Device> {
        use crate::engine::devices::{Device, Group, Kind, Lock, Show, State};
        let mut off = Device::example(
            "Virtual Audio Cable",
            "Contoso Audio",
            Group::Software,
            Kind::Sound,
            None,
        );
        off.enabled = false;
        off.by_balai = true;
        off.state = State::Disabled;
        let mut broken = Device::example(
            "Game Controller",
            "Microsoft",
            Group::Problem,
            Kind::Other,
            None,
        );
        broken.state = State::Problem(43);
        let mut printer = Device::example(
            "Photo Printer",
            "Litware",
            Group::Absent,
            Kind::Printer,
            Some(Lock::Absent),
        );
        printer.state = State::Unplugged;
        let mut hidden = Device::example(
            "Old USB Drive",
            "Microsoft",
            Group::Absent,
            Kind::Other,
            Some(Lock::Absent),
        );
        hidden.state = State::Unplugged;
        hidden.show = Show::Hidden;
        vec![
            broken,
            off,
            Device::example(
                "Contoso VPN Adapter",
                "Contoso",
                Group::Software,
                Kind::Network,
                None,
            ),
            Device::example("HD Webcam", "Fabrikam", Group::Hardware, Kind::Camera, None),
            Device::example(
                "Fabrikam Graphics",
                "Fabrikam",
                Group::Hardware,
                Kind::Other,
                Some(Lock::Essential),
            ),
            printer,
            hidden,
        ]
    }

    #[test]
    fn devices_page_explains_what_can_be_changed() {
        let mut harness = open_app();
        harness.state_mut().devices.set_devices(sample_devices());
        click(&mut harness, "Pilotes");
        for label in [
            "Ajoutés par des logiciels",
            "Matériel",
            "Débranchés en ce moment",
            "Désactivé par Balai",
        ] {
            assert!(is_shown(&harness, label), "{label}");
        }
        assert!(is_shown(
            &harness,
            "Votre PC en a besoin : à laisser en marche."
        ));
        assert!(is_shown(
            &harness,
            "Débranché : branchez-le pour le régler."
        ));
        assert!(is_shown(&harness, "Problème signalé par Windows"));
        assert!(is_shown(
            &harness,
            "Windows l'a arrêté après un problème signalé par l'appareil. (code 43)"
        ));
        assert!(is_shown(
            &harness,
            "Pilote 1.4.2, du 14/11/2023 · installé le 24/12/2024"
        ));
        capture(&mut harness, "pilotes");

        // Les appareils cachés n'apparaissent qu'avec leur case, même pendant une recherche.
        harness.state_mut().devices.set_search("usb");
        harness.run_steps(3);
        assert!(!is_shown(&harness, "Old USB Drive"));
        harness.state_mut().devices.set_hidden(true);
        harness.run_steps(3);
        assert!(is_shown(&harness, "Old USB Drive"));
        harness.state_mut().devices.set_hidden(false);
        harness.state_mut().devices.set_search("");
        harness.run_steps(3);

        // Rien ne s'arrête sans confirmation.
        harness.state_mut().devices.set_admin(true);
        harness.state_mut().devices.set_search("webcam");
        harness.run_steps(3);
        click(&mut harness, "HD Webcam");
        assert!(is_shown(&harness, "Désactiver HD Webcam ?"));
        assert!(is_shown(
            &harness,
            "Plus aucune appli ne pourra se servir de cette caméra. Vous pourrez le réactiver ici à tout moment."
        ));
        capture(&mut harness, "pilotes-confirmation");
        click(&mut harness, "Annuler");
        assert!(!is_shown(&harness, "Désactiver HD Webcam ?"));

        // En mode avancé, un appareil bloqué s'ouvre aussi, avec un avertissement.
        harness.state_mut().devices.set_search("graphics");
        harness.run_steps(3);
        click(&mut harness, "Fabrikam Graphics");
        assert!(
            !is_shown(&harness, "Désactiver Fabrikam Graphics ?"),
            "bloqué hors mode avancé"
        );
        toggle_advanced(&mut harness);
        assert!(harness.state().devices.advanced());
        harness.state_mut().devices.set_search("graphics");
        harness.run_steps(3);
        click(&mut harness, "Fabrikam Graphics");
        assert!(is_shown(&harness, "Désactiver Fabrikam Graphics ?"));
        assert!(
            harness
                .query_by_label_contains("Balai déconseille d'arrêter cet appareil")
                .is_some()
        );
        capture(&mut harness, "pilotes-avance");
        click(&mut harness, "Annuler");
        assert!(
            !harness.state().devices.is_busy(),
            "aucun changement demandé à Windows"
        );
        toggle_advanced(&mut harness);
        harness.state_mut().devices.set_search("webcam");
        harness.run_steps(3);
        assert!(
            !harness.state().devices.is_busy(),
            "aucun changement demandé à Windows"
        );
        harness.state_mut().devices.set_search("");
        harness.run_steps(3);
        assert!(is_shown(&harness, "Tout réactiver"));

        // La recherche porte sur le nom, le fabricant et le type.
        harness
            .get_by_role(egui::accesskit::Role::TextInput)
            .click();
        harness.run_steps(2);
        harness
            .get_by_role(egui::accesskit::Role::TextInput)
            .type_text("fabrikam");
        harness.run_steps(3);
        assert!(is_shown(&harness, "HD Webcam") && is_shown(&harness, "Fabrikam Graphics"));
        assert!(!is_shown(&harness, "Virtual Audio Cable"));
        assert!(
            !is_shown(&harness, "Ajoutés par des logiciels"),
            "partie vide masquée"
        );
        capture(&mut harness, "pilotes-recherche");
        harness.state_mut().devices.set_search("son");
        harness.run_steps(3);
        assert!(is_shown(&harness, "Virtual Audio Cable") && !is_shown(&harness, "HD Webcam"));
        harness.state_mut().devices.set_search("zzz");
        harness.run_steps(3);
        assert!(is_shown(
            &harness,
            "Aucun appareil ne correspond à « zzz »."
        ));
    }

    /// Lit les appareils de ce PC, sans en changer aucun.
    #[test]
    fn devices_page_lists_this_pc() {
        let mut harness = open_app();
        click(&mut harness, "Pilotes");
        wait_until(&mut harness, "appareils", |h| {
            h.state().devices.is_listed() && !h.state().devices.is_busy()
        });
        capture(&mut harness, "pilotes-pc");
        click(
            &mut harness,
            "Montrer aussi les pilotes fournis par Windows",
        );
        harness.run_steps(2);
        wait_until(&mut harness, "appareils", |h| !h.state().devices.is_busy());
        assert!(is_shown(
            &harness,
            "Votre PC en a besoin : à laisser en marche."
        ));
        capture(&mut harness, "pilotes-pc-tout");

        // Les contrôleurs USB ont un pilote de Microsoft : la recherche les trouve quand même.
        click(
            &mut harness,
            "Montrer aussi les pilotes fournis par Windows",
        );
        harness.state_mut().devices.set_search("usb");
        harness.run_steps(3);
        assert!(is_shown(
            &harness,
            "Votre PC en a besoin : à laisser en marche."
        ));
        capture(&mut harness, "pilotes-pc-usb");
        harness.state_mut().devices.set_search("");
        harness.state_mut().devices.set_hidden(true);
        harness.run_steps(3);
        capture(&mut harness, "pilotes-pc-caches");
    }

    /// Lit la liste de ce PC, sans rien désinstaller.
    #[test]
    #[ignore]
    fn uninstall_page_lists_software() {
        let mut harness = open_app();
        click(&mut harness, "Désinstaller");
        wait_until(&mut harness, "liste", |h| h.state().uninstall.is_listed());
        capture(&mut harness, "desinstaller");
    }

    #[test]
    fn drives_show_their_identity_and_warn_at_home() {
        use crate::engine::drives::{Facts, State, example};
        let mut harness = open_app();
        let mut tired = example("ST2000DM008", "EXEMPLE2", 1863, &["D:"]);
        tired.kind = "Disque dur (à plateaux)";
        tired.connection = Some("SATA");
        tired.facts = Some(Facts {
            damaged: 24,
            hours: Some(31_400),
            celsius: Some(41),
            ..Facts::default()
        });
        let mut stick = example("Ultra", "", 58, &["E:"]);
        (stick.serial, stick.facts) = (None, None);
        stick.kind = "Clé USB ou carte mémoire";
        stick.connection = Some("USB");
        let good = example("Samsung SSD 970 EVO Plus", "EXEMPLE1", 931, &["C:"]);
        assert_eq!(good.state(), State::Good);
        let view = &mut harness.state_mut().drives;
        view.set_drives(vec![good, tired, stick]);
        assert!(view.alert().is_none(), "à surveiller n'est pas une urgence");
        click(&mut harness, "Santé des disques");
        for text in [
            "EXEMPLE1",
            "Samsung",
            "Seagate",
            "À surveiller",
            "État inconnu",
        ] {
            assert!(is_shown(&harness, text), "{text}");
        }
        capture(&mut harness, "disques");

        let mut dying = example("CT500P3SSD8", "EXEMPLE3", 465, &["C:"]);
        dying.facts.as_mut().unwrap().failing = true;
        harness.state_mut().drives.set_drives(vec![dying]);
        click(&mut harness, "Accueil");
        assert!(harness.query_by_label_contains("CT500P3SSD8").is_some());
        assert!(
            is_shown(&harness, "Analyser mon PC"),
            "rien n'est encore analysé"
        );
        capture(&mut harness, "accueil-alerte-disque");
        click(&mut harness, "Voir ce disque");
        assert!(is_shown(&harness, "À remplacer"));
        capture(&mut harness, "disque-panne");
    }

    #[test]
    fn a_store_app_is_removed_by_windows_after_a_warning() {
        use crate::engine::uninstall::{Removal, Software};
        let mut app = Software::example("Dessin Express");
        app.removal = Removal::Package { from_store: true };
        let mut harness = open_app();
        let list = vec![Software::example("Montage Vidéo"), app];
        harness.state_mut().uninstall.set_software(list);
        click(&mut harness, "Désinstaller");
        assert!(harness.query_by_label_contains("Microsoft Store").is_some());
        capture(&mut harness, "desinstaller-store");
        let buttons = harness.get_all_by_label("Désinstaller");
        buttons.last().unwrap().click();
        harness.run_steps(3);
        assert!(is_shown(&harness, "Désinstaller Dessin Express ?"));
        let warning = "n'iront pas à la Corbeille";
        assert!(harness.query_by_label_contains(warning).is_some());
        capture(&mut harness, "desinstaller-store-confirmation");
        click(&mut harness, "Annuler");
        assert!(is_shown(&harness, "Dessin Express"));
    }

    #[test]
    fn uninstalling_asks_first_and_shows_what_remains() {
        use crate::engine::leftovers::{Leftover, Related};
        use crate::engine::uninstall::{Removal, Software};
        use std::path::PathBuf;
        let names = ["Dessin Pro", "Montage Vidéo", "Pilote audio", "Vieux jeu"];
        let list = names.map(|name| {
            let mut software = Software::example(name);
            software.component = name.starts_with("Pilote");
            if name == "Vieux jeu" {
                software.removal = Removal::Missing(r"C:\absent\u.exe".into());
            }
            software
        });
        let mut harness = open_app();
        harness.state_mut().uninstall.set_software(list.into());
        click(&mut harness, "Désinstaller");
        assert!(is_shown(&harness, "Dessin Pro") && !is_shown(&harness, "Pilote audio"));
        capture(&mut harness, "desinstaller-exemple");
        // Le menu porte le même nom que les boutons : on vise celui de la liste.
        let buttons = harness.get_all_by_label("Désinstaller");
        buttons.last().unwrap().click();
        harness.run_steps(3);
        assert!(is_shown(&harness, "Désinstaller Vieux jeu ?"));
        capture(&mut harness, "desinstaller-confirmation");
        click(&mut harness, "Annuler");

        harness.state_mut().uninstall.set_rest(Leftover {
            folder: r"C:\absent\Dessin".into(),
            program: Some((r"C:\absent\Dessin".into(), 120 << 20)),
            data: vec![(r"C:\absent\reglages".into(), 5 << 20)],
            related: ["module.dll", "Extensions"]
                .map(|name| Related {
                    path: PathBuf::from(r"C:\absent\Commun").join(name),
                    size: 3 << 20,
                })
                .into(),
            drivers: vec!["dessinusb".into()],
            ..Leftover::empty("Dessin Pro")
        });
        harness.run_steps(3);
        capture(&mut harness, "desinstaller-restes");
        let chosen = |h: &Window| h.state().uninstall.chosen_for_test();
        assert!(chosen(&harness).related.is_empty(), "à vérifier d'abord");
        click(&mut harness, "Tout cocher");
        assert_eq!(chosen(&harness).related.len(), 2);
        assert!(chosen(&harness).data.is_empty());
        click(&mut harness, "Laisser tel quel");
        assert!(is_shown(&harness, "Dessin Pro"));

        // Le désinstalleur n'a rien fait : on propose de s'en passer, sans l'imposer.
        let broken = Software::example("Dessin Pro");
        harness.state_mut().uninstall.set_stuck(broken);
        harness.run_steps(3);
        click(&mut harness, "Retirer sans son désinstalleur");
        assert!(is_shown(
            &harness,
            "Retirer Dessin Pro sans son désinstalleur ?"
        ));
        capture(&mut harness, "desinstaller-sans-desinstalleur");
        click(&mut harness, "Annuler");
        assert!(is_shown(&harness, "Dessin Pro"));
    }

    /// Cherche sur ce PC, sans rien retirer.
    #[test]
    #[ignore]
    fn leftovers_page_searches_by_itself() {
        let mut harness = open_app();
        harness.state_mut().uninstall.set_software(Vec::new());
        click(&mut harness, "Désinstaller");
        click(&mut harness, "Logiciels mal désinstallés");
        wait_until(&mut harness, "recherche", |h| {
            h.state().leftovers.is_searched()
        });
        assert!(harness.state().leftovers.chosen_for_test().is_empty());
        capture(&mut harness, "mal-desinstalles");
    }

    #[test]
    fn leftovers_keep_settings_unless_asked() {
        use crate::engine::leftovers::{Kind, Leftover, Trace};
        let trace = |all_users| Trace {
            kind: Kind::Startup {
                key: r"Software\balai-absent".into(),
                value: "x".into(),
            },
            all_users,
        };
        let leftover = |name: &str, all_users| Leftover {
            folder: format!(r"C:\absent\{name}").into(),
            traces: vec![trace(false), trace(all_users)],
            data: vec![(r"C:\absent\reglages".into(), 5 << 20)],
            ..Leftover::empty(name)
        };
        let mut harness = open_app();
        harness
            .state_mut()
            .leftovers
            .set_found(vec![leftover("Dessin", false), leftover("Commun", true)]);
        harness.state_mut().uninstall.set_software(Vec::new());
        click(&mut harness, "Désinstaller");
        click(&mut harness, "Logiciels mal désinstallés");
        let chosen = |h: &Window| h.state().leftovers.chosen_for_test();
        assert!(chosen(&harness).is_empty(), "rien n'est coché d'avance");

        click(&mut harness, "Dessin");
        assert_eq!(chosen(&harness).len(), 1);
        assert!(chosen(&harness)[0].data.is_empty());
        let settings = "Mettre aussi ses réglages à la Corbeille (5,0 Mo)";
        harness.get_all_by_label(settings).next().unwrap().click();
        harness.run_steps(3);
        assert_eq!(chosen(&harness)[0].data.len(), 1);

        // Les traces communes à tous les comptes restent verrouillées.
        click(&mut harness, "Commun");
        let expected = if crate::engine::winapi::is_admin() {
            2
        } else {
            1
        };
        assert_eq!(chosen(&harness).len(), expected);

        // Même dans la plus petite fenêtre, le bouton du bas reste entier.
        for width in [860.0, 1120.0] {
            harness.set_size(vec2(width, 560.0));
            harness.run_steps(3);
            let button = harness.get_by_label_contains("Retirer les traces (");
            assert!(button.rect().right() <= width, "{width}");
            capture(&mut harness, &format!("mal-desinstalles-{width}"));
        }
        harness
            .get_by_label_contains("Retirer les traces (")
            .click();
        harness.run_steps(3);
        capture(&mut harness, "mal-desinstalles-confirmation");
        click(&mut harness, "Annuler");
        assert!(!harness.state().leftovers.busy());
    }

    #[test]
    fn options_are_remembered() {
        #[derive(Default)]
        struct Memory(std::collections::HashMap<String, String>);
        impl eframe::Storage for Memory {
            fn get_string(&self, key: &str) -> Option<String> {
                self.0.get(key).cloned()
            }
            fn set_string(&mut self, key: &str, value: String) {
                self.0.insert(key.to_owned(), value);
            }
            fn remove_string(&mut self, key: &str) {
                self.0.remove(key);
            }
            fn flush(&mut self) {}
        }

        let mut memory = Memory::default();
        let ctx = Context::default();
        let mut app = App::new(&ctx, Some(&memory));
        assert!(
            app.options == Options::default(),
            "simple au premier lancement"
        );
        let wanted = Options {
            language: Some(Lang::English),
            theme: ThemePreference::Light,
            zoom: 115,
            advanced: true,
        };
        app.options = wanted;
        let map = MapOptions {
            detail: Detail::Full,
            tint: Tint::Weight,
            names: false,
            links: false,
            list: true,
            animated: false,
        };
        app.disk.map = map;
        eframe::App::save(&mut app, &mut memory);
        let again = App::new(&ctx, Some(&memory));
        assert_eq!((again.options, again.disk.map), (wanted, map));
        memory
            .0
            .values_mut()
            .for_each(|v| *v = "n'importe quoi".into());
        assert_eq!(App::new(&ctx, Some(&memory)).options, Options::default());
    }

    #[test]
    fn options_change_the_whole_window_at_once() {
        let mut harness = open_app();
        click(&mut harness, "Options");
        capture(&mut harness, "options");
        click(&mut harness, "Claires");
        assert!(color::is_light());
        capture(&mut harness, "options-clair");
        click(&mut harness, "English");
        assert!(is_shown(&harness, "Duplicate files") && !is_shown(&harness, "Accueil"));
        capture(&mut harness, "options-anglais");
        for (label, name) in [
            ("Home", "anglais-accueil"),
            ("Clean up", "anglais-nettoyer"),
            ("Startup apps", "anglais-demarrage"),
        ] {
            click(&mut harness, label);
            capture(&mut harness, name);
        }
    }

    #[test]
    fn a_newer_version_leads_to_the_download_page() {
        use crate::engine::update::{DOWNLOAD_PAGE, Outcome};
        let mut harness = open_app();
        click(&mut harness, "Options");
        assert!(is_shown(&harness, "Vérifier les mises à jour"));
        harness
            .state_mut()
            .updates
            .set_outcome(Outcome::Unreachable);
        harness.run_steps(2);
        assert!(is_shown(&harness, "Vérifier les mises à jour"));
        harness.state_mut().updates.set_outcome(Outcome::UpToDate);
        harness.run_steps(2);
        assert!(is_shown(&harness, "C'est la plus récente."));
        assert_eq!(harness.state().updates.newer(), None);
        capture(&mut harness, "maj-a-jour");

        let newer = Outcome::Newer("9.9.9".into());
        harness.state_mut().updates.set_outcome(newer);
        harness.run_steps(2);
        assert!(is_shown(&harness, "La version 9.9.9 est disponible."));
        capture(&mut harness, "maj-disponible");
        // Le badge, sous le logo, reste visible sur toutes les pages.
        for button in [
            "Ouvrir la page de téléchargement",
            "Version 9.9.9 disponible",
        ] {
            harness.get_by_label(button).click();
            let opened = (0..4).any(|_| {
                harness.step();
                let commands = &harness.output().platform_output.commands;
                commands.iter().any(
                    |c| matches!(c, egui::OutputCommand::OpenUrl(open) if open.url == DOWNLOAD_PAGE),
                )
            });
            assert!(opened, "la page n'a pas été ouverte : {button}");
            click(&mut harness, "Accueil");
        }
        capture(&mut harness, "maj-badge");
    }

    /// Chaque page s'affiche dans chaque langue, même dans la plus petite fenêtre.
    #[test]
    fn every_page_is_shown_in_every_language() {
        use crate::engine::uninstall::Software;
        let dir = TempDir::new();
        for name in ["Photos/plage.jpg", "Photos/plage (1).jpg", "Notes/a.pdf"] {
            dir.file(name, &vec![name.len() as u8 % 2; 2 << 20]);
        }
        dir.file("Photos/été.mp4", &vec![7; 3 << 20]);
        dir.file("Tri/été.mp4", &vec![7; 3 << 20]);
        let mut harness = open_app();
        let ctx = harness.ctx.clone();
        let list = ["Pixel Studio", "Harbor Mail", "Tiny Racer"].map(Software::example);
        harness.state_mut().uninstall.set_software(list.into());
        harness.state_mut().devices.set_devices(sample_devices());
        harness.state_mut().duplicates.set_root(dir.0.clone());
        harness.state_mut().duplicates.search(&ctx);
        wait_until(&mut harness, "doublons", |h| !h.state().duplicates.busy());
        harness.state_mut().disk.start(&ctx, dir.0.clone());
        wait_until(&mut harness, "analyse", |h| h.state().disk.scan().is_some());

        for lang in Lang::ALL {
            let app = harness.state_mut();
            app.options.language = Some(lang);
            app.apply_options(&ctx);
            harness.run_steps(4);
            for (page, name) in [
                ("Accueil", "accueil"),
                ("Nettoyer", "nettoyer"),
                ("Espace utilisé", "espace"),
                ("Carte", "carte"),
                ("Fichiers en double", "doublons"),
                ("Déplacer un dossier", "deplacer"),
                ("Désinstaller", "desinstaller"),
                ("Forcer une suppression", "forcer"),
                ("Pilotes", "pilotes"),
                ("Options", "options"),
            ] {
                let label = crate::lang::text(page);
                let menu = harness
                    .query_all_by_label(label)
                    .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()));
                let menu = menu.unwrap_or_else(|| panic!("{lang:?}, absent du menu : {page}"));
                assert!(menu.rect().right() < 260.0, "{lang:?}, trop long : {page}");
                menu.click();
                harness.run_steps(3);
                wait_until(&mut harness, "mesure", |h| !h.state().clean.busy());
                for (size, suffix) in [(vec2(860.0, 560.0), "-petit"), (vec2(1120.0, 740.0), "")] {
                    harness.set_size(size);
                    harness.run_steps(3);
                    capture(
                        &mut harness,
                        &format!("lang-{}-{name}{suffix}", lang.code()),
                    );
                }
            }
        }
    }

    /// Sert aussi aux images du README : rien n'y vient du PC.
    #[test]
    fn english_tour_with_sample_data() {
        use crate::engine::scan::Node;
        use crate::engine::uninstall::Software;
        fn folder(name: &str, gib: u64, children: Vec<Node>) -> Node {
            Node {
                name: name.into(),
                size: gib << 30,
                own_size: 0,
                files: gib * 1731,
                children,
                unreadable: false,
            }
        }
        let drive = |name: &str, folders: &[(&str, u64)]| {
            let children = folders.iter().map(|(n, size)| folder(n, *size, Vec::new()));
            let total = folders.iter().map(|(_, size)| size).sum();
            folder(name, total, children.collect())
        };
        let drives = vec![
            drive(
                r"D:\",
                &[
                    ("Games", 212),
                    ("Videos", 96),
                    ("Music", 41),
                    ("Archives", 22),
                ],
            ),
            drive(
                r"C:\",
                &[
                    ("Users", 118),
                    ("Program Files", 64),
                    ("Windows", 38),
                    ("ProgramData", 14),
                ],
            ),
            drive(r"E:\", &[("Photos", 74), ("Backups", 52), ("Work", 18)]),
        ];
        let total = drives.iter().map(|d| d.size >> 30).sum();

        let mut harness = open_app();
        let ctx = harness.ctx.clone();
        let app = harness.state_mut();
        app.options.language = Some(Lang::English);
        app.apply_options(&ctx);
        app.disk.set_scan(folder("", total, drives));
        harness.run_steps(3);
        click(&mut harness, "Map");
        harness.run_steps(6);
        assert!(is_shown(&harness, "Drive D:") && is_shown(&harness, "Games"));
        capture(&mut harness, "readme-map");

        let samples = [
            ("Pixel Studio", "Northlight", "4.2", 1840),
            ("Harbor Mail", "Harbor Software", "12.0.3", 310),
            ("Tiny Racer", "Two Foxes Games", "1.8", 6200),
            ("Notepad Deluxe", "Papermill", "7.1", 48),
            ("Video Trimmer", "Cutline", "2.0.1", 265),
            ("Budget Planner", "Ledgerly", "2026.1", 120),
        ];
        let list = samples.map(|(name, publisher, version, mib)| {
            let mut software = Software::example(name);
            software.publisher = publisher.into();
            software.version = version.into();
            software.size = Some(mib << 20);
            software
        });
        harness.state_mut().uninstall.set_software(list.into());
        click(&mut harness, "Uninstall");
        assert!(is_shown(&harness, "Pixel Studio"));
        capture(&mut harness, "readme-uninstall");

        use crate::engine::drives::{Facts, example};
        let mut old = example("ST2000DM008", "SAMPLE-0002", 1863, &["D:"]);
        old.kind = "Disque dur (à plateaux)";
        old.connection = Some("SATA");
        old.facts = Some(Facts {
            damaged: 24,
            hours: Some(31_400),
            celsius: Some(41),
            ..Facts::default()
        });
        let new = example("Samsung SSD 970 EVO Plus", "SAMPLE-0001", 931, &["C:"]);
        harness.state_mut().drives.set_drives(vec![new, old]);
        click(&mut harness, "Drive health");
        assert!(is_shown(&harness, "Healthy"));
        capture(&mut harness, "readme-drives");

        harness.state_mut().options.theme = ThemePreference::Light;
        harness.state_mut().apply_options(&ctx);
        click(&mut harness, "Map");
        click(&mut harness, "Drive D:");
        harness.run_steps(6);
        click(&mut harness, "All my drives");
        click(&mut harness, "Display");
        click(&mut harness, "By size");
        click(&mut harness, "Display");
        harness.run_steps(6);
        capture(&mut harness, "readme-map-light");
    }

    #[test]
    fn the_map_shows_every_drive_together() {
        let drives = [TempDir::new(), TempDir::new(), TempDir::new()];
        let folders = [
            ("Utilisateurs", 70),
            ("Windows", 40),
            ("Programmes", 34),
            ("Données", 16),
            ("Pilotes", 6),
            ("Journaux", 3),
        ];
        for (drive, part) in drives.iter().zip([1, 2, 4]) {
            for (name, size) in folders.iter().skip(part - 1) {
                let content = vec![1; size * 9_000 / part];
                drive.file(&format!("{name} {part}/x/a.bin"), &content);
            }
        }
        // Un lien d'un disque à l'autre.
        junction(
            &drives[1].0.join(r"Windows 2\raccourci"),
            &drives[0].0.join("Utilisateurs 1"),
        );
        // Et un autre dans l'autre sens : les deux traits ne doivent pas se confondre.
        junction(
            &drives[0].0.join(r"Utilisateurs 1\retour"),
            &drives[1].0.join("Windows 2"),
        );
        let mut harness = open_app();
        click(&mut harness, "Carte");
        capture(&mut harness, "carte-vide");
        let faster = "Analyse rapide";
        harness.state_mut().disk.set_slowed(Vec::new());
        harness.run_steps(3);
        assert!(!is_shown(&harness, faster), "déjà administrateur");
        let paths = drives.iter().map(|d| d.0.clone()).collect();
        harness.state_mut().disk.set_drives(paths);
        click(&mut harness, "Analyser tous mes disques");
        wait_for(&mut harness, "Utilisateurs 1");
        harness.run_steps(6);
        assert!(is_shown(&harness, "Windows 2") && is_shown(&harness, "Données 4"));
        let slowed = vec![drives[0].0.clone()];
        harness.state_mut().disk.set_slowed(slowed);
        harness.run_steps(3);
        assert!(is_shown(&harness, faster));
        capture(&mut harness, "carte-disques");
        a_click_on_a_line_explains_the_link(&mut harness);
        // Clic sur un dossier d'un des disques, puis retour à l'ensemble.
        click(&mut harness, "Windows 2");
        harness.run_steps(6);
        assert!(!is_shown(&harness, "Données 4"));
        click(&mut harness, "Tous mes disques");
        harness.run_steps(6);
        assert!(is_shown(&harness, "Données 4"));
        click(&mut harness, "Espace utilisé");
        assert!(is_shown(&harness, "Vue d'ensemble"));
        capture(&mut harness, "espace-disques");
    }

    /// Le trait est courbe et passe derrière des bulles : on le cherche tout du long.
    fn a_click_on_a_line_explains_the_link(harness: &mut Window) {
        let center = |h: &Window, name: &str| h.get_by_label(name).rect().center();
        let (from, to) = (
            center(harness, "Windows 2"),
            center(harness, "Utilisateurs 1"),
        );
        let across = (to - from).rot90();
        let spots = [0.9, 0.8, 0.5, 0.3].into_iter().flat_map(|part| {
            (-60..=60).map(move |step| from + (to - from) * part + across * step as f32 / 120.0)
        });
        let mut found = None;
        for spot in spots {
            harness.hover_at(spot);
            harness.run_steps(2);
            if harness.output().platform_output.cursor_icon == egui::CursorIcon::PointingHand {
                found = Some(spot);
                break;
            }
        }
        let press = |harness: &mut Window, pos| {
            for pressed in [true, false] {
                harness.event(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
                harness.step();
            }
            harness.run_steps(10);
        };
        press(harness, found.expect("aucun trait trouvé"));
        assert!(is_shown(harness, "Lien entre dossiers") && is_shown(harness, "Actif"));
        capture(harness, "carte-fiche");
        click(harness, "Fermer");
        assert!(!is_shown(harness, "Lien entre dossiers"));
    }

    #[test]
    fn the_map_opens_folders_and_comes_back() {
        let dir = TempDir::new();
        let sizes = [90, 60, 45, 30, 22, 15, 9, 6, 4, 2];
        let names = [
            "Vidéos",
            "Jeux",
            "Photos",
            "Musique",
            "Documents",
            "Projets",
            "Archives",
            "Téléchargements",
            "Bureau",
            "Divers",
        ];
        for (name, size) in names.iter().zip(sizes) {
            for (part, share) in [("2022", 2), ("2023", 4), ("Vacances d'été", 5), ("Tri", 9)] {
                let content = vec![1; size * 20_000 / share];
                dir.file(&format!("{name}/{part}/a.bin"), &content);
            }
        }
        let mut harness = open_app();
        // Un lien qui marche, et un lien cassé.
        junction(&dir.0.join(r"Jeux\mes photos"), &dir.0.join("Photos"));
        let gone = dir.0.join("parti");
        std::fs::create_dir(&gone).unwrap();
        junction(&dir.0.join(r"Musique\ancien"), &gone);
        std::fs::remove_dir(&gone).unwrap();
        click(&mut harness, "Carte");
        let ctx = harness.ctx.clone();
        harness.state_mut().disk.start(&ctx, dir.0.clone());
        wait_for(&mut harness, "Vidéos");
        harness.run_steps(6);
        capture(&mut harness, "carte");
        click(&mut harness, "Vidéos");
        harness.run_steps(6);
        capture(&mut harness, "carte-dossier");
        assert!(!is_shown(&harness, "Jeux"));
        // La bulle du centre porte le même nom que le chemin affiché au-dessus.
        harness.get_all_by_label("Vidéos").last().unwrap().click();
        harness.run_steps(6);
        assert!(is_shown(&harness, "Jeux"));

        harness.get_by_label("Jeux").hover();
        harness.run_steps(6);
        capture(&mut harness, "carte-survol");
        // La liste des liens mène au dossier visé.
        click(&mut harness, "Liste des liens (2)");
        harness.run_steps(2);
        assert!(is_shown(&harness, "Actif") && is_shown(&harness, "Cassé"));
        harness.get_by_label("Actif").hover();
        harness.run_steps(6);
        capture(&mut harness, "carte-liens");
        click(&mut harness, "Affichage");
        capture(&mut harness, "carte-affichage");
        let redraws_soon = |h: &Window| {
            let views = &h.output().viewport_output;
            views[&egui::ViewportId::ROOT].repaint_delay < Duration::from_secs(1)
        };
        harness.get_by_label("Complet").hover();
        harness.run_steps(6);
        assert!(redraws_soon(&harness), "la carte bouge");
        click(&mut harness, "Animations");
        harness.run_steps(6);
        assert!(
            !redraws_soon(&harness),
            "case décochée : plus rien ne bouge"
        );
        click(&mut harness, "Animations");
        harness.run_steps(6);
        assert!(redraws_soon(&harness));
        // Un quart de seconde par étape : elle continue sans toucher la souris.
        harness.run_steps(40);
        assert!(redraws_soon(&harness), "la carte bouge toujours");
        click(&mut harness, "Complet");
        click(&mut harness, "Par poids");
        click(&mut harness, "Affichage");
        harness.run_steps(6);
        capture(&mut harness, "carte-complete");
        harness
            .get_all_by_label("Où il mène")
            .next()
            .unwrap()
            .click();
        harness.run_steps(6);
        assert!(!is_shown(&harness, "Jeux"), "on est dans Photos");
    }

    /// Analyse tout le PC, sans rien supprimer : long, donc à la demande.
    #[test]
    #[ignore]
    fn whole_pc_analysis() {
        let mut harness = open_app();
        harness.run_steps(3);
        capture(&mut harness, "accueil");
        click(&mut harness, "Analyser mon PC");
        harness.run_steps(3);
        capture(&mut harness, "accueil-analyse");
        wait_for(&mut harness, "Résultat de l'analyse");
        capture(&mut harness, "accueil-resultats");
        click(&mut harness, "Voir");
        capture(&mut harness, "espace");
        click(&mut harness, "Gros fichiers");
        capture(&mut harness, "gros-fichiers");
    }
}
