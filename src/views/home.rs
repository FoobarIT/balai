use super::{Headline, Page};
use crate::engine::util::format_size;
use crate::tr;
use crate::ui::{self, color, icon, muted, semibold};
use eframe::egui::{
    Align, Color32, Layout, Mesh, RichText, ScrollArea, Sense, Shape, TextStyle, Ui, pos2, vec2,
};
use std::path::PathBuf;
use sysinfo::Disks;

/// Sous cette part d'espace libre, le disque est signalé.
const LOW_SPACE: f64 = 0.10;

pub struct HomeView {
    /// `None` si Windows refuse de lister les disques.
    disks: Option<Disks>,
    /// « Analyser mon PC » a été demandé au moins une fois.
    pub analyzed: bool,
    /// Passer en administrateur accélérerait l'analyse.
    pub can_go_faster: bool,
}

/// Une des recherches lancées par « Analyser mon PC ».
pub struct Card {
    pub page: Page,
    pub icon: char,
    pub searching: &'static str,
    pub button: &'static str,
    pub busy: bool,
    /// `None` tant que la recherche n'a pas abouti.
    pub headline: Option<Headline>,
}

pub enum HomeAction {
    AnalyzeAll,
    /// Pareil, après avoir relancé Balai en administrateur.
    AnalyzeFaster,
    Stop,
    Open(Page),
    Scan(PathBuf),
}

impl Default for HomeView {
    fn default() -> Self {
        Self {
            disks: Disks::new_with_refreshed_list().ok(),
            analyzed: false,
            can_go_faster: false,
        }
    }
}

impl HomeView {
    /// Relit l'espace libre, par exemple après un nettoyage.
    pub fn refresh(&mut self) {
        self.disks = Disks::new_with_refreshed_list().ok();
    }

    /// `freed` : octets déjà libérés par le nettoyage.
    pub fn ui(&mut self, ui: &mut Ui, mut cards: Vec<Card>, freed: u64) -> Option<HomeAction> {
        let mut action = None;
        // Les disques sont vérifiés dès l'ouverture : ce n'est pas encore une analyse.
        let busy = cards.iter().any(|c| c.busy && c.page != Page::Drives);
        let started = self.analyzed;
        // Pendant l'analyse, l'ordre ne bouge pas sous la souris.
        if !busy {
            cards = by_gain(cards);
        }

        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            action = hero(ui, busy && started, started, freed, self.can_go_faster);
            ui.add_space(16.0);

            if started {
                ui::section(ui, tr!("Résultats"));
                for (index, card) in cards.iter().enumerate() {
                    let gain = card.headline.as_ref().map_or(0, |h| h.gain);
                    let first = !busy && index == 0 && gain > 0;
                    if result_card(ui, card, first) {
                        action = Some(HomeAction::Open(card.page));
                    }
                }
                ui.add_space(16.0);
            }

            ui::section(ui, tr!("Vos disques"));
            if let Some(root) = self.disk_list(ui, busy) {
                action = Some(HomeAction::Scan(root));
            }
        });
        action
    }

    fn disk_list(&self, ui: &mut Ui, busy: bool) -> Option<PathBuf> {
        let mut chosen = None;
        let Some(disks) = &self.disks else {
            ui::notice(
                ui,
                color::warning(),
                tr!("Impossible de lire l'état des disques."),
            );
            return None;
        };
        for disk in disks.iter().filter(|d| d.total_space() > 0) {
            let (total, free) = (disk.total_space(), disk.available_space());
            let free_share = free as f64 / total as f64;
            let low = free_share < LOW_SPACE;
            let tint = if low {
                color::danger()
            } else {
                color::accent()
            };
            ui::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui::ring(ui, 58.0, 1.0 - free_share as f32, tint);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let letter = disk.mount_point().display().to_string();
                            let letter = tr!("Disque {}", letter.trim_end_matches('\\'));
                            ui.label(RichText::new(letter).size(17.0).family(semibold()));
                            ui.label(muted(disk.name().to_string_lossy()));
                            if low {
                                let text =
                                    RichText::new(tr!("Presque plein")).color(color::danger());
                                ui.label(text.family(semibold()));
                            }
                        });
                        ui.label(muted(tr!(
                            "{} libres sur {}",
                            format_size(free),
                            format_size(total)
                        )));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            if ui.button(tr!("Voir ce qui prend de la place")).clicked() {
                                chosen = Some(disk.mount_point().to_path_buf());
                            }
                        });
                    });
                });
            });
        }
        chosen
    }
}

/// Ce qui fait gagner le plus de place d'abord, ce qui est déjà en ordre à la fin.
pub fn by_gain(mut cards: Vec<Card>) -> Vec<Card> {
    cards.sort_by_key(|card| {
        let headline = card.headline.as_ref();
        let useful = headline.is_some_and(|h| h.useful);
        (!useful, std::cmp::Reverse(headline.map_or(0, |h| h.gain)))
    });
    cards
}

