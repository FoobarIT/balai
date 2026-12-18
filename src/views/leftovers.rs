use super::{Headline, Refused};
use crate::engine::leftovers::{self, Kind, Leftover, Proof, Related, Report};
use crate::engine::places;
use crate::engine::task::{Poll, Task};
use crate::engine::util::{count_of, format_size, open_folder};
use crate::engine::winapi;
use crate::tr;
use crate::ui::{self, color, muted};
use eframe::egui::{Button, Context, Label, RichText, ScrollArea, Ui, ViewportCommand};

pub struct LeftoversView {
    /// `None` tant que la recherche n'a pas abouti.
    items: Option<Vec<Item>>,
    job: Option<Job>,
    confirming: bool,
    message: Option<String>,
    pub refused: Refused,
    admin: bool,
}

pub(super) struct Item {
    pub leftover: Leftover,
    pub checked: bool,
    /// Retirer aussi ses réglages : jamais coché d'avance.
    with_data: bool,
    /// Cases des éléments à vérifier, dans le même ordre que `related`.
    picked: Vec<bool>,
    /// La recherche approfondie a déjà eu lieu.
    deepened: bool,
}

enum Job {
    Search(Task<Vec<Leftover>>),
    Remove(Task<Report>),
    /// Recherche approfondie pour la fiche de ce rang.
    Deepen(usize, Task<Leftover>),
}

impl Default for LeftoversView {
    fn default() -> Self {
        Self {
            items: None,
            job: None,
            confirming: false,
            message: None,
            refused: Refused::default(),
            admin: winapi::is_admin(),
        }
    }
}

impl LeftoversView {
    /// Change quelque chose sur le PC en ce moment : fermer Balai couperait ce travail.
    pub fn is_changing(&self) -> bool {
        matches!(self.job, Some(Job::Remove(_)))
    }

    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn is_searched(&self) -> bool {
        self.items.is_some()
    }

    pub fn search(&mut self, ctx: &Context) {
        if self.job.is_none() {
            self.job = Some(Job::Search(ui::spawn(ctx, leftovers::find)));
        }
    }

    /// Arrête la recherche, mais jamais un retrait déjà accepté.
    pub fn cancel_search(&self) {
        if let Some(Job::Search(task)) = &self.job {
            task.progress.cancel();
        }
    }

    pub fn headline(&self) -> Option<Headline> {
        let count = self.items.as_ref()?.len();
        Some(Headline {
            title: match count {
                0 => tr!("Aucun logiciel mal désinstallé").into(),
                1 => tr!("1 logiciel mal désinstallé").into(),
                _ => tr!("{} logiciels mal désinstallés", count),
            },
            detail: if count == 0 {
                tr!("Windows ne garde pas de trace de logiciels disparus.").into()
            } else {
                tr!("Ils ne sont plus là, mais Windows en garde des traces.").into()
            },
            useful: count > 0,
            gain: 0,
        })
    }

