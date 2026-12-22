//! Thème et composants partagés par les pages.

use crate::engine::places;
use crate::engine::task::{Progress, Task};
use crate::engine::util::{count_of, env_path, format_size, leave_folder, reveal};
use crate::engine::winapi;
use crate::lang::{self, Lang};
use crate::tr;
use eframe::egui::{
    self, Align, Align2, Button, Color32, Context, CornerRadius, FontData, FontDefinitions,
    FontFamily, FontId, Frame, Id, Label, Layout, Response, RichText, Sense, Shape, Stroke,
    TextStyle, Theme, Ui, WidgetText, pos2, vec2,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

pub mod color {
    use eframe::egui::{Color32, Context, Theme};
    use std::cell::Cell;

    thread_local! {
        static LIGHT: Cell<bool> = const { Cell::new(false) };
    }

    pub fn is_light() -> bool {
        LIGHT.get()
    }

    /// Suit le thème choisi. À appeler avant de dessiner.
    pub fn follow(ctx: &Context) {
        use_theme(ctx.theme());
    }

    pub(super) fn use_theme(theme: Theme) {
        LIGHT.set(theme == Theme::Light);
    }

    /// Nom, couleur en sombre, couleur en clair.
    macro_rules! palette {
        ($($name:ident $dark:tt $light:tt)*) => {
            $(pub fn $name() -> Color32 {
                let (red, green, blue) = if is_light() { $light } else { $dark };
                Color32::from_rgb(red, green, blue)
            })*
        };
    }

    palette! {
        sidebar (12, 13, 18) (235, 237, 246)
        background (18, 19, 26) (247, 248, 252)
        card (27, 29, 39) (255, 255, 255)
        card_hover (34, 37, 50) (239, 241, 251)
        border (40, 43, 57) (220, 223, 235)
        control (43, 46, 61) (225, 228, 241)
        control_hover (57, 61, 80) (208, 213, 233)
        text (236, 238, 246) (24, 27, 42)
        muted (152, 157, 178) (90, 96, 120)
        accent (130, 152, 255) (74, 88, 212)
        on_accent (12, 16, 40) (255, 255, 255)
        success (82, 211, 162) (16, 124, 84)
        warning (246, 185, 89) (146, 88, 0)
        danger (248, 113, 122) (196, 38, 54)
        on_danger (0, 0, 0) (255, 255, 255)
        link (86, 214, 232) (0, 116, 144)
        hero_left (55, 66, 170) (66, 78, 196)
        hero_right (118, 62, 166) (134, 72, 186)
        hero_text (220, 223, 250) (228, 230, 252)
    }

    /// Couleurs des branches de la vue en bulles, autour du violet du logo.
    pub fn branch(index: usize) -> Color32 {
        const DARK: [(u8, u8, u8); 8] = [
            (130, 152, 255),
            (236, 128, 196),
            (92, 200, 222),
            (246, 185, 89),
            (180, 134, 255),
            (82, 211, 162),
            (250, 142, 122),
            (104, 176, 255),
        ];
        const LIGHT: [(u8, u8, u8); 8] = [
            (74, 88, 212),
            (190, 58, 142),
            (12, 128, 152),
            (176, 108, 0),
            (124, 68, 208),
            (16, 134, 90),
            (206, 76, 52),
            (28, 112, 204),
        ];
        let colors = if is_light() { LIGHT } else { DARK };
        let (red, green, blue) = colors[index % colors.len()];
        Color32::from_rgb(red, green, blue)
    }

    /// Du violet au rouge, selon la part occupée (de 0 à 1).
    pub fn weight(share: f32) -> Color32 {
        // En passant par le rose : un mélange direct donnerait une couleur terne.
        let pink = branch(1);
        if share < 0.15 {
            mix(accent(), pink, share.max(0.0) / 0.15)
        } else {
            mix(pink, danger(), ((share - 0.15) / 0.25).min(1.0))
        }
    }

    /// Mélange opaque : `share` de `b` dans `a`.
    pub fn mix(a: Color32, b: Color32, share: f32) -> Color32 {
        let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share) as u8;
        Color32::from_rgb(part(a.r(), b.r()), part(a.g(), b.g()), part(a.b(), b.b()))
    }
}

