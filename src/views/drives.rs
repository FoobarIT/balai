use super::Headline;
use crate::engine::drives::{self, Drive, State};
use crate::engine::task::{Task, take_finished};
use crate::engine::util::{count_of, format_count, format_size};
use crate::lang;
use crate::tr;
use crate::ui::{self, color, icon, muted, semibold};
use eframe::egui::{Align, Button, Color32, Context, Grid, Layout, RichText, ScrollArea, Ui};

#[derive(Default)]
pub struct DrivesView {
    /// `None` tant que les disques n'ont pas été interrogés.
    drives: Option<Vec<Drive>>,
    task: Option<Task<Vec<Drive>>>,
}

impl DrivesView {
    pub fn check(&mut self, ctx: &Context) {
        if self.task.is_none() {
            self.task = Some(ui::spawn(ctx, |_| drives::list()));
        }
    }

    pub fn is_checked(&self) -> bool {
        self.drives.is_some()
    }

    pub fn busy(&self) -> bool {
        self.task.is_some()
    }

    pub fn poll(&mut self) {
        if let Some(result) = take_finished(&mut self.task) {
            self.drives = Some(result.unwrap_or_default());
        }
    }

    fn count(&self, state: State) -> usize {
        let drives = self.drives.iter().flatten();
        drives.filter(|d| d.state() == state).count()
    }

    /// Phrase d'alerte, si un disque risque de faire perdre des fichiers.
    pub fn alert(&self) -> Option<String> {
        let drives = self.drives.iter().flatten();
        let bad: Vec<String> = drives
            .filter(|d| d.state() == State::Bad)
            .map(label)
            .collect();
        (!bad.is_empty()).then(|| {
            tr!(
                "Un disque risque de tomber en panne : {}. Copiez vos fichiers importants \
                 ailleurs dès maintenant.",
                bad.join(", ")
            )
        })
    }

    pub fn headline(&self) -> Option<Headline> {
        let drives = self.drives.as_ref()?;
        let (bad, watch) = (self.count(State::Bad), self.count(State::Watch));
        let unknown = self.count(State::Unknown);
        let title = if bad > 0 {
            tr!("Un disque risque de tomber en panne")
        } else if watch > 0 {
            tr!("Un disque est à surveiller")
        } else if unknown == drives.len() {
            tr!("Vos disques ne disent rien de leur santé")
        } else {
            tr!("Vos disques sont en bonne santé")
        };
        Some(Headline {
            title: title.into(),
            detail: tr!("Marque, numéro de série, température et usure de chaque disque.").into(),
            useful: bad + watch > 0 || unknown == drives.len(),
            // Une panne qui s'annonce passe avant tout le reste.
            gain: if bad > 0 { u64::MAX } else { 0 },
        })
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui::title(
            ui,
            tr!("Santé des disques"),
            tr!("Ce que chaque disque dit de lui-même, pour être prévenu avant une panne."),
        );
        ui.horizontal(|ui| {
            let button = ui.add_enabled(!self.busy(), Button::new(tr!("Vérifier à nouveau")));
            if button.clicked() {
                self.check(ui.ctx());
            }
            if self.busy() {
                ui::spinner(ui);
                ui.label(tr!("Lecture de l'état des disques…"));
            }
        });
        ui.add_space(8.0);
        let Some(drives) = &self.drives else { return };
        if drives.is_empty() {
            ui::notice(
                ui,
                color::warning(),
                tr!("Impossible de lire l'état des disques."),
            );
            return;
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (index, drive) in drives.iter().enumerate() {
                ui.push_id(index, |ui| drive_card(ui, drive));
                ui.add_space(4.0);
            }
            ui.add_space(4.0);
            ui.label(
                muted(tr!(
                    "Un disque en bonne santé peut quand même tomber en panne sans prévenir : \
                     gardez toujours une copie de vos fichiers importants."
                ))
                .small(),
            );
        });
    }

    #[cfg(test)]
    pub fn set_drives(&mut self, drives: Vec<Drive>) {
        self.drives = Some(drives);
    }
}

/// Comme « Samsung 970 EVO (C:, D:) ».
fn label(drive: &Drive) -> String {
    let name = match drive.name() {
        name if name.is_empty() => tr!("Disque sans nom").to_owned(),
        name => name,
    };
    if drive.letters.is_empty() {
        name
    } else {
        format!("{name} ({})", drive.letters.join(", "))
    }
}

