use super::Headline;
use crate::engine::cleaner::{self, Category, Tally};
use crate::engine::task::{Poll, Task};
use crate::engine::util::{count_of, format_size, open_browsers};
use crate::engine::winapi;
use crate::lang;
use crate::msg;
use crate::tr;
use crate::ui::{self, color, muted};
use eframe::egui::{Align, Context, Layout, RichText, ScrollArea, Ui, ViewportCommand};
use std::path::PathBuf;
use std::sync::Arc;

pub struct CleanView {
    categories: Arc<Vec<Category>>,
    checked: Vec<bool>,
    drives: Arc<Vec<PathBuf>>,
    /// Disques que l'utilisateur veut nettoyer.
    drive_on: Vec<bool>,
    /// Dernière mesure, par catégorie puis par disque ; vide s'il n'y en a pas.
    measured: Vec<Vec<Tally>>,
    job: Option<Job>,
    /// Navigateurs ouverts au moment de demander confirmation.
    confirming: Option<Vec<&'static str>>,
    message: Option<String>,
    /// Octets libérés depuis l'ouverture du logiciel.
    freed: u64,
    admin: bool,
    advanced: bool,
}

enum Job {
    Measure(Task<Vec<Vec<Tally>>>),
    Clean(Task<Tally>),
}

impl Default for CleanView {
    fn default() -> Self {
        let drives = winapi::drives();
        let categories = cleaner::categories(&drives);
        Self {
            checked: categories.iter().map(|c| c.default_on).collect(),
            categories: Arc::new(categories),
            drive_on: vec![true; drives.len()],
            drives: Arc::new(drives),
            measured: Vec::new(),
            job: None,
            confirming: None,
            message: None,
            freed: 0,
            admin: winapi::is_admin(),
            advanced: false,
        }
    }
}

impl CleanView {
    pub fn set_advanced(&mut self, advanced: bool) {
        self.advanced = advanced;
    }

    /// Change quelque chose sur le PC en ce moment : fermer Balai couperait ce travail.
    pub fn is_changing(&self) -> bool {
        matches!(self.job, Some(Job::Clean(_)))
    }

    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn freed(&self) -> u64 {
        self.freed
    }

    #[cfg(test)]
    pub fn set_freed(&mut self, bytes: u64) {
        self.freed = bytes;
    }

    #[cfg(test)]
    pub fn ticked_for_test(&self, index: usize) -> bool {
        self.checked[index]
    }

    pub fn is_measured(&self) -> bool {
        !self.measured.is_empty()
    }

    /// Arrête la recherche, mais jamais un nettoyage déjà accepté.
    pub fn cancel_search(&self) {
        if let Some(Job::Measure(task)) = &self.job {
            task.progress.cancel();
        }
    }

    pub fn headline(&self) -> Option<Headline> {
        if !self.is_measured() {
            return None;
        }
        let total = self.chosen_total();
        let useful = total.files > 0;
        Some(Headline {
            title: if useful {
                tr!("{} de fichiers inutiles", format_size(total.bytes))
            } else {
                tr!("Aucun fichier inutile").into()
            },
            detail: tr!("Des restes laissés par Windows et vos logiciels.").into(),
            useful,
            gain: total.bytes,
        })
    }

    pub fn measure(&mut self, ctx: &Context) {
        if self.job.is_some() {
            return;
        }
        let (categories, drives) = (self.categories.clone(), self.drives.clone());
        self.job = Some(Job::Measure(ui::spawn(ctx, move |progress| {
            progress.begin_stage(msg!("Recherche des fichiers inutiles"), 0);
            let by_drive = |c: &Category| drives.iter().map(|d| c.measure(d, progress)).collect();
            categories.iter().map(by_drive).collect()
        })));
    }

    fn clean(&mut self, ctx: &Context) {
        let categories = self.categories.clone();
        let chosen = self.chosen();
        let drives = self.drives.iter().zip(&self.drive_on);
        let drives: Vec<PathBuf> = drives
            .filter(|(_, on)| **on)
            .map(|(d, _)| d.clone())
            .collect();
        self.message = None;
        self.job = Some(Job::Clean(ui::spawn(ctx, move |progress| {
            progress.begin_stage(msg!("Nettoyage"), 0);
            let mut total = Tally::default();
            for index in chosen {
                for drive in &drives {
                    if !progress.cancelled() {
                        total.add(categories[index].clean(drive, progress));
                    }
                }
            }
            total
        })));
    }