/// Dessins de la police d'icônes de Windows, présents dans Windows 10 et 11.
pub mod icon {
    pub const HOME: char = '\u{e80f}';
    pub const CLEAN: char = '\u{ea99}';
    pub const DISK: char = '\u{eb05}';
    pub const DRIVE: char = '\u{eda2}';
    pub const MAP: char = '\u{f003}';
    pub const COPIES: char = '\u{e8c8}';
    pub const POWER: char = '\u{e7e8}';
    pub const UNINSTALL: char = '\u{e74d}';
    pub const LEFTOVERS: char = '\u{ea86}';
    pub const SEARCH: char = '\u{e721}';
    pub const OPTIONS: char = '\u{e713}';
    pub const LOCKED: char = '\u{e72e}';
    pub const MOVE: char = '\u{e8de}';
    pub const DONE: char = '\u{e73e}';
    pub const DEVICES: char = '\u{e772}';
}

/// Police semi-grasse, pour les titres.
pub fn semibold() -> FontFamily {
    FontFamily::Name("semibold".into())
}

fn icons() -> FontFamily {
    FontFamily::Name("icons".into())
}

pub fn icon(icon: char, size: f32) -> RichText {
    RichText::new(icon).size(size).family(icons())
}

/// Polices de Windows, normale et grasse, pour une écriture que les autres n'ont pas.
fn fonts_of(lang: Lang) -> Option<[&'static str; 2]> {
    match lang {
        Lang::Chinese => Some(["msyh.ttc", "msyhbd.ttc"]),
        Lang::Japanese => Some(["YuGothR.ttc", "YuGothB.ttc"]),
        Lang::Korean => Some(["malgun.ttf", "malgunbd.ttf"]),
        _ => None,
    }
}