/// Grand bandeau d'accueil, avec le bouton principal.
fn hero(
    ui: &mut Ui,
    busy: bool,
    started: bool,
    freed: u64,
    can_go_faster: bool,
) -> Option<HomeAction> {
    const HEIGHT: f32 = 156.0;
    const RADIUS: f32 = 14.0;
    let gained = tr!("Vous avez libéré {}", format_size(freed));
    let (title, detail) = if busy {
        (
            tr!("Analyse en cours…"),
            tr!("Cela peut prendre quelques minutes. Vous pouvez continuer à utiliser votre PC."),
        )
    } else if freed > 0 {
        (
            gained.as_str(),
            tr!("De la place gagnée pour de bon, depuis l'ouverture de Balai."),
        )
    } else if started {
        (
            tr!("Résultat de l'analyse"),
            tr!("L'analyse n'a rien supprimé. C'est toujours vous qui décidez."),
        )
    } else {
        (
            tr!("Faisons de la place sur votre PC"),
            tr!("L'analyse ne supprime rien. C'est toujours vous qui décidez ensuite."),
        )
    };
    let width = ui.available_width();
    let font = TextStyle::Body.resolve(ui.style());
    let height = HEIGHT + ui::extra_height(ui, detail, font, width - 48.0);
    let size = vec2(width, height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());

    // Un dégradé n'a pas de coins arrondis : deux bords unis les lui donnent.
    let left = rect.with_max_x(rect.left() + 2.0 * RADIUS);
    let right = rect.with_min_x(rect.right() - 2.0 * RADIUS);
    ui.painter().rect_filled(left, RADIUS, color::hero_left());
    ui.painter().rect_filled(right, RADIUS, color::hero_right());
    let mut mesh = Mesh::default();
    for (x, tint) in [
        (rect.left() + RADIUS, color::hero_left()),
        (rect.right() - RADIUS, color::hero_right()),
    ] {
        mesh.colored_vertex(pos2(x, rect.top()), tint);
        mesh.colored_vertex(pos2(x, rect.bottom()), tint);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    ui.painter().add(Shape::mesh(mesh));

    let mut action = None;
    let layout = Layout::top_down(Align::LEFT);
    ui::place(ui, rect.shrink(24.0), layout, |ui| {
        ui.label(
            RichText::new(title)
                .size(26.0)
                .family(semibold())
                .color(Color32::WHITE),
        );
        ui.label(RichText::new(detail).color(color::hero_text()));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if busy {
                ui::spinner(ui);
                if ui.button(tr!("Arrêter l'analyse")).clicked() {
                    action = Some(HomeAction::Stop);
                }
                return;
            }
            let label = if started {
                tr!("Refaire l'analyse")
            } else {
                tr!("Analyser mon PC")
            };
            let button = ui::on_hero(label);
            if ui.add_sized(vec2(200.0, 40.0), button).clicked() {
                action = Some(HomeAction::AnalyzeAll);
            }
            if can_go_faster {
                ui.add_space(4.0);
                let button = ui::on_hero_quiet(tr!("Analyse rapide"));
                let button = ui.add_sized(vec2(160.0, 40.0), button);
                let button = button.on_hover_text(tr!(
                    "La même analyse, mais l'espace utilisé est mesuré bien plus vite. Les \
                     fichiers en double prennent autant de temps. Windows demandera votre accord, \
                     puis Balai se rouvrira en administrateur."
                ));
                if button.clicked() {
                    action = Some(HomeAction::AnalyzeFaster);
                }
            }
        });
    });
    action
}

/// Renvoie `true` si l'utilisateur veut ouvrir la page correspondante.
fn result_card(ui: &mut Ui, card: &Card, first: bool) -> bool {
    let mut open = false;
    ui::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui.set_min_height(42.0);
            let settled = !card.busy && card.headline.as_ref().is_some_and(|h| !h.useful);
            if settled {
                ui::tile(ui, icon::DONE, color::success());
            } else {
                ui::tile(ui, card.icon, color::accent());
            }
            ui.add_space(6.0);
            if card.busy {
                ui::spinner(ui);
                ui.label(card.searching);
                return;
            }
            let Some(headline) = &card.headline else {
                ui.label(muted(tr!("Recherche interrompue.")));
                return;
            };
            ui.vertical(|ui| {
                if first {
                    let hint = RichText::new(tr!("Commencez par là")).color(color::accent());
                    ui.label(hint.small().family(semibold()));
                }
                let title = RichText::new(&headline.title).size(16.0);
                ui.label(title.family(semibold()));
                ui.label(muted(&headline.detail).small());
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if headline.useful {
                    open = ui.add(ui::primary(card.button)).clicked();
                }
            });
        });
    });
    open
}
