//! Page « Forcer une suppression » : ferme ce qui bloque un élément, puis le supprime.

use crate::engine::blocked::{self, Blocker, Deletion, Found, Kind};
use crate::engine::places;
use crate::engine::task::{Progress, Task, take_finished};
use crate::engine::util::{count_of, format_count, is_protected};
use crate::engine::winapi;
use crate::lang;
use crate::tr;
use crate::ui::{self, color, icon, muted, semibold};
use eframe::egui::{
    self, Align, Context, Layout, RichText, ScrollArea, Sense, Shape, Stroke, Ui, vec2,
};
use std::path::{Path, PathBuf};

const FILES_SHOWN: usize = 3;

#[derive(Default)]
pub struct BlockedView {
    target: Option<PathBuf>,
    /// À traiter ensuite.
    waiting: Vec<PathBuf>,
    job: Option<Task<Option<Outcome>>>,
    found: Option<Found>,
    /// Programmes à qui on a déjà demandé de se fermer.
    asked: Vec<(u32, u64)>,
    /// Programme dont l'arrêt forcé est en cours.
    forcing: Option<Blocker>,
    confirming: Option<Question>,
    /// L'utilisateur a accepté la suppression : elle reprend dès que la voie est libre.
    accepted: bool,
    message: Option<String>,
}

enum Outcome {
    Searched(Found),
    Tried(Deletion),
}

enum Question {
    Delete,
    Force(Blocker),
}

enum Request {
    Delete,
    Close(Blocker),
    Force(Blocker),
}

impl BlockedView {
    /// Propose de supprimer ces éléments, l'un après l'autre.
    pub fn open(&mut self, ctx: &Context, targets: Vec<PathBuf>) {
        // Une suppression déjà acceptée va jusqu'au bout.
        if self.accepted && self.job.is_some() {
            self.waiting.extend(targets);
            return;
        }
        self.waiting = targets;
        self.next(ctx);
    }

    /// Passe à l'élément suivant, s'il y en a un.
    fn next(&mut self, ctx: &Context) {
        self.message = None;
        self.accepted = false;
        self.asked.clear();
        self.found = None;
        self.target = None;
        if !self.waiting.is_empty() {
            self.target = Some(self.waiting.remove(0));
            self.run(ctx, |_| {});
        }
    }

    /// Fait quelque chose, puis supprime l'élément si c'est accepté et si plus rien ne
    /// le bloque. Sinon, cherche seulement ce qui le bloque.
    fn run(&mut self, ctx: &Context, first: impl FnOnce(&Progress) + Send + 'static) {
        let Some(target) = self.target.clone() else {
            return;
        };
        if let Some(previous) = &self.job {
            previous.progress.cancel();
        }
        self.message = None;
        self.confirming = None;
        let accepted = self.accepted;
        self.job = Some(ui::spawn(ctx, move |progress| {
            first(progress);
            if accepted {
                blocked::delete(&target, progress).map(Outcome::Tried)
            } else {
                blocked::find(&target, progress).map(Outcome::Searched)
            }
        }));
    }

    fn close(&mut self, ctx: &Context, programs: Vec<Blocker>) {
        let ids = programs.iter().map(|b| (b.pid, b.started));
        self.asked.extend(ids);
        self.run(ctx, move |progress| blocked::close_all(&programs, progress));
    }

    pub fn poll(&mut self, ctx: &Context) {
        let Some(result) = take_finished(&mut self.job) else {
            return;
        };
        let forced = self.forcing.take();
        match result {
            Some(Some(Outcome::Searched(found))) => self.found = Some(found),
            Some(Some(Outcome::Tried(deletion))) => self.deleted(ctx, deletion),
            Some(None) => self.accepted = false,
            None => {
                self.accepted = false;
                self.message = Some(tr!("Une erreur interne a interrompu la recherche.").into());
            }
        }
        let remaining = self.found.iter().flat_map(|f| &f.blockers);
        let same = |b: &Blocker| remaining.clone().any(|r| r.is_same(b));
        if let Some(blocker) = forced.filter(same) {
            self.message = Some(tr!(
                "Windows n'a pas laissé arrêter « {} ». Il faut peut-être des droits \
                 d'administrateur.",
                blocker.name
            ));
        }
    }

