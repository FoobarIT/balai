//! Vue en bulles : le dossier affiché au centre, ses plus gros sous-dossiers
//! autour, et leurs propres sous-dossiers au bout des branches.

use crate::engine::places;
use crate::engine::scan::{Link, LinkState, Node};
use crate::engine::util::{count_of, format_size, open_folder};
use crate::tr;
use crate::ui::{color, muted, semibold};
use eframe::egui::{
    Color32, CursorIcon, FontId, Id, Painter, Pos2, Rect, Response, RichText, Role, Sense, Shape,
    Stroke, Ui, Vec2, WidgetInfo, pos2, text::LayoutJob, vec2,
};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Detail {
    Simple,
    Normal,
    Full,
}

impl Detail {
    /// Nombre de branches, de petites bulles par branche, et taille des bulles.
    fn amounts(self) -> (usize, usize, f32) {
        match self {
            Self::Simple => (5, 0, 1.15),
            Self::Normal => (8, 4, 1.0),
            Self::Full => (14, 6, 0.88),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tint {
    /// Une couleur par branche.
    Folder,
    /// Du violet au rouge, selon la place occupée.
    Weight,
}

/// Réglages de la carte, mémorisés.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MapOptions {
    pub detail: Detail,
    pub tint: Tint,
    /// Écrit aussi le nom des petites bulles.
    pub names: bool,
    /// Dessine les liens entre dossiers.
    pub links: bool,
    /// Affiche la liste des liens à droite.
    pub list: bool,
    /// Fait bouger les liens, les points lumineux et les halos.
    pub animated: bool,
}

impl Default for MapOptions {
    fn default() -> Self {
        Self {
            detail: Detail::Normal,
            tint: Tint::Folder,
            names: true,
            links: true,
            list: false,
            animated: true,
        }
    }
}

const KEY: &str = "carte";

impl MapOptions {
    pub fn load(storage: &dyn eframe::Storage) -> Self {
        let text = storage.get_string(KEY).unwrap_or_default();
        let words: Vec<&str> = text.split(' ').collect();
        let has = |word| words.contains(&word);
        // Absent, ou écrit par autre chose que nous : réglages d'origine.
        if !has("v1") {
            return Self::default();
        }
        Self {
            detail: if has("simple") {
                Detail::Simple
            } else if has("complet") {
                Detail::Full
            } else {
                Detail::Normal
            },
            tint: if has("poids") {
                Tint::Weight
            } else {
                Tint::Folder
            },
            names: has("noms"),
            links: has("liens"),
            list: has("liste"),
            animated: !has("fixe"),
        }
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        let words = [
            (true, "v1"),
            (self.detail == Detail::Simple, "simple"),
            (self.detail == Detail::Full, "complet"),
            (self.tint == Tint::Weight, "poids"),
            (self.names, "noms"),
            (self.links, "liens"),
            (self.list, "liste"),
            (!self.animated, "fixe"),
        ];
        let words = words.iter().filter(|(on, _)| *on).map(|(_, word)| *word);
        storage.set_string(KEY, words.collect::<Vec<_>>().join(" "));
    }
}

/// À partir de ce rayon, le nom tient dans la bulle.
const NAMED: f32 = 23.0;

pub enum Move {
    /// Entre dans un sous-dossier, ou dans un sous-dossier de celui-ci.
    Enter(Vec<String>),
    Up,
    /// Montre ces liens ; aucun : ferme la fiche.
    Links(Vec<Link>),
}

/// Ce que montre la carte.
pub struct Scene<'a> {
    pub node: &'a Node,
    /// Nom écrit au centre.
    pub title: &'a str,
    pub path: &'a Path,
    pub can_go_up: bool,
    pub options: MapOptions,
    pub links: &'a [&'a Link],
    /// Liens à mettre en valeur : survolé dans la liste, ou montrés par la fiche.
    pub focus: &'a [Link],
}

struct Bubble {
    name: String,
    size: u64,
    /// Inconnu pour un regroupement.
    files: Option<u64>,
    radius: f32,
    pos: Pos2,
    /// Place idéale, quand aucune autre bulle ne gêne.
    anchor: Pos2,
    tint: Color32,
    /// Chemin à partir du dossier affiché ; vide si la bulle n'en est pas un.
    path: Vec<String>,
    /// Bulle d'où part la branche.
    parent: usize,
}