fn verdict(state: State) -> (&'static str, Color32) {
    match state {
        State::Good => (tr!("En bonne santé"), color::success()),
        State::Watch => (tr!("À surveiller"), color::warning()),
        State::Bad => (tr!("À remplacer"), color::danger()),
        State::Unknown => (tr!("État inconnu"), color::muted()),
    }
}

fn drive_card(ui: &mut Ui, drive: &Drive) {
    let state = drive.state();
    let (text, tint) = verdict(state);
    ui::card(ui, |ui| {
        ui.horizontal(|ui| {
            ui::tile(ui, icon::DRIVE, tint);
            ui.add_space(6.0);
            ui.label(RichText::new(label(drive)).size(17.0).family(semibold()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(text).color(tint).family(semibold()));
            });
        });
        ui.add_space(6.0);
        let facts = drive.facts.as_ref();
        for problem in facts.map(|f| f.problems()).unwrap_or_default() {
            ui.label(RichText::new(lang::text(problem)).color(tint));
        }
        match state {
            State::Good => {}
            State::Watch => {
                ui.label(tr!(
                    "Gardez une copie de vos fichiers importants, et revenez voir de temps en \
                     temps."
                ));
            }
            State::Bad => {
                ui.label(tr!(
                    "Copiez vos fichiers importants ailleurs dès maintenant, puis faites \
                     remplacer ce disque."
                ));
            }
            State::Unknown => {
                ui.label(muted(tr!(
                    "Ce disque ne donne pas son état de santé. C'est courant pour les clés USB \
                     et les disques externes."
                )));
            }
        }
        if state != State::Good {
            ui.add_space(6.0);
        }
        ui.columns(2, |columns| {
            identity(&mut columns[0], drive);
            health(&mut columns[1], drive);
        });
    });
}

fn identity(ui: &mut Ui, drive: &Drive) {
    let unknown = || tr!("Non précisé").to_owned();
    Grid::new("identite").spacing([18.0, 6.0]).show(ui, |ui| {
        line(
            ui,
            tr!("Marque"),
            drive.brand.clone().unwrap_or_else(unknown),
        );
        let model = Some(&drive.model).filter(|m| !m.is_empty()).cloned();
        line(ui, tr!("Modèle"), model.unwrap_or_else(unknown));
        ui.label(muted(tr!("Numéro de série")));
        match &drive.serial {
            Some(serial) => {
                ui.horizontal(|ui| {
                    ui.label(serial);
                    let copy = ui.small_button(tr!("Copier"));
                    if copy
                        .on_hover_text(tr!("Utile pour faire jouer la garantie"))
                        .clicked()
                    {
                        ui.ctx().copy_text(serial.clone());
                    }
                });
            }
            None => {
                ui.label(unknown());
            }
        }
        ui.end_row();
        line(ui, tr!("Type"), lang::text(drive.kind).to_owned());
        if let Some(connection) = drive.connection {
            line(ui, tr!("Connexion"), connection.to_owned());
        }
        line(ui, tr!("Taille"), format_size(drive.size));
    });
}

fn health(ui: &mut Ui, drive: &Drive) {
    Grid::new("sante").spacing([18.0, 6.0]).show(ui, |ui| {
        if let Some(facts) = &drive.facts {
            if let Some(celsius) = facts.celsius {
                line(ui, tr!("Température"), format!("{celsius} °C"));
            }
            if let Some(worn) = facts.worn {
                ui.label(muted(tr!("Usure")));
                ui.label(format!("{worn} %")).on_hover_text(tr!(
                    "Calculée par le disque : ce qu'il a déjà écrit, comparé à ce que son \
                     fabricant a prévu"
                ));
                ui.end_row();
            }
            if let Some(hours) = facts.hours {
                line(ui, tr!("Temps allumé"), time_on(hours));
            }
            if let Some(written) = facts.written {
                line(ui, tr!("Données écrites"), format_size(written));
            }
            if facts.damaged > 0 {
                line(ui, tr!("Zones abîmées"), format_count(facts.damaged));
            }
        }
        if let Some(firmware) = &drive.firmware {
            line(ui, tr!("Micrologiciel"), firmware.clone());
        }
    });
}

fn line(ui: &mut Ui, name: &str, value: String) {
    ui.label(muted(name));
    ui.label(value);
    ui.end_row();
}

fn time_on(hours: u64) -> String {
    let count = format_count(hours);
    match hours / 24 {
        0 | 1 => tr!("{} h", count),
        days => tr!("{} h, soit {}", count, count_of(days, "jour")),
    }
}
