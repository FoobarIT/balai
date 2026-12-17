//! Page « Déplacer un dossier » : vers un autre disque, avec un lien à l'ancienne place.

use crate::engine::moving::{self, Destination, Journal, Moved, Outcome, Plan, State};
use crate::engine::places;
use crate::engine::task::{Progress, Task, take_finished};
use crate::engine::util::{count_of, format_size, open_folder};
use crate::engine::winapi;
use crate::lang;
use crate::tr;
use crate::ui::{self, color, icon, muted, semibold};
use eframe::egui::{Align, Context, Label, Layout, RichText, ScrollArea, Ui, vec2};
use std::path::{Path, PathBuf};

pub struct MovingView {
    drives: Vec<PathBuf>,
    /// `None` si Windows n'indique pas où ranger le carnet.
    pub journal: Option<Journal>,
    moved: Vec<Moved>,
    /// Gros dossiers repérés par l'analyse des disques.
    pub suggestions: Vec<(PathBuf, u64)>,
    plan: Option<Plan>,
    destination: Option<PathBuf>,
    job: Option<Job>,
    confirming: Option<Question>,
    message: Option<String>,
}

enum Job {
    Measure(Task<Option<Plan>>),
    Work(Task<Outcome>, Work),
}

#[derive(Clone)]
enum Work {
    Send {
        source: PathBuf,
        target: PathBuf,
        size: u64,
    },
    BringBack(Moved),
    Finish(Moved),
}

enum Question {
    Send,
    BringBack(Moved),
}

impl Default for MovingView {
    fn default() -> Self {
        Self {
            drives: winapi::drives(),
            journal: Journal::open(),
            moved: Vec::new(),
            suggestions: Vec::new(),
            plan: None,
            destination: None,
            job: None,
            confirming: None,
            message: None,
        }
    }
}

impl MovingView {
    pub fn refresh(&mut self) {
        self.moved = self.journal.iter().flat_map(Journal::list).collect();
    }

    #[cfg(test)]
    pub fn set_drives(&mut self, drives: Vec<PathBuf>) {
        self.drives = drives;
    }

    /// Répare un déplacement coupé par une panne. Renvoie `true` s'il y en avait un.
    pub fn repair(&mut self) -> bool {
        let repaired: Vec<_> = self.journal.iter().flat_map(Journal::repair).collect();
        if repaired.is_empty() {
            return false;
        }
        let names: Vec<String> = repaired.iter().map(|path| places::friendly(path)).collect();
        self.message = Some(tr!(
            "Un déplacement a été interrompu la dernière fois. Ce dossier est de retour à sa \
             place, au complet : {}.",
            names.join(", ")
        ));
        true
    }

    /// Mesure ce dossier, et propose où l'envoyer.
    pub fn choose(&mut self, ctx: &Context, source: PathBuf) {
        if self.job.is_some() {
            return;
        }
        self.message = None;
        self.plan = None;
        let drives = self.drives.clone();
        let journal = self.journal.clone();
        self.job = Some(Job::Measure(ui::spawn(ctx, move |progress| {
            let mut plan = moving::plan(&source, &drives, progress)?;
            let known = journal.and_then(|journal| journal.refusal(&source));
            plan.refusal = plan.refusal.or(known);
            Some(plan)
        })));
    }

    fn start(&mut self, ctx: &Context, work: Work) {
        let Some(journal) = self.journal.clone() else {
            return;
        };
        self.message = None;
        let order = work.clone();
        let run = move |progress: &Progress| match &order {
            Work::Send { source, target, .. } => journal.send(source, target, progress),
            Work::BringBack(moved) => journal.bring_back(moved, progress),
            Work::Finish(moved) => journal.finish(moved, progress),
        };
        self.job = Some(Job::Work(ui::spawn(ctx, run), work));
    }

    /// Change quelque chose sur le PC en ce moment : fermer Balai couperait ce travail.
    pub fn is_changing(&self) -> bool {
        matches!(self.job, Some(Job::Work(..)))
    }

