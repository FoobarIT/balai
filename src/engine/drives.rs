//! Fiche d'identité et santé de chaque disque, telles que le disque les annonce.

use super::winapi::{self, Prediction, RawDrive};
use crate::msg;

pub struct Drive {
    pub brand: Option<String>,
    pub model: String,
    pub serial: Option<String>,
    pub firmware: Option<String>,
    pub size: u64,
    pub kind: &'static str,
    pub connection: Option<&'static str>,
    /// Comme « C: ».
    pub letters: Vec<String>,
    /// `None` si le disque ne dit rien de sa santé, comme la plupart des clés USB.
    pub facts: Option<Facts>,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Facts {
    /// Le disque prévoit lui-même sa panne.
    pub failing: bool,
    pub read_only: bool,
    /// Plus assez de mémoire de secours pour remplacer les zones usées.
    pub spare_low: bool,
    /// Zones abîmées, ou lectures ratées.
    pub damaged: u64,
    /// Part de la durée de vie prévue déjà consommée ; peut dépasser 100.
    pub worn: Option<u8>,
    pub celsius: Option<i32>,
    pub too_hot: bool,
    pub hours: Option<u64>,
    pub written: Option<u64>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Good,
    Watch,
    Bad,
    Unknown,
}

const WORN_OUT: u8 = 90;

impl Drive {
    pub fn state(&self) -> State {
        self.facts.as_ref().map_or(State::Unknown, Facts::state)
    }

    /// Marque et modèle, sans répéter la marque.
    pub fn name(&self) -> String {
        let model = self.model.as_str();
        match &self.brand {
            _ if model.is_empty() => self.brand.clone().unwrap_or_default(),
            Some(brand) if !starts_with(model, brand) => format!("{brand} {model}"),
            _ => model.to_owned(),
        }
    }
}

impl Facts {
    pub fn state(&self) -> State {
        if self.failing || self.read_only || self.spare_low {
            State::Bad
        } else if self.damaged > 0 || self.too_hot || self.is_worn() {
            State::Watch
        } else {
            State::Good
        }
    }

    fn is_worn(&self) -> bool {
        self.worn.is_some_and(|worn| worn >= WORN_OUT)
    }

    /// Ce qui ne va pas, en phrases à traduire.
    pub fn problems(&self) -> Vec<&'static str> {
        [
            (
                self.failing,
                msg!("Le disque annonce lui-même qu'il risque de tomber en panne."),
            ),
            (
                self.read_only,
                msg!("Il n'accepte plus aucune écriture, pour protéger ce qu'il contient."),
            ),
            (
                self.spare_low,
                msg!("Sa mémoire de secours, qui remplace les zones usées, est presque épuisée."),
            ),
            (
                self.damaged > 0,
                msg!("Certaines zones sont abîmées, ou n'ont pas pu être relues."),
            ),
            (
                self.is_worn(),
                msg!("Il arrive au bout de la durée de vie prévue par son fabricant."),
            ),
            (
                self.too_hot,
                msg!("Il est très chaud en ce moment : vérifiez que l'air circule bien."),
            ),
        ]
        .into_iter()
        .filter_map(|(wrong, text)| wrong.then_some(text))
        .collect()
    }
}

/// Interroge tous les disques branchés. Lecture seule ; peut réveiller un disque en veille.
pub fn list() -> Vec<Drive> {
    let letters = winapi::drive_letters();
    let drives = winapi::raw_drives().into_iter().map(|raw| {
        let mut drive = describe(&raw);
        drive.letters = letters
            .iter()
            .filter(|(_, numbers)| numbers.contains(&raw.number))
            .map(|(letter, _)| format!("{letter}:"))
            .collect();
        drive
    });
    drives.collect()
}

/// Façon dont le disque est relié au PC (STORAGE_BUS_TYPE).
mod bus {
    pub const ATA: u32 = 3;
    pub const USB: u32 = 7;
    pub const RAID: u32 = 8;
    pub const SATA: u32 = 11;
    pub const SD: u32 = 12;
    pub const MMC: u32 = 13;
    pub const VIRTUAL: u32 = 14;
    pub const FILE_VIRTUAL: u32 = 15;
    pub const SPACES: u32 = 16;
    pub const NVME: u32 = 17;
    pub const UFS: u32 = 19;
}

