//! Lecture directe de la MFT, la table où NTFS note tous les fichiers d'un disque.
//!
//! La lire d'une traite évite d'ouvrir chaque dossier l'un après l'autre. Windows ne
//! le permet qu'à un administrateur. Rien n'est jamais écrit sur le disque.

use super::task::Progress;
use rayon::prelude::*;
use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use std::path::{Component, Path, Prefix};
use std::time::{Duration, SystemTime};

/// Numéro du dossier racine.
pub const ROOT: u32 = 5;
/// Les premiers numéros sont réservés à NTFS. Windows ne montre pas ces fichiers.
const FIRST_USER_FILE: u32 = 24;

/// NTFS ne gère pas de taille plus grande : au-delà, la fiche est abîmée.
const LARGEST: u64 = 1 << 50;

const CHUNK: u64 = 8 << 20;
const SLICE: usize = 512 << 10;

const STANDARD_INFORMATION: u32 = 0x10;
const ATTRIBUTE_LIST: u32 = 0x20;
const FILE_NAME: u32 = 0x30;
const DATA: u32 = 0x80;
const REPARSE_POINT: u32 = 0xC0;
const END: u32 = 0xFFFF_FFFF;

/// Tous les fichiers et dossiers d'un disque.
pub struct Table {
    /// Rangés par numéro de fichier.
    files: Vec<Facts>,
    /// Rangés par dossier parent.
    names: Vec<Name>,
    /// Pour chaque numéro de dossier, début de son contenu dans `names`.
    starts: Vec<u32>,
}

#[derive(Clone, Copy, Default)]
pub struct Facts {
    pub size: u64,
    /// Place prise sur le disque ; inconnue (0) pour un tout petit fichier.
    allocated: u64,
    modified: u64,
    pub attributes: u32,
    /// Sorte de renvoi : lien, jonction, fichier en ligne…
    tag: u32,
    /// Change quand NTFS réutilise ce numéro pour un autre fichier.
    sequence: u16,
    used: bool,
    pub folder: bool,
}

struct Name {
    parent: u32,
    parent_sequence: u16,
    file: u32,
    text: Box<str>,
}

pub struct Child<'a> {
    pub id: u32,
    pub name: &'a str,
    pub facts: &'a Facts,
}

/// Ce qu'une fiche de la table apprend sur un fichier. Un fichier compliqué en a
/// plusieurs : la principale, et d'autres qui la complètent.
struct Record {
    file: u32,
    main: bool,
    facts: Facts,
}

#[derive(Default)]
struct Part {
    records: Vec<Record>,
    names: Vec<Name>,
}

impl Facts {
    /// Lien ou jonction, par opposition aux autres usages des points d'analyse.
    pub fn is_link(&self) -> bool {
        const NAME_SURROGATE: u32 = 0x2000_0000;
        self.tag & NAME_SURROGATE != 0
    }

    /// Fichier d'un service en ligne dont le contenu n'est pas sur ce PC.
    pub fn is_cloud_only(&self) -> bool {
        const CLOUD: u32 = 0x9000_001A;
        let cloud = self.tag & 0xFFFF_0FFF == CLOUD;
        super::util::attributes_cloud_only(self.attributes)
            || (cloud && self.size > 0 && self.allocated == 0)
    }

    pub fn modified(&self) -> SystemTime {
        /// Du 1er janvier 1601 au 1er janvier 1970, en dixièmes de microseconde.
        const EPOCH: u64 = 116_444_736_000_000_000;
        let ticks = self.modified.saturating_sub(EPOCH);
        let since = Duration::new(ticks / 10_000_000, (ticks % 10_000_000) as u32 * 100);
        SystemTime::UNIX_EPOCH
            .checked_add(since)
            .unwrap_or(SystemTime::UNIX_EPOCH)
    }
}

impl Table {
    /// Contenu d'un dossier, dans le désordre.
    pub fn children(&self, folder: u32) -> impl Iterator<Item = Child<'_>> {
        let index = folder as usize;
        let range = match (self.starts.get(index), self.starts.get(index + 1)) {
            (Some(&start), Some(&end)) => start as usize..end as usize,
            _ => 0..0,
        };
        self.names[range].iter().map(|name| Child {
            id: name.file,
            name: &name.text,
            facts: &self.files[name.file as usize],
        })
    }
}

