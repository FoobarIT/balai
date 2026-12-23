use crate::engine::devices::{self, Device, Group, Kind, Lock, Outcome, Show, State};
use crate::engine::task::{Poll, Task};
use crate::engine::util::format_date;
use crate::engine::winapi;
use crate::tr;
use crate::ui::{self, color, icon, muted};
use eframe::egui::{
    self, Align, Color32, Context, Layout, RichText, ScrollArea, TextEdit, Ui, ViewportCommand,
    vec2,
};

pub struct DevicesView {
    /// `None` tant que la liste n'a pas été lue.
    devices: Option<Vec<Device>>,
    /// Montrer aussi les appareils dont le pilote vient de Microsoft.
    everything: bool,
    /// Montrer aussi ce que le Gestionnaire de périphériques cache.
    hidden: bool,
    /// Mode avancé : les blocages de Balai deviennent de simples avertissements.
    advanced: bool,
    admin: bool,
    job: Option<Job>,
    /// Appareil à arrêter, en attente de confirmation.
    confirming: Option<Device>,
    message: Option<(Color32, String)>,
    search: String,
}

enum Job {
    List(Task<Vec<Device>>),
    Change(Task<String>),
}

impl Default for DevicesView {
    fn default() -> Self {
        Self {
            devices: None,
            everything: false,
            hidden: false,
            advanced: false,
            admin: winapi::is_admin(),
            job: None,
            confirming: None,
            message: None,
            search: String::new(),
        }
    }
}

impl DevicesView {
    pub fn set_advanced(&mut self, advanced: bool) {
        self.advanced = advanced;
    }

    pub fn is_listed(&self) -> bool {
        self.devices.is_some()
    }

    pub fn refresh(&mut self, ctx: &Context) {
        if self.job.is_some() {
            return;
        }
        self.job = Some(Job::List(ui::spawn(ctx, |_| devices::list())));
    }

    /// Change un appareil en ce moment : fermer Balai couperait ce travail.
    pub fn is_changing(&self) -> bool {
        matches!(self.job, Some(Job::Change(_)))
    }