fn describe(raw: &RawDrive) -> Drive {
    // STORAGE_DEVICE_DESCRIPTOR : les textes sont rangés après, à l'endroit indiqué.
    let text = |at: usize| match word(&raw.descriptor, at) {
        Some(offset) if offset > 0 => text_at(&raw.descriptor, offset as usize),
        _ => None,
    };
    let bus = word(&raw.descriptor, 28).unwrap_or(0);
    let removable = raw.descriptor.get(10).is_some_and(|&b| b != 0);
    // L'identité donnée par un disque NVMe est celle de son étiquette ; Windows, lui,
    // annonce un autre numéro de série.
    let identity = |from: usize, to: usize| clean(raw.identity.as_deref()?.get(from..to)?);
    let nvme = bus == bus::NVME || raw.identity.is_some();

    let product = identity(24, 64).or_else(|| text(16)).unwrap_or_default();
    let vendor = text(12).filter(|v| !["ata", "nvme"].contains(&v.to_lowercase().as_str()));
    let model = match vendor {
        Some(vendor) if brand_of(&product).is_none() && !starts_with(&product, &vendor) => {
            format!("{vendor} {product}").trim().to_owned()
        }
        _ => product,
    };
    let brand = brand_of(&model).map(str::to_owned);

    let ssd = msg!("SSD (sans pièce mobile)");
    let kind = match bus {
        bus::SD | bus::MMC if removable => msg!("Carte mémoire"),
        bus::VIRTUAL | bus::FILE_VIRTUAL | bus::SPACES => msg!("Disque virtuel"),
        bus::USB if removable => msg!("Clé USB ou carte mémoire"),
        _ if nvme || matches!(bus, bus::UFS | bus::MMC) => ssd,
        _ => match raw.seek_penalty {
            Some(true) => msg!("Disque dur (à plateaux)"),
            Some(false) => ssd,
            None => msg!("Non précisé"),
        },
    };
    let connection = match bus {
        bus::USB => Some("USB"),
        _ if nvme => Some("NVMe"),
        bus::ATA | bus::SATA => Some("SATA"),
        bus::RAID => Some("RAID"),
        bus::SD => Some("SD"),
        bus::MMC => Some("eMMC"),
        bus::UFS => Some("UFS"),
        _ => None,
    };
    let hard_disk = raw.seek_penalty == Some(true);
    let smart = || {
        Some(smart_facts(
            raw.prediction.as_ref()?,
            brand.as_deref(),
            hard_disk,
        ))
    };
    Drive {
        serial: match identity(4, 24) {
            None if nvme => None,
            found => found.or_else(|| text(24)),
        },
        firmware: identity(64, 72).or_else(|| text(20)),
        size: raw.size,
        kind,
        connection,
        letters: Vec::new(),
        facts: raw
            .nvme_health
            .as_deref()
            .and_then(nvme_facts)
            .or_else(smart),
        brand,
        model,
    }
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let part = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes(part.try_into().ok()?))
}

fn text_at(bytes: &[u8], at: usize) -> Option<String> {
    let bytes = bytes.get(at..)?;
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    clean(&bytes[..end])
}

/// Les textes sont complétés par des espaces. Certains appareils y laissent des caractères
/// invalides.
fn clean(bytes: &[u8]) -> Option<String> {
    let text: String = bytes
        .iter()
        .map(|&b| if b.is_ascii_graphic() { b as char } else { ' ' })
        .collect();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let meaningful = text.chars().any(|c| c.is_alphanumeric() && c != '0');
    meaningful.then_some(text)
}

fn starts_with(text: &str, start: &str) -> bool {
    text.to_lowercase().starts_with(&start.to_lowercase())
}