/// Lit la table de ce disque. `None` si ce n'est pas possible : ce n'est pas un disque
/// entier, pas du NTFS, ou Balai n'a pas les droits. Il reste alors le parcours habituel.
pub fn read(root: &Path, progress: &Progress) -> Option<Table> {
    let letter = drive_letter(root)?;
    const SHARE_ALL: u32 = 7;
    let mut options = std::fs::OpenOptions::new();
    options.read(true).share_mode(SHARE_ALL);
    let volume = options.open(format!(r"\\.\{letter}:")).ok()?;
    load(&volume, progress).ok()
}

/// La lettre, si ce chemin désigne un disque entier.
pub fn drive_letter(root: &Path) -> Option<char> {
    let mut parts = root.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return None;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return None;
    };
    (parts.next() == Some(Component::RootDir) && parts.next().is_none()).then_some(letter as char)
}

fn load(volume: &File, progress: &Progress) -> Result<Table> {
    let stream = Stream::open(volume)?;
    let mut parts = Vec::new();
    let mut offset = 0;
    let mut current = stream.read(0, CHUNK)?;
    while !current.is_empty() {
        if progress.cancelled() {
            return Err(ErrorKind::Interrupted.into());
        }
        let next = offset + current.len() as u64;
        // Pendant l'étude d'un morceau, le suivant est déjà en cours de lecture.
        let (following, done) = rayon::join(
            || stream.read(next, CHUNK),
            || parse_chunk(&mut current, offset, stream.record, progress),
        );
        parts.extend(done);
        offset = next;
        current = following?;
    }
    assemble(parts, (stream.length / stream.record as u64) as usize)
}

fn parse_chunk(chunk: &mut [u8], offset: u64, record: usize, progress: &Progress) -> Vec<Part> {
    let first = offset / record as u64;
    let per_slice = SLICE.max(record) / record;
    chunk
        .par_chunks_mut(per_slice * record)
        .enumerate()
        .map(|(index, slice)| {
            let mut part = Part::default();
            let first = first + (index * per_slice) as u64;
            for (i, bytes) in slice.chunks_exact_mut(record).enumerate() {
                // Une fiche illisible ou libre ne doit pas arrêter les autres.
                if let Ok(id) = u32::try_from(first + i as u64) {
                    parse_record(bytes, id, &mut part);
                }
            }
            let files = part.records.iter().filter(|r| r.main && !r.facts.folder);
            let (count, size) = files.fold((0, 0), |(n, s), r| (n + 1, s + r.facts.size));
            progress.add(count, size);
            part
        })
        .collect()
}

fn assemble(parts: Vec<Part>, count: usize) -> Result<Table> {
    let mut files = vec![Facts::default(); count];
    for record in parts.iter().flat_map(|p| &p.records).filter(|r| r.main) {
        files[record.file as usize] = record.facts;
    }
    for record in parts.iter().flat_map(|p| &p.records).filter(|r| !r.main) {
        let Some(file) = files.get_mut(record.file as usize) else {
            continue;
        };
        let extra = record.facts;
        if file.used && file.sequence == extra.sequence {
            file.size = file.size.max(extra.size);
            file.allocated = file.allocated.max(extra.allocated);
            file.tag |= extra.tag;
        }
    }
    let root = files.get(ROOT as usize).copied().unwrap_or_default();
    if !root.used || !root.folder {
        return Err(invalid());
    }

    let mut names: Vec<Name> = parts.into_iter().flat_map(|p| p.names).collect();
    names.retain(|name| {
        let parent = files.get(name.parent as usize).copied().unwrap_or_default();
        name.file >= FIRST_USER_FILE
            && files.get(name.file as usize).is_some_and(|f| f.used)
            && parent.used
            && parent.folder
            && parent.sequence == name.parent_sequence
    });
    names.par_sort_unstable_by_key(|n| (n.parent, n.file));
    // Un dossier n'a qu'un seul parent : sur un disque abîmé, deux feraient une boucle.
    let mut placed = vec![false; count];
    names.retain(|name| {
        let index = name.file as usize;
        !files[index].folder || !std::mem::replace(&mut placed[index], true)
    });
    let mut starts = vec![0u32; count + 1];
    for name in &names {
        starts[name.parent as usize + 1] += 1;
    }
    for i in 1..starts.len() {
        starts[i] += starts[i - 1];
    }
    Ok(Table {
        files,
        names,
        starts,
    })
}