pub fn show(ui: &mut Ui, scene: &Scene) -> Option<Move> {
    let size = ui.available_size();
    let (area, background) = ui.allocate_exact_size(size.max(vec2(320.0, 260.0)), Sense::CLICK);
    let animated = scene.options.animated;
    let (time, minimized) = ui.input(|i| (i.time, i.viewport().minimized == Some(true)));
    // Sans animation, le temps reste à zéro : tout est dessiné à la même place.
    let time = if animated { time } else { 0.0 };
    let beat = time as f32;
    if animated && !minimized {
        let pause = std::time::Duration::from_millis(50);
        ui.ctx().request_repaint_after(pause);
    }
    let bubbles = layout(scene.node, scene.title, scene.options, area.shrink(6.0));
    let key = place_key(scene.path);
    let grown = growth(ui, &key);
    let center = area.center();
    let at = |pos: Pos2| center + (pos - center) * grown;

    // D'abord la souris : ce qu'elle survole change la couleur des traits.
    let responses: Vec<Response> = bubbles
        .iter()
        .enumerate()
        .map(|(index, bubble)| {
            // Carré inscrit : deux bulles voisines ne se disputent jamais un clic.
            let side = Vec2::splat(bubble.radius * grown * 1.6);
            let rect = Rect::from_center_size(at(bubble.pos), side);
            let sense = if clickable(bubble, index, scene) {
                Sense::click()
            } else {
                Sense::hover()
            };
            let id = ui.scope_id().with((&key, index));
            let response = ui.interact(rect, id, sense);
            let enabled = ui.is_enabled();
            response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &bubble.name));
            response
        })
        .collect();
    let hovered = responses.iter().position(Response::hovered);

    let places = Places::new(scene.path, &bubbles);
    let counts = places.counts(bubbles.len(), scene.links);
    let lines = if scene.options.links {
        places.lines(scene.links, scene.focus)
    } else {
        Vec::new()
    };
    // Au centre, tout est concerné : inutile d'atténuer quoi que ce soit.
    let active = hovered.filter(|&index| index > 0);
    let branch = |i: usize| match bubbles[i].parent {
        0 => i,
        parent => parent,
    };
    let concerned = |index: usize| {
        active.is_none_or(|active| {
            index == 0
                || branch(index) == branch(active)
                || lines.iter().any(|l| l.touches(index) && l.touches(active))
        })
    };

    let painter = ui.painter_at(area);
    for (index, bubble) in bubbles.iter().enumerate().skip(1) {
        let parent = &bubbles[bubble.parent];
        let width = if bubble.parent == 0 { 3.0 } else { 1.5 };
        let (width, strength) = match active {
            Some(_) if concerned(index) => (width + 1.0, 1.0),
            Some(_) => (width, 0.2),
            None => (width, 0.55),
        };
        let stroke = Stroke::new(width, bubble.tint.gamma_multiply(strength));
        painter.line_segment([at(parent.pos), at(bubble.pos)], stroke);
        if bubble.parent == 0 && animated {
            let way = (beat * 0.2 + index as f32 * 0.37).fract();
            let spot = at(parent.pos) + (at(bubble.pos) - at(parent.pos)) * way;
            let light = strength * (way * TAU / 2.0).sin();
            painter.circle_filled(spot, 3.5, bubble.tint.gamma_multiply(light));
        }
    }
    let ends: Vec<(usize, usize)> = lines.iter().map(|l| (l.from, l.to)).collect();
    let bends = routes(ui, &bubbles, &ends, area);
    let curves: Vec<Vec<Pos2>> = ends
        .iter()
        .zip(&bends)
        .map(|(&(from, to), bend)| {
            let ends = [&bubbles[from], &bubbles[to]];
            link_points(ends.map(|b| (at(b.pos), b.radius * grown)), center, *bend)
        })
        .collect();
    // Traits sous la souris, du plus proche au plus loin, si elle n'est pas sur une bulle.
    let mouse = background.hover_pos().filter(|_| hovered.is_none());
    let pointed = mouse.map_or(Vec::new(), |mouse| lines_at(mouse, &curves));
    for (index, (line, curve)) in lines.iter().zip(&curves).enumerate() {
        let bright = pointed.contains(&index) || line.focused;
        let strength = match active {
            _ if bright => 1.0,
            _ if !pointed.is_empty() || !scene.focus.is_empty() => 0.3,
            Some(active) if !line.touches(active) => 0.2,
            _ => 0.9,
        };
        let to = at(bubbles[line.to].pos);
        draw_link(&painter, curve, to, strength, bright, time);
    }

    let mut chosen = None;
    if background.clicked() {
        // À côté d'un trait, la liste est vide : la fiche se ferme.
        let links = pointed.iter().flat_map(|&index| &lines[index].links);
        chosen = Some(Move::Links(links.map(|link| (*link).clone()).collect()));
    }
    if !pointed.is_empty() {
        background
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_ui_at_pointer(|ui| {
                for &index in &pointed {
                    let line = &lines[index];
                    let (from, to) = (&bubbles[line.from].name, &bubbles[line.to].name);
                    let title = tr!("De « {} » vers « {} »", from, to);
                    ui.label(RichText::new(title).family(semibold()));
                    ui.label(count_of(line.links.len() as u64, "lien"));
                }
                ui.label(muted(tr!("Cliquez pour en savoir plus")));
            });
    }

    let mut labels: Vec<Rect> = Vec::new();
    for (index, (bubble, response)) in bubbles.iter().zip(responses).enumerate() {
        let (pos, radius) = (at(bubble.pos), bubble.radius * grown);
        let can_click = clickable(bubble, index, scene);
        let hover = ui
            .ctx()
            .animate_bool(response.id, response.hovered() && can_click);
        let faded = !concerned(index);
        if bubble.parent == 0 && !faded {
            let breath = (beat * 1.5 + index as f32).sin();
            let wide = if index == 0 { 14.0 } else { 6.0 } + 2.5 * breath;
            painter.circle_filled(pos, radius + wide, bubble.tint.gamma_multiply(0.14));
        }
        paint(&painter, bubble, pos, radius, index == 0, hover, faded);
        let outside = bubble.parent != 0 && bubble.radius < NAMED;
        if scene.options.names && outside && grown == 1.0 && !faded {
            small_label(&painter, bubble, area, &bubbles, &mut labels);
        }
        let (leaving, broken) = counts[index];
        if scene.options.links && broken > 0 {
            let dot = pos + Vec2::angled(-TAU / 8.0) * radius;
            let edge = Stroke::new(2.0, color::background());
            painter.circle(dot, 6.0, color::danger(), edge);
        }
        // « Tous mes disques » n'est pas un vrai dossier.
        if !bubble.path.is_empty() || index == 0 && !scene.path.as_os_str().is_empty() {
            let mut folder = scene.path.to_path_buf();
            folder.extend(&bubble.path);
            response.context_menu(|ui| folder_menu(ui, &folder));
        }
        if response.clicked() {
            chosen = Some(if index == 0 {
                Move::Up
            } else {
                Move::Enter(bubble.path.clone())
            });
        }
        response.on_hover_ui(|ui| {
            ui.label(RichText::new(&bubble.name).family(semibold()));
            let size = format_size(bubble.size);
            if index == 0 {
                ui.label(size);
            } else {
                let share = bubble.size as f64 * 100.0 / scene.node.size.max(1) as f64;
                let share = format!("{share:.0}");
                ui.label(tr!("{}, soit {} % de ce dossier", size, share));
            }
            if let Some(files) = bubble.files {
                ui.label(count_of(files, "fichier"));
            }
            if leaving > 0 {
                ui.label(count_of(leaving, "lien"));
            }
            if broken > 0 {
                let text = tr!("Liens cassés : {}", broken);
                ui.label(RichText::new(text).color(color::danger()));
            }
            if can_click {
                ui.label(muted(if index == 0 {
                    tr!("Cliquez pour revenir en arrière")
                } else {
                    tr!("Cliquez pour voir ce qu'il contient")
                }));
            }
        });
    }
    chosen
}