/// Les disques annoncent rarement leur marque : on la reconnaît au début du modèle.
/// « # » : un chiffre doit suivre, pour ne pas confondre « ST4000 » et « Store ».
fn brand_of(model: &str) -> Option<&'static str> {
    const BRANDS: &[(&str, &[&str])] = &[
        ("Samsung", &["samsung", "mz-", "mznl", "mzvl", "mz7l"]),
        (
            "Western Digital",
            &["wdc", "wd ", "wd#", "wd_", "western digital"],
        ),
        ("SanDisk", &["sandisk"]),
        ("Seagate", &["seagate", "st#"]),
        ("Crucial", &["crucial", "ct#"]),
        ("Micron", &["micron", "mtfd"]),
        ("Kingston", &["kingston", "skc#", "snv#"]),
        ("Toshiba", &["toshiba"]),
        ("Kioxia", &["kioxia"]),
        ("HGST", &["hgst"]),
        ("Hitachi", &["hitachi"]),
        ("Intel", &["intel", "ssdpe"]),
        ("Solidigm", &["solidigm"]),
        ("SK hynix", &["sk hynix", "skhynix", "hfs#", "hfm#"]),
        ("ADATA", &["adata"]),
        ("Corsair", &["corsair", "force mp"]),
        ("Lexar", &["lexar"]),
        ("Sabrent", &["sabrent"]),
        ("Patriot", &["patriot"]),
        ("Transcend", &["transcend", "ts#"]),
        ("PNY", &["pny"]),
        ("Gigabyte", &["gigabyte"]),
        ("MSI", &["msi "]),
        ("Verbatim", &["verbatim"]),
        ("Intenso", &["intenso"]),
        ("Maxtor", &["maxtor"]),
        ("Netac", &["netac"]),
        ("Silicon Power", &["silicon power"]),
        ("Plextor", &["plextor"]),
        ("Lite-On", &["lite-on", "liteon"]),
        ("OCZ", &["ocz"]),
        ("Apple", &["apple"]),
    ];
    let model = model.to_lowercase();
    let matches = |start: &&str| match start.strip_suffix('#') {
        Some(start) => model
            .strip_prefix(start)
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit())),
        None => model.starts_with(start),
    };
    let found = BRANDS.iter().find(|(_, starts)| starts.iter().any(matches));
    found.map(|(brand, _)| *brand)
}

/// Journal de santé NVMe, le même pour toutes les marques.
fn nvme_facts(log: &[u8]) -> Option<Facts> {
    // Journal vide : l'appareil a répondu sans rien dire.
    if log.len() < 176 || log.iter().all(|&b| b == 0) {
        return None;
    }
    let number = |at: usize| log[at..at + 8].try_into().map(u64::from_le_bytes).ok();
    let kelvin = i32::from(u16::from_le_bytes([log[1], log[2]]));
    let celsius = Some(kelvin - 273).filter(|c| (1..150).contains(c));
    let (alarm, spare, least) = (log[0], log[3], log[4]);
    Some(Facts {
        spare_low: alarm & 1 != 0 || spare < least,
        failing: alarm & 4 != 0,
        read_only: alarm & 8 != 0,
        damaged: number(160)?,
        worn: Some(log[5]),
        celsius,
        // Le disque a sa propre limite, en plus de la nôtre.
        too_hot: alarm & 2 != 0 || celsius.is_some_and(|c| c >= 75),
        hours: number(128),
        // Compté par milliers de blocs de 512 octets.
        written: number(48).map(|units| units.saturating_mul(512_000)),
    })
}

