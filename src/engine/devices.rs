//! Appareils et leurs pilotes : les arrêter et les remettre en marche.
//!
//! Comme le bouton « Désactiver » du Gestionnaire de périphériques : rien n'est
//! désinstallé, et un clic suffit pour revenir en arrière. Le démarrage des pilotes avec
//! Windows n'est jamais changé : une erreur pourrait empêcher le PC de s'allumer.

use super::util::env_path;
use super::winapi::{self, DeviceChange, DeviceInfo};
use std::fs::File;
use std::path::PathBuf;

/// Les parties de la page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// Windows signale un problème : affiché en premier.
    Problem,
    /// Ajouté par un logiciel, sans matériel derrière.
    Software,
    Hardware,
    /// Débranché en ce moment.
    Absent,
}

/// Pourquoi l'interrupteur est bloqué.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lock {
    /// Le PC en a besoin pour démarrer, s'afficher ou être utilisé.
    Essential,
    /// Windows refuse de l'arrêter.
    Refused,
    /// Débranché : Windows ne peut le régler que lorsqu'il est là.
    Absent,
}

/// État de l'appareil, comme dans ses propriétés du Gestionnaire de périphériques.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Working,
    Disabled,
    Unplugged,
    /// Windows n'a trouvé aucun pilote (code 28).
    NoDriver,
    /// Le changement attend un redémarrage du PC.
    Restart,
    /// Présent, sans problème signalé, mais pas lancé.
    Stopped,
    /// Code d'erreur donné par Windows.
    Problem(u32),
}

/// À partir de quand l'appareil apparaît, du plus visible au plus caché.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Show {
    /// Toujours : pilote d'un autre éditeur, caméra, lecteur d'empreintes, problème.
    Usual,
    /// Avec « Montrer aussi les pilotes fournis par Windows », ou pendant une recherche.
    Windows,
    /// Avec « Montrer les appareils cachés », comme dans le Gestionnaire de périphériques.
    Hidden,
}

/// Ce que fait l'appareil, pour une phrase simple.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Sound,
    Camera,
    Bluetooth,
    Fingerprint,
    Network,
    Sensor,
    Phone,
    Printer,
    Other,
}

#[derive(Clone)]
pub struct Device {
    pub id: String,
    pub name: String,
    /// Catégorie du Gestionnaire de périphériques, dans la langue de Windows.
    pub category: String,
    /// Auteur du pilote, à défaut le fabricant.
    pub maker: String,
    pub group: Group,
    pub kind: Kind,
    pub enabled: bool,
    pub state: State,
    pub show: Show,
    /// Version et date du pilote, quand Windows les connaît.
    pub driver_version: String,
    pub driver_date: Option<u64>,
    /// Installation du pilote sur ce PC, comme dans l'onglet « Événements » de Windows.
    pub installed: Option<u64>,
    pub lock: Option<Lock>,
    /// Désactivé depuis Balai : « Tout réactiver » le remet en marche.
    pub by_balai: bool,
}

/// Catégories sans lesquelles le PC ne démarre plus, ne s'affiche plus ou ne répond plus.
const ESSENTIAL: [&str; 17] = [
    "system",
    "computer",
    "processor",
    "diskdrive",
    "scsiadapter",
    "hdc",
    "volume",
    "volumesnapshot",
    "keyboard",
    "mouse",
    "hidclass",
    "display",
    "monitor",
    "usb",
    "securitydevices",
    "firmware",
    "legacydriver",
];

/// Morceaux techniques d'autres appareils : montrés seulement avec ceux de Windows.
const PARTS: [&str; 4] = [
    "softwarecomponent",
    "extension",
    "audioendpoint",
    "printqueue",
];

/// Tous les appareils, cachés compris : la page choisit lesquels montrer.
pub fn list() -> Vec<Device> {
    let journal = Journal::open();
    let mine = journal.as_ref().map(Journal::list).unwrap_or_default();
    let mut devices: Vec<Device> = winapi::devices()
        .into_iter()
        .filter_map(|info| sort_out(info, &mine))
        .collect();
    // Dans chaque partie, ce que l'on peut changer passe avant ce qui est bloqué.
    devices.sort_by_key(|d| (d.group, d.lock.is_some(), d.name.to_lowercase()));
    devices
}