    pub fn poll(&mut self, ctx: &Context) {
        match &self.job {
            Some(Job::Search(task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(found) => {
                    // Une recherche interrompue serait trompeuse.
                    if !task.progress.cancelled() {
                        self.items = Some(found.into_iter().map(Item::new).collect());
                    }
                    self.job = None;
                }
                Poll::Crashed => self.fail(),
            },
            Some(Job::Remove(task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(report) => {
                    self.message = Some(summary(&report));
                    self.refused = Refused::new(report.refused);
                    self.job = None;
                    self.search(ctx);
                }
                Poll::Crashed => self.fail(),
            },
            Some(Job::Deepen(index, task)) => match task.poll() {
                Poll::Pending => {}
                Poll::Done(left) => {
                    if let Some(item) = self.items.iter_mut().flatten().nth(*index) {
                        let checked = item.checked;
                        *item = Item::to_clean(left);
                        item.checked = checked;
                    }
                    self.job = None;
                }
                Poll::Crashed => self.fail(),
            },
            None => {}
        }
    }

    fn deepen(&mut self, ctx: &Context, index: usize) {
        let Some(item) = self.items.iter().flatten().nth(index) else {
            return;
        };
        let left = item.leftover.clone();
        self.message = None;
        let task = ui::spawn(ctx, move |progress| leftovers::deepen(left, progress));
        self.job = Some(Job::Deepen(index, task));
    }

    fn fail(&mut self) {
        self.job = None;
        self.message = Some(tr!("Une erreur interne a interrompu l'opération.").into());
    }

    /// Ce qui sera retiré : les réglages n'y figurent que s'ils ont été cochés.
    fn chosen(&self) -> Vec<Leftover> {
        let allowed = |item: &&Item| item.checked && (self.admin || !item.leftover.needs_admin());
        let items = self.items.iter().flatten().filter(allowed);
        let chosen = items.map(Item::chosen);
        chosen.filter(|left| !left.is_empty()).collect()
    }

    fn remove(&mut self, ctx: &Context) {
        let chosen = self.chosen();
        self.message = None;
        self.job = Some(Job::Remove(ui::spawn(ctx, move |progress| {
            leftovers::remove(chosen, progress)
        })));
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui.label(muted(tr!(
            "Ces logiciels ne sont plus sur votre PC, mais Windows en garde des traces."
        )));
        ui.add_space(4.0);
        let idle = self.job.is_none();
        let chosen = self.chosen();
        ui.horizontal(|ui| {
            let again = Button::new(tr!("Rechercher à nouveau"));
            if ui.add_enabled(idle, again).clicked() {
                self.message = None;
                self.search(&ctx);
            }
            if let Some(folder) = leftovers::backup_folder().filter(|f| f.is_dir())
                && ui
                    .button(tr!("Voir les sauvegardes"))
                    .on_hover_text(tr!("Double-cliquez sur une sauvegarde pour tout remettre"))
                    .clicked()
            {
                open_folder(&folder);
            }
        });
        ui.add_space(8.0);

        match &self.job {
            Some(Job::Search(task)) => ui::progress(ui, &task.progress),
            Some(Job::Remove(task)) => ui::progress(ui, &task.progress),
            Some(Job::Deepen(_, task)) => ui::progress(ui, &task.progress),
            None => {}
        }
        if let Some(message) = &self.message {
            ui::notice(ui, color::accent(), message);
            self.refused.ui(ui);
        }
        let admin = self.admin;
        let locked = |item: &Item| !admin && item.leftover.needs_admin();
        if self.items.iter().flatten().any(locked) {
            // L'un sous l'autre : côte à côte, ils débordent d'une petite fenêtre.
            ui.label(tr!(
                "Certaines traces concernent tous les comptes du PC : il faut \
                 l'accord d'un administrateur."
            ));
            let restart = Button::new(tr!("Relancer en administrateur"));
            let ready = idle && !ui::is_working(ui.ctx());
            if ui.add_enabled(ready, restart).clicked() && winapi::restart_as_admin() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            ui.add_space(4.0);
        }

        let count = chosen.len() as u64;
        ui::action_bar(ui, &ui::chosen(count, "logiciel"), |ui| {
            let label = tr!("Retirer les traces ({})", count);
            let ready = idle && count > 0;
            if ui.add_enabled(ready, ui::primary(&label)).clicked() {
                self.confirming = true;
            }
        });
        let mut deepen = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if self.items.as_ref().is_some_and(Vec::is_empty) {
                ui::card(ui, |ui| {
                    ui.label(tr!("Rien à signaler : aucun logiciel mal désinstallé."));
                });
            }
            for (index, item) in self.items.iter_mut().flatten().enumerate() {
                let allowed = admin || !item.leftover.needs_admin();
                if item_card(ui, item, idle && allowed, idle) {
                    deepen = Some(index);
                }
            }
        });
        if let Some(index) = deepen {
            self.deepen(&ctx, index);
        }

        if self.confirming {
            let body = confirmation(&chosen);
            let (title, action) = (tr!("Retirer ces traces ?"), tr!("Retirer"));
            let answer = ui::confirm(&ctx, title, &body, action, ui::Effect::CanUndo);
            if let Some(accepted) = answer {
                self.confirming = false;
                if accepted {
                    self.remove(&ctx);
                }
            }
        }
    }
}

impl Item {
    fn new(leftover: Leftover) -> Self {
        Self {
            leftover,
            checked: false,
            with_data: false,
            picked: Vec::new(),
            deepened: false,
        }
    }

    /// L'utilisateur vient de désinstaller ce logiciel : ses traces sont cochées.
    pub fn to_clean(leftover: Leftover) -> Self {
        Self {
            checked: true,
            picked: vec![false; leftover.related.len()],
            deepened: true,
            ..Self::new(leftover)
        }
    }

    /// Les réglages et les éléments à vérifier ne partent que si leur case est cochée.
    pub fn chosen(&self) -> Leftover {
        let mut leftover = self.leftover.clone();
        if !self.with_data {
            leftover.keep_settings();
        }
        let mut picked = self.picked.iter();
        leftover
            .related
            .retain(|_| picked.next().is_some_and(|picked| *picked));
        leftover
    }
}

