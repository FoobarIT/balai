use super::Refused;
use super::leftovers::{Item, item_card, summary};
use crate::engine::leftovers::{self, Report};
use crate::engine::task::{Poll, Task};
use crate::engine::uninstall::{self, Outcome, Removal, Software};
use crate::engine::util::{count_of, format_size};
use crate::engine::winapi::{self, Picture};
use crate::tr;
use crate::ui::{self, color, icon, muted, semibold};
use eframe::egui::{
    self, Align, Align2, Button, ColorImage, Context, FontId, Layout, Rect, RichText, ScrollArea,
    Sense, TextEdit, TextureHandle, TextureOptions, Ui, ViewportCommand, vec2,
};
use std::path::Path;

const ROW: f32 = 64.0;

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Name,
    Size,
}

pub struct UninstallView {
    /// `None` tant que la liste n'a pas été lue.
    entries: Option<Vec<Entry>>,
    search: String,
    sort: Sort,
    advanced: bool,
    admin: bool,
    job: Option<Job>,
    confirming: Option<Software>,
    /// Logiciel à proposer dès que la liste sera lue, après un redémarrage.
    resuming: Option<String>,
    /// Son désinstalleur n'a pas abouti.
    stuck: Option<Software>,
    /// La confirmation porte sur un retrait sans désinstalleur.
    forced: bool,
    /// Programmes encore ouverts, signalés une fois avant le retrait.
    warned: bool,
    /// Restes du logiciel qui vient d'être désinstallé.
    rest: Option<Item>,
    message: Option<String>,
    pub refused: Refused,
}

struct Entry {
    software: Software,
    picture: Option<TextureHandle>,
}

enum Job {
    List(Task<Vec<(Software, Option<Picture>)>>),
    Uninstall(Box<Software>, Task<Outcome>),
    Clean(Task<Report>),
}

impl Default for UninstallView {
    fn default() -> Self {
        Self {
            entries: None,
            search: String::new(),
            sort: Sort::Name,
            advanced: false,
            admin: winapi::is_admin(),
            job: None,
            confirming: None,
            resuming: None,
            stuck: None,
            forced: false,
            warned: false,
            rest: None,
            message: None,
            refused: Refused::default(),
        }
    }
}

impl UninstallView {
    pub fn set_advanced(&mut self, advanced: bool) {
        self.advanced = advanced;
    }

    pub fn resume(&mut self, id: String) {
        self.resuming = Some(id);
    }

    pub fn is_listed(&self) -> bool {
        self.entries.is_some()
    }

    pub fn refresh(&mut self, ctx: &Context) {
        if self.job.is_some() {
            return;
        }
        self.job = Some(Job::List(ui::spawn(ctx, |_| {
            let list = uninstall::everything().into_iter();
            list.map(|software| {
                let picture = match &software.logo {
                    Some(logo) => app_logo(logo),
                    None => software.picture(),
                };
                (software, picture)
            })
            .collect()
        })));
    }

    fn start(&mut self, ctx: &Context, software: Software) {
        self.message = None;
        self.refused = Refused::default();
        self.rest = None;
        self.stuck = None;
        self.warned = false;
        let (target, forced) = (software.clone(), self.forced);
        let task = ui::spawn(ctx, move |progress| {
            uninstall::uninstall(&target, forced, progress)
        });
        self.job = Some(Job::Uninstall(Box::new(software), task));
    }

    /// Change quelque chose sur le PC en ce moment : fermer Balai couperait ce travail.
    pub fn is_changing(&self) -> bool {
        matches!(self.job, Some(Job::Uninstall(..) | Job::Clean(_)))
    }