/// Rend l'appareil lisible. Sans nom, il n'apprendrait rien à personne.
fn sort_out(info: DeviceInfo, mine: &[String]) -> Option<Device> {
    let class = info.class.to_lowercase();
    if info.name.is_empty() {
        return None;
    }
    let maker = if info.provider.is_empty() {
        info.manufacturer.clone()
    } else {
        info.provider.clone()
    };
    let third_party = !maker.is_empty()
        && !maker.to_lowercase().starts_with("microsoft")
        && !maker.starts_with('(');
    let state = if !info.present {
        State::Unplugged
    } else if info.disabled {
        State::Disabled
    } else {
        match info.problem {
            28 => State::NoDriver,
            14 => State::Restart,
            0 if info.restart => State::Restart,
            0 if !info.started => State::Stopped,
            0 => State::Working,
            code => State::Problem(code),
        }
    };
    let kind = kind_of(&class);
    let problem = matches!(state, State::NoDriver | State::Problem(_));
    // Comme le Gestionnaire de périphériques, qui ne montre les appareils débranchés
    // qu'avec les cachés. Ceux d'un autre éditeur restent visibles : ils ont été ajoutés.
    let show = if info.hidden || (!info.present && !third_party) {
        Show::Hidden
    } else if problem
        || (!PARTS.contains(&class.as_str())
            && (third_party || matches!(kind, Kind::Camera | Kind::Fingerprint)))
    {
        Show::Usual
    } else {
        Show::Windows
    };
    let group = if problem {
        Group::Problem
    } else if !info.present {
        Group::Absent
    } else if info.software {
        Group::Software
    } else {
        Group::Hardware
    };
    // La carte réseau qui relie le PC à Internet est matérielle : seules les virtuelles
    // (VPN, machines virtuelles) sont proposées. Un « appareil système » ajouté par le
    // logiciel d'un autre éditeur, comme le bus virtuel d'un utilitaire de souris, n'est
    // pas indispensable au PC.
    let added = info.software && third_party;
    let essential = (ESSENTIAL.contains(&class.as_str()) && !(class == "system" && added))
        || (class == "net" && !info.software);
    let lock = if essential {
        Some(Lock::Essential)
    } else if !info.present {
        Some(Lock::Absent)
    } else if !info.disableable && !info.disabled {
        Some(Lock::Refused)
    } else {
        None
    };
    Some(Device {
        by_balai: info.disabled && mine.iter().any(|id| id.eq_ignore_ascii_case(&info.id)),
        kind,
        enabled: !info.disabled,
        state,
        show,
        driver_version: info.driver_version,
        driver_date: info.driver_date,
        installed: info.installed,
        id: info.id,
        name: info.name,
        category: info.category,
        maker,
        group,
        lock,
    })
}

fn kind_of(class: &str) -> Kind {
    match class {
        "media" | "audioprocessingobject" => Kind::Sound,
        "camera" | "image" => Kind::Camera,
        "bluetooth" => Kind::Bluetooth,
        "biometric" => Kind::Fingerprint,
        "net" => Kind::Network,
        "sensor" => Kind::Sensor,
        "wpd" => Kind::Phone,
        "printer" => Kind::Printer,
        _ => Kind::Other,
    }
}

/// Ce qui s'est passé après un clic.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Done,
    AfterRestart,
    Refused,
}

impl Device {
    /// Le texte cherché apparaît dans son nom, sa catégorie, son fabricant ou son
    /// identifiant, où figure par exemple « USB » ou « BTH ».
    pub fn matches(&self, wanted: &str, kind: &str) -> bool {
        let wanted = wanted.trim().to_lowercase();
        [&self.name, &self.category, &self.maker, &self.id, kind]
            .iter()
            .any(|text| text.to_lowercase().contains(&wanted))
    }

    /// Arrête ou remet en marche l'appareil, et note ce que Balai a arrêté.
    pub fn set_enabled(&mut self, enabled: bool) -> Outcome {
        // Remettre en marche est toujours sans danger ; arrêter, seulement sans verrou.
        if !enabled && self.lock.is_some() {
            return Outcome::Refused;
        }
        let outcome = match winapi::set_device_enabled(&self.id, enabled) {
            Ok(DeviceChange::Done) => Outcome::Done,
            Ok(DeviceChange::AfterRestart) => Outcome::AfterRestart,
            Err(_) => return Outcome::Refused,
        };
        self.enabled = enabled;
        if let Some(journal) = Journal::open() {
            if enabled {
                journal.forget(&self.id);
            } else {
                journal.write(&self.id);
            }
        }
        self.by_balai = !enabled;
        outcome
    }
}