/// Fiche d'un logiciel. Renvoie `true` si l'utilisateur veut chercher plus loin.
pub(super) fn item_card(ui: &mut Ui, item: &mut Item, enabled: bool, idle: bool) -> bool {
    let leftover = &item.leftover;
    let mut deepen = false;
    ui::card(ui, |ui| {
        ui.add_enabled_ui(enabled, |ui| {
            let name = RichText::new(&leftover.name)
                .size(16.0)
                .family(ui::semibold());
            ui::checkbox(ui, &mut item.checked, name);
        });
        ui.label(muted(description(leftover)).small());
        if !leftover.drivers.is_empty() {
            let text = tr!(
                "Ce logiciel a installé un pilote ({}). Je n'y touche pas : l'enlever à la main \
                 peut bloquer un appareil. Pour le retirer, réinstallez le logiciel depuis le \
                 site de son éditeur, puis désinstallez-le.",
                leftover.drivers.join(", ")
            );
            ui::notice(ui, color::warning(), &text);
        }
        if leftover.has_settings() {
            ui.add_enabled_ui(enabled && item.checked, |ui| {
                let size = format_size(leftover.data_size());
                let label = if leftover.data.is_empty() {
                    tr!("Retirer aussi ses réglages").to_owned()
                } else {
                    tr!("Mettre aussi ses réglages à la Corbeille ({})", size)
                };
                ui::checkbox(ui, &mut item.with_data, label).on_hover_text(tr!(
                    "Ils peuvent contenir des sauvegardes ou des préférences"
                ));
            });
        }
        if !leftover.related.is_empty() {
            ui.add_enabled_ui(enabled && item.checked, |ui| {
                related_list(ui, &leftover.related, &mut item.picked);
            });
        }
        ui.push_id(("detail", &leftover.folder, &leftover.name), |ui| {
            ui.collapsing(muted(tr!("Voir le détail")).small(), |ui| {
                details(ui, leftover);
            });
        });
        if !item.deepened {
            let button = Button::new(tr!("Chercher plus loin"));
            deepen = ui
                .add_enabled(idle, button)
                .on_hover_text(tr!(
                    "Cherche ses services, ses tâches et ses fichiers rangés ailleurs"
                ))
                .clicked();
        }
    });
    deepen
}

/// Éléments trouvés par leur nom ou leur signature : à l'utilisateur de trancher.
fn related_list(ui: &mut Ui, related: &[Related], picked: &mut [bool]) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(tr!("À vérifier")).family(ui::semibold()));
        let all = picked.iter().all(|p| *p);
        let label = if all {
            tr!("Tout décocher")
        } else {
            tr!("Tout cocher")
        };
        if ui.small_button(label).clicked() {
            picked.fill(!all);
        }
    });
    ui.label(
        muted(tr!(
            "Ces éléments portent le nom du logiciel ou la signature de son éditeur. Cochez ceux \
             dont vous n'avez plus besoin."
        ))
        .small(),
    );
    let enabled = ui.is_enabled();
    for (item, picked) in related.iter().zip(picked) {
        let clicked = ui::clickable(ui, enabled, |ui, _| {
            ui::row(
                ui,
                |ui| {
                    ui.label(muted(format_size(item.size)).small());
                },
                |ui| {
                    let path = item.path.display().to_string();
                    let name = item.path.file_name().unwrap_or_default();
                    ui::checkbox(ui, picked, name.to_string_lossy());
                    let folder = places::friendly(item.path.parent().unwrap_or(&item.path));
                    ui.add(Label::new(muted(folder).small()).truncate())
                        .on_hover_text(path);
                },
            );
        });
        if clicked {
            *picked = !*picked;
        }
    }
}

