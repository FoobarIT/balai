//! Garde la taille des dossiers à chaque analyse, pour montrer ce qui a grossi depuis.
//!
//! Un repère est un petit fichier texte : une ligne par dossier, avec sa profondeur,
//! sa taille et son nom. Le contenu des fichiers n'y figure jamais.

use super::scan::{BigFile, Node, Scan};
use super::util::{env_path, is_inside};
use super::winapi;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const MIB: u64 = 1 << 20;
const DAY: u64 = 86_400;
const HEADER: &str = "balai 1";

/// Les dossiers plus petits ne sont pas retenus : un repère reste ainsi léger.
const SMALLEST_KEPT: u64 = 10 * MIB;
/// Sous cette taille, un changement n'explique pas un disque plein.
const SMALLEST_SHOWN: u64 = 100 * MIB;
/// Au-delà, les changements d'un même dossier sont réunis en un seul.
const DETAILS_SHOWN: usize = 3;

#[derive(Clone)]
pub struct History {
    folder: PathBuf,
}

/// Un dossier dont la taille a changé.
pub struct Change {
    pub path: PathBuf,
    pub delta: i64,
    /// Taille actuelle ; `None` si le dossier a disparu.
    pub size: Option<u64>,
    /// Ne concerne que les fichiers qui n'entrent pas dans les autres lignes.
    pub rest: bool,
    /// Plus gros fichier modifié depuis le repère.
    pub recent: Option<BigFile>,
}

pub struct Growth {
    pub since: u64,
    pub total: i64,
    /// Du changement le plus fort au plus faible.
    pub grown: Vec<Change>,
    pub shrunk: Vec<Change>,
    /// Endroits analysés maintenant, mais pas ce jour-là.
    pub missing: Vec<PathBuf>,
}

pub fn seconds(time: SystemTime) -> u64 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Chaque disque a ses propres repères, même quand ils sont analysés ensemble.
fn roots(scan: &Scan) -> Vec<(PathBuf, &Node)> {
    if scan.root.as_os_str().is_empty() {
        let drives = scan.tree.children.iter();
        drives.map(|d| (PathBuf::from(&d.name), d)).collect()
    } else {
        vec![(scan.root.clone(), &scan.tree)]
    }
}

/// Désigne un endroit par le numéro du disque plutôt que par sa lettre, qui peut
/// passer d'une clé USB à une autre.
fn key(root: &Path) -> String {
    let path = root.to_string_lossy().to_lowercase();
    let text = match (winapi::volume_serial(root), path.split_once(':')) {
        (Some(serial), Some((_, rest))) => format!("{serial:08x}:{rest}"),
        _ => path,
    };
    blake3::hash(text.trim_end_matches('\\').as_bytes()).to_hex()[..16].to_owned()
}

impl History {
    pub fn open() -> Option<Self> {
        // Les tests n'écrivent pas dans les données de l'utilisateur.
        if cfg!(test) {
            return None;
        }
        Some(Self::in_folder(
            env_path("LOCALAPPDATA")?.join(r"Balai\Historique"),
        ))
    }

    pub fn in_folder(folder: PathBuf) -> Self {
        Self { folder }
    }

    fn file(&self, root: &Path, time: u64) -> PathBuf {
        self.folder.join(format!("{}-{time}.txt", key(root)))
    }