/// Les appareils que Balai a arrêtés : un petit fichier pour chacun, pour qu'une coupure
/// ne fasse jamais oublier les autres.
pub struct Journal {
    folder: PathBuf,
}

impl Journal {
    pub fn open() -> Option<Self> {
        // Les tests n'écrivent pas dans les données de l'utilisateur.
        if cfg!(test) {
            return None;
        }
        Some(Self::in_folder(
            env_path("LOCALAPPDATA")?.join(r"Balai\Appareils"),
        ))
    }

    pub fn in_folder(folder: PathBuf) -> Self {
        Self { folder }
    }

    fn page(&self, id: &str) -> PathBuf {
        let key = blake3::hash(id.to_lowercase().as_bytes()).to_hex();
        self.folder.join(format!("{}.txt", &key[..16]))
    }

    fn write(&self, id: &str) -> Option<()> {
        std::fs::create_dir_all(&self.folder).ok()?;
        let mut file = File::create(self.page(id)).ok()?;
        std::io::Write::write_all(&mut file, id.as_bytes()).ok()?;
        file.sync_all().ok()
    }

    fn forget(&self, id: &str) {
        let _ = std::fs::remove_file(self.page(id));
    }

    fn list(&self) -> Vec<String> {
        let Ok(pages) = std::fs::read_dir(&self.folder) else {
            return Vec::new();
        };
        let ids = pages
            .flatten()
            .filter_map(|page| std::fs::read_to_string(page.path()).ok());
        ids.map(|id| id.trim().to_owned())
            .filter(|id| !id.is_empty())
            .collect()
    }
}