    fn deleted(&mut self, ctx: &Context, deletion: Deletion) {
        let restart = tr!(
            "Windows refuse toujours. Redémarrez le PC, puis réessayez ici avant d'ouvrir autre \
             chose."
        );
        match deletion {
            Deletion::Done => {
                let target = self.target.take().unwrap_or_default();
                let name = name_of(&target);
                self.next(ctx);
                self.message = Some(if is_recoverable(&target) {
                    tr!("C'est fait ! « {} » est dans la Corbeille.", name)
                } else {
                    tr!("C'est fait ! « {} » est supprimé.", name)
                });
            }
            Deletion::Blocked(found) => {
                let can_act = |b: &Blocker| b.can_close() || b.can_force();
                let message = if found.blockers.iter().any(can_act) {
                    tr!(
                        "Pas encore supprimé : il reste un logiciel ouvert. Fermez-le, ou forcez \
                         son arrêt ci-dessous."
                    )
                } else {
                    restart
                };
                self.message = found.refusal.is_none().then(|| message.into());
                self.found = Some(found);
            }
            Deletion::Refused(found) => {
                self.found = Some(found);
                self.accepted = false;
                self.message = Some(restart.into());
            }
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui::title(
            ui,
            tr!("Forcer une suppression"),
            tr!(
                "Windows refuse de supprimer un fichier ou un dossier ? Balai ferme ce qui le \
                 bloque, puis le supprime."
            ),
        );
        if let Some(target) = self.source_bar(ui) {
            self.open(&ctx, vec![target]);
        }
        if let Some(task) = &self.job {
            ui::progress(ui, &task.progress);
        }
        // Sans élément choisi, le message est déjà au-dessus de la zone où glisser.
        if let Some(message) = self.message.as_ref().filter(|_| self.target.is_some()) {
            ui::notice(ui, color::accent(), message);
        }
        if !self.waiting.is_empty() && self.job.is_none() {
            ui.horizontal(|ui| {
                let count = count_of(self.waiting.len() as u64, "autre");
                ui.label(muted(tr!("À traiter ensuite : {}", count)));
                if ui.button(tr!("Passer au suivant")).clicked() {
                    self.next(&ctx);
                }
            });
        }
        let (Some(target), Some(found)) = (&self.target, &self.found) else {
            return;
        };

        let idle = self.job.is_none();
        let mut request = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if target_card(ui, target, found, idle) {
                request = Some(Request::Delete);
            }
            if !found.blockers.is_empty() {
                ui.add_space(8.0);
                let count = count_of(found.blockers.len() as u64, "logiciel");
                ui::section(ui, &tr!("Utilisé par : {}", count));
            }
            for blocker in &found.blockers {
                let asked = self.asked.contains(&(blocker.pid, blocker.started));
                if let Some(asked_for) = blocker_card(ui, blocker, target, asked, idle) {
                    request = Some(asked_for);
                }
            }
            let hidden = found.blockers.iter().any(|b| b.kind == Kind::Unknown);
            if (hidden || found.denied > 0) && !winapi::is_admin() {
                ui.add_space(6.0);
                let restart = egui::Button::new(tr!("Relancer en administrateur"));
                if ui.add_enabled(idle, restart).clicked() && winapi::restart_to_unblock(target) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        });

        match request {
            Some(Request::Delete) => self.confirming = Some(Question::Delete),
            Some(Request::Close(blocker)) => self.close(&ctx, vec![blocker]),
            Some(Request::Force(blocker)) => self.confirming = Some(Question::Force(blocker)),
            None => {}
        }
        match &self.confirming {
            Some(Question::Delete) => self.confirm_deletion(&ctx),
            Some(Question::Force(blocker)) => {
                let blocker = blocker.clone();
                self.confirm_force(&ctx, blocker);
            }
            None => {}
        }
    }