/// Relevé SMART des disques SATA : jusqu'à 30 lignes de 12 octets.
fn smart_facts(prediction: &Prediction, brand: Option<&str>, hard_disk: bool) -> Facts {
    let lines = prediction.details.get(2..362).unwrap_or_default();
    let line = |id: u8| lines.as_chunks::<12>().0.iter().find(|l| l[0] == id);
    let raw = |id: u8| line(id).map(|l| u32::from_le_bytes([l[5], l[6], l[7], l[8]]));
    // Zones remplacées, en attente, puis illisibles.
    let damaged = [5, 197, 198].map(|id| u64::from(raw(id).unwrap_or(0)));
    // Le numéro de la ligne « durée de vie restante » dépend du fabricant.
    let life = match brand {
        _ if hard_disk => None,
        Some("Samsung") => Some(177),
        Some("Crucial" | "Micron") => Some(202),
        Some("Intel") => Some(233),
        Some("Kingston") => Some(231),
        _ => None,
    };
    let left = life.and_then(line).map(|l| l[3]);
    let celsius = [194, 190]
        .into_iter()
        .filter_map(|id| line(id).map(|l| i32::from(l[5])))
        .find(|c| (1..120).contains(c));
    Facts {
        failing: prediction.failing,
        // Une même zone peut être comptée deux fois : le plus grand nombre suffit.
        damaged: damaged.into_iter().max().unwrap_or(0),
        worn: left.filter(|l| (1..=100).contains(l)).map(|l| 100 - l),
        celsius,
        too_hot: celsius.is_some_and(|c| c >= if hard_disk { 58 } else { 75 }),
        // Les bits du haut servent parfois à autre chose.
        hours: raw(9).map(|h| u64::from(h & 0x00ff_ffff)),
        ..Facts::default()
    }
}