/// Ces polices pèsent plusieurs mégaoctets : seule celle de la langue choisie est lue.
pub fn use_fonts_of(ctx: &Context, lang: Lang) {
    let wanted = fonts_of(lang);
    let id = Id::unique("polices-de-la-langue");
    let before = ctx.data_mut(|data| data.get_temp::<Option<[&'static str; 2]>>(id));
    if before.flatten() != wanted {
        ctx.data_mut(|data| data.insert_temp(id, wanted));
        ctx.set_fonts(fonts(wanted));
    }
}

/// Inter, police libre fournie avec le logiciel. Les caractères qu'elle n'a pas, et
/// les icônes, viennent des polices de Windows.
fn fonts(extra: Option<[&'static str; 2]>) -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let folder = env_path("SystemRoot").unwrap_or_default().join("Fonts");
    for (family, files) in [
        (FontFamily::Proportional, &["segoeui.ttf"][..]),
        (semibold(), &["seguisb.ttf", "segoeui.ttf"]),
        (icons(), &["SegoeIcons.ttf", "segmdl2.ttf"]),
    ] {
        let mut names = fallback.clone();
        let extra = extra.map(|[normal, bold]| if family == semibold() { bold } else { normal });
        if let Some(name) = extra
            && let Ok(bytes) = std::fs::read(folder.join(name))
        {
            let data = FontData::from_owned(bytes);
            fonts.font_data.insert(name.into(), data.into());
            names.insert(0, name.into());
        }
        let font = files
            .iter()
            .find_map(|file| Some((*file, std::fs::read(folder.join(file)).ok()?)));
        if let Some((name, bytes)) = font {
            let data = FontData::from_owned(bytes);
            fonts.font_data.insert(name.into(), data.into());
            names.insert(0, name.into());
        }
        let inter: Option<(&str, &'static [u8])> = match &family {
            FontFamily::Proportional => {
                Some(("Inter", include_bytes!("../assets/fonts/Inter-Regular.ttf")))
            }
            family if *family == semibold() => Some((
                "Inter-SemiBold",
                include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
            )),
            _ => None,
        };
        if let Some((name, bytes)) = inter {
            let data = FontData::from_static(bytes);
            fonts.font_data.insert(name.into(), data.into());
            names.insert(0, name.into());
        }
        fonts.families.insert(family, names);
    }
    fonts
}

#[cfg(test)]
pub fn theme_ready(ctx: &Context) -> bool {
    ctx.fonts(|fonts| fonts.definitions().families.contains_key(&semibold()))
}

pub const ROW_HEIGHT: f32 = 28.0;

pub fn apply_theme(ctx: &Context) {
    ctx.set_fonts(fonts(None));
    for theme in [Theme::Dark, Theme::Light] {
        color::use_theme(theme);
        ctx.style_mut_of(theme, set_style);
    }
    color::follow(ctx);
}

fn set_style(style: &mut egui::Style) {
    {
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(14.0, 7.0);
        for (text_style, size) in [
            (TextStyle::Small, 13.5),
            (TextStyle::Body, 15.0),
            (TextStyle::Button, 15.0),
        ] {
            style
                .text_styles
                .insert(text_style, FontId::proportional(size));
        }
        // Les libellés ne sont pas des champs de texte.
        style.interaction.selectable_labels = false;

        let visuals = &mut style.visuals;
        visuals.panel_fill = color::background();
        visuals.window_fill = color::card();
        visuals.window_stroke = Stroke::new(1.0, color::control());
        visuals.extreme_bg_color = color::sidebar();
        visuals.selection.bg_fill = color::accent().gamma_multiply(0.45);
        visuals.selection.stroke = Stroke::new(1.0, color::text());
        visuals.hyperlink_color = color::accent();

        let widgets = &mut visuals.widgets;
        for (state, fill) in [
            (&mut widgets.inactive, color::control()),
            (&mut widgets.hovered, color::control_hover()),
            (&mut widgets.active, color::control_hover()),
            (&mut widgets.open, color::control_hover()),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke = Stroke::new(1.0, color::text());
            state.corner_radius = CornerRadius::same(8);
        }
        widgets.noninteractive.fg_stroke = Stroke::new(1.0, color::text());
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, color::control());
    }
}

/// Lance un travail en arrière-plan qui réveille l'interface à la fin.
pub fn spawn<T: Send + 'static>(
    ctx: &Context,
    work: impl FnOnce(&Progress) -> T + Send + 'static,
) -> Task<T> {
    let ctx = ctx.clone();
    Task::spawn(move || ctx.request_repaint(), work)
}

/// Fait choisir un dossier à l'utilisateur.
pub fn pick_folder() -> Option<PathBuf> {
    let chosen = rfd::FileDialog::new().pick_folder();
    leave_folder();
    chosen
}

pub fn pick_file() -> Option<PathBuf> {
    let chosen = rfd::FileDialog::new().pick_file();
    leave_folder();
    chosen
}

pub fn title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(28.0).family(semibold()));
    ui.label(muted(subtitle));
    ui.add_space(14.0);
}

pub fn muted(text: impl Into<String>) -> RichText {
    RichText::new(text).color(color::muted())
}

pub fn card<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
    card_filled(ui, color::card(), content)
}

/// Zone où un clic n'importe où équivaut à cocher sa case. Renvoie `true` après ce clic ;
/// les boutons et les cases qu'elle contient gardent les leurs.
pub fn clickable(ui: &mut Ui, enabled: bool, content: impl FnOnce(&mut Ui, bool)) -> bool {
    // Pas d'arrêt au clavier : la case s'en charge déjà.
    let sense = if enabled {
        Sense::CLICK
    } else {
        Sense::hover()
    };
    let area = ui.scope_builder(egui::UiBuilder::new().sense(sense), |ui| {
        let hovered = enabled && ui.response().contains_pointer();
        content(ui, hovered);
    });
    enabled && area.response.clicked()
}

/// Carte avec une case à cocher, cliquable en entier.
pub fn choice_card(ui: &mut Ui, enabled: bool, content: impl FnOnce(&mut Ui)) -> bool {
    clickable(ui, enabled, |ui, hovered| {
        let fill = if hovered {
            color::card_hover()
        } else {
            color::card()
        };
        card_filled(ui, fill, content);
    })
}