fn clickable(bubble: &Bubble, index: usize, scene: &Scene) -> bool {
    if index == 0 {
        scene.can_go_up
    } else {
        !bubble.path.is_empty()
    }
}

/// Menu du clic droit.
fn folder_menu(ui: &mut Ui, folder: &Path) {
    if ui.button(tr!("Ouvrir dans l'Explorateur")).clicked() {
        open_folder(folder);
        ui.close();
    }
    if ui.button(tr!("Copier le chemin")).clicked() {
        ui.ctx().copy_text(folder.display().to_string());
        ui.close();
    }
}

// ---------------------------------------------------------------------- Liens

/// Chemin comparable : Windows ne distingue pas les majuscules.
fn place_key(path: &Path) -> String {
    let text = path.to_string_lossy().to_lowercase();
    text.trim_end_matches('\\').to_owned()
}

/// Retrouve la bulle qui représente un dossier.
struct Places {
    center: String,
    bubbles: HashMap<String, usize>,
    /// Bulle « Autres », pour les dossiers trop petits pour avoir la leur.
    others: Option<usize>,
}

struct Line<'a> {
    from: usize,
    to: usize,
    focused: bool,
    /// Liens que ce trait représente.
    links: Vec<&'a Link>,
}

impl Line<'_> {
    fn touches(&self, index: usize) -> bool {
        self.from == index || self.to == index
    }
}

impl Places {
    fn new(center_path: &Path, bubbles: &[Bubble]) -> Self {
        let mut places = Self {
            center: place_key(center_path),
            bubbles: HashMap::new(),
            others: None,
        };
        for (index, bubble) in bubbles.iter().enumerate().skip(1) {
            if bubble.path.is_empty() {
                places.others = Some(index);
            } else {
                let mut folder = PathBuf::from(center_path);
                folder.extend(&bubble.path);
                places.bubbles.insert(place_key(&folder), index);
            }
        }
        places
    }

    /// Plus petite bulle contenant ce dossier ; `None` s'il est hors de la carte.
    fn find(&self, folder: &str) -> Option<usize> {
        let mut key = folder;
        loop {
            if let Some(index) = self.bubbles.get(key) {
                return Some(*index);
            }
            if key == self.center {
                let hidden = folder != self.center;
                return Some(self.others.filter(|_| hidden).unwrap_or(0));
            }
            key = key.rsplit_once('\\')?.0;
        }
    }

    /// Un lien est rangé dans un dossier : c'est de lui que part le trait.
    fn source(&self, link: &Link) -> Option<usize> {
        self.find(&place_key(link.path.parent()?))
    }