#[cfg(test)]
pub fn example(model: &str, serial: &str, gib: u64, letters: &[&str]) -> Drive {
    Drive {
        brand: brand_of(model).map(str::to_owned),
        model: model.into(),
        serial: Some(serial.into()),
        firmware: Some("1B2Q".into()),
        size: gib << 30,
        kind: msg!("SSD (sans pièce mobile)"),
        connection: Some("NVMe"),
        letters: letters.iter().map(|l| (*l).to_owned()).collect(),
        facts: Some(Facts {
            worn: Some(4),
            celsius: Some(38),
            hours: Some(5210),
            written: Some(18 << 40),
            ..Facts::default()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor(bus: u32, texts: [&str; 4]) -> Vec<u8> {
        let mut bytes = vec![0u8; 40];
        bytes[28..32].copy_from_slice(&bus.to_le_bytes());
        for (text, at) in texts.iter().zip([12, 16, 20, 24]) {
            if !text.is_empty() {
                let offset = bytes.len() as u32;
                bytes[at..at + 4].copy_from_slice(&offset.to_le_bytes());
                bytes.extend(text.as_bytes());
                bytes.push(0);
            }
        }
        bytes
    }

    fn smart(lines: &[(u8, u8, u32)]) -> Prediction {
        let mut details = vec![0u8; 512];
        for (index, (id, current, raw)) in lines.iter().enumerate() {
            let at = 2 + index * 12;
            details[at] = *id;
            details[at + 3] = *current;
            details[at + 5..at + 9].copy_from_slice(&raw.to_le_bytes());
        }
        Prediction {
            failing: false,
            details,
        }
    }

    #[test]
    fn a_sata_disk_is_described() {
        let texts = ["", "ST4000DM004-2CV104", "0001", "  ZFN0ABCD "];
        let mut raw = RawDrive {
            descriptor: descriptor(bus::SATA, texts),
            seek_penalty: Some(true),
            prediction: Some(smart(&[(5, 100, 0), (9, 90, 0x7700_2000), (194, 60, 31)])),
            ..RawDrive::default()
        };
        let drive = describe(&raw);
        assert_eq!(drive.name(), "Seagate ST4000DM004-2CV104");
        assert_eq!(drive.serial.as_deref(), Some("ZFN0ABCD"));
        assert_eq!(drive.kind, "Disque dur (à plateaux)");
        assert_eq!(drive.state(), State::Good);
        let facts = drive.facts.unwrap();
        assert_eq!((facts.hours, facts.celsius), (Some(0x2000), Some(31)));
        assert_eq!(facts.worn, None, "un disque à plateaux ne s'use pas ainsi");

        raw.prediction = Some(smart(&[(197, 100, 8), (198, 100, 3)]));
        let drive = describe(&raw);
        assert_eq!(drive.state(), State::Watch);
        assert_eq!(drive.facts.unwrap().damaged, 8);

        raw.prediction.as_mut().unwrap().failing = true;
        assert_eq!(describe(&raw).state(), State::Bad);
        raw.prediction = None;
        assert_eq!(describe(&raw).state(), State::Unknown);
    }

    #[test]
    fn wear_is_only_read_where_the_brand_is_known() {
        let mut raw = RawDrive {
            descriptor: descriptor(bus::SATA, ["", "CT500MX500SSD1", "", "X1"]),
            seek_penalty: Some(false),
            prediction: Some(smart(&[(202, 93, 7), (177, 5, 0)])),
            ..RawDrive::default()
        };
        assert_eq!(describe(&raw).facts.unwrap().worn, Some(7));
        raw.descriptor = descriptor(bus::SATA, ["", "Inconnu 500", "", "X1"]);
        let drive = describe(&raw);
        assert_eq!((drive.brand, drive.facts.unwrap().worn), (None, None));
    }

    #[test]
    fn an_nvme_disk_gives_the_serial_of_its_label() {
        let mut identity = vec![b' '; 4096];
        identity[4..14].copy_from_slice(b"S4EWNX0123");
        identity[24..48].copy_from_slice(b"Samsung SSD 970 EVO Plus");
        identity[64..72].copy_from_slice(b"2B2QEXM7");
        let mut log = vec![0u8; 512];
        log[1..3].copy_from_slice(&313u16.to_le_bytes());
        log[3..6].copy_from_slice(&[100, 10, 3]);
        log[48..56].copy_from_slice(&2_000_000u64.to_le_bytes());
        log[128..136].copy_from_slice(&1234u64.to_le_bytes());
        let texts = ["NVMe", "Samsung SSD 970", "2B2Q", "0025_3885."];
        let mut raw = RawDrive {
            descriptor: descriptor(bus::NVME, texts),
            identity: Some(identity),
            nvme_health: Some(log.clone()),
            ..RawDrive::default()
        };
        let drive = describe(&raw);
        assert_eq!(drive.name(), "Samsung SSD 970 EVO Plus");
        assert_eq!(drive.serial.as_deref(), Some("S4EWNX0123"));
        assert_eq!(drive.firmware.as_deref(), Some("2B2QEXM7"));
        assert_eq!(drive.state(), State::Good);
        let facts = drive.facts.unwrap();
        assert_eq!((facts.celsius, facts.worn), (Some(40), Some(3)));
        assert_eq!(facts.hours, Some(1234));
        assert_eq!(facts.written, Some(1_024_000_000_000));

        log[5] = 95;
        raw.nvme_health = Some(log.clone());
        assert_eq!(describe(&raw).state(), State::Watch, "usé");
        log[3] = 5;
        raw.nvme_health = Some(log);
        assert_eq!(describe(&raw).state(), State::Bad, "plus de réserve");

        // Sans sa vraie identité, mieux vaut aucun numéro qu'un faux.
        raw.identity = None;
        assert_eq!(describe(&raw).serial, None);
    }

    #[test]
    fn odd_answers_are_harmless() {
        for descriptor in [vec![], vec![0xff; 12], vec![0xff; 40]] {
            describe(&RawDrive {
                descriptor,
                identity: Some(vec![0; 10]),
                nvme_health: Some(vec![1; 5]),
                prediction: Some(Prediction {
                    failing: false,
                    details: vec![9; 20],
                }),
                ..RawDrive::default()
            });
        }
        assert_eq!(nvme_facts(&[0; 512]), None);
        assert_eq!(brand_of("Store n go"), None);
        assert_eq!(clean(b"0000000000"), None);
    }

    /// Interroge les vrais disques de ce PC, sans afficher ce qui les identifie.
    #[test]
    #[ignore]
    fn real_drives_answer() {
        let drives = list();
        assert!(drives.iter().any(|d| !d.letters.is_empty() && d.size > 0));
        for drive in &drives {
            let serial = drive.serial.is_some();
            println!("{} : {:?}, série {serial}", drive.kind, drive.state());
        }
    }
}