    pub fn poll(&mut self, ctx: &Context) {
        let Some(job) = &self.job else { return };
        match job {
            Job::List(task) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(list) => {
                    self.devices = Some(list);
                    self.job = None;
                }
                Poll::Crashed => {
                    self.devices = Some(Vec::new());
                    self.job = None;
                    self.message = Some((
                        color::danger(),
                        tr!("Une erreur interne a interrompu l'opération.").into(),
                    ));
                }
            },
            Job::Change(task) => {
                let message = match task.poll() {
                    Poll::Pending => return,
                    Poll::Done(message) => (color::accent(), message),
                    Poll::Crashed => (
                        color::danger(),
                        tr!("Une erreur interne a interrompu l'opération.").into(),
                    ),
                };
                self.message = Some(message);
                self.job = None;
                // Windows dit lui-même où en est chaque appareil.
                self.refresh(ctx);
            }
        }
    }

    fn change(&mut self, ctx: &Context, mut device: Device, enabled: bool) {
        let anyway = self.advanced;
        self.message = None;
        self.job = Some(Job::Change(ui::spawn(ctx, move |_| {
            let name = device.name.clone();
            match device.set_enabled(enabled, anyway) {
                Outcome::Done if enabled => tr!("{} est de nouveau en marche.", name),
                Outcome::Done => tr!(
                    "{} est désactivé. Vous pouvez le réactiver ici à tout moment.",
                    name
                ),
                Outcome::AfterRestart => tr!(
                    "Le changement de {} se fera au prochain redémarrage du PC.",
                    name
                ),
                Outcome::Refused => tr!("Windows a refusé de changer {}.", name),
            }
        })));
    }

    fn turn_all_back_on(&mut self, ctx: &Context) {
        let mine: Vec<Device> = self
            .devices
            .iter()
            .flatten()
            .filter(|d| d.by_balai)
            .cloned()
            .collect();
        self.message = None;
        self.job = Some(Job::Change(ui::spawn(ctx, move |_| {
            let outcomes: Vec<Outcome> = mine
                .into_iter()
                .map(|mut d| d.set_enabled(true, false))
                .collect();
            if outcomes.contains(&Outcome::Refused) {
                tr!(
                    "Certains appareils n'ont pas pu être réactivés : ils sont peut-être débranchés."
                )
                .into()
            } else if outcomes.contains(&Outcome::AfterRestart) {
                tr!("Certains changements se feront au prochain redémarrage du PC.").into()
            } else {
                tr!("Tout ce que Balai avait désactivé est de nouveau en marche.").into()
            }
        })));
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui::title(
            ui,
            tr!("Pilotes"),
            tr!("Arrêtez un appareil dont vous ne vous servez pas, sans rien désinstaller."),
        );
        ui.label(tr!(
            "Un appareil désactivé ne se lance plus, même après un redémarrage. Vous pouvez \
             le réactiver à tout moment."
        ));
        ui.add_space(6.0);
        if !self.admin {
            ui.horizontal_wrapped(|ui| {
                ui.label(muted(tr!(
                    "Pour désactiver un appareil, Windows demande les droits d'administrateur."
                )));
                if !ui::is_working(&ctx)
                    && ui.button(tr!("Relancer en administrateur")).clicked()
                    && winapi::restart_to_open(winapi::DEVICES_PAGE)
                {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            });
            ui.add_space(4.0);
        }
        if let Some((tint, message)) = &self.message {
            ui::notice(ui, *tint, message);
            ui.add_space(4.0);
        }
        ui.horizontal(|ui| {
            let search = ui::icon(icon::SEARCH, 16.0).color(color::muted());
            ui.add_sized(vec2(20.0, 34.0), egui::Label::new(search));
            let field = TextEdit::singleline(&mut self.search)
                .hint_text(tr!("Rechercher un appareil"))
                .margin(vec2(10.0, 7.0));
            ui.add_sized(vec2(280.0, 34.0), field);
        });
        ui.add_space(4.0);
        let mut everything = self.everything;
        let mine = self.devices.iter().flatten().any(|d| d.by_balai);
        let mut all_back = false;
        ui::row(
            ui,
            |ui| {
                all_back = mine
                    && self.admin
                    && ui
                        .add_enabled(self.job.is_none(), ui::primary(tr!("Tout réactiver")))
                        .on_hover_text(tr!("Remet en marche tout ce que Balai a désactivé"))
                        .clicked();
            },
            |ui| {
                ui.add_enabled_ui(self.job.is_none(), |ui| {
                    ui::checkbox(
                        ui,
                        &mut everything,
                        tr!("Montrer aussi les pilotes fournis par Windows"),
                    )
                });
                if self.job.is_some() {
                    ui::spinner(ui);
                    ui.label(muted(if self.is_changing() {
                        tr!("Changement en cours…")
                    } else {
                        tr!("Lecture des appareils…")
                    }));
                }
            },
        );
        if all_back {
            self.turn_all_back_on(&ctx);
        }
        self.everything = everything;
        ui::checkbox(ui, &mut self.hidden, tr!("Montrer les appareils cachés")).on_hover_text(tr!(
            "Comme « Afficher les périphériques cachés » du Gestionnaire de périphériques"
        ));
        ui.add_space(6.0);

        let Some(list) = &self.devices else { return };
        if list.is_empty() && self.job.is_none() {
            ui.label(muted(tr!("Aucun appareil à montrer.")));
            return;
        }
        // Une recherche parcourt aussi les appareils de Windows.
        let searching = !self.search.trim().is_empty();
        let level = if self.hidden {
            Show::Hidden
        } else if self.everything || searching {
            Show::Windows
        } else {
            Show::Usual
        };
        let matches = |device: &&Device| {
            device.show <= level && device.matches(&self.search, &kind_name(device))
        };
        if !list.iter().any(|d| matches(&d)) {
            if !searching {
                ui.label(muted(tr!("Aucun appareil à montrer.")));
                return;
            }
            ui.label(muted(tr!(
                "Aucun appareil ne correspond à « {} ».",
                self.search.trim()
            )));
            return;
        }
        let (mut wanted, idle, admin) = (None, self.job.is_none(), self.admin);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for group in [
                Group::Problem,
                Group::Software,
                Group::Hardware,
                Group::Absent,
            ] {
                let mut devices = list
                    .iter()
                    .filter(|d| d.group == group)
                    .filter(matches)
                    .peekable();
                if devices.peek().is_none() {
                    continue;
                }
                ui.add_space(8.0);
                ui::section(ui, group_title(group));
                for device in devices {
                    if let Some(enabled) = device_card(ui, device, idle && admin, self.advanced) {
                        wanted = Some((device.clone(), enabled));
                    }
                }
            }
        });
        match wanted {
            Some((device, true)) => self.change(&ctx, device, true),
            Some((device, false)) => self.confirming = Some(device),
            None => {}
        }
        if let Some(device) = &self.confirming {
            // Un appareil que Balai déconseille d'arrêter : bouton rouge, et l'on dit pourquoi.
            let risky = device.lock.is_some();
            let mut body = format!(
                "{} {}",
                consequence(device),
                tr!("Vous pourrez le réactiver ici à tout moment.")
            );
            if risky {
                body = format!(
                    "{} {}",
                    tr!(
                        "Attention : Balai déconseille d'arrêter cet appareil. Si votre clavier, \
                         votre souris ou votre écran cesse de marcher, vous ne pourrez peut-être \
                         plus vous en servir pour le réactiver."
                    ),
                    body
                );
            }
            let effect = if risky {
                ui::Effect::Forever
            } else {
                ui::Effect::CanUndo
            };
            let answer = ui::confirm(
                &ctx,
                &tr!("Désactiver {} ?", device.name),
                &body,
                tr!("Désactiver"),
                effect,
            );
            if let Some(yes) = answer {
                let device = self.confirming.take().unwrap();
                if yes {
                    self.change(&ctx, device, false);
                }
            }
        }
    }
}

