use super::Headline;
use crate::engine::startup::{self, Entry};
use crate::engine::util::count_of;
use crate::engine::winapi;
use crate::lang;
use crate::tr;
use crate::ui::{self, color, muted};
use eframe::egui::{Align, Layout, RichText, ScrollArea, Ui, ViewportCommand};

pub struct StartupView {
    /// `None` tant que la liste n'a pas été lue.
    entries: Option<Vec<Entry>>,
    admin: bool,
    message: Option<String>,
}

impl Default for StartupView {
    fn default() -> Self {
        Self {
            entries: None,
            admin: winapi::is_admin(),
            message: None,
        }
    }
}

impl StartupView {
    pub fn refresh(&mut self) {
        self.entries = Some(startup::list());
        self.message = None;
    }

    fn active(&self) -> usize {
        self.entries
            .iter()
            .flatten()
            .filter(|e| e.is_active())
            .count()
    }

    pub fn headline(&self) -> Option<Headline> {
        self.entries.as_ref()?;
        let active = self.active();
        Some(Headline {
            title: match active {
                0 => tr!("Aucun logiciel ne démarre avec votre PC").into(),
                1 => tr!("1 logiciel démarre avec votre PC").into(),
                _ => tr!("{} logiciels démarrent avec votre PC", active),
            },
            detail: tr!("Moins il y en a, plus votre PC s'allume vite.").into(),
            useful: active > 0,
            gain: 0,
        })
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        ui::title(
            ui,
            tr!("Démarrage du PC"),
            tr!("Ces logiciels s'ouvrent tout seuls quand vous allumez votre PC."),
        );
        ui.label(tr!(
            "Décochez ceux dont vous n'avez pas besoin tout de suite. Ils restent installés, \
             et vous pouvez les recocher à tout moment."
        ));
        ui.add_space(6.0);
        if let Some(message) = &self.message {
            ui::notice(ui, color::accent(), message);
        }
        let count = count_of(self.active() as u64, "logiciel");
        ui.label(
            RichText::new(tr!("{} au démarrage", count))
                .size(17.0)
                .family(ui::semibold()),
        );
        ui.add_space(4.0);

        let mut message = None;
        let admin = self.admin;
        let is_locked = |entry: &Entry| entry.security || (entry.all_users && !admin);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for entry in self.entries.iter_mut().flatten() {
                if !is_locked(entry) {
                    message = entry_card(ui, entry, admin).or(message.take());
                }
            }
            // Ce que l'on ne peut pas changer ici ne doit pas gêner le reste.
            let mut locked = self.entries.iter_mut().flatten().filter(|e| is_locked(e));
            let Some(first) = locked.next() else { return };
            ui.add_space(10.0);
            ui::row(
                ui,
                |ui| {
                    if !admin
                        && !ui::is_working(ui.ctx())
                        && ui
                            .button(tr!("Relancer en administrateur"))
                            .on_hover_text(tr!("Pour régler aussi ceux communs à tous les comptes"))
                            .clicked()
                        && winapi::restart_as_admin()
                    {
                        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
                    }
                },
                |ui| ui::section(ui, tr!("À ne pas changer, ou réservé à l'administrateur")),
            );
            for entry in std::iter::once(first).chain(locked) {
                entry_card(ui, entry, admin);
            }
        });
        if message.is_some() {
            self.message = message;
        }
    }
}

/// Renvoie un message si l'utilisateur vient de changer ce réglage.
fn entry_card(ui: &mut Ui, entry: &mut Entry, admin: bool) -> Option<String> {
    let locked = if entry.security {
        Some(tr!("Protège votre PC : à laisser activé."))
    } else if entry.all_users && !admin {
        Some(tr!(
            "Commun à tous les comptes : réservé à l'administrateur."
        ))
    } else {
        None
    };
    let missing = tr!("Programme introuvable : désinstallé, ou abîmé. Cette ligne est sans effet.");
    let detail = if entry.missing { Some(missing) } else { locked };
    let mut wanted = entry.enabled;
    let clicked = ui::choice_card(ui, locked.is_none(), |ui| {
        ui.horizontal(|ui| {
            ui.add_enabled_ui(locked.is_none(), |ui| ui::checkbox(ui, &mut wanted, ""));
            ui.vertical(|ui| {
                ui.label(RichText::new(lang::text(&entry.title)).family(ui::semibold()));
                if let Some(detail) = detail {
                    ui.label(muted(detail).small());
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(if entry.missing {
                    RichText::new(tr!("Introuvable")).color(color::warning())
                } else if entry.enabled {
                    RichText::new(tr!("S'ouvre tout seul")).color(color::accent())
                } else {
                    muted(tr!("Désactivé"))
                });
            })
            .response
            .on_hover_text(
                entry
                    .program
                    .as_ref()
                    .map_or(String::new(), |p| p.display().to_string()),
            );
        });
    });
    if clicked {
        wanted = !wanted;
    }
    if wanted == entry.enabled {
        return None;
    }
    let title = lang::text(&entry.title).to_owned();
    Some(match entry.set_enabled(wanted) {
        Ok(()) if wanted => tr!("{} s'ouvrira de nouveau avec Windows.", title),
        Ok(()) => {
            tr!(
                "{} ne s'ouvrira plus tout seul. Vous pouvez toujours l'ouvrir vous-même.",
                title
            )
        }
        Err(_) => tr!("Windows a refusé de modifier le réglage de {}.", title),
    })
}