/// Case à cocher bien visible, même vide.
pub fn checkbox(ui: &mut Ui, checked: &mut bool, label: impl Into<WidgetText>) -> Response {
    const SIDE: f32 = 20.0;
    const GAP: f32 = 9.0;
    let label: WidgetText = label.into();
    let name = label.text().to_owned();
    let text = (!name.is_empty()).then(|| {
        let wrap = Some(egui::TextWrapMode::Extend);
        label.into_galley(ui, wrap, f32::INFINITY, TextStyle::Body)
    });
    let text_size = text.as_ref().map_or(vec2(0.0, 0.0), |t| t.size());
    let gap = if text.is_some() { GAP } else { 0.0 };
    let size = vec2(SIDE + gap + text_size.x, text_size.y.max(SIDE));
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *checked = !*checked;
        response.mark_changed();
    }
    let (enabled, on) = (ui.is_enabled(), *checked);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, &name));

    let center = rect.left_center() + vec2(SIDE / 2.0, 0.0);
    let square = egui::Rect::from_center_size(center, vec2(SIDE, SIDE)).shrink(1.0);
    let painter = ui.painter();
    if on {
        painter.rect_filled(square, 5, color::accent());
        let at = |x: f32, y: f32| square.min + vec2(x, y) * square.width();
        let tick = vec![at(0.24, 0.52), at(0.43, 0.71), at(0.77, 0.31)];
        let stroke = Stroke::new(2.2, color::on_accent());
        painter.add(egui::Shape::line(tick, stroke));
    } else {
        painter.rect_filled(square, 5, color::background());
    }
    let edge = if on || response.hovered() || response.has_focus() {
        color::accent()
    } else {
        color::muted()
    };
    let width = if response.has_focus() { 2.5 } else { 1.5 };
    let stroke = Stroke::new(width, edge);
    painter.rect_stroke(square, 5, stroke, egui::StrokeKind::Middle);
    if let Some(text) = text {
        let left = pos2(square.right() + GAP, rect.center().y - text.size().y / 2.0);
        painter.galley(left, text, color::text());
    }
    response
}

/// Rond d'un choix unique, bien visible. Le clic est celui de la carte qui l'entoure.
pub fn radio(ui: &mut Ui, selected: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
    let edge = if selected {
        color::accent()
    } else {
        color::muted()
    };
    let painter = ui.painter();
    painter.circle_stroke(rect.center(), 8.5, Stroke::new(1.5, edge));
    if selected {
        painter.circle_filled(rect.center(), 4.5, edge);
    }
}

/// Barre fixe en bas d'une page : ce qui est coché à gauche, les boutons à droite. À
/// dessiner avant la liste, qui prend la place restante.
pub fn action_bar(ui: &mut Ui, summary: &str, buttons: impl FnOnce(&mut Ui)) {
    let frame = Frame::new().inner_margin(egui::Margin {
        top: 14,
        ..Default::default()
    });
    egui::Panel::bottom("actions")
        .resizable(false)
        .frame(frame)
        .show(ui, |ui| {
            let size = vec2(ui.available_width(), 40.0);
            ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                buttons(ui);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let summary = RichText::new(summary).size(16.0).family(semibold());
                    ui.add(Label::new(summary).truncate());
                });
            });
        });
}

/// Résumé de ce qui est coché, pour la barre du bas.
pub fn chosen(count: u64, noun: &str) -> String {
    if count == 0 {
        tr!("Rien n'est coché").to_owned()
    } else {
        tr!("Coché : {}", count_of(count, noun))
    }
}

/// Au centre d'une page encore vide : à quoi elle sert, et par quoi commencer.
pub fn empty_page(
    ui: &mut Ui,
    image: char,
    title: &str,
    text: &str,
    buttons: impl FnOnce(&mut Ui),
) {
    ui.add_space((ui.available_height() * 0.16).max(12.0));
    ui.vertical_centered(|ui| {
        ui.label(icon(image, 46.0).color(color::accent()));
        ui.add_space(10.0);
        ui.label(RichText::new(title).font(title_font()));
        ui.add_space(2.0);
        ui.scope(|ui| {
            ui.set_max_width(520.0);
            ui.label(muted(text));
        });
        ui.add_space(14.0);
        buttons(ui);
    });
}

fn card_filled<R>(ui: &mut Ui, fill: Color32, content: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, color::border()))
        .corner_radius(12)
        .inner_margin(16)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui)
        })
        .inner
}