fn group_title(group: Group) -> &'static str {
    match group {
        Group::Problem => tr!("Problème signalé par Windows"),
        Group::Software => tr!("Ajoutés par des logiciels"),
        Group::Hardware => tr!("Matériel"),
        Group::Absent => tr!("Débranchés en ce moment"),
    }
}

fn kind_name(device: &Device) -> String {
    // Le nom donné par Windows en dit plus que « Appareil ».
    if device.kind == Kind::Other && !device.category.is_empty() {
        return device.category.clone();
    }
    let name = match device.kind {
        Kind::Sound => tr!("Son"),
        Kind::Camera => tr!("Caméra"),
        Kind::Bluetooth => tr!("Bluetooth"),
        Kind::Fingerprint => tr!("Lecteur d'empreintes"),
        Kind::Network if device.group == Group::Software => tr!("Carte réseau virtuelle"),
        Kind::Network => tr!("Réseau"),
        Kind::Sensor => tr!("Capteur"),
        Kind::Phone => tr!("Téléphone ou appareil photo"),
        Kind::Printer => tr!("Imprimante"),
        Kind::Other => tr!("Appareil"),
    };
    name.into()
}

/// Ce qui ne marchera plus, en une phrase.
fn consequence(device: &Device) -> &'static str {
    match device.kind {
        Kind::Sound => tr!("Le son ne passera plus par cet appareil."),
        Kind::Camera => tr!("Plus aucune appli ne pourra se servir de cette caméra."),
        Kind::Bluetooth => tr!("Les claviers, souris et casques Bluetooth ne marcheront plus."),
        Kind::Fingerprint => tr!("Il faudra vous connecter avec votre code ou votre mot de passe."),
        Kind::Network => tr!("Ce qui passe par cette carte réseau sera coupé, par exemple un VPN."),
        _ => tr!("Ce qui se sert de cet appareil ne marchera plus."),
    }
}

/// Ce qui ne va pas, avec le code d'erreur que Windows donne dans ses propriétés.
fn problem_text(state: State) -> Option<String> {
    let (text, code) = match state {
        State::NoDriver => (
            tr!("Windows n'a pas trouvé de pilote pour cet appareil."),
            28,
        ),
        State::Restart => return Some(tr!("Redémarrez le PC pour finir le changement.").into()),
        State::Problem(code) => {
            let text = match code {
                1 | 18 => tr!("Le pilote doit être réinstallé."),
                3 | 39 => tr!("Le pilote est absent ou abîmé."),
                10 => tr!("L'appareil ne peut pas démarrer."),
                12 => tr!("Pas assez de ressources libres pour cet appareil."),
                19 => tr!("Sa configuration dans le registre est abîmée."),
                24 | 31 => tr!("Il ne fonctionne pas correctement."),
                43 => tr!("Windows l'a arrêté après un problème signalé par l'appareil."),
                48 => tr!("Son pilote a été bloqué, car il pose problème avec Windows."),
                52 => tr!("Windows ne peut pas vérifier la signature de son pilote."),
                _ => tr!("Windows signale un problème."),
            };
            (text, code)
        }
        _ => return None,
    };
    Some(tr!("{} (code {})", text, code))
}