    pub fn poll(&mut self) {
        match self.job.take() {
            Some(Job::Measure(task)) => {
                let mut slot = Some(task);
                match take_finished(&mut slot) {
                    Some(Some(plan)) => self.planned(plan),
                    Some(None) => self.crashed(),
                    None => self.job = slot.map(Job::Measure),
                }
            }
            Some(Job::Work(task, work)) => {
                let mut slot = Some(task);
                match take_finished(&mut slot) {
                    Some(Some(outcome)) => self.worked(&work, outcome),
                    Some(None) => self.crashed(),
                    None => self.job = slot.map(|task| Job::Work(task, work)),
                }
            }
            None => {}
        }
    }

    fn crashed(&mut self) {
        self.message = Some(tr!("Une erreur interne a interrompu le déplacement.").into());
        self.refresh();
    }

    fn planned(&mut self, plan: Option<Plan>) {
        let room = |plan: &Plan| {
            let possible = plan.destinations.iter();
            let possible = possible.filter(|d| d.has_room_for(plan.size));
            Some(possible.max_by_key(|d| d.free)?.root.clone())
        };
        self.destination = plan.as_ref().and_then(room);
        self.plan = plan;
    }

    fn worked(&mut self, work: &Work, outcome: Outcome) {
        self.refresh();
        self.message = match outcome {
            Outcome::Cancelled => Some(tr!("Annulé : rien n'a bougé.").into()),
            Outcome::Failed(reason) => Some(lang::text(reason).into()),
            Outcome::Done { leftover } => {
                let mut text = match work {
                    Work::Send {
                        source,
                        target,
                        size,
                    } => {
                        self.plan = None;
                        self.suggestions.retain(|(path, _)| path != source);
                        tr!(
                            "C'est fait ! « {} » est sur le {}, et {} sont libérés. Vous le \
                             retrouvez au même endroit qu'avant.",
                            name_of(source),
                            drive_name(target),
                            format_size(*size)
                        )
                    }
                    Work::BringBack(moved) => {
                        tr!("« {} » est de retour à sa place.", name_of(&moved.source))
                    }
                    Work::Finish(_) => tr!("L'ancien dossier est effacé.").to_owned(),
                };
                if let Some(folder) = leftover {
                    text += &tr!(
                        "\n\nWindows n'a pas laissé effacer une partie de l'ancien dossier, devenu \
                         inutile : {}",
                        folder.display()
                    );
                }
                Some(text)
            }
        };
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui::title(
            ui,
            tr!("Déplacer un dossier"),
            tr!("Un disque est plein ? Envoyez un gros dossier sur un autre, sans rien casser."),
        );
        match &self.job {
            Some(Job::Measure(task)) => ui::progress(ui, &task.progress),
            Some(Job::Work(task, _)) => ui::progress(ui, &task.progress),
            None => {}
        }
        if let Some(message) = &self.message {
            ui::notice(ui, color::accent(), message);
            ui.add_space(8.0);
        }
        let idle = self.job.is_none();
        let (dropped, hovering) = ui::dropped(ui);
        let mut chosen = dropped.filter(|_| idle);

        if self.plan.is_some() {
            ui.add_enabled_ui(idle, |ui| self.plan_ui(ui));
        } else if idle {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                if self.drives.len() < 2 {
                    let title = tr!("Il faut un second disque");
                    let text = tr!(
                        "Balai n'a trouvé qu'un seul disque interne sur ce PC. Les clés USB et les \
                         disques du réseau ne conviennent pas : une fois débranchés, vos logiciels \
                         ne trouveraient plus rien."
                    );
                    ui::empty_page(ui, icon::MOVE, title, text, |_| {});
                } else {
                    let picked = self.first_choice(ui, hovering);
                    chosen = chosen.take().or(picked);
                }
                self.moved_list(ui);
            });
        }
        if let Some(source) = chosen {
            self.choose(&ctx, source);
        }
        self.questions(&ctx);
    }

    /// Choix du dossier : glissé, cherché, ou parmi les plus gros.
    fn first_choice(&self, ui: &mut Ui, hovering: bool) -> Option<PathBuf> {
        let mut chosen = None;
        let title = tr!("Glissez ici le dossier à déplacer");
        let text =
            tr!("Vos logiciels le retrouveront au même endroit. Vous pourrez revenir en arrière.");
        ui::drop_zone(ui, 230.0, hovering, icon::MOVE, title, text, |ui| {
            let button = ui::primary_large(tr!("Choisir un dossier…"));
            if ui.add_sized(vec2(240.0, 42.0), button).clicked() {
                chosen = ui::pick_folder();
            }
        });
        if !self.suggestions.is_empty() {
            ui.add_space(12.0);
            ui::section(ui, tr!("Vos plus gros dossiers"));
        }
        for (path, size) in &self.suggestions {
            ui::card(ui, |ui| {
                ui::row(
                    ui,
                    |ui| {
                        if ui.button(tr!("Choisir")).clicked() {
                            chosen = Some(path.clone());
                        }
                        ui.label(RichText::new(format_size(*size)).family(semibold()));
                    },
                    |ui| folder_label(ui, path),
                );
            });
        }
        chosen
    }

    fn plan_ui(&mut self, ui: &mut Ui) {
        let Some(plan) = &self.plan else { return };
        let mut close = false;
        let mut send = false;
        let ready = plan.refusal.is_none() && self.destination.is_some();
        ui::action_bar(ui, &tr!("À déplacer : {}", format_size(plan.size)), |ui| {
            let label = tr!("Déplacer ({})", format_size(plan.size));
            send = ui.add_enabled(ready, ui::primary(&label)).clicked();
            close = ui.button(tr!("Choisir un autre dossier")).clicked();
        });
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui::card(ui, |ui| {
                let name = RichText::new(name_of(&plan.source)).size(18.0);
                ui.add(Label::new(name.family(semibold())).truncate());
                if let Some(parent) = plan.source.parent() {
                    let parent = muted(tr!("Dans : {}", places::friendly(parent)));
                    ui.add(Label::new(parent).truncate());
                }
                if let Some(reason) = plan.refusal {
                    ui.label(RichText::new(lang::text(reason)).color(color::warning()));
                } else {
                    let files = count_of(plan.files, "fichier");
                    ui.label(format!("{}, {files}", format_size(plan.size)));
                }
            });
            if plan.refusal.is_some() {
                return;
            }
            ui.add_space(8.0);
            ui::section(ui, tr!("Où l'envoyer ?"));
            if plan.destinations.is_empty() {
                ui.label(tr!("Aucun autre disque interne ne convient."));
            }
            for place in &plan.destinations {
                let selected = self.destination.as_ref() == Some(&place.root);
                if destination_card(ui, place, plan.size, selected) {
                    self.destination = Some(place.root.clone());
                }
            }
            if let Some(root) = &self.destination {
                let target = moving::target_on(root, &plan.source);
                ui.add_space(4.0);
                ui.label(muted(tr!(
                    "Il ira dans « {} ». À son ancienne place, un lien mènera vers lui.",
                    target.display()
                )));
            }
        });
        if send {
            self.confirming = Some(Question::Send);
        }
        if close {
            self.plan = None;
            self.message = None;
        }
    }

    fn moved_list(&mut self, ui: &mut Ui) {
        if self.moved.is_empty() {
            return;
        }
        ui.add_space(12.0);
        ui::section(ui, tr!("Déjà déplacés"));
        let mut finish = None;
        for moved in &self.moved {
            ui::card(ui, |ui| {
                ui::row(
                    ui,
                    |ui| match moved.state {
                        State::Working => {
                            if ui.button(tr!("Remettre à sa place")).clicked() {
                                self.confirming = Some(Question::BringBack(moved.clone()));
                            }
                            if ui.button(tr!("Ouvrir")).clicked() {
                                open_folder(&moved.source);
                            }
                        }
                        State::Unfinished => {
                            if ui.button(tr!("Finir d'effacer l'ancien")).clicked() {
                                finish = Some(moved.clone());
                            }
                        }
                        State::Missing => {
                            let text = RichText::new(tr!("Introuvable"));
                            ui.label(text.color(color::danger()));
                        }
                    },
                    |ui| folder_label(ui, &moved.source),
                );
                let detail = match moved.state {
                    State::Working => tr!("Rangé dans « {} »", moved.target.display()),
                    State::Unfinished => tr!(
                        "Le déplacement a réussi, mais l'ancien dossier prend encore de la place."
                    )
                    .to_owned(),
                    State::Missing => tr!(
                        "Il devrait être dans « {} ». Ce disque est-il bien branché ?",
                        moved.target.display()
                    ),
                };
                ui.label(muted(detail));
            });
        }
        if let Some(moved) = finish {
            self.start(&ui.ctx().clone(), Work::Finish(moved));
        }
    }

    fn questions(&mut self, ctx: &Context) {
        let (title, body, action, work) = match (&self.confirming, &self.plan) {
            (Some(Question::Send), Some(plan)) => {
                let Some(root) = &self.destination else {
                    return;
                };
                let target = moving::target_on(root, &plan.source);
                (
                    tr!("Déplacer « {} » ?", name_of(&plan.source)),
                    tr!(
                        "Fermez d'abord les logiciels qui l'utilisent. L'original n'est effacé \
                         qu'une fois la copie vérifiée, et vous pourrez le remettre à sa place.\n\n\
                         Si ce PC a plusieurs comptes, les autres pourront peut-être ouvrir ce \
                         dossier."
                    )
                    .to_owned(),
                    tr!("Déplacer"),
                    Work::Send {
                        source: plan.source.clone(),
                        target,
                        size: plan.size,
                    },
                )
            }
            (Some(Question::BringBack(moved)), _) => (
                tr!("Remettre « {} » à sa place ?", name_of(&moved.source)),
                tr!(
                    "Il reviendra sur le {}, où il reprendra de la place. Fermez d'abord les \
                     logiciels qui l'utilisent.",
                    drive_name(&moved.source)
                ),
                tr!("Remettre à sa place"),
                Work::BringBack(moved.clone()),
            ),
            _ => return,
        };
        if let Some(accepted) = ui::confirm(ctx, &title, &body, action, ui::Effect::CanUndo) {
            self.confirming = None;
            if accepted {
                self.start(ctx, work);
            }
        }
    }
}