    pub fn poll(&mut self, ctx: &Context) {
        match &self.job {
            Some(Job::Measure(task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(tallies) => {
                    // Une mesure interrompue serait trompeuse.
                    if !task.progress.cancelled() {
                        self.measured = tallies;
                    }
                    self.job = None;
                }
                Poll::Crashed => self.fail(),
            },
            Some(Job::Clean(task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(total) => {
                    self.freed += total.bytes;
                    self.message = Some(summary(total));
                    self.job = None;
                    self.measure(ctx);
                }
                Poll::Crashed => self.fail(),
            },
            None => {}
        }
    }

    fn fail(&mut self) {
        self.job = None;
        self.message = Some(tr!("Une erreur interne a interrompu l'opération.").into());
    }

    fn allowed(&self, index: usize) -> bool {
        self.admin || !self.categories[index].needs_admin
    }

    /// Une catégorie masquée n'est jamais nettoyée, même si elle est restée cochée.
    fn visible(&self, index: usize) -> bool {
        self.advanced || !self.categories[index].advanced
    }

    fn chosen(&self) -> Vec<usize> {
        (0..self.categories.len())
            .filter(|&i| self.checked[i] && self.visible(i) && self.allowed(i))
            .collect()
    }

    /// Mesure d'une catégorie sur les disques choisis.
    fn tally(&self, index: usize) -> Option<Tally> {
        let mut total = Tally::default();
        let tallies = self.measured.get(index)?.iter().zip(&self.drive_on);
        tallies
            .filter(|(_, on)| **on)
            .for_each(|(t, _)| total.add(*t));
        Some(total)
    }

    fn chosen_total(&self) -> Tally {
        let mut total = Tally::default();
        for index in self.chosen() {
            total.add(self.tally(index).unwrap_or_default());
        }
        total
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui::title(
            ui,
            tr!("Nettoyer"),
            tr!("Des fichiers dont Windows et vos logiciels n'ont plus besoin."),
        );

        let idle = self.job.is_none();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(idle, eframe::egui::Button::new(tr!("Rechercher à nouveau")))
                .clicked()
            {
                self.message = None;
                self.measure(&ctx);
            }
            if self.advanced && !self.admin {
                let response = ui
                    .add_enabled(
                        idle && !ui::is_working(&ctx),
                        eframe::egui::Button::new(tr!("Relancer en administrateur")),
                    )
                    .on_hover_text(tr!(
                        "Nécessaire pour les catégories réservées à l'administrateur"
                    ));
                if response.clicked() && winapi::restart_as_admin() {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        });
        ui.add_space(8.0);
        if self.drives.len() > 1 {
            ui.horizontal(|ui| {
                ui.label(muted(tr!("Disques à nettoyer")));
                for (drive, on) in self.drives.iter().zip(&mut self.drive_on) {
                    ui.add_enabled_ui(idle, |ui| ui::checkbox(ui, on, letter(drive)));
                    ui.add_space(6.0);
                }
            });
            ui.add_space(4.0);
        }

        match &self.job {
            Some(Job::Measure(task)) => ui::progress(ui, &task.progress),
            Some(Job::Clean(task)) => ui::progress(ui, &task.progress),
            None => {}
        }
        if let Some(message) = &self.message {
            ui::notice(ui, color::accent(), message);
        }

        let total = self.chosen_total();
        let mut asked = false;
        let summary = if !self.is_measured() {
            String::new()
        } else if total.files == 0 && !self.chosen().is_empty() {
            tr!("Rien à enlever pour l'instant").to_owned()
        } else {
            ui::chosen(total.files, "fichier")
        };
        ui::action_bar(ui, &summary, |ui| {
            let label = tr!("Nettoyer ({})", format_size(total.bytes));
            let ready = idle && total.files > 0;
            asked = ui.add_enabled(ready, ui::danger(&label)).clicked();
        });
        if asked {
            let browsers = |&i: &usize| self.categories[i].concerns_browsers();
            let concerned = self.chosen().iter().any(browsers);
            self.confirming = Some(if concerned {
                open_browsers()
            } else {
                Vec::new()
            });
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let shown = (0..self.categories.len()).filter(|&i| self.visible(i));
            let mut shown: Vec<usize> = shown.collect();
            if idle && self.is_measured() {
                // Ce qui n'a rien à enlever passe à la fin, sans changer l'ordre du reste.
                shown.sort_by_key(|&i| self.tally(i).is_some_and(|t| t.files == 0));
            }
            for index in shown {
                self.category(ui, index, idle);
            }
        });

        if let Some(browsers) = &self.confirming {
            let mut body = tr!(
                "{} vont être effacés pour de bon. Vos documents, vos photos et vos mots de passe ne sont pas concernés.",
                format_size(total.bytes)
            );
            let bin = |&index: &usize| self.categories[index].empties_recycle_bin();
            if self.chosen().iter().any(bin) {
                body += tr!(
                    "\n\nLa Corbeille sera aussi vidée : ce que vous y avez mis ne pourra plus être récupéré."
                );
            }
            if !browsers.is_empty() {
                body += &tr!(
                    "\n\nEncore ouvert : {}. Enregistrez votre travail et fermez-le d'abord, sinon une partie des fichiers restera en place.",
                    browsers.join(", ")
                );
            }
            let (title, action) = (tr!("Nettoyer maintenant ?"), tr!("Nettoyer"));
            let answer = ui::confirm(&ctx, title, &body, action, ui::Effect::Forever);
            if let Some(accepted) = answer {
                self.confirming = None;
                if accepted {
                    self.clean(&ctx);
                }
            }
        }
    }

    fn category(&mut self, ui: &mut Ui, index: usize, idle: bool) {
        let allowed = self.allowed(index);
        let tally = self.tally(index);
        // Répartition par disque, pour montrer d'où vient le total.
        let parts = self.measured.get(index).into_iter().flatten();
        let parts = parts.zip(&self.drive_on).zip(self.drives.iter());
        let parts: Vec<String> = parts
            .filter(|((tally, on), _)| **on && tally.files > 0)
            .map(|((tally, _), drive)| format!("{} {}", letter(drive), format_size(tally.bytes)))
            .collect();
        let category = &self.categories[index];
        let checked = &mut self.checked[index];
        let clicked = ui::choice_card(ui, allowed && idle, |ui| {
            ui.horizontal(|ui| {
                ui.add_enabled_ui(allowed && idle, |ui| {
                    let mut shown = *checked && allowed;
                    if ui::checkbox(ui, &mut shown, "").changed() {
                        *checked = shown;
                    }
                });
                ui.vertical(|ui| {
                    // Garde la place du total, à droite.
                    ui.set_max_width(ui.available_width() - 200.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(lang::text(category.name)).family(ui::semibold()));
                        if !allowed {
                            ui.label(
                                RichText::new(tr!("administrateur"))
                                    .small()
                                    .color(color::warning()),
                            );
                        }
                    });
                    ui.label(muted(lang::text(category.description)).small());
                    if self.drives.len() > 1 && !parts.is_empty() {
                        let parts = RichText::new(parts.join("   ·   ")).color(color::accent());
                        ui.label(parts.small());
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| match tally {
                    Some(tally) if tally.files > 0 => {
                        ui.label(
                            RichText::new(format_size(tally.bytes))
                                .size(16.0)
                                .family(ui::semibold()),
                        );
                        ui.label(muted(count_of(tally.files, "fichier")));
                    }
                    Some(_) => {
                        ui.label(muted(tr!("rien à enlever")));
                    }
                    None => {
                        ui.label(muted("—"));
                    }
                });
            });
        });
        if clicked {
            self.checked[index] = !self.checked[index];
        }
    }
}

/// « D: »
fn letter(drive: &std::path::Path) -> String {
    drive
        .display()
        .to_string()
        .trim_end_matches('\\')
        .to_owned()
}

fn summary(total: Tally) -> String {
    let mut text = tr!("C'est fait ! {} libérés.", format_size(total.bytes));
    if total.skipped > 0 {
        text += &tr!(
            " {} en cours d'utilisation : laissés en place, sans gravité.",
            count_of(total.skipped, "fichier")
        );
    }
    text
}