    fn confirm_deletion(&mut self, ctx: &Context) {
        let (Some(target), Some(found)) = (&self.target, &self.found) else {
            return;
        };
        let to_close: Vec<Blocker> = found
            .blockers
            .iter()
            .filter(|b| b.can_close())
            .cloned()
            .collect();
        let recoverable = is_recoverable(target);
        let mut body = if recoverable {
            tr!(
                "« {} » ira dans la Corbeille de Windows : vous pourrez le récupérer en cas d'erreur.",
                name_of(target)
            )
        } else {
            tr!(
                "« {} » n'est pas sur un disque interne : il peut être supprimé définitivement, \
                 sans passer par la Corbeille.",
                name_of(target)
            )
        };
        if !to_close.is_empty() {
            let mut names: Vec<&str> = to_close.iter().map(|b| b.name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            body += &tr!(
                "\n\nAvant, Balai demandera à ces logiciels de se fermer : {}. Enregistrez votre \
                 travail.",
                names.join(", ")
            );
        }
        if is_protected(target) {
            body += tr!(
                "\n\nSi ce logiciel est encore installé, passez plutôt par la page Désinstaller."
            );
        }
        let title = tr!("Supprimer « {} » ?", name_of(target));
        let action = if recoverable {
            tr!("Mettre à la Corbeille")
        } else {
            tr!("Supprimer")
        };
        match ui::confirm(ctx, &title, &body, action, effect_on(target)) {
            Some(true) => {
                self.confirming = None;
                self.accepted = true;
                self.close(ctx, to_close);
            }
            Some(false) => self.confirming = None,
            None => {}
        }
    }

    fn confirm_force(&mut self, ctx: &Context, blocker: Blocker) {
        let mut body = tr!(
            "« {} » sera arrêté tout de suite. Tout ce qui n'y est pas enregistré sera perdu.",
            blocker.name
        );
        if self.accepted {
            body += tr!("\n\nLa suppression reprendra ensuite.");
        }
        let (title, action) = (tr!("Forcer l'arrêt ?"), tr!("Forcer l'arrêt"));
        match ui::confirm(ctx, title, &body, action, ui::Effect::Forever) {
            Some(true) => {
                self.forcing = Some(blocker.clone());
                self.run(ctx, move |_| blocker.force());
            }
            Some(false) => self.confirming = None,
            None => {}
        }
    }

    /// Choix de l'endroit. Renvoie celui que l'utilisateur vient de désigner.
    fn source_bar(&mut self, ui: &mut Ui) -> Option<PathBuf> {
        let mut chosen = None;
        let mut again = false;
        let idle = self.job.is_none();
        if self.target.is_some() {
            ui.add_enabled_ui(idle, |ui| {
                ui.horizontal(|ui| {
                    again = ui.button(tr!("Vérifier à nouveau")).clicked();
                    if ui.button(tr!("Choisir un fichier…")).clicked() {
                        chosen = ui::pick_file();
                    }
                    if ui.button(tr!("Choisir un dossier…")).clicked() {
                        chosen = ui::pick_folder();
                    }
                });
            });
        }
        if again {
            self.accepted = false;
            self.run(&ui.ctx().clone(), |_| {});
        }
        let (dropped, hovering) = ui.input(|input| {
            let mut files = input.raw.dropped_files.iter();
            (
                files.next().map(|f| f.path().to_path_buf()),
                !input.raw.hovered_files.is_empty(),
            )
        });
        if self.target.is_none() && idle {
            if let Some(message) = &self.message {
                ui::notice(ui, color::accent(), message);
                ui.add_space(8.0);
            }
            chosen = drop_zone(ui, hovering);
        } else if hovering {
            ui::notice(ui, color::accent(), tr!("Lâchez-le ici."));
        }
        ui.add_space(8.0);
        chosen.or(dropped.filter(|_| idle))
    }
}

fn effect_on(target: &Path) -> ui::Effect {
    if is_recoverable(target) {
        ui::Effect::CanUndo
    } else {
        ui::Effect::Forever
    }
}

/// Une clé USB ou un disque réseau n'ont pas toujours de Corbeille.
fn is_recoverable(path: &Path) -> bool {
    path.ancestors().last().is_some_and(winapi::is_fixed_drive)
}

/// Grande zone où lâcher l'élément à supprimer, ou le choisir.
fn drop_zone(ui: &mut Ui, hovering: bool) -> Option<PathBuf> {
    let size = vec2(ui.available_width(), 300.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let (fill, tint) = if hovering {
        (color::card_hover(), color::accent())
    } else {
        (color::card(), color::muted())
    };
    ui.painter().rect_filled(rect, 12, fill);
    // Windows interdit de glisser un fichier vers un logiciel administrateur.
    let can_drop = !winapi::is_admin();
    if can_drop {
        let edge = rect.shrink(1.0);
        let corners = [
            edge.left_top(),
            edge.right_top(),
            edge.right_bottom(),
            edge.left_bottom(),
            edge.left_top(),
        ];
        let dashes = Shape::dashed_line(&corners, Stroke::new(1.5, tint), 8.0, 6.0);
        ui.painter().extend(dashes);
    }
    let mut chosen = None;
    let layout = Layout::top_down(Align::Center);
    ui::place(ui, rect.shrink(24.0), layout, |ui| {
        ui.add_space(16.0);
        ui.label(ui::icon(icon::LOCKED, 40.0).color(color::accent()));
        ui.add_space(8.0);
        let title = if hovering {
            tr!("Lâchez-le ici.")
        } else if can_drop {
            tr!("Glissez ici ce que Windows refuse de supprimer")
        } else {
            tr!("Choisissez ce que Windows refuse de supprimer")
        };
        ui.label(RichText::new(title).size(20.0).family(semibold()));
        ui.label(muted(tr!(
            "Un fichier ou un dossier. Rien n'est supprimé sans votre accord."
        )));
        ui.add_space(14.0);
        let button = ui::primary_large(tr!("Choisir un fichier…"));
        if ui.add_sized(vec2(240.0, 42.0), button).clicked() {
            chosen = ui::pick_file();
        }
        let button = egui::Button::new(tr!("Choisir un dossier…"));
        if ui.add_sized(vec2(240.0, 38.0), button).clicked() {
            chosen = ui::pick_folder();
        }
    });
    chosen
}

fn name_of(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => places::friendly(path),
    }
}

/// Renvoie `true` si l'utilisateur veut supprimer l'élément.
fn target_card(ui: &mut Ui, target: &Path, found: &Found, idle: bool) -> bool {
    let mut delete = false;
    if found.missing {
        ui::notice(
            ui,
            color::accent(),
            tr!("Cet élément n'existe plus, ou Windows en refuse l'accès."),
        );
        return false;
    }
    ui::card(ui, |ui| {
        ui::row(
            ui,
            |ui| {
                let button = ui::by_effect(tr!("Supprimer"), effect_on(target));
                if found.refusal.is_none() && ui.add_enabled(idle, button).clicked() {
                    delete = true;
                }
            },
            |ui| {
                let name = RichText::new(name_of(target)).size(18.0).family(semibold());
                ui.add(egui::Label::new(name).truncate())
                    .on_hover_text(target.display().to_string());
            },
        );
        if let Some(parent) = target.parent() {
            let parent = muted(tr!("Dans : {}", places::friendly(parent)));
            ui.add(egui::Label::new(parent).truncate());
        }
        if let Some(reason) = found.refusal {
            ui.label(RichText::new(lang::text(reason)).color(color::warning()));
        } else if found.blockers.is_empty() {
            let text = tr!("Plus rien ne l'utilise : vous pouvez le supprimer.");
            ui.label(RichText::new(text).color(color::success()));
        }
        if found.denied > 0 {
            ui.label(tr!(
                "Votre compte n'a pas le droit de modifier une partie du contenu ({}) : Windows \
                 peut demander l'accord d'un administrateur.",
                format_count(found.denied)
            ));
        }
        if found.quick && found.blockers.is_empty() {
            ui.label(muted(tr!(
                "Ce dossier contient beaucoup de fichiers : la vérification a été rapide."
            )));
        }
    });
    delete
}

fn blocker_card(
    ui: &mut Ui,
    blocker: &Blocker,
    target: &Path,
    asked: bool,
    idle: bool,
) -> Option<Request> {
    let mut request = None;
    ui::card(ui, |ui| {
        ui::row(
            ui,
            |ui| {
                // Forcer ne vient qu'en dernier recours.
                let force = blocker.can_force() && (asked || !blocker.can_close());
                let label = tr!("Forcer l'arrêt");
                if force && ui.add_enabled(idle, ui::danger(label)).clicked() {
                    request = Some(Request::Force(blocker.clone()));
                }
                let label = if blocker.kind == Kind::Explorer {
                    tr!("Fermer ses fenêtres")
                } else {
                    tr!("Fermer")
                };
                let close = ui::primary(label);
                if blocker.can_close() && ui.add_enabled(idle, close).clicked() {
                    request = Some(Request::Close(blocker.clone()));
                }
            },
            |ui| {
                ui.label(ui::icon(icon::LOCKED, 16.0).color(color::accent()));
                let name = RichText::new(&blocker.name).size(17.0).family(semibold());
                ui.add(egui::Label::new(name).truncate());
            },
        );
        let note = match blocker.kind {
            Kind::App if asked && blocker.has_window => Some(tr!(
                "Toujours ouvert : il attend peut-être votre réponse, par exemple pour enregistrer."
            )),
            Kind::App if !blocker.has_window => Some(tr!(
                "Il travaille sans fenêtre. Regardez s'il a une icône près de l'horloge."
            )),
            Kind::App => None,
            Kind::Explorer => Some(tr!("C'est lui qui affiche vos dossiers.")),
            Kind::Windows => Some(tr!(
                "Il fait partie de Windows : Balai ne l'arrête pas de force. Si besoin, \
                 redémarrez le PC."
            )),
            Kind::Unknown => Some(tr!(
                "Il faut des droits d'administrateur pour en savoir plus."
            )),
            Kind::Ourselves => Some(tr!(
                "C'est ce logiciel. Attendez la fin de la recherche en cours, puis vérifiez à \
                 nouveau."
            )),
        };
        if let Some(note) = note {
            ui.label(muted(note));
        }
        for file in blocker.files.iter().take(FILES_SHOWN) {
            let name = match file.strip_prefix(target) {
                Ok(rest) if !rest.as_os_str().is_empty() => rest.display().to_string(),
                _ => places::friendly(file),
            };
            ui.add(egui::Label::new(tr!("Utilise : {}", name)).truncate())
                .on_hover_text(file.display().to_string());
        }
        if let Some(more) = blocker.files.len().checked_sub(FILES_SHOWN + 1) {
            let more = count_of(more as u64 + 1, "autre");
            ui.label(muted(tr!("et {}", more)));
        }
    });
    request
}