    pub fn poll(&mut self, ctx: &Context) {
        let crash = tr!("Une erreur interne a interrompu l'opération.");
        match &self.job {
            Some(Job::List(task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(list) => {
                    self.set_list(ctx, list);
                    self.job = None;
                }
                Poll::Crashed => {
                    self.entries = Some(Vec::new());
                    self.job = None;
                    self.message = Some(crash.into());
                }
            },
            Some(Job::Uninstall(software, task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(outcome) => {
                    let name = &software.name;
                    if matches!(outcome, Outcome::StillThere | Outcome::NotStarted) {
                        self.stuck = Some(software.as_ref().clone());
                    }
                    self.message = match outcome {
                        Outcome::Done(None) => {
                            Some(tr!("{} est désinstallé, sans aucun reste.", name))
                        }
                        Outcome::Done(Some(left)) => {
                            self.rest = Some(Item::to_clean(*left));
                            None
                        }
                        Outcome::StillThere => Some(tr!(
                            "{} est encore installé. Si vous avez annulé, c'est normal. \
                             Sinon, recommencez quand son désinstalleur a terminé.",
                            name
                        )),
                        Outcome::Refused => Some(tr!(
                            "Windows a refusé de retirer {}. Fermez l'application, puis \
                             recommencez.",
                            name
                        )),
                        Outcome::NotStarted => Some(tr!(
                            "Le désinstalleur de {} ne s'est pas ouvert : autorisation \
                             refusée, ou fichier abîmé.",
                            name
                        )),
                    };
                    self.job = None;
                    self.refresh(ctx);
                }
                Poll::Crashed => {
                    self.job = None;
                    self.message = Some(crash.into());
                }
            },
            Some(Job::Clean(task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(report) => {
                    self.message = Some(summary(&report));
                    self.refused = Refused::new(report.refused);
                    self.job = None;
                    self.refresh(ctx);
                }
                Poll::Crashed => {
                    self.job = None;
                    self.message = Some(crash.into());
                }
            },
            None => {}
        }
    }

    fn set_list(&mut self, ctx: &Context, list: Vec<(Software, Option<Picture>)>) {
        let entries = list.into_iter().map(|(software, picture)| {
            let picture = picture.map(|p| {
                let image = ColorImage::from_rgba_unmultiplied([p.side, p.side], &p.rgba);
                ctx.load_texture(&software.name, image, TextureOptions::LINEAR)
            });
            Entry { software, picture }
        });
        let entries: Vec<Entry> = entries.collect();
        if let Some(id) = self.resuming.take() {
            let found = entries.iter().find(|e| e.software.id() == id);
            self.confirming = found.map(|e| e.software.clone());
            self.forced = false;
        }
        self.entries = Some(entries);
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        if let Some(message) = &self.message {
            ui::notice(ui, color::accent(), message);
            self.refused.ui(ui);
            ui.add_space(6.0);
        }
        if self.job.is_none() && self.rest.is_none() && self.stuck.is_some() {
            ui.horizontal(|ui| {
                let button = ui.button(tr!("Retirer sans son désinstalleur"));
                if button
                    .on_hover_text(tr!(
                        "Si son désinstalleur ne marche pas, je peux retirer le logiciel moi-même"
                    ))
                    .clicked()
                {
                    self.confirming = self.stuck.clone();
                    self.forced = true;
                }
            });
            ui.add_space(6.0);
        }
        match &self.job {
            Some(Job::Uninstall(software, task)) => {
                waiting_card(ui, software, task);
                return;
            }
            Some(Job::Clean(task)) => {
                ui::progress(ui, &task.progress);
                return;
            }
            Some(Job::List(_)) if self.entries.is_none() => {
                ui.horizontal(|ui| {
                    ui::spinner(ui);
                    ui.label(tr!("Lecture de vos logiciels…"));
                });
                return;
            }
            _ => {}
        }
        if self.rest.is_some() {
            self.rest_panel(ui);
        } else {
            self.list(ui);
        }
    }

    /// Dernière étape : ce que l'éditeur a laissé derrière lui.
    fn rest_panel(&mut self, ui: &mut Ui) {
        let Some(item) = &mut self.rest else { return };
        let allowed = self.admin || !item.leftover.needs_admin();
        let name = item.leftover.name.clone();
        let heading = tr!("Il reste des traces de {}", name);
        ui.label(RichText::new(heading).size(18.0).family(semibold()));
        ui.label(muted(tr!(
            "Les fichiers iront à la Corbeille, et les lignes du registre seront sauvegardées."
        )));
        ui.add_space(8.0);
        let mut close = false;
        let mut clean = false;
        ui::action_bar(ui, "", |ui| {
            let button = ui::primary(tr!("Nettoyer les restes"));
            let ready = allowed && item.checked && !item.chosen().is_empty();
            clean = ui.add_enabled(ready, button).clicked();
            close = ui.button(tr!("Laisser tel quel")).clicked();
            if !allowed && ui.button(tr!("Relancer en administrateur")).clicked() {
                restart(ui.ctx());
            }
        });
        let scroll = ScrollArea::vertical().auto_shrink(false);
        scroll.show(ui, |ui| item_card(ui, item, allowed, true));
        let chosen = item.chosen();
        if clean && !self.warned {
            let open = open_programs(&chosen);
            if !open.is_empty() {
                self.warned = true;
                clean = false;
                self.message = Some(tr!(
                    "Encore ouvert : {}. Fermez-le, puis cliquez à nouveau sur « Nettoyer les \
                     restes ».",
                    open.join(", ")
                ));
            }
        }
        if clean {
            self.message = None;
            let ctx = ui.ctx().clone();
            self.job = Some(Job::Clean(ui::spawn(&ctx, move |progress| {
                leftovers::remove(vec![chosen], progress)
            })));
        }
        if clean || close {
            self.rest = None;
        }
    }

    fn list(&mut self, ui: &mut Ui) {
        // Sur deux lignes si la fenêtre est étroite.
        ui.horizontal_wrapped(|ui| {
            let search = icon(icon::SEARCH, 16.0).color(color::muted());
            ui.add_sized(vec2(20.0, 34.0), egui::Label::new(search));
            let field = TextEdit::singleline(&mut self.search)
                .hint_text(tr!("Rechercher un logiciel"))
                .margin(vec2(10.0, 7.0));
            ui.add_sized(vec2(280.0, 34.0), field);
            ui.add_space(8.0);
            ui.label(muted(tr!("Trier par")));
            ui.selectable_value(&mut self.sort, Sort::Name, tr!("Nom"));
            ui.selectable_value(&mut self.sort, Sort::Size, tr!("Taille"));
            ui.add_space(8.0);
            let idle = self.job.is_none();
            let again = Button::new(tr!("Rechercher à nouveau"));
            if ui.add_enabled(idle, again).clicked() {
                self.message = None;
                self.stuck = None;
                self.refresh(ui.ctx());
            }
        });
        ui.add_space(8.0);

        let all = self.entries.as_deref().unwrap_or_default();
        let wanted = self.search.trim().to_lowercase();
        let matches = |entry: &&Entry| {
            let s = &entry.software;
            s.name.to_lowercase().contains(&wanted) || s.publisher.to_lowercase().contains(&wanted)
        };
        let mut shown: Vec<&Entry> = all
            .iter()
            .filter(|e| self.advanced || !e.software.component)
            .filter(matches)
            .collect();
        if self.sort == Sort::Size {
            shown.sort_by_key(|e| std::cmp::Reverse(e.software.size));
        }
        let hidden = all.iter().filter(|e| e.software.component).count();
        let mut info = count_of(shown.len() as u64, "logiciel");
        if !self.advanced && hidden > 0 {
            info += &tr!(" · non affiché : {}", count_of(hidden as u64, "composant"));
        }
        let label = ui.label(muted(info).small());
        if !self.advanced && hidden > 0 {
            label.on_hover_text(tr!(
                "Ils servent à d'autres logiciels. Le mode avancé, dans les options, les montre."
            ));
        }

        let mut chosen = None;
        let scroll = ScrollArea::vertical().auto_shrink(false);
        scroll.show_rows(ui, ROW, shown.len(), |ui, range| {
            for entry in &shown[range] {
                if software_row(ui, entry, self.admin) {
                    chosen = Some(entry.software.clone());
                }
            }
        });
        if let Some(software) = chosen {
            if software.needs_admin() && !self.admin {
                if ui::is_working(ui.ctx()) {
                    self.message = Some(
                        tr!("Un travail est en cours sur une autre page. Attendez qu'il finisse.")
                            .into(),
                    );
                } else if winapi::restart_to_uninstall(&software.id()) {
                    ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                }
            } else {
                self.confirming = Some(software);
                self.forced = false;
            }
        }

        if let Some(software) = &self.confirming {
            let mut body = match &software.removal {
                Removal::Command(..) if self.forced => tr!(
                    "À n'utiliser que si son désinstalleur ne marche pas : lui seul connaît tous \
                     ses composants.\n\nJe cherche moi-même ses fichiers et ses traces, et je \
                     vous les montre avant de retirer quoi que ce soit."
                )
                .to_owned(),
                Removal::Command(..) => {
                    tr!("1. Le désinstalleur du logiciel s'ouvre : suivez ses \
                     étapes.\n2. Je cherche ensuite ce qu'il a oublié, et je vous le montre \
                     avant de retirer quoi que ce soit.")
                    .to_owned()
                }
                Removal::Package { from_store } => {
                    let mut text = tr!(
                        "Windows retire l'application et tout ce qu'elle garde pour elle : \
                         réglages, parties sauvegardées, notes… Ces données n'iront pas à la \
                         Corbeille."
                    )
                    .to_owned();
                    if *from_store {
                        text += tr!(
                            "\n\nVous pourrez réinstaller l'application depuis le Microsoft Store, \
                             mais sans ces données, sauf si elle les garde aussi en ligne."
                        );
                    }
                    text
                }
                Removal::Missing(_) => tr!("Son désinstalleur a disparu. Je cherche moi-même ses \
                     fichiers et ses traces, et je vous les montre avant de retirer quoi que ce \
                     soit.")
                .to_owned(),
            };
            if software.component {
                body += tr!(
                    "\n\nAttention : d'autres logiciels, ou votre matériel, peuvent en avoir \
                         besoin pour fonctionner."
                );
            }
            let title = if self.forced {
                tr!("Retirer {} sans son désinstalleur ?", software.name)
            } else {
                tr!("Désinstaller {} ?", software.name)
            };
            let ctx = ui.ctx().clone();
            // Les données d'une application du Store ne passent pas par la Corbeille.
            let effect = match software.removal {
                Removal::Package { .. } => ui::Effect::Forever,
                _ => ui::Effect::CanUndo,
            };
            let answer = ui::confirm(&ctx, &title, &body, tr!("Continuer"), effect);
            if let Some(accepted) = answer {
                let software = self.confirming.take();
                if let Some(software) = software.filter(|_| accepted) {
                    self.start(&ctx, software);
                }
            }
        }
    }

    #[cfg(test)]
    pub fn set_software(&mut self, list: Vec<Software>) {
        let entries = list.into_iter().map(|software| Entry {
            software,
            picture: None,
        });
        self.entries = Some(entries.collect());
    }

    #[cfg(test)]
    pub fn set_rest(&mut self, left: leftovers::Leftover) {
        self.rest = Some(Item::to_clean(left));
    }

    #[cfg(test)]
    pub fn set_stuck(&mut self, software: Software) {
        self.stuck = Some(software);
    }

    #[cfg(test)]
    pub fn chosen_for_test(&self) -> leftovers::Leftover {
        self.rest.as_ref().unwrap().chosen()
    }
}

/// Image d'une application du Store. Beaucoup sont blanches sur fond transparent : sans
/// fond, elles seraient invisibles dans le thème clair.
fn app_logo(file: &Path) -> Option<Picture> {
    let image = eframe::icon_data::from_png_bytes(&std::fs::read(file).ok()?).ok()?;
    if image.width != image.height {
        return None;
    }
    let mut rgba = image.rgba;
    let pixels = rgba.as_chunks_mut::<4>().0;
    let white = |p: &[u8; 4]| p[..3].iter().all(|&c| c > 230);
    let drawn = pixels.iter().filter(|p| p[3] > 40);
    if drawn.clone().all(white) && pixels.iter().any(|p| p[3] <= 40) {
        let back = color::hero_left();
        for pixel in pixels {
            let share = f32::from(pixel[3]) / 255.0;
            let front = egui::Color32::from_rgb(pixel[0], pixel[1], pixel[2]);
            *pixel = color::mix(back, front, share).to_array();
        }
    }
    Some(Picture {
        side: image.width as usize,
        rgba,
    })
}

/// Programmes ouverts depuis les dossiers à retirer.
fn open_programs(left: &leftovers::Leftover) -> Vec<String> {
    let program = left.program.iter().map(|(path, _)| path);
    let folders = program.chain(left.related.iter().map(|r| &r.path));
    folders.flat_map(|f| winapi::running_in(f)).collect()
}

fn restart(ctx: &Context) {
    if !ui::is_working(ctx) && winapi::restart_as_admin() {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn waiting_card(ui: &mut Ui, software: &Software, task: &Task<Outcome>) {
    let name = &software.name;
    if let Removal::Package { .. } = software.removal {
        ui::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui::spinner(ui);
                let text = tr!("Désinstallation de {}…", name);
                ui.label(RichText::new(text).size(17.0).family(semibold()));
            });
            ui.label(muted(tr!("Windows s'en occupe. Il n'y a rien à faire.")));
        });
        return;
    }
    if task.progress.stage() != uninstall::WAITING {
        ui::progress(ui, &task.progress);
        return;
    }
    ui::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui::spinner(ui);
            let text = tr!("Désinstallation de {}…", name);
            ui.label(RichText::new(text).size(17.0).family(semibold()));
        });
        ui.label(muted(tr!(
            "Suivez les étapes de sa fenêtre. Elle est peut-être derrière celle-ci."
        )));
        ui.add_space(6.0);
        if ui
            .button(tr!("J'ai terminé"))
            .on_hover_text(tr!(
                "À utiliser si cette page ne détecte pas la fin toute seule"
            ))
            .clicked()
        {
            task.progress.cancel();
        }
    });
}