/// Le contenu de la MFT, éparpillé sur le disque.
struct Stream<'a> {
    volume: &'a File,
    cluster: u64,
    record: usize,
    /// Octets réellement remplis.
    length: u64,
    /// Morceaux successifs : adresse sur le disque et longueur, en octets.
    runs: Vec<(u64, u64)>,
}

impl<'a> Stream<'a> {
    fn open(volume: &'a File) -> Result<Self> {
        // Un disque ne se lit que par secteurs entiers, de 4 Ko au plus.
        let mut boot = [0u8; 4096];
        volume.seek_read(&mut boot, 0)?;
        if &boot[3..11] != b"NTFS    " {
            return Err(invalid());
        }
        let sector = u64::from(u16_at(&boot, 0x0B).ok_or_else(invalid)?);
        let cluster = sector * power(boot[0x0D], 1);
        let record = power(boot[0x40], cluster);
        let start = u64_at(&boot, 0x30).ok_or_else(invalid)?;
        let sound = matches!(sector, 256..=4096)
            && cluster.is_power_of_two()
            && cluster <= 2 << 20
            && matches!(record, 512..=65536)
            && record.is_power_of_two();
        let start = start.checked_mul(cluster).filter(|_| sound);
        let mut stream = Stream {
            volume,
            cluster,
            record: record as usize,
            length: record,
            runs: vec![(start.ok_or_else(invalid)?, record.next_multiple_of(cluster))],
        };

        // La première fiche de la table décrit la table elle-même.
        let mut first = stream.read(0, record)?;
        let sequence = repair(&mut first).ok_or_else(invalid)?;
        let (mut runs, mut list) = (Vec::new(), None);
        for attribute in attributes(&first) {
            match (attribute.kind, attribute.unnamed()) {
                (DATA, true) => {
                    stream.length = attribute.initialized().ok_or_else(invalid)?;
                    runs = attribute.runs(cluster).ok_or_else(invalid)?;
                }
                (ATTRIBUTE_LIST, _) => list = Some(attribute),
                _ => {}
            }
        }
        if runs.is_empty() || stream.length < u64::from(FIRST_USER_FILE) * record {
            return Err(invalid());
        }
        stream.runs = runs;
        if let Some(list) = list {
            let list = match list.value() {
                Some(value) => value.to_vec(),
                None => stream.outside(&list)?,
            };
            stream.follow(&list, sequence)?;
        }
        let known: u64 = stream.runs.iter().map(|r| r.1).sum();
        if known < stream.length {
            return Err(invalid());
        }
        stream.length -= stream.length % record;
        Ok(stream)
    }

    /// Une table très morcelée tient ses adresses sur plusieurs fiches. Chacune se
    /// trouve dans une partie de la table décrite par les précédentes.
    fn follow(&mut self, list: &[u8], sequence: u16) -> Result<()> {
        let mut entries = Vec::new();
        let mut rest = list;
        while let (Some(kind), Some(size)) = (u32_at(rest, 0), u16_at(rest, 4)) {
            let size = usize::from(size);
            if size < 0x1A || size > rest.len() {
                break;
            }
            let first = u64_at(rest, 8).ok_or_else(invalid)?;
            let (id, _) = reference(rest, 0x10).ok_or_else(invalid)?;
            if kind == DATA && rest[6] == 0 && first > 0 {
                entries.push((first, id));
            }
            rest = &rest[size..];
        }
        entries.sort_unstable();
        for (first, id) in entries {
            let known: u64 = self.runs.iter().map(|r| r.1).sum();
            if known != first.checked_mul(self.cluster).ok_or_else(invalid)? {
                return Err(invalid());
            }
            let size = self.record as u64;
            let mut record = self.read_known(u64::from(id) * size, size)?;
            repair(&mut record).ok_or_else(invalid)?;
            if reference(&record, 0x20) != Some((0, sequence)) {
                return Err(invalid());
            }
            let more = attributes(&record)
                .find(|a| a.kind == DATA && a.unnamed() && a.first_cluster() == Some(first))
                .and_then(|a| a.runs(self.cluster))
                .ok_or_else(invalid)?;
            self.runs.extend(more);
        }
        Ok(())
    }