fn details(ui: &mut Ui, leftover: &Leftover) {
    let mut lines = Vec::new();
    match (&leftover.program, &leftover.proof) {
        (Some((path, _)), _) => lines.push(tr!("Dossier restant : {}", path.display())),
        (None, Proof::FolderGone) if !leftover.folder.as_os_str().is_empty() => {
            lines.push(tr!("Dossier disparu : {}", leftover.folder.display()));
        }
        _ => {}
    }
    lines.extend(leftover.traces.iter().map(|trace| match &trace.kind {
        Kind::Listed { title, .. } => tr!("Liste des logiciels : {}", title),
        Kind::Startup { value, .. } => tr!("Démarrage du PC : {}", value),
        Kind::Shortcut(path) => tr!("Raccourci : {}", path.display()),
        Kind::Service { title, .. } => tr!("Service : {}", title),
        Kind::Task(path) => tr!("Tâche planifiée : {}", path),
        Kind::Firewall { .. } => tr!("Autorisation du pare-feu").to_owned(),
        Kind::Key(key) => tr!("Registre : {}", key),
    }));
    for (path, size) in &leftover.data {
        let size = format_size(*size);
        lines.push(tr!("Réglages : {} ({})", path.display(), size));
    }
    for (key, _) in &leftover.data_keys {
        lines.push(tr!("Réglages dans le registre : {}", key));
    }
    for line in lines {
        ui.label(muted(line).small());
    }
}

/// « Il reste 1 ligne dans la liste des logiciels, 2 raccourcis. »
fn description(leftover: &Leftover) -> String {
    let count = |test: fn(&Kind) -> bool| {
        let traces = leftover.traces.iter();
        traces.filter(|t| test(&t.kind)).count() as u64
    };
    let mut parts = Vec::new();
    let listed = count(|k| matches!(k, Kind::Listed { .. }));
    if listed > 0 {
        let lines = count_of(listed, "ligne");
        parts.push(tr!("{} dans la liste des logiciels", lines));
    }
    let startup = count(|k| matches!(k, Kind::Startup { .. }));
    if startup > 0 {
        let lines = count_of(startup, "ligne");
        parts.push(tr!("{} dans le démarrage du PC", lines));
    }
    let shortcuts = count(|k| matches!(k, Kind::Shortcut(_)));
    if shortcuts > 0 {
        parts.push(count_of(shortcuts, "raccourci"));
    }
    let background = count(|k| matches!(k, Kind::Service { .. } | Kind::Task(_)));
    if background > 0 {
        let programs = count_of(background, "programme");
        parts.push(tr!("{} en arrière-plan", programs));
    }
    let other = count(|k| matches!(k, Kind::Firewall { .. } | Kind::Key(_)));
    if other > 0 {
        let lines = count_of(other, "ligne");
        parts.push(tr!("{} dans les réglages de Windows", lines));
    }
    if let Some((_, size)) = &leftover.program {
        parts.push(tr!("le dossier du logiciel ({})", format_size(*size)));
    }
    if !parts.is_empty() {
        tr!("Il reste {}.", parts.join(", "))
    } else if leftover.related.is_empty() {
        tr!("Il ne reste que ses réglages.").to_owned()
    } else {
        tr!("Ces éléments semblent liés à ce logiciel.").to_owned()
    }
}

fn confirmation(chosen: &[Leftover]) -> String {
    let names: Vec<&str> = chosen.iter().map(|l| l.name.as_str()).collect();
    let mut body = tr!(
        "{}.\n\nLes raccourcis iront à la Corbeille. Le reste est sauvegardé avant d'être \
         retiré : vous pourrez tout remettre.\n\nSi l'un de ces logiciels est sur un disque \
         débranché, annulez et rebranchez-le d'abord.",
        names.join(", ")
    );
    let size: u64 = chosen.iter().map(Leftover::data_size).sum();
    if chosen.iter().any(|l| !l.data.is_empty()) {
        body += &tr!(
            "\n\nVous avez aussi coché des réglages ({}). Ils peuvent contenir des sauvegardes : \
             ils resteront dans la Corbeille tant que vous ne la videz pas.",
            format_size(size)
        );
    }
    body
}

pub(super) fn summary(report: &Report) -> String {
    let mut parts = Vec::new();
    if !report.cleaned.is_empty() {
        parts.push(tr!(
            "C'est fait ! Traces retirées : {}.",
            report.cleaned.join(", ")
        ));
    }
    if !report.failed.is_empty() {
        parts.push(tr!("Windows n'a pas tout laissé retirer pour : {}. Une partie est peut-être encore utilisée, ou réservée à l'administrateur.", report.failed.join(", ")));
    }
    if parts.is_empty() {
        return tr!("Retrait annulé : rien n'a changé.").into();
    }
    parts.join(" ")
}

#[cfg(test)]
impl LeftoversView {
    /// Remplace la recherche par une liste d'essai.
    pub fn set_found(&mut self, found: Vec<Leftover>) {
        self.items = Some(found.into_iter().map(Item::new).collect());
    }

    pub fn chosen_for_test(&self) -> Vec<Leftover> {
        self.chosen()
    }
}