/// Renvoie `true` si l'utilisateur veut désinstaller ce logiciel.
fn software_row(ui: &mut Ui, entry: &Entry, admin: bool) -> bool {
    let software = &entry.software;
    let size = vec2(ui.available_width(), ROW);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let fill = if response.contains_pointer() {
        color::card_hover()
    } else {
        color::card()
    };
    ui.painter().rect_filled(rect, 10, fill);

    let picture = Rect::from_center_size(rect.left_center() + vec2(34.0, 0.0), vec2(36.0, 36.0));
    match &entry.picture {
        Some(texture) => egui::Image::new(texture).paint_at(ui, picture),
        None => {
            let first = software.name.chars().find(|c| c.is_alphanumeric());
            let initial = first.unwrap_or('?').to_uppercase().to_string();
            ui.painter()
                .rect_filled(picture, 9, color::accent().gamma_multiply(0.18));
            let font = FontId::new(17.0, semibold());
            let center = picture.center();
            ui.painter().text(
                center,
                Align2::CENTER_CENTER,
                initial,
                font,
                color::accent(),
            );
        }
    }

    let mut wanted = false;
    let mut inner = rect.shrink2(vec2(14.0, 10.0));
    inner.min.x = picture.right() + 14.0;
    let layout = Layout::right_to_left(Align::Center);
    ui::place(ui, inner, layout, |ui| {
        let locked = software.needs_admin() && !admin;
        let button = ui.add(Button::new(tr!("Désinstaller")));
        wanted = button.clicked();
        if locked {
            button.on_hover_text(tr!("Relance d'abord le logiciel en administrateur"));
        }
        ui.add_space(8.0);
        if let Some(size) = software.size {
            ui.label(RichText::new(format_size(size)).family(semibold()));
        }
        if matches!(software.removal, Removal::Missing(_)) {
            ui.label(RichText::new(tr!("Désinstalleur perdu")).color(color::warning()));
        } else if software.component {
            ui.label(RichText::new(tr!("Composant")).color(color::warning()));
        }
        ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let name = RichText::new(&software.name).family(semibold());
            ui.add(egui::Label::new(name).truncate());
            let origin = match software.removal {
                Removal::Package { from_store: true } => "Microsoft Store",
                _ => "",
            };
            let parts = [
                software.publisher.as_str(),
                software.version.as_str(),
                origin,
            ];
            let parts: Vec<&str> = parts.into_iter().filter(|p| !p.is_empty()).collect();
            ui.add(egui::Label::new(muted(parts.join(" · ")).small()).truncate());
        });
    });
    wanted
}