    /// Traits à dessiner, sans doublon.
    fn lines<'a>(&self, links: &[&'a Link], focus: &[Link]) -> Vec<Line<'a>> {
        let mut lines: Vec<Line> = Vec::new();
        for &link in links.iter().filter(|l| l.state == LinkState::Active) {
            let ends = self.source(link).zip(self.find(&place_key(&link.target)));
            let Some((from, to)) = ends.filter(|(from, to)| from != to) else {
                continue;
            };
            let focused = focus.contains(link);
            match lines.iter_mut().find(|l| l.from == from && l.to == to) {
                Some(line) => {
                    line.focused |= focused;
                    line.links.push(link);
                }
                None => lines.push(Line {
                    from,
                    to,
                    focused,
                    links: vec![link],
                }),
            }
        }
        lines
    }

    /// Pour chaque bulle : les liens qui y sont rangés, et ceux d'entre eux qui sont cassés.
    fn counts(&self, bubbles: usize, links: &[&Link]) -> Vec<(u64, u64)> {
        let mut counts = vec![(0, 0); bubbles];
        for link in links {
            if let Some(index) = self.source(link) {
                counts[index].0 += 1;
                counts[index].1 += u64::from(link.state == LinkState::Broken);
            }
        }
        counts
    }
}

/// Courbe d'un lien : seulement la partie visible, entre les bords des deux bulles.
/// `bend` dit de combien elle s'écarte de la ligne droite, vers l'extérieur si positif.
fn link_points(ends: [(Pos2, f32); 2], center: Pos2, bend: f32) -> Vec<Pos2> {
    let [(from, from_radius), (to, to_radius)] = ends;
    let middle = from + (to - from) / 2.0;
    let side = (to - from).rot90();
    let side = if side.dot(middle - center) < 0.0 {
        -side
    } else {
        side
    };
    let bend = middle + side * bend;
    let point = |t: f32| {
        let first = from + (bend - from) * t;
        let second = bend + (to - bend) * t;
        first + (second - first) * t
    };
    (0..=48)
        .map(|step| point(step as f32 / 48.0))
        .filter(|p| p.distance(from) > from_radius + 2.0 && p.distance(to) > to_radius + 9.0)
        .collect()
}

/// Distance à laquelle la souris attrape un trait.
const REACH: f32 = 8.0;

/// Traits assez proches de la souris, le plus proche d'abord.
fn lines_at(mouse: Pos2, curves: &[Vec<Pos2>]) -> Vec<usize> {
    let distances = curves.iter().map(|curve| distance_to(mouse, curve));
    let near = distances.enumerate().filter(|(_, d)| *d < REACH);
    let mut near: Vec<(usize, f32)> = near.collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near.into_iter().map(|(index, _)| index).collect()
}

/// Courbure de chaque trait, recalculée seulement quand la carte change.
fn routes(ui: &Ui, bubbles: &[Bubble], ends: &[(usize, usize)], area: Rect) -> Vec<f32> {
    let mut hasher = DefaultHasher::new();
    ends.hash(&mut hasher);
    for bubble in bubbles {
        [bubble.pos.x, bubble.pos.y, bubble.radius]
            .map(f32::to_bits)
            .hash(&mut hasher);
    }
    let key = hasher.finish();
    let id = Id::unique("map-routes");
    if let Some((known, bends)) = ui.data(|d| d.get_temp::<(u64, Vec<f32>)>(id))
        && known == key
    {
        return bends;
    }
    let bends = find_routes(bubbles, ends, area);
    ui.data_mut(|d| d.insert_temp(id, (key, bends.clone())));
    bends
}

/// Choisit pour chaque trait le chemin le plus dégagé : ni derrière une bulle, ni sur un
/// autre trait, ni hors de la carte, et assez long pour être cliqué.
fn find_routes(bubbles: &[Bubble], ends: &[(usize, usize)], area: Rect) -> Vec<f32> {
    /// De la courbe la plus naturelle à la plus large.
    const BENDS: [f32; 20] = [
        0.35, 0.2, 0.5, -0.2, -0.35, 0.7, -0.5, 0.9, -0.7, 1.2, -0.9, 1.6, -1.2, -1.6, 2.2, -2.2,
        3.0, -3.0, 4.0, -4.0,
    ];
    /// En dessous de cette longueur visible, un trait est difficile à cliquer.
    const SHORT: f32 = 50.0;
    // Les plus courts d'abord : ce sont eux qui ont le moins de choix.
    let mut order: Vec<usize> = (0..ends.len()).collect();
    let span = |&index: &usize| {
        let (from, to) = ends[index];
        bubbles[from].pos.distance(bubbles[to].pos)
    };
    order.sort_by(|a, b| span(a).total_cmp(&span(b)));
    let space = area.shrink(6.0);
    let mut drawn: Vec<Pos2> = Vec::new();
    let mut bends = vec![BENDS[0]; ends.len()];
    for index in order {
        let (from, to) = ends[index];
        let tips = [&bubbles[from], &bubbles[to]].map(|b| (b.pos, b.radius));
        let rate = |bend: f32| {
            let points = link_points(tips, area.center(), bend);
            let (mut free, mut blocked) = (0.0, 0.0);
            for piece in points.windows(2) {
                let (point, length) = (piece[0], piece[0].distance(piece[1]));
                let hidden = !space.contains(point)
                    || bubbles
                        .iter()
                        .any(|b| point.distance(b.pos) < b.radius + 5.0)
                    || drawn.iter().any(|d| d.distance(point) < 2.0 * REACH);
                if hidden {
                    blocked += length;
                } else {
                    free += length;
                }
            }
            bend.abs() * 4.0 + blocked / 4.0 + 60.0 * (1.0 - free / SHORT).max(0.0)
        };
        let costs = BENDS.map(|bend| (bend, rate(bend)));
        let best = costs.into_iter().min_by(|a, b| a.1.total_cmp(&b.1));
        bends[index] = best.map_or(BENDS[0], |(bend, _)| bend);
        let points = link_points(tips, area.center(), bends[index]);
        drawn.extend(points.iter().step_by(2));
    }
    bends
}