#[cfg(test)]
impl Device {
    /// Appareil inventé, pour montrer la page sans rien lire du PC.
    pub fn example(name: &str, maker: &str, group: Group, kind: Kind, lock: Option<Lock>) -> Self {
        Self {
            id: format!(r"ROOT\EXEMPLE\{name}"),
            name: name.into(),
            category: String::new(),
            maker: maker.into(),
            group,
            kind,
            enabled: true,
            state: State::Working,
            show: Show::Usual,
            driver_version: "1.4.2".into(),
            driver_date: Some(1_700_000_000),
            installed: Some(1_735_000_000),
            lock,
            by_balai: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::TempDir;

    fn info(class: &str, provider: &str) -> DeviceInfo {
        DeviceInfo {
            id: r"ROOT\MEDIA\0000".into(),
            name: "Câble audio virtuel".into(),
            class: class.into(),
            category: String::new(),
            provider: provider.into(),
            manufacturer: String::new(),
            present: true,
            disabled: false,
            disableable: true,
            hidden: false,
            software: true,
            started: true,
            restart: false,
            problem: 0,
            driver_version: String::new(),
            driver_date: None,
            installed: None,
        }
    }

    #[test]
    fn essential_devices_are_locked() {
        for class in ["DiskDrive", "Keyboard", "Display", "HIDClass", "USB"] {
            let device = sort_out(info(class, "Contoso"), &[]).unwrap();
            assert_eq!(device.lock, Some(Lock::Essential), "{class}");
        }
        let card = DeviceInfo {
            software: false,
            ..info("Net", "Intel")
        };
        assert_eq!(sort_out(card, &[]).unwrap().lock, Some(Lock::Essential));
        // Bus virtuel d'un utilitaire : seuls ceux de Microsoft et le matériel restent bloqués.
        assert_eq!(
            sort_out(info("System", "Logitech"), &[]).unwrap().lock,
            None
        );
        assert!(
            sort_out(info("System", "Microsoft"), &[])
                .unwrap()
                .lock
                .is_some()
        );
        let chipset = DeviceInfo {
            software: false,
            ..info("System", "Intel")
        };
        assert_eq!(sort_out(chipset, &[]).unwrap().lock, Some(Lock::Essential));
        let vpn = sort_out(info("Net", "WireGuard LLC"), &[]).unwrap();
        assert_eq!(
            (vpn.lock, vpn.group, vpn.kind),
            (None, Group::Software, Kind::Network)
        );
    }

    #[test]
    fn hidden_devices_are_kept_apart() {
        let show = |info: DeviceInfo| sort_out(info, &[]).unwrap().show;
        assert_eq!(show(info("MEDIA", "Contoso")), Show::Usual);
        assert_eq!(show(info("MEDIA", "Microsoft")), Show::Windows);
        assert_eq!(show(info("SoftwareComponent", "Contoso")), Show::Windows);
        let hidden = DeviceInfo {
            hidden: true,
            ..info("MEDIA", "Contoso")
        };
        assert_eq!(show(hidden), Show::Hidden);
        let gone = |provider: &str| DeviceInfo {
            present: false,
            ..info("Printer", provider)
        };
        assert_eq!(show(gone("Microsoft")), Show::Hidden);
        let printer = sort_out(gone("Contoso"), &[]).unwrap();
        assert_eq!(
            (printer.group, printer.lock, printer.state, printer.show),
            (
                Group::Absent,
                Some(Lock::Absent),
                State::Unplugged,
                Show::Usual
            )
        );
        let nameless = DeviceInfo {
            name: String::new(),
            ..info("MEDIA", "Contoso")
        };
        assert!(sort_out(nameless, &[]).is_none());
    }

    #[test]
    fn states_follow_windows() {
        let state = |info: DeviceInfo| sort_out(info, &[]).unwrap().state;
        assert_eq!(state(info("MEDIA", "Contoso")), State::Working);
        let with = |problem, started, restart| DeviceInfo {
            problem,
            started,
            restart,
            ..info("MEDIA", "Microsoft")
        };
        assert_eq!(state(with(28, false, false)), State::NoDriver);
        assert_eq!(state(with(43, false, false)), State::Problem(43));
        assert_eq!(state(with(14, false, false)), State::Restart);
        assert_eq!(state(with(0, true, true)), State::Restart);
        assert_eq!(state(with(0, false, false)), State::Stopped);
        // Un problème se voit toujours, même avec un pilote de Microsoft.
        let broken = sort_out(with(10, false, false), &[]).unwrap();
        assert_eq!((broken.group, broken.show), (Group::Problem, Show::Usual));
        let off = DeviceInfo {
            disabled: true,
            problem: 22,
            ..info("MEDIA", "Contoso")
        };
        assert_eq!(state(off), State::Disabled);
    }

    #[test]
    fn windows_drivers_are_marked() {
        let show = |class, provider| sort_out(info(class, provider), &[]).unwrap().show;
        assert_eq!(show("MEDIA", "Microsoft"), Show::Windows);
        assert_eq!(show("MEDIA", "Realtek"), Show::Usual);
        // « (Standard port types) » : nom donné par Windows, pas un éditeur.
        assert_eq!(show("Ports", "(Standard port types)"), Show::Windows);
    }

    #[test]
    fn balai_remembers_what_it_turned_off() {
        let dir = TempDir::new();
        let journal = Journal::in_folder(dir.0.join("Appareils"));
        assert!(journal.list().is_empty());
        journal.write(r"ROOT\MEDIA\0000").unwrap();
        journal.write(r"USB\VID_1&PID_2\3").unwrap();
        let mut ids = journal.list();
        ids.sort();
        assert_eq!(ids, [r"ROOT\MEDIA\0000", r"USB\VID_1&PID_2\3"]);

        let off = DeviceInfo {
            disabled: true,
            ..info("MEDIA", "Contoso")
        };
        assert!(sort_out(off, &ids).unwrap().by_balai);
        assert!(
            !sort_out(info("MEDIA", "Contoso"), &ids).unwrap().by_balai,
            "déjà rallumé"
        );
        journal.forget(r"root\media\0000");
        assert_eq!(journal.list(), [r"USB\VID_1&PID_2\3"]);
    }

    /// Lit les appareils de ce PC, sans en changer aucun.
    #[test]
    fn devices_of_this_pc_are_read() {
        let all = winapi::devices();
        assert!(
            all.iter()
                .any(|d| d.present && d.class.eq_ignore_ascii_case("DiskDrive"))
        );
        let shown = list();
        // Débranché et venu de Windows : seulement avec les appareils cachés.
        let gone = shown.iter().filter(|d| d.group == Group::Absent);
        let from_windows = gone.filter(|d| d.maker.to_lowercase().starts_with("microsoft"));
        assert!(from_windows.into_iter().all(|d| d.show == Show::Hidden));
        let disk = shown
            .iter()
            .find(|d| d.id.to_uppercase().starts_with("SCSI\\DISK"));
        assert!(disk.is_none_or(|d| d.lock == Some(Lock::Essential)));
    }
}