    /// Valeur d'un attribut rangé ailleurs sur le disque.
    fn outside(&self, attribute: &Attribute) -> Result<Vec<u8>> {
        const LONGEST: u64 = 1 << 20;
        let length = attribute.initialized().ok_or_else(invalid)?;
        let runs = attribute.runs(self.cluster).ok_or_else(invalid)?;
        if length > LONGEST {
            return Err(invalid());
        }
        read_runs(self.volume, &runs, self.cluster, 0, length)
    }

    /// Lit au plus `size` octets ; rien une fois la fin atteinte.
    fn read(&self, offset: u64, size: u64) -> Result<Vec<u8>> {
        let size = size.min(self.length.saturating_sub(offset));
        self.read_known(offset, size)
    }

    fn read_known(&self, offset: u64, size: u64) -> Result<Vec<u8>> {
        read_runs(self.volume, &self.runs, self.cluster, offset, size)
    }
}

/// Lit `size` octets à partir de `offset`, dans un fichier fait de ces morceaux.
fn read_runs(
    volume: &File,
    runs: &[(u64, u64)],
    cluster: u64,
    offset: u64,
    size: u64,
) -> Result<Vec<u8>> {
    // Le disque ne donne que des groupes de secteurs entiers.
    let start = offset - offset % cluster;
    let end = (offset + size).next_multiple_of(cluster);
    let mut buffer = vec![0u8; (end - start) as usize];
    let (mut filled, mut position) = (0usize, 0u64);
    for &(address, length) in runs {
        let wanted = start + filled as u64;
        if filled < buffer.len() && wanted < position + length {
            let skipped = wanted - position;
            let count = (length - skipped).min((buffer.len() - filled) as u64) as usize;
            let mut target = &mut buffer[filled..filled + count];
            let mut from = address.checked_add(skipped).ok_or_else(invalid)?;
            while !target.is_empty() {
                let read = volume.seek_read(target, from)?;
                if read == 0 {
                    return Err(ErrorKind::UnexpectedEof.into());
                }
                from += read as u64;
                target = &mut target[read..];
            }
            filled += count;
        }
        position += length;
    }
    if filled < buffer.len() {
        return Err(ErrorKind::UnexpectedEof.into());
    }
    let skipped = (offset - start) as usize;
    buffer.drain(..skipped);
    buffer.truncate(size as usize);
    Ok(buffer)
}

fn parse_record(bytes: &mut [u8], id: u32, part: &mut Part) -> Option<()> {
    const IN_USE: u16 = 1;
    const FOLDER: u16 = 2;
    const DIRECTORY: u32 = 0x10;
    let flags = u16_at(bytes, 0x16)?;
    if flags & IN_USE == 0 {
        return None;
    }
    let sequence = repair(bytes)?;
    // Une fiche qui en complète une autre donne le numéro de la principale.
    let (file, sequence, main) = match reference(bytes, 0x20)? {
        (0, 0) => (id, sequence, true),
        (base, sequence) => (base, sequence, false),
    };
    let mut facts = Facts {
        sequence,
        used: true,
        folder: flags & FOLDER != 0,
        ..Facts::default()
    };
    for attribute in attributes(bytes) {
        match attribute.kind {
            STANDARD_INFORMATION => {
                if let Some(value) = attribute.value() {
                    facts.modified = u64_at(value, 0x08).unwrap_or(0);
                    facts.attributes = u32_at(value, 0x20).unwrap_or(0);
                }
            }
            FILE_NAME => {
                if let Some(name) = attribute.value().and_then(|v| read_name(v, file)) {
                    part.names.push(name);
                }
            }
            // Un fichier peut avoir d'autres contenus, nommés : Windows ne les compte pas.
            DATA if attribute.unnamed() => {
                if let Some((size, allocated)) = attribute.sizes() {
                    facts.size = size;
                    facts.allocated = allocated;
                }
            }
            REPARSE_POINT => {
                let tag = attribute.value().and_then(|v| u32_at(v, 0));
                facts.tag = tag.unwrap_or(0);
            }
            _ => {}
        }
    }
    // Windows ajoute lui-même cet attribut, que le disque ne note pas ici.
    if facts.folder {
        facts.attributes |= DIRECTORY;
    }
    part.records.push(Record { file, main, facts });
    Some(())
}