fn state_label(device: &Device) -> RichText {
    match device.state {
        State::Working => RichText::new(tr!("En marche")).color(color::accent()),
        State::Disabled if device.by_balai => muted(tr!("Désactivé par Balai")),
        State::Disabled => muted(tr!("Désactivé")),
        State::Unplugged => muted(tr!("Débranché")),
        State::Stopped => muted(tr!("Arrêté")),
        State::NoDriver => RichText::new(tr!("Pilote manquant")).color(color::warning()),
        State::Restart => RichText::new(tr!("Redémarrage nécessaire")).color(color::warning()),
        State::Problem(_) => RichText::new(tr!("Problème")).color(color::warning()),
    }
}

/// Renvoie l'état voulu si l'utilisateur vient de cliquer.
fn device_card(ui: &mut Ui, device: &Device, can_change: bool, advanced: bool) -> Option<bool> {
    // Remettre en marche reste possible, même pour un appareil verrouillé. En mode avancé,
    // seul un appareil débranché reste bloqué : Windows ne peut pas le régler.
    let open = can_change
        && (device.lock.is_none()
            || (advanced || !device.enabled) && device.lock != Some(Lock::Absent));
    let reason = match device.lock {
        Some(Lock::Essential) => Some(tr!("Votre PC en a besoin : à laisser en marche.")),
        Some(Lock::Refused) => Some(tr!("Windows ne permet pas d'arrêter cet appareil.")),
        Some(Lock::Absent) => Some(tr!("Débranché : branchez-le pour le régler.")),
        Some(Lock::Carries) => Some(tr!(
            "Votre clavier, votre souris ou un disque passe par cet appareil : à laisser en marche."
        )),
        None => None,
    };
    let mut wanted = device.enabled;
    let clicked = ui::choice_card(ui, open, |ui| {
        ui.horizontal(|ui| {
            ui.add_enabled_ui(open, |ui| ui::checkbox(ui, &mut wanted, ""));
            ui.vertical(|ui| {
                ui.label(RichText::new(&device.name).family(ui::semibold()));
                let about = match device.maker.as_str() {
                    "" => kind_name(device),
                    maker => format!("{} · {maker}", kind_name(device)),
                };
                ui.label(muted(about).small());
                let driver = match (device.driver_version.as_str(), device.driver_date) {
                    ("", _) => None,
                    (version, Some(date)) => {
                        Some(tr!("Pilote {}, du {}", version, format_date(date)))
                    }
                    (version, None) => Some(tr!("Pilote {}", version)),
                };
                let installed = device
                    .installed
                    .map(|date| tr!("installé le {}", format_date(date)));
                let driver = match (driver, installed) {
                    (Some(driver), Some(installed)) => Some(format!("{driver} · {installed}")),
                    (driver, installed) => driver.or(installed),
                };
                if let Some(driver) = driver {
                    ui.label(muted(driver).small());
                }
                if let Some(problem) = problem_text(device.state) {
                    ui.label(RichText::new(problem).small().color(color::warning()));
                }
                if let Some(reason) = reason {
                    ui.label(muted(reason).small());
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(state_label(device));
            });
        });
    });
    if clicked {
        wanted = !wanted;
    }
    (wanted != device.enabled).then_some(wanted)
}

#[cfg(test)]
impl DevicesView {
    pub fn set_devices(&mut self, devices: Vec<Device>) {
        self.devices = Some(devices);
    }

    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
    }

    pub fn set_search(&mut self, text: &str) {
        self.search = text.into();
    }

    pub fn advanced(&self) -> bool {
        self.advanced
    }

    pub fn set_admin(&mut self, admin: bool) {
        self.admin = admin;
    }
}