/// Distance entre la souris et une courbe.
fn distance_to(mouse: Pos2, points: &[Pos2]) -> f32 {
    let distances = points.windows(2).map(|ends| {
        let along = ends[1] - ends[0];
        let t = (mouse - ends[0]).dot(along) / along.length_sq().max(0.01);
        mouse.distance(ends[0] + along * t.clamp(0.0, 1.0))
    });
    distances.fold(f32::INFINITY, f32::min)
}

/// Pointillés qui avancent vers le vrai dossier, avec une flèche au bout.
fn draw_link(painter: &Painter, points: &[Pos2], to: Pos2, strength: f32, bright: bool, time: f64) {
    const DASH: f32 = 6.0;
    const GAP: f32 = 5.0;
    const SPEED: f64 = 22.0;
    let Some(last) = points.last() else { return };
    let tint = color::link().gamma_multiply(strength);
    if bright {
        let glow = Stroke::new(10.0, tint.gamma_multiply(0.2));
        painter.add(Shape::line(points.to_vec(), glow));
    }
    let stroke = Stroke::new(if bright { 3.0 } else { 2.0 }, tint);
    // Décalage négatif : le premier tiret sort de sous la bulle, sans à-coup.
    let step = f64::from(DASH + GAP);
    let offset = ((time * SPEED).rem_euclid(step) - step) as f32;
    let dashes = Shape::dashed_line_with_offset(points, stroke, &[DASH], &[GAP], offset);
    painter.extend(dashes);
    let forward = (to - *last).normalized();
    let side = forward.rot90() * 4.5;
    let arrow = vec![*last + forward * 8.0, *last + side, *last - side];
    painter.add(Shape::convex_polygon(arrow, tint, Stroke::NONE));
}

/// De 0,6 à 1 : les bulles s'écartent du centre quand on change de dossier.
fn growth(ui: &Ui, key: &str) -> f32 {
    const SECONDS: f64 = 0.22;
    let id = Id::unique("map-opened");
    let now = ui.input(|i| i.time);
    let opened: Option<(String, f64)> = ui.data(|d| d.get_temp(id));
    let since = match opened {
        Some((shown, since)) if shown == key => since,
        _ => {
            ui.data_mut(|d| d.insert_temp(id, (key.to_owned(), now)));
            now
        }
    };
    let progress = ((now - since) / SECONDS).clamp(0.0, 1.0) as f32;
    if progress < 1.0 {
        ui.ctx().request_repaint();
    }
    let left = 1.0 - progress;
    1.0 - 0.4 * left * left
}

// ------------------------------------------------------------------ Placement

/// La surface d'une bulle suit sa taille, sans jamais la rendre invisible.
fn radius(size: u64, biggest: u64, min: f32, max: f32) -> f32 {
    let share = size as f32 / biggest.max(1) as f32;
    min.max(max * share.sqrt())
}