fn read_name(value: &[u8], file: u32) -> Option<Name> {
    /// Nom court hérité du DOS, en plus du vrai nom.
    const SHORT: u8 = 2;
    let (parent, parent_sequence) = reference(value, 0)?;
    let length = usize::from(*value.get(0x40)?);
    if *value.get(0x41)? == SHORT {
        return None;
    }
    let units: Vec<u16> = value
        .get(0x42..0x42 + 2 * length)?
        .as_chunks()
        .0
        .iter()
        .map(|&pair| u16::from_le_bytes(pair))
        .collect();
    Some(Name {
        parent,
        parent_sequence,
        file,
        text: String::from_utf16_lossy(&units).into(),
    })
}

/// Remet en place la fin de chaque secteur, que NTFS remplace par un témoin pour
/// repérer une écriture interrompue. Renvoie le numéro de série de la fiche.
fn repair(record: &mut [u8]) -> Option<u16> {
    const SECTOR: usize = 512;
    if record.get(..4)? != b"FILE" {
        return None;
    }
    let start = usize::from(u16_at(record, 4)?);
    let count = usize::from(u16_at(record, 6)?);
    if count != record.len() / SECTOR + 1 || start + 2 * count > SECTOR - 2 {
        return None;
    }
    let witness = u16_at(record, start)?;
    for i in 1..count {
        let end = i * SECTOR - 2;
        if u16_at(record, end)? != witness {
            return None;
        }
        let saved = start + 2 * i;
        record.copy_within(saved..saved + 2, end);
    }
    u16_at(record, 0x10)
}

struct Attribute<'a> {
    kind: u32,
    bytes: &'a [u8],
}

fn attributes(record: &[u8]) -> impl Iterator<Item = Attribute<'_>> {
    let mut offset = u16_at(record, 0x14).map_or(usize::MAX, usize::from);
    std::iter::from_fn(move || {
        let rest = record.get(offset..)?;
        let kind = u32_at(rest, 0)?;
        let length = u32_at(rest, 4)? as usize;
        if kind == END || length < 0x18 {
            return None;
        }
        offset += length;
        let bytes = rest.get(..length)?;
        Some(Attribute { kind, bytes })
    })
}

impl<'a> Attribute<'a> {
    fn unnamed(&self) -> bool {
        self.bytes[9] == 0
    }

    /// Les petites valeurs sont dans la fiche, les autres ailleurs sur le disque.
    fn is_inside(&self) -> bool {
        self.bytes[8] == 0
    }

    fn value(&self) -> Option<&'a [u8]> {
        if !self.is_inside() {
            return None;
        }
        let start = usize::from(u16_at(self.bytes, 0x14)?);
        let length = u32_at(self.bytes, 0x10)? as usize;
        self.bytes.get(start..start.checked_add(length)?)
    }

    /// Place de ce morceau dans le contenu, en groupes de secteurs.
    fn first_cluster(&self) -> Option<u64> {
        if self.is_inside() {
            return None;
        }
        u64_at(self.bytes, 0x10)
    }

    /// Taille du contenu, et place prise. Seul le premier morceau les donne.
    fn sizes(&self) -> Option<(u64, u64)> {
        if self.is_inside() {
            return Some((u64::from(u32_at(self.bytes, 0x10)?), 0));
        }
        if self.first_cluster()? != 0 {
            return None;
        }
        const COMPRESSED_OR_SPARSE: u16 = 0x80FF;
        let packed = u16_at(self.bytes, 0x0C)? & COMPRESSED_OR_SPARSE != 0;
        let allocated = u64_at(self.bytes, if packed { 0x40 } else { 0x28 })?;
        let size = u64_at(self.bytes, 0x30).filter(|&size| size <= LARGEST)?;
        Some((size, allocated))
    }

    fn initialized(&self) -> Option<u64> {
        self.first_cluster().filter(|&first| first == 0)?;
        u64_at(self.bytes, 0x38)
    }

    /// Adresses du contenu. Chacune est notée par son écart avec la précédente.
    fn runs(&self, cluster: u64) -> Option<Vec<(u64, u64)>> {
        self.first_cluster()?;
        let mut rest = self.bytes.get(usize::from(u16_at(self.bytes, 0x20)?)..)?;
        let mut runs = Vec::new();
        let mut address = 0i64;
        while let Some((&header, after)) = rest.split_first() {
            if header == 0 {
                break;
            }
            let (length_size, move_size) = (usize::from(header & 15), usize::from(header >> 4));
            // Un morceau sans adresse serait un trou : la table n'en a jamais.
            if !(1..=8).contains(&length_size) || !(1..=8).contains(&move_size) {
                return None;
            }
            let length = little(after.get(..length_size)?);
            let shift = 64 - 8 * move_size as u32;
            let moved = after.get(length_size..length_size + move_size)?;
            address = address.checked_add((little(moved) << shift) as i64 >> shift)?;
            let start = u64::try_from(address).ok()?.checked_mul(cluster)?;
            let length = length.checked_mul(cluster).filter(|&l| l <= LARGEST)?;
            runs.push((start, length));
            rest = &after[length_size + move_size..];
        }
        Some(runs)
    }
}