/// Renvoie `true` si l'utilisateur choisit ce disque.
fn destination_card(ui: &mut Ui, place: &Destination, size: u64, selected: bool) -> bool {
    let enough = place.has_room_for(size);
    ui::choice_card(ui, enough, |ui| {
        ui.horizontal(|ui| {
            ui::radio(ui, selected);
            ui.add_space(4.0);
            let name = RichText::new(places::friendly(&place.root)).size(16.0);
            ui.label(name.family(semibold()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(muted(tr!("{} libres", format_size(place.free))));
                if !enough {
                    let text = RichText::new(tr!("Pas assez de place"));
                    ui.label(text.color(color::warning()));
                }
            });
        });
    })
}

fn folder_label(ui: &mut Ui, path: &Path) {
    let name = RichText::new(name_of(path)).family(semibold());
    ui.add(Label::new(name).truncate())
        .on_hover_text(path.display().to_string());
    if let Some(parent) = path.parent() {
        let parent = muted(places::friendly(parent)).small();
        ui.add(Label::new(parent).truncate());
    }
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// « disque D: », au milieu d'une phrase.
fn drive_name(path: &Path) -> String {
    let letter = path.components().next();
    let letter = letter.map(|part| part.as_os_str().to_string_lossy().into_owned());
    tr!("disque {}", letter.unwrap_or_default())
}