/// Élément que l'utilisateur vient de lâcher sur la fenêtre, et s'il en tient un au-dessus.
pub fn dropped(ui: &Ui) -> (Option<PathBuf>, bool) {
    ui.input(|input| {
        let mut files = input.raw.dropped_files.iter();
        (
            files.next().map(|f| f.path().to_path_buf()),
            !input.raw.hovered_files.is_empty(),
        )
    })
}

fn title_font() -> FontId {
    FontId::new(20.0, semibold())
}

/// Hauteur prise par les lignes suivantes d'un texte trop long pour une seule.
pub fn extra_height(ui: &Ui, text: &str, font: FontId, width: f32) -> f32 {
    let galley = (ui.painter()).layout(text.to_owned(), font, color::muted(), width);
    let first = galley.rows.first().map_or(0.0, |row| row.size.y);
    galley.size().y - first
}

/// Grande zone où lâcher un fichier ou un dossier, ou le choisir avec un bouton. `height`
/// convient à un titre et un texte d'une seule ligne.
pub fn drop_zone(
    ui: &mut Ui,
    height: f32,
    hovering: bool,
    image: char,
    title: &str,
    text: &str,
    buttons: impl FnOnce(&mut Ui),
) {
    let extra = [
        (title, title_font()),
        (text, TextStyle::Body.resolve(ui.style())),
    ]
    .map(|(text, font)| extra_height(ui, text, font, ui.available_width() - 48.0));
    let height = height + extra[0] + extra[1];
    let size = vec2(ui.available_width(), height);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let (fill, tint) = if hovering {
        (color::card_hover(), color::accent())
    } else {
        (color::card(), color::muted())
    };
    ui.painter().rect_filled(rect, 12, fill);
    // Windows interdit de glisser un fichier vers un logiciel administrateur.
    if !winapi::is_admin() {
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
    place(
        ui,
        rect.shrink(24.0),
        Layout::top_down(Align::Center),
        |ui| {
            ui.add_space(16.0);
            ui.label(icon(image, 40.0).color(color::accent()));
            ui.add_space(8.0);
            let title = if hovering {
                tr!("Lâchez-le ici.")
            } else {
                title
            };
            ui.label(RichText::new(title).size(20.0).family(semibold()));
            ui.label(muted(text));
            ui.add_space(14.0);
            buttons(ui);
        },
    );
}

/// Liste des endroits où chercher. Renvoie le nouveau choix ; un chemin vide désigne tous
/// les disques.
pub fn place_choice(ui: &mut Ui, id: &str, current: &Path, drives: &[PathBuf]) -> Option<PathBuf> {
    let mut chosen = None;
    let mut browse = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(places::friendly(current))
        .width(260.0)
        .height(420.0)
        .truncate()
        .show_ui(ui, |ui| {
            let home = std::env::home_dir().into_iter();
            let folders = places::personal_folders().iter().map(|(_, p)| p.clone());
            let all = std::iter::once(PathBuf::new());
            for folder in all.chain(drives.iter().cloned()).chain(home).chain(folders) {
                let label = places::friendly(&folder);
                if ui.selectable_label(folder == current, label).clicked() {
                    chosen = Some(folder);
                }
            }
            ui.separator();
            browse = ui.selectable_label(false, tr!("Autre dossier…")).clicked();
        });
    if browse {
        chosen = pick_folder();
    }
    chosen
}

/// Bandeau d'information ou d'avertissement.
pub fn notice(ui: &mut Ui, tint: Color32, text: &str) {
    Frame::new()
        .fill(tint.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0, tint.gamma_multiply(0.5)))
        .corner_radius(10)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).color(tint));
        });
}

/// Remplit un emplacement déjà réservé, sans déplacer la suite de la page.
pub fn place(ui: &mut Ui, rect: egui::Rect, layout: Layout, content: impl FnOnce(&mut Ui)) {
    let place = egui::UiBuilder::new().max_rect(rect).layout(layout);
    content(&mut ui.new_child(place));
}