fn layout(node: &Node, title: &str, options: MapOptions, area: Rect) -> Vec<Bubble> {
    let (most_branches, most_leaves, zoom) = options.detail.amounts();
    let room = (area.width() / 820.0)
        .min(area.height() / 500.0)
        .clamp(0.6, 1.5);
    let scale = room * zoom;
    let tint = |rank: usize, size: u64| match options.tint {
        Tint::Folder => color::branch(rank),
        Tint::Weight => color::weight(size as f32 / node.size.max(1) as f32),
    };
    let middle = area.center();
    let mut bubbles = vec![Bubble {
        name: title.to_owned(),
        size: node.size,
        files: Some(node.files),
        radius: 66.0 * scale,
        pos: middle,
        anchor: middle,
        tint: color::hero_left(),
        path: Vec::new(),
        parent: 0,
    }];

    // Nom, taille et sous-dossier, du plus gros au plus petit.
    let children = node.children.iter().filter(|c| c.size > 0);
    let mut branches: Vec<(String, u64, Option<&Node>)> = children
        .clone()
        .take(most_branches)
        .map(|c| (c.name.clone(), c.size, Some(c)))
        .collect();
    let rest: u64 = children.skip(most_branches).map(|c| c.size).sum();
    let others = rest + node.own_size;
    if others > 0 {
        let name = if rest > 0 {
            tr!("Autres")
        } else {
            tr!("Fichiers")
        };
        branches.push((name.to_owned(), others, None));
    }

    // Peu de branches, comme avec deux ou trois disques : leurs dossiers ont la place
    // d'être plus nombreux et plus gros.
    let roomy = branches.len() <= 4;
    let (most_leaves, leaf_min, leaf_max, gap) = if roomy {
        (most_leaves + 4, 13.0, 38.0, 74.0)
    } else {
        (most_leaves, 6.0, 20.0, 26.0)
    };
    let biggest = branches.iter().map(|b| b.1).max().unwrap_or(0);
    let count = branches.len();
    let spread = vec2(
        area.width() / 2.0 - 120.0 * scale,
        area.height() / 2.0 - 70.0 * scale,
    );
    if count == 3 {
        // Trois branches tiennent mieux côte à côte, sous leur origine.
        let top = pos2(middle.x, area.top() + bubbles[0].radius + 8.0);
        (bubbles[0].pos, bubbles[0].anchor) = (top, top);
    }
    let center = bubbles[0].pos;
    for (rank, (name, size, child)) in branches.iter().enumerate() {
        // Les plus gros d'un côté et de l'autre, pour équilibrer l'image.
        let slot = if rank % 2 == 0 {
            rank / 2
        } else {
            count.div_ceil(2) + rank / 2
        };
        let angle = TAU * (slot as f32 + 0.5) / count as f32 - TAU / 4.0;
        let side = if rank == 0 { 1.0 } else { -1.0 };
        let anchor = match count {
            1 | 2 => center + vec2(area.width() * 0.28 * side, 0.0),
            3 => {
                let column = [-1.0, 1.0, 0.0][rank] * area.width() / 3.0;
                pos2(middle.x + column, area.top() + area.height() * 0.64)
            }
            _ => center + Vec2::angled(angle) * spread,
        };
        bubbles.push(Bubble {
            name: places::folder_name(name),
            size: *size,
            files: child.map(|c| c.files),
            radius: radius(*size, biggest, 40.0, 60.0) * scale,
            pos: anchor,
            anchor,
            tint: match child {
                Some(_) => tint(rank, *size),
                None => color::muted(),
            },
            path: child.iter().map(|_| name.clone()).collect(),
            parent: 0,
        });
    }
    // Les branches gardent de la place pour leurs propres bulles.
    settle(
        &mut bubbles,
        1,
        gap * scale,
        area.shrink(if roomy { 36.0 * scale } else { 0.0 }),
    );

    let first_leaf = bubbles.len();
    for (rank, (name, _, child)) in branches.iter().enumerate() {
        let Some(child) = child else { continue };
        let parent = rank + 1;
        let (pos, around, branch_tint) = {
            let branch = &bubbles[parent];
            (branch.pos, branch.radius, branch.tint)
        };
        let outward = (pos - center).angle();
        let leaves: Vec<&Node> = child
            .children
            .iter()
            .filter(|c| c.size > 0)
            .take(most_leaves)
            .collect();
        // Tout autour de la branche, sauf du côté du centre.
        let (widest, step) = if roomy { (4.4, 0.95) } else { (3.0, 0.75) };
        for (index, leaf) in leaves.iter().enumerate() {
            let turn = index as f32 - (leaves.len() as f32 - 1.0) / 2.0;
            let radius = radius(leaf.size, child.size, leaf_min, leaf_max) * scale;
            let angle = outward + turn * (widest / leaves.len() as f32).min(step);
            let anchor = pos + Vec2::angled(angle) * (around + radius + 14.0 * scale);
            bubbles.push(Bubble {
                name: leaf.name.clone(),
                size: leaf.size,
                files: Some(leaf.files),
                radius,
                pos: anchor,
                anchor,
                tint: match options.tint {
                    Tint::Folder => branch_tint,
                    Tint::Weight => tint(rank, leaf.size),
                },
                path: vec![name.clone(), leaf.name.clone()],
                parent,
            });
        }
    }
    settle(&mut bubbles, first_leaf, 5.0 * scale, area);
    bubbles
}

/// Écarte les bulles qui se touchent. Celles d'avant `first` ne bougent plus.
fn settle(bubbles: &mut [Bubble], first: usize, gap: f32, area: Rect) {
    const ROUNDS: usize = 160;
    for round in 0..ROUNDS {
        // D'abord chacune vers sa place idéale ; à la fin, seulement les écarts.
        let pull = if round < ROUNDS / 2 { 0.05 } else { 0.0 };
        for bubble in &mut bubbles[first..] {
            bubble.pos += (bubble.anchor - bubble.pos) * pull;
        }
        for a in first..bubbles.len() {
            for b in (0..bubbles.len()).filter(|&b| b < first || b > a) {
                let apart = bubbles[a].pos - bubbles[b].pos;
                let wanted = bubbles[a].radius + bubbles[b].radius + gap;
                let distance = apart.length();
                if distance >= wanted {
                    continue;
                }
                let direction = if distance > 0.01 {
                    apart / distance
                } else {
                    Vec2::angled(a as f32)
                };
                let push = direction * (wanted - distance);
                if b < first {
                    bubbles[a].pos += push;
                } else {
                    bubbles[a].pos += push / 2.0;
                    bubbles[b].pos -= push / 2.0;
                }
            }
        }
        for bubble in &mut bubbles[first..] {
            let inside = area.shrink(bubble.radius);
            bubble.pos = bubble.pos.clamp(inside.min, inside.max);
        }
    }
}