    /// Dates des repères de cet endroit.
    fn times(&self, root: &Path) -> Vec<u64> {
        let prefix = key(root) + "-";
        let Ok(entries) = std::fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        entries
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                let time = name.strip_prefix(&prefix)?.strip_suffix(".txt")?;
                time.parse().ok()
            })
            .collect()
    }

    /// Enregistre un repère pour chaque endroit analysé.
    pub fn save(&self, scan: &Scan, now: u64) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        for (root, node) in roots(scan) {
            let mut text = format!("{HEADER}\n");
            write_node(node, 0, &mut text);
            // Un fichier coupé en plein milieu ne doit jamais passer pour un repère.
            let file = self.file(&root, now);
            let draft = file.with_extension("tmp");
            let mut output = File::create(&draft)?;
            output.write_all(text.as_bytes())?;
            // Écrit pour de bon avant de prendre son nom, au cas où le courant serait coupé.
            output.sync_all()?;
            drop(output);
            std::fs::rename(&draft, &file)?;
            for old in outdated(self.times(&root), now) {
                let _ = std::fs::remove_file(self.file(&root, old));
            }
        }
        Ok(())
    }

    fn load(&self, root: &Path, time: u64) -> Option<Node> {
        read_tree(&std::fs::read_to_string(self.file(root, time)).ok()?)
    }

    /// Repères auxquels comparer cette analyse, du plus récent au plus ancien, et
    /// celui à proposer d'abord.
    pub fn choices(&self, scan: &Scan, now: u64) -> (Vec<u64>, Option<u64>) {
        let mut places: BTreeMap<u64, usize> = BTreeMap::new();
        for (root, _) in roots(scan) {
            for time in self.times(&root).into_iter().filter(|t| *t < now) {
                *places.entry(time).or_default() += 1;
            }
        }
        // De préférence un repère qui couvre tous les disques, et pas d'aujourd'hui :
        // on veut savoir ce qui a changé depuis la dernière fois.
        let best = places.values().max().copied();
        let mut complete = places.iter().filter(|(_, n)| Some(**n) == best);
        let oldest = complete.clone().next();
        let before_today = complete.rfind(|(time, _)| now - **time >= DAY * 3 / 4);
        let advised = before_today.or(oldest).map(|(time, _)| *time);
        (places.into_keys().rev().collect(), advised)
    }

    pub fn compare(&self, scan: &Scan, since: u64) -> Growth {
        let mut growth = Growth {
            since,
            total: 0,
            grown: Vec::new(),
            shrunk: Vec::new(),
            missing: Vec::new(),
        };
        let mut changes = Vec::new();
        for (root, new) in roots(scan) {
            match self.load(&root, since) {
                Some(old) => growth.total += compare(&root, 0, &old, new, &mut changes),
                None => growth.missing.push(root),
            }
        }
        add_recent_files(&mut changes, &scan.big_files, since);
        changes.sort_by_key(|c| Reverse(c.delta.unsigned_abs()));
        (growth.grown, growth.shrunk) = changes.into_iter().partition(|c| c.delta > 0);
        growth
    }

    pub fn is_empty(&self) -> bool {
        std::fs::read_dir(&self.folder).map_or(true, |mut files| files.next().is_none())
    }

    /// Oublie tous les repères.
    pub fn clear(&self) {
        let Ok(files) = std::fs::read_dir(&self.folder) else {
            return;
        };
        // Dossier remplacé par un lien : ces fichiers ne sont pas les nôtres.
        if std::fs::symlink_metadata(&self.folder).is_ok_and(|m| m.is_symlink()) {
            return;
        }
        for path in files.flatten().map(|file| file.path()) {
            if path.extension().is_some_and(|e| e == "txt" || e == "tmp") {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

/// Repères en trop : on les garde tous un jour, puis un par jour pendant un mois,
/// puis un par mois pendant deux ans.
fn outdated(mut times: Vec<u64>, now: u64) -> Vec<u64> {
    times.sort_unstable_by_key(|t| Reverse(*t));
    let mut kept = HashSet::new();
    times.retain(|&time| {
        let age = now.saturating_sub(time);
        let step = match age / DAY {
            0 => 1,
            1..30 => DAY,
            30..730 => 30 * DAY,
            _ => return true,
        };
        !kept.insert((step, time / step))
    });
    times
}

/// Un dossier illisible est noté même dans un petit dossier : il fausserait la
/// comparaison avec une analyse faite en administrateur.
fn is_kept(node: &Node) -> bool {
    node.size >= SMALLEST_KEPT || node.unreadable || node.children.iter().any(is_kept)
}

fn write_node(node: &Node, depth: usize, text: &mut String) {
    // Windows interdit ces caractères, mais un disque venu d'ailleurs peut en contenir.
    if node.name.contains(['\n', '\r']) {
        return;
    }
    let mark = if node.unreadable { "!" } else { "" };
    let _ = writeln!(text, "{depth} {mark}{} {}", node.size, node.name);
    for child in node.children.iter().filter(|c| is_kept(c)) {
        write_node(child, depth + 1, text);
    }
}

/// `None` si le fichier est abîmé.
fn read_tree(text: &str) -> Option<Node> {
    let mut lines = text.lines();
    if lines.next()? != HEADER {
        return None;
    }
    // Dossiers ouverts, de la racine au dernier lu.
    let mut open: Vec<Node> = Vec::new();
    for line in lines {
        let mut parts = line.splitn(3, ' ');
        let depth: usize = parts.next()?.parse().ok()?;
        let size = parts.next()?;
        let node = Node {
            unreadable: size.starts_with('!'),
            size: size.trim_start_matches('!').parse().ok()?,
            name: parts.next()?.to_owned(),
            ..Node::default()
        };
        if depth > open.len() || (depth == 0) != open.is_empty() {
            return None;
        }
        close(&mut open, depth);
        open.push(node);
    }
    close(&mut open, 1);
    open.pop()
}

/// Range chaque dossier terminé dans son parent.
fn close(open: &mut Vec<Node>, depth: usize) {
    while open.len() > depth.max(1) {
        if let (Some(done), Some(parent)) = (open.pop(), open.last_mut()) {
            parent.children.push(done);
        }
    }
}

/// Ajoute à `changes` les dossiers responsables, et renvoie le changement total. Leur
/// somme donne ce total, aux petits changements près : rien n'est compté deux fois.
fn compare(path: &Path, depth: usize, old: &Node, new: &Node, changes: &mut Vec<Change>) -> i64 {
    let mut total = new.size as i64 - old.size as i64;
    if old.unreadable || new.unreadable {
        return 0;
    }
    let mut found = Vec::new();
    let mut before: HashMap<String, &Node> = old
        .children
        .iter()
        .map(|c| (c.name.to_lowercase(), c))
        .collect();
    for child in &new.children {
        let place = path.join(&child.name);
        let Some(old) = before.remove(&child.name.to_lowercase()) else {
            if child.size >= SMALLEST_SHOWN {
                found.push(Change::new(place, child.size as i64, Some(child.size)));
            }
            continue;
        };
        // Ce qui n'a pas pu être lu l'une des deux fois ne compte pas.
        let apparent = child.size as i64 - old.size as i64;
        total -= apparent - compare(&place, depth + 1, old, child, &mut found);
    }
    for gone in before.into_values() {
        if gone.size >= SMALLEST_SHOWN {
            let place = path.join(&gone.name);
            found.push(Change::new(place, -(gone.size as i64), None));
        }
    }

    let same_direction = found.iter().all(|c| (c.delta > 0) == (total > 0));
    if found.len() > DETAILS_SHOWN && same_direction && depth >= 2 && !is_crossroads(path) {
        found.clear();
    }
    let rest = total - found.iter().map(|c| c.delta).sum::<i64>();
    if rest.unsigned_abs() >= SMALLEST_SHOWN {
        let mut change = Change::new(path.to_path_buf(), rest, Some(new.size));
        change.rest = !found.is_empty();
        found.push(change);
    }
    changes.append(&mut found);
    total
}

/// Dossier qui réunit des choses sans rapport : le citer seul n'apprendrait rien.
fn is_crossroads(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let name = name.to_lowercase();
    const NAMES: [&str; 8] = [
        "appdata",
        "local",
        "locallow",
        "roaming",
        "programdata",
        "program files",
        "program files (x86)",
        // Les jeux Steam.
        "common",
    ];
    NAMES.contains(&name.as_str())
        || std::env::home_dir().is_some_and(|home| is_inside(&home, path))
}

/// `files` va du plus gros au plus petit.
fn add_recent_files(changes: &mut [Change], files: &[BigFile], since: u64) {
    let since = SystemTime::UNIX_EPOCH + Duration::from_secs(since);
    for change in changes.iter_mut().filter(|c| c.delta > 0) {
        let limit = change.delta as u64 + SMALLEST_KEPT;
        let file = files.iter().find(|f| {
            let here = if change.rest {
                f.path.parent() == Some(&change.path)
            } else {
                f.path.starts_with(&change.path)
            };
            here && f.modified >= since && f.size <= limit
        });
        change.recent = file.cloned();
    }
}

impl Change {
    fn new(path: PathBuf, delta: i64, size: Option<u64>) -> Self {
        Self {
            path,
            delta,
            size,
            rest: false,
            recent: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::TempDir;

    fn node(name: &str, mib: u64, children: Vec<Node>) -> Node {
        Node {
            name: name.into(),
            size: mib * MIB + children.iter().map(|c| c.size).sum::<u64>(),
            children,
            ..Node::default()
        }
    }

    fn scan(drives: Vec<Node>) -> Scan {
        Scan {
            root: PathBuf::new(),
            tree: node("", 0, drives),
            big_files: Vec::new(),
            denied: 0,
            links: Vec::new(),
        }
    }

    fn changes(old: &Node, new: &Node) -> (i64, Vec<(String, i64)>) {
        let mut found = Vec::new();
        let total = compare(Path::new(r"Q:\"), 0, old, new, &mut found);
        let name = |c: &Change| c.path.display().to_string();
        let mut list: Vec<_> = found
            .iter()
            .map(|c| (name(c), c.delta / MIB as i64))
            .collect();
        list.sort();
        (total / MIB as i64, list)
    }

    #[test]
    fn the_folder_that_grew_is_found_once() {
        let old = node(
            r"Q:\",
            50,
            vec![
                node("Films", 10, vec![node("Vacances", 500, vec![])]),
                node("Vieux", 800, vec![]),
                node("Photos", 300, vec![]),
            ],
        );
        let new = node(
            r"Q:\",
            60,
            vec![
                node("FILMS", 10, vec![node("Vacances", 2500, vec![])]),
                node("Photos", 340, vec![]),
                node("Jeux", 700, vec![]),
            ],
        );
        let (total, list) = changes(&old, &new);
        assert_eq!(total, 10 + 2000 + 40 + 700 - 800);
        let expected = [
            (r"Q:\FILMS\Vacances", 2000),
            (r"Q:\Jeux", 700),
            (r"Q:\Vieux", -800),
        ];
        assert_eq!(list, expected.map(|(p, d)| (p.to_owned(), d)));
    }

    #[test]
    fn scattered_changes_are_grouped() {
        let parts = |mib| {
            let names = ["a", "b", "c", "d", "e"];
            names.map(|n| node(n, mib, vec![])).into()
        };
        let tree = |mib| {
            let game = node("Jeu", 0, parts(mib));
            node(r"Q:\", 0, vec![node("Jeux", 0, vec![game])])
        };
        let (total, list) = changes(&tree(50), &tree(250));
        assert_eq!(total, 1000);
        assert_eq!(list, [(r"Q:\Jeux\Jeu".to_owned(), 1000)]);
    }

    #[test]
    fn unreadable_folders_never_look_like_growth() {
        let mut hidden = node("Secret", 0, vec![]);
        hidden.unreadable = true;
        let old = node(r"Q:\", 20, vec![node("Coin", 1, vec![hidden])]);
        let secret = node("Secret", 9000, vec![]);
        let new = node(r"Q:\", 20, vec![node("Coin", 1, vec![secret])]);

        // Comme en vrai : l'ancien état passe par un fichier.
        let mut text = format!("{HEADER}\n");
        write_node(&old, 0, &mut text);
        let old = read_tree(&text).unwrap();
        assert_eq!(changes(&old, &new), (0, vec![]));
        assert_eq!(changes(&new, &old), (0, vec![]));
    }

    #[test]
    fn saved_points_are_read_back_and_compared() {
        let dir = TempDir::new();
        let history = History::in_folder(dir.0.join("Historique"));
        let drive = dir.0.join("disque").display().to_string();
        let other = dir.0.join("autre").display().to_string();
        let state = |mib| node(&drive, 5, vec![node("Mes films été", mib, vec![])]);
        let now = 1000 * DAY;

        assert!(history.is_empty());
        history
            .save(&scan(vec![state(200)]), now - 3 * DAY)
            .unwrap();
        history.save(&scan(vec![state(300)]), now - 60).unwrap();
        let mut current = scan(vec![state(1200), node(&other, 400, vec![])]);
        let file = PathBuf::from(&drive).join("Mes films été").join("a.mkv");
        current.big_files.push(BigFile {
            size: 600 * MIB,
            path: file.clone(),
            modified: SystemTime::UNIX_EPOCH + Duration::from_secs(now - DAY),
        });
        history.save(&current, now).unwrap();

        let (choices, advised) = history.choices(&current, now);
        assert_eq!(choices, [now - 60, now - 3 * DAY]);
        assert_eq!(advised, Some(now - 3 * DAY));

        let growth = history.compare(&current, now - 3 * DAY);
        assert_eq!(growth.total, 1000 * MIB as i64);
        assert_eq!(growth.missing, [PathBuf::from(&other)]);
        assert!(growth.shrunk.is_empty());
        assert_eq!(growth.grown.len(), 1);
        assert_eq!(growth.grown[0].size, Some(1200 * MIB));
        assert_eq!(growth.grown[0].recent.as_ref().unwrap().path, file);

        // Une seule analyse plus tôt dans la journée : c'est elle qu'on propose.
        let (_, advised) = history.choices(&current, now - 3 * DAY + 60);
        assert_eq!(advised, Some(now - 3 * DAY));

        history.clear();
        assert!(history.is_empty());
    }

    #[test]
    fn damaged_points_are_refused() {
        let good = format!("{HEADER}\n0 50 Q:\\\n1 40 a b\n2 !0 c\n1 10 d\n");
        let tree = read_tree(&good).unwrap();
        assert_eq!(tree.children.len(), 2);
        assert_eq!(tree.children[0].name, "a b");
        assert!(tree.children[0].children[0].unreadable);
        for bad in [
            "",
            "balai 9\n0 5 a",
            "balai 1\n1 5 a",
            "balai 1\n0 5 a\n2 5 b",
            "balai 1\n0 5 a\n0 5 b",
            "balai 1\n0 x a",
            "balai 1\n0 5",
        ] {
            assert!(read_tree(bad).is_none(), "{bad}");
        }
        assert!(read_tree("balai 1\n").is_none());
    }

    #[test]
    fn old_points_are_thinned_out_without_losing_the_past() {
        let mut times: Vec<u64> = Vec::new();
        let start = 20_000 * DAY;
        for day in 0..400 {
            let now = start + day * DAY + 7200;
            times.extend([now - 3600, now]);
            for old in outdated(times.clone(), now) {
                times.retain(|t| *t != old);
            }
            assert!(times.contains(&now));
        }
        assert!((40..=50).contains(&times.len()), "{}", times.len());
        assert!(times[0] < start + 32 * DAY, "l'année passée est oubliée");
    }
}