/// Retour en arrière : touche Retour arrière, ou bouton du côté de la souris.
pub fn wants_back(ui: &Ui) -> bool {
    !ui.ctx().egui_wants_keyboard_input()
        && ui.input(|input| {
            input.key_pressed(egui::Key::Backspace)
                || input.pointer.button_pressed(egui::PointerButton::Extra1)
        })
}

/// Petit titre de rubrique.
pub fn section(ui: &mut Ui, text: &str) {
    ui.label(muted(text).size(13.0).family(semibold()));
    ui.add_space(2.0);
}

/// Icône dans un carré teinté.
pub fn tile(ui: &mut Ui, icon: char, tint: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 10, tint.gamma_multiply(0.16));
    let font = FontId::new(18.0, icons());
    ui.painter()
        .text(rect.center(), Align2::CENTER_CENTER, icon, font, tint);
}

/// Jauge ronde, avec le pourcentage au centre.
pub fn ring(ui: &mut Ui, size: f32, fraction: f32, tint: Color32) {
    const THICKNESS: f32 = 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    let radius = (size - THICKNESS) / 2.0;
    let center = rect.center();
    ui.painter()
        .circle_stroke(center, radius, Stroke::new(THICKNESS, color::control()));
    let fraction = fraction.clamp(0.0, 1.0);
    let steps = (fraction * 72.0).ceil().max(1.0) as usize;
    let points = (0..=steps).map(|step| {
        let turn = fraction * step as f32 / steps as f32 - 0.25;
        center + radius * egui::Vec2::angled(turn * std::f32::consts::TAU)
    });
    let line = egui::Shape::line(points.collect(), Stroke::new(THICKNESS, tint));
    ui.painter().add(line);
    let text = format!("{:.0} %", fraction * 100.0);
    let font = FontId::new(13.0, semibold());
    ui.painter()
        .text(center, Align2::CENTER_CENTER, text, font, color::text());
}

pub fn nav_button(ui: &mut Ui, selected: bool, icon: char, label: &str) -> Response {
    let size = vec2(ui.available_width(), 40.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, label));
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let active = ui.ctx().animate_bool(response.id.with("active"), selected);
    let painter = ui.painter();
    painter.rect_filled(rect, 9, color::control().gamma_multiply(0.5 * hover));
    painter.rect_filled(rect, 9, color::accent().gamma_multiply(0.15 * active));
    let mark = egui::Rect::from_center_size(
        rect.left_center() + vec2(2.0, 0.0),
        vec2(3.0, 18.0 * active),
    );
    painter.rect_filled(mark, 2, color::accent());
    let (tint, text, family) = if selected {
        (color::accent(), color::text(), semibold())
    } else {
        (color::muted(), color::muted(), FontFamily::Proportional)
    };
    let left = rect.left_center();
    let font = FontId::new(16.0, icons());
    painter.text(
        left + vec2(22.0, 0.0),
        Align2::CENTER_CENTER,
        icon,
        font,
        tint,
    );
    let font = FontId::new(15.0, family);
    painter.text(
        left + vec2(42.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        font,
        text,
    );
    if response.has_focus() {
        let stroke = Stroke::new(1.0, color::accent());
        painter.rect_stroke(rect, 9, stroke, egui::StrokeKind::Inside);
    }
    response
}

/// Bouton clair, posé sur le bandeau coloré de l'accueil.
pub fn on_hero(label: &str) -> Button<'_> {
    let text = RichText::new(label).size(16.0).family(semibold());
    Button::new(text.color(color::hero_left())).fill(Color32::WHITE)
}

/// Second choix du bandeau : un simple contour.
pub fn on_hero_quiet(label: &str) -> Button<'_> {
    let text = RichText::new(label).size(16.0).family(semibold());
    Button::new(text.color(Color32::WHITE))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.5, Color32::WHITE))
}

pub fn primary(label: &str) -> Button<'_> {
    Button::new(
        RichText::new(label)
            .family(semibold())
            .color(color::on_accent()),
    )
    .fill(color::accent())
}

/// Bouton principal d'une page, impossible à manquer.
pub fn primary_large(label: &str) -> Button<'_> {
    let text = RichText::new(label).size(16.0).family(semibold());
    Button::new(text.color(color::on_accent())).fill(color::accent())
}