// -------------------------------------------------------------------- Dessin

fn paint(
    painter: &Painter,
    bubble: &Bubble,
    pos: Pos2,
    radius: f32,
    center: bool,
    hover: f32,
    faded: bool,
) {
    let strength = if faded { 0.35 } else { 1.0 };
    let radius = radius + 2.0 * hover;
    let (fill, text) = if center {
        painter.circle_filled(pos, radius + 8.0, bubble.tint.gamma_multiply(0.25));
        (
            color::mix(bubble.tint, Color32::WHITE, 0.12 * hover),
            Color32::WHITE,
        )
    } else {
        // Fond opaque : les traits ne doivent pas se voir à travers.
        let share = (0.2 + 0.14 * hover) * strength;
        let fill = color::mix(color::background(), bubble.tint, share);
        let text = color::mix(color::background(), color::text(), strength);
        (fill, text)
    };
    let edge = color::mix(color::background(), bubble.tint, strength);
    painter.circle(pos, radius, fill, Stroke::new(1.5, edge));
    let (name_size, size_size) = match bubble.parent {
        _ if center => (16.0, 14.0),
        0 => (13.0, 12.0),
        _ if bubble.radius >= NAMED => (11.5, 11.0),
        _ => return,
    };
    let width = radius * 1.84;
    let name = fitted(painter, &bubble.name, name_size, text, width);
    let size = format_size(bubble.size);
    let faded = text.gamma_multiply(0.8);
    let size = fitted(painter, &size, size_size, faded, width);
    let top = pos.y - (name.size().y + size.size().y) / 2.0;
    let left = |width: f32| pos.x - width / 2.0;
    let below = top + name.size().y;
    painter.galley(Pos2::new(left(name.size().x), top), name, text);
    painter.galley(Pos2::new(left(size.size().x), below), size, faded);
}

/// Nom d'une petite bulle, seulement s'il y a la place de l'écrire.
fn small_label(
    painter: &Painter,
    bubble: &Bubble,
    area: Rect,
    bubbles: &[Bubble],
    labels: &mut Vec<Rect>,
) {
    let font = FontId::proportional(11.5);
    let galley = one_line(painter, &bubble.name, font, color::muted(), 92.0);
    let size = galley.size();
    let offset = bubble.radius + 3.0;
    let spots = [
        Rect::from_min_size(bubble.pos + vec2(offset, -size.y / 2.0), size),
        Rect::from_min_size(bubble.pos + vec2(-offset - size.x, -size.y / 2.0), size),
        Rect::from_min_size(bubble.pos + vec2(-size.x / 2.0, offset), size),
        Rect::from_min_size(bubble.pos + vec2(-size.x / 2.0, -offset - size.y), size),
    ];
    let free = |spot: &Rect| {
        area.contains_rect(*spot)
            && !labels.iter().any(|l| l.intersects(*spot))
            && !bubbles
                .iter()
                .any(|b| spot.distance_to_pos(b.pos) < b.radius + 1.0)
    };
    if let Some(spot) = spots.into_iter().find(free) {
        painter.galley(spot.min, galley, color::muted());
        labels.push(spot);
    }
}

fn one_line(
    painter: &Painter,
    text: &str,
    font: FontId,
    tint: Color32,
    width: f32,
) -> std::sync::Arc<eframe::egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_owned(), font, tint);
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    painter.layout_job(job)
}