fn little(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .rev()
        .fold(0, |value, &b| value << 8 | u64::from(b))
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(little(bytes.get(offset..offset + 2)?) as u16)
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(little(bytes.get(offset..offset + 4)?) as u32)
}

fn u64_at(bytes: &[u8], offset: usize) -> Option<u64> {
    Some(little(bytes.get(offset..offset + 8)?))
}

/// Désignation d'un fichier : son numéro, et le nombre de fois où ce numéro a servi.
fn reference(bytes: &[u8], offset: usize) -> Option<(u32, u16)> {
    let value = u64_at(bytes, offset)?;
    let id = u32::try_from(value & 0xFFFF_FFFF_FFFF).ok()?;
    Some((id, (value >> 48) as u16))
}

/// Taille notée sur un octet : un nombre de `unit`, ou l'opposé d'une puissance de deux.
fn power(value: u8, unit: u64) -> u64 {
    match value as i8 {
        small @ ..0 => 1u64
            .checked_shl(u32::from(small.unsigned_abs()))
            .unwrap_or(0),
        _ => u64::from(value) * unit,
    }
}

fn invalid() -> Error {
    ErrorKind::InvalidData.into()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::engine::util::testing::TempDir;

    const RECORD: usize = 1024;
    const CLUSTER: usize = 4096;
    const IN_USE: u16 = 1;
    const FOLDER: u16 = 3;

    fn put(bytes: &mut [u8], offset: usize, value: &[u8]) {
        bytes[offset..offset + value.len()].copy_from_slice(value);
    }

    fn place(id: u32, sequence: u16) -> [u8; 8] {
        (u64::from(id) | u64::from(sequence) << 48).to_le_bytes()
    }

    fn inside(kind: u32, value: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; (0x18 + value.len()).next_multiple_of(8)];
        let length = bytes.len() as u32;
        put(&mut bytes, 0, &kind.to_le_bytes());
        put(&mut bytes, 4, &length.to_le_bytes());
        put(&mut bytes, 0x10, &(value.len() as u32).to_le_bytes());
        put(&mut bytes, 0x14, &0x18u16.to_le_bytes());
        put(&mut bytes, 0x18, value);
        bytes
    }

    fn outside(kind: u32, first: u64, size: u64, runs: &[u8]) -> Vec<u8> {
        let mut bytes = vec![0; (0x41 + runs.len()).next_multiple_of(8)];
        let length = bytes.len() as u32;
        put(&mut bytes, 0, &kind.to_le_bytes());
        put(&mut bytes, 4, &length.to_le_bytes());
        bytes[8] = 1;
        put(&mut bytes, 0x10, &first.to_le_bytes());
        put(&mut bytes, 0x20, &0x40u16.to_le_bytes());
        for offset in [0x28, 0x30, 0x38] {
            put(&mut bytes, offset, &size.to_le_bytes());
        }
        put(&mut bytes, 0x40, runs);
        bytes
    }

    fn named(parent: (u32, u16), name: &str, space: u8) -> Vec<u8> {
        let units: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let mut value = vec![0; 0x42];
        put(&mut value, 0, &place(parent.0, parent.1));
        value[0x40] = (units.len() / 2) as u8;
        value[0x41] = space;
        value.extend(units);
        inside(FILE_NAME, &value)
    }

    fn standard(attributes: u32) -> Vec<u8> {
        let mut value = [0; 0x30];
        put(&mut value, 0x08, &130_000_000_000_000_000u64.to_le_bytes());
        put(&mut value, 0x20, &attributes.to_le_bytes());
        inside(STANDARD_INFORMATION, &value)
    }

    fn record(flags: u16, base: [u8; 8], attributes: &[Vec<u8>]) -> Vec<u8> {
        let mut bytes = vec![0; RECORD];
        put(&mut bytes, 0, b"FILE");
        put(&mut bytes, 4, &0x30u16.to_le_bytes());
        put(&mut bytes, 6, &3u16.to_le_bytes());
        put(&mut bytes, 0x10, &1u16.to_le_bytes());
        put(&mut bytes, 0x14, &0x38u16.to_le_bytes());
        put(&mut bytes, 0x16, &flags.to_le_bytes());
        put(&mut bytes, 0x20, &base);
        let mut offset = 0x38;
        for attribute in attributes {
            put(&mut bytes, offset, attribute);
            offset += attribute.len();
        }
        put(&mut bytes, offset, &END.to_le_bytes());
        put(&mut bytes, 0x30, &7u16.to_le_bytes());
        for (saved, end) in [(0x32, 510), (0x34, 1022)] {
            bytes.copy_within(end..end + 2, saved);
            put(&mut bytes, end, &7u16.to_le_bytes());
        }
        bytes
    }

    /// Un petit disque dont la table est en deux morceaux, le second étant décrit
    /// par une fiche à part.
    pub fn example_disk(dir: &TempDir) -> File {
        const ALONE: [u8; 8] = [0; 8];
        let root = (ROOT, 1);
        let mut table = vec![vec![0; RECORD]; 40];
        let mut list = Vec::new();
        for (first, id) in [(0u64, 0), (8, 20)] {
            let mut entry = vec![0; 0x20];
            put(&mut entry, 0, &DATA.to_le_bytes());
            put(&mut entry, 4, &0x20u16.to_le_bytes());
            put(&mut entry, 8, &first.to_le_bytes());
            put(&mut entry, 0x10, &place(id, 1));
            list.extend(entry);
        }
        // Huit groupes de secteurs à l'adresse 4, puis deux à l'adresse 2.
        let size = (40 * RECORD) as u64;
        let main = outside(DATA, 0, size, &[0x11, 8, 4]);
        table[0] = record(IN_USE, ALONE, &[inside(ATTRIBUTE_LIST, &list), main]);
        table[20] = record(IN_USE, place(0, 1), &[outside(DATA, 8, 0, &[0x11, 2, 2])]);
        table[5] = record(FOLDER, ALONE, &[standard(0), named(root, ".", 3)]);
        table[6] = record(IN_USE, ALONE, &[named(root, "$Bitmap", 3)]);

        let photos = named(root, "Été à la mer", 1);
        let short = named(root, "TALAM~1", 2);
        table[24] = record(FOLDER, ALONE, &[standard(0), short, photos]);
        let inner = (24, 1);
        // Le contenu et le second nom de ce fichier sont sur une autre fiche.
        table[25] = record(IN_USE, ALONE, &[standard(0x20), named(inner, "a.jpg", 1)]);
        table[38] = record(
            IN_USE,
            place(25, 1),
            &[named(root, "copie.jpg", 1), outside(DATA, 0, 7000, &[])],
        );
        table[26] = record(
            IN_USE,
            ALONE,
            &[named(inner, "b.txt", 3), inside(DATA, b"12345")],
        );
        let link = inside(REPARSE_POINT, &0xA000_0003u32.to_le_bytes());
        table[27] = record(FOLDER, ALONE, &[named(root, "lien", 3), link]);
        let online = inside(REPARSE_POINT, &0x9000_701Au32.to_le_bytes());
        let mut content = outside(DATA, 0, 900, &[]);
        put(&mut content, 0x0C, &0x8000u16.to_le_bytes());
        table[28] = record(
            IN_USE,
            ALONE,
            &[named(inner, "nuage.zip", 3), online, content],
        );
        // Supprimé, rangé dans un dossier disparu, puis mal écrit.
        table[29] = record(0, ALONE, &[named(root, "parti", 3)]);
        table[30] = record(IN_USE, ALONE, &[named((24, 9), "ancien", 3)]);
        table[31] = record(IN_USE, ALONE, &[named(root, "abîmé", 3)]);
        table[31][1022] ^= 1;
        // Deux dossiers rangés l'un dans l'autre.
        table[32] = record(
            FOLDER,
            ALONE,
            &[named((33, 1), "x", 3), named(root, "x", 3)],
        );
        table[33] = record(FOLDER, ALONE, &[named((32, 1), "y", 3)]);

        let mut disk = vec![0; 12 * CLUSTER];
        put(&mut disk, 3, b"NTFS    ");
        put(&mut disk, 0x0B, &512u16.to_le_bytes());
        disk[0x0D] = 8;
        put(&mut disk, 0x30, &4u64.to_le_bytes());
        disk[0x40] = -10i8 as u8;
        for (index, bytes) in table.iter().enumerate() {
            let start = if index < 32 { 4 * CLUSTER } else { 2 * CLUSTER };
            put(&mut disk, start + index % 32 * RECORD, bytes);
        }
        File::open(dir.file("disque.img", &disk)).unwrap()
    }

    /// Lit une image de disque comme si c'était un disque.
    pub fn read_image(image: &File) -> Option<Table> {
        load(image, &Progress::default()).ok()
    }

    fn listed(table: &Table, folder: u32) -> Vec<(String, u64)> {
        let children = table.children(folder);
        let mut found: Vec<_> = children
            .map(|c| (c.name.to_owned(), c.facts.size))
            .collect();
        found.sort();
        found
    }

    #[test]
    fn every_kind_of_record_is_understood() {
        let dir = TempDir::new();
        let table = read_image(&example_disk(&dir)).unwrap();
        let root = listed(&table, ROOT);
        let expected = [
            ("copie.jpg", 7000),
            ("lien", 0),
            ("x", 0),
            ("Été à la mer", 0),
        ];
        assert_eq!(root, expected.map(|(n, s)| (n.to_owned(), s)));
        let inner = listed(&table, 24);
        let expected = [("a.jpg", 7000), ("b.txt", 5), ("nuage.zip", 900)];
        assert_eq!(inner, expected.map(|(n, s)| (n.to_owned(), s)));

        let cloud: Vec<_> = table
            .children(24)
            .filter(|c| c.facts.is_cloud_only())
            .collect();
        assert_eq!(cloud.len(), 1);
        assert_eq!(cloud[0].name, "nuage.zip");
        let links: Vec<_> = table.children(ROOT).filter(|c| c.facts.is_link()).collect();
        assert_eq!(links.len(), 1);
        assert!(links[0].facts.folder);
        // 130 000 000 000 000 000 dixièmes de microseconde : décembre 2012.
        let since = table.files[25]
            .modified()
            .duration_since(SystemTime::UNIX_EPOCH);
        assert_eq!(since.unwrap().as_secs(), 1_355_526_400);
    }

    #[test]
    fn damaged_disks_never_crash() {
        let dir = TempDir::new();
        example_disk(&dir);
        let path = dir.0.join("disque.img");
        let sound = std::fs::read(&path).unwrap();
        let mut seed = 1u64;
        let mut next = |limit: usize| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % limit
        };
        for _ in 0..3000 {
            let mut disk = sound.clone();
            for _ in 0..4 {
                let used = [(0, 0x50), (4 * CLUSTER, 0x200), (4 * CLUSTER, 8 * CLUSTER)];
                let (start, length) = used[next(3)];
                disk[start + next(length)] = next(256) as u8;
            }
            std::fs::write(&path, &disk).unwrap();
            let _ = read_image(&File::open(&path).unwrap());
        }
        std::fs::write(&path, b"NTFS").unwrap();
        assert!(read_image(&File::open(&path).unwrap()).is_none());
    }

    #[test]
    fn only_whole_drives_are_read_directly() {
        assert_eq!(drive_letter(Path::new(r"C:\")), Some('C'));
        for other in [r"C:\Windows", "C:", r"\\serveur\partage\", ""] {
            assert_eq!(drive_letter(Path::new(other)), None, "{other}");
        }
    }

    /// Image faite par un autre logiciel, à donner dans la variable BALAI_NTFS.
    #[test]
    #[ignore]
    fn foreign_image_is_understood() {
        let image = File::open(std::env::var("BALAI_NTFS").unwrap()).unwrap();
        let table = read_image(&image).unwrap();
        let mut folders = vec![(ROOT, String::new())];
        while let Some((id, path)) = folders.pop() {
            for child in table.children(id) {
                let path = format!("{path}/{}", child.name);
                println!("{path} {} {}", child.facts.size, child.facts.folder);
                if child.facts.folder {
                    folders.push((child.id, path));
                }
            }
        }
    }
}