/// Réservé à ce qui ne peut pas être annulé.
pub fn danger(label: &str) -> Button<'_> {
    Button::new(
        RichText::new(label)
            .family(semibold())
            .color(color::on_danger()),
    )
    .fill(color::danger())
}

/// Peut-on annuler ce que fait un bouton, par exemple grâce à la Corbeille ?
#[derive(Clone, Copy, PartialEq)]
pub enum Effect {
    CanUndo,
    Forever,
}

/// Violet si l'on peut revenir en arrière, rouge sinon.
pub fn by_effect(label: &str, effect: Effect) -> Button<'_> {
    match effect {
        Effect::CanUndo => primary(label),
        Effect::Forever => danger(label),
    }
}

pub fn bar(ui: &mut Ui, width: f32, fraction: f32, tint: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 8.0), Sense::hover());
    paint_bar(ui, rect, fraction, tint);
}

pub fn paint_bar(ui: &Ui, rect: egui::Rect, fraction: f32, tint: Color32) {
    ui.painter().rect_filled(rect, 4, color::control());
    let mut filled = rect;
    filled.set_width(rect.width() * fraction.clamp(0.0, 1.0));
    if filled.width() >= 1.0 {
        ui.painter().rect_filled(filled, 4, tint);
    }
}

/// Roue d'attente. Celle d'egui redessine la fenêtre aussi vite que l'écran le permet, et
/// prendrait du temps de calcul à l'analyse.
pub fn spinner(ui: &mut Ui) {
    const FRAME: Duration = Duration::from_millis(66);
    let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    ui.ctx().request_repaint_after(FRAME);
    let turn = (ui.input(|input| input.time) % 1.2) as f32 / 1.2 * std::f32::consts::TAU;
    let points = (0..=20).map(|step| {
        let angle = turn + step as f32 / 20.0 * 4.4;
        rect.center() + egui::Vec2::angled(angle) * 7.0
    });
    let stroke = Stroke::new(2.0, ui.visuals().text_color());
    let line = egui::Shape::line(points.collect(), stroke);
    ui.painter().add(line);
}

/// À tenir à jour à chaque image : une page change quelque chose sur le PC.
pub fn set_working(ctx: &Context, working: bool) {
    ctx.data_mut(|data| data.insert_temp(Id::unique("travail-en-cours"), working));
}

/// Vrai tant que relancer Balai couperait un travail, sur cette page ou une autre.
pub fn is_working(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp(Id::unique("travail-en-cours"))) == Some(true)
}

/// Progression d'une tâche, avec un bouton pour l'annuler.
pub fn progress(ui: &mut Ui, progress: &Progress) {
    ui.ctx().request_repaint_after(Duration::from_millis(100));
    let files = progress.files.load(Relaxed);
    let bytes = progress.bytes.load(Relaxed);
    let total = progress.total_bytes.load(Relaxed);
    card(ui, |ui| {
        ui.horizontal(|ui| {
            spinner(ui);
            ui.label(RichText::new(lang::text(progress.stage())).family(semibold()));
            ui.label(muted(if total > 0 {
                tr!("{} sur {}", format_size(bytes), format_size(total))
            } else {
                format!("{}, {}", count_of(files, "fichier"), format_size(bytes))
            }));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if progress.cancelled() {
                    ui.label(muted(tr!("Arrêt en cours…")));
                } else if ui.button(tr!("Annuler")).clicked() {
                    progress.cancel();
                }
            });
        });
        if total > 0 {
            bar(
                ui,
                ui.available_width(),
                bytes as f32 / total as f32,
                color::accent(),
            );
        }
    });
}

/// Demande de confirmation. `Some(true)` si elle est acceptée, `Some(false)` si
/// elle est refusée, `None` tant que l'utilisateur n'a pas répondu.
pub fn confirm(
    ctx: &Context,
    title: &str,
    body: &str,
    action: &str,
    effect: Effect,
) -> Option<bool> {
    let frame = Frame::new()
        .fill(color::card())
        .stroke(Stroke::new(1.0, color::control_hover()))
        .corner_radius(14)
        .inner_margin(24);
    let modal = egui::Modal::new(Id::unique("confirmation"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(RichText::new(title).size(18.0).family(semibold()));
            ui.add_space(6.0);
            ui.label(body);
            ui.add_space(14.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(by_effect(action, effect)).clicked() {
                    Some(true)
                } else if ui.button(tr!("Annuler")).clicked() {
                    Some(false)
                } else {
                    None
                }
            })
            .inner
        });
    modal.inner.or(modal.should_close().then_some(false))
}