/// Réduit un peu les noms trop longs, plutôt que de les couper tout de suite.
fn fitted(
    painter: &Painter,
    text: &str,
    size: f32,
    tint: Color32,
    width: f32,
) -> std::sync::Arc<eframe::egui::Galley> {
    let full = |size| {
        one_line(
            painter,
            text,
            FontId::new(size, semibold()),
            tint,
            f32::INFINITY,
        )
    };
    let needed = full(size).size().x;
    let smaller = (size * width / needed.max(1.0)).clamp(9.0, size);
    one_line(painter, text, FontId::new(smaller, semibold()), tint, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: String, size: u64, children: Vec<Node>) -> Node {
        Node {
            name,
            size,
            own_size: 0,
            files: 1,
            children,
            unreadable: false,
        }
    }

    #[test]
    fn bubbles_never_overlap_nor_leave_the_page() {
        let child = |i: u64| {
            let leaves = (1..8).map(|j| folder(format!("{i}-{j}"), 90 / j, Vec::new()));
            folder(format!("dossier {i}"), 1000 / (i + 1), leaves.collect())
        };
        for (width, height) in [(800.0, 470.0), (560.0, 320.0), (1500.0, 900.0)] {
            let details = [Detail::Simple, Detail::Normal, Detail::Full];
            let cases = [0, 1, 2, 3, 4, 5, 8, 30].into_iter();
            for (count, detail) in cases.flat_map(|c| details.map(|d| (c, d))) {
                let options = MapOptions {
                    detail,
                    ..MapOptions::default()
                };
                let node = folder("C:".into(), 5000, (0..count).map(child).collect());
                let area = Rect::from_min_size(pos2(40.0, 60.0), vec2(width, height));
                let bubbles = layout(&node, "C:", options, area);
                assert!(bubbles.len() > detail.amounts().0.min(count as usize));
                for (i, a) in bubbles.iter().enumerate() {
                    let space = Rect::from_center_size(a.pos, Vec2::splat(a.radius * 2.0));
                    assert!(area.expand(1.0).contains_rect(space), "{} dehors", a.name);
                    for b in &bubbles[i + 1..] {
                        let touching = a.radius + b.radius - a.pos.distance(b.pos);
                        assert!(
                            touching < 4.0,
                            "{width} {count} {detail:?} : {} et {}",
                            a.name,
                            b.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn links_join_the_right_bubbles() {
        let leaf = |name: &str| folder(name.into(), 10, Vec::new());
        let mut children: Vec<Node> = (0..9).map(|i| leaf(&format!("d{i}"))).collect();
        children[0].children = vec![leaf("Sous")];
        let node = folder(r"C:\Moi".into(), 90, children);
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 500.0));
        let bubbles = layout(&node, "Moi", MapOptions::default(), area);
        let places = Places::new(Path::new(r"C:\Moi\"), &bubbles);
        let name = |folder: &str| {
            let index = places.find(&place_key(Path::new(folder)));
            index.map(|i| bubbles[i].name.as_str())
        };
        assert_eq!(name(r"c:\moi\D0\sous\plus\loin"), Some("Sous"));
        assert_eq!(name(r"C:\Moi\d3\x"), Some("d3"));
        assert_eq!(name(r"C:\Moi"), Some("Moi"));
        assert_eq!(
            name(r"C:\Moi\d8"),
            Some("Autres"),
            "trop petit pour sa bulle"
        );
        assert_eq!(name(r"D:\ailleurs"), None);

        let link = |path: &str, target: &str, state| Link {
            path: path.into(),
            target: target.into(),
            state,
            system: false,
        };
        let all = [
            link(r"C:\Moi\d1\a", r"C:\Moi\d2", LinkState::Active),
            link(r"C:\Moi\d1\b", r"C:\Moi\d2\x", LinkState::Active),
            link(r"C:\Moi\d1\c", r"C:\Moi\d4", LinkState::Broken),
            link(r"C:\Moi\d1\d", r"D:\x", LinkState::Active),
        ];
        let links: Vec<&Link> = all.iter().collect();
        let lines = places.lines(&links, &all[1..2]);
        assert_eq!(lines.len(), 1, "même trait, une seule fois");
        assert!(lines[0].focused);
        assert_eq!(places.counts(bubbles.len(), &links)[lines[0].from], (4, 1));
    }

    #[test]
    fn every_line_can_be_clicked() {
        let leaves = |i: u64| (0..4).map(move |j| folder(format!("{i}-{j}"), 90, Vec::new()));
        for (count, width, height) in [(2, 800.0, 470.0), (3, 800.0, 470.0), (8, 800.0, 470.0)] {
            let children =
                (0..count).map(|i| folder(format!("d{i}"), 900 - i, leaves(i).collect()));
            let node = folder("C:".into(), 9000, children.collect());
            let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height));
            let bubbles = layout(&node, "C:", MapOptions::default(), area);
            let last = bubbles.len() - 1;
            // Aller et retour, dossiers voisins, dossier vers son parent, longs trajets.
            let ends = [
                (1, 2),
                (2, 1),
                (last, bubbles[last].parent),
                (last, last - 1),
                (last - 1, last),
                (last, 1),
                (1, last),
                (2, last - 2),
            ];
            let bends = find_routes(&bubbles, &ends, area);
            let curves: Vec<Vec<Pos2>> = ends
                .iter()
                .zip(&bends)
                .map(|(&(from, to), bend)| {
                    let tips = [&bubbles[from], &bubbles[to]].map(|b| (b.pos, b.radius));
                    link_points(tips, area.center(), *bend)
                })
                .collect();
            for (index, curve) in curves.iter().enumerate() {
                let under: Vec<Vec<usize>> = curve
                    .iter()
                    .filter(|p| area.contains(**p))
                    .filter(|p| !bubbles.iter().any(|b| b.pos.distance(**p) < b.radius))
                    .map(|p| lines_at(*p, &curves))
                    .collect();
                let name = format!("{count} dossiers : trait {:?}", ends[index]);
                assert!(under.iter().any(|u| u.contains(&index)), "{name} caché");
                // Entre deux petites bulles voisines, la place manque parfois pour l'aller et
                // le retour : le clic montre alors les deux.
                let neighbours = [(last, last - 1), (last - 1, last)].contains(&ends[index]);
                let alone = under.iter().any(|u| *u == [index]);
                assert!(alone || neighbours, "{name} recouvert");
            }
        }
    }
}