/// Texte aligné à droite dans une colonne de largeur fixe.
fn cell(ui: &mut Ui, width: f32, text: RichText) {
    ui.allocate_ui_with_layout(
        vec2(width, ROW_HEIGHT),
        Layout::right_to_left(Align::Center),
        |ui| {
            ui.set_min_width(width);
            ui.add(Label::new(text).truncate());
        },
    );
}

/// Ligne de hauteur fixe : `right` est posé depuis la droite, `left` prend le reste.
pub fn row(ui: &mut Ui, right: impl FnOnce(&mut Ui), left: impl FnOnce(&mut Ui)) {
    let size = vec2(ui.available_width(), ROW_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_height(ROW_HEIGHT);
        right(ui);
        ui.with_layout(Layout::left_to_right(Align::Center), left);
    });
}

/// Ligne décrivant un fichier. Sans `selected`, le fichier n'est pas supprimable.
/// Renvoie `true` si la case vient de changer.
pub fn file_row(
    ui: &mut Ui,
    selected: Option<&mut bool>,
    path: &Path,
    note: RichText,
    size: u64,
) -> bool {
    let mut changed = false;
    let choice = selected.is_some();
    let mut value = selected.as_deref().copied().unwrap_or_default();
    let clicked = clickable(ui, choice, |ui, hovered| {
        if hovered {
            let size = vec2(ui.available_width(), ROW_HEIGHT);
            let area = egui::Rect::from_min_size(ui.cursor().min, size);
            ui.painter().rect_filled(area, 6, color::card_hover());
        }
        row(
            ui,
            |ui| {
                if ui.small_button(tr!("Voir")).clicked() {
                    reveal(path);
                }
                cell(
                    ui,
                    76.0,
                    RichText::new(format_size(size)).family(semibold()),
                );
                cell(ui, 112.0, note);
            },
            |ui| {
                let check = ui
                    .add_enabled_ui(choice, |ui| checkbox(ui, &mut value, ""))
                    .inner;
                changed = check.changed();
                check.on_disabled_hover_text(tr!("Fichier nécessaire à Windows ou à un logiciel"));
                let full = path.display().to_string();
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let folder = places::friendly(path.parent().unwrap_or(path));
                ui.add(Label::new(name.into_owned()).truncate())
                    .on_hover_text(full);
                ui.label(muted(keep_end(ui, &folder)).small());
            },
        );
    });
    if clicked {
        value = !value;
    }
    if let Some(selected) = selected {
        *selected = value;
    }
    changed || clicked
}

/// Raccourcit un chemin par le début : deux copies diffèrent surtout par la fin.
fn keep_end(ui: &Ui, folder: &str) -> String {
    let font = TextStyle::Small.resolve(ui.style());
    let width = |text: &str| {
        let galley = ui
            .painter()
            .layout_no_wrap(text.to_owned(), font.clone(), color::muted());
        galley.size().x
    };
    let mut text = folder.to_owned();
    let mut rest = folder;
    while width(&text) > ui.available_width() {
        // Un seul nom, trop long : le texte sera coupé au bord de la colonne.
        let Some((_, end)) = rest.split_once(places::separator()) else {
            break;
        };
        rest = end;
        text = format!("…{}{rest}", places::separator());
    }
    text
}

/// Choix d'une taille dans une liste.
pub fn size_choice(ui: &mut Ui, id: &str, value: &mut u64, choices: &[u64]) -> bool {
    let before = *value;
    egui::ComboBox::from_id_salt(id)
        .selected_text(format_size(*value))
        .width(80.0)
        .show_ui(ui, |ui| {
            for &choice in choices {
                ui.selectable_value(value, choice, format_size(choice));
            }
        });
    *value != before
}
