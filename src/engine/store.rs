//! Applications du Microsoft Store, que Windows range à part des autres logiciels.

use super::scan;
use super::task::Progress;
use std::path::{Path, PathBuf};
use windows::ApplicationModel::{Package, PackageSignatureKind};
use windows::Foundation::Uri;
use windows::Management::Deployment::PackageManager;
use windows::core::{HSTRING, Result};

pub struct App {
    pub name: String,
    pub publisher: String,
    pub version: String,
    /// Nom complet, qui désigne cette version précise.
    pub id: String,
    pub size: Option<u64>,
    pub logo: Option<PathBuf>,
    /// Vient bien du Store, et non d'un site ou d'un autre logiciel.
    pub from_store: bool,
    /// Absente du menu Démarrer : codec, langue, module d'un logiciel.
    pub component: bool,
}

/// Applications du compte courant que l'on peut retirer.
pub fn list() -> Vec<App> {
    // Un compte vide désigne celui qui utilise Balai.
    let packages =
        PackageManager::new().and_then(|m| m.FindPackagesByUserSecurityId(&HSTRING::new()));
    let Ok(packages) = packages else {
        return Vec::new();
    };
    let apps = packages.into_iter().filter_map(|p| read(&p).ok().flatten());
    apps.collect()
}

fn read(package: &Package) -> Result<Option<App>> {
    let signature = package.SignatureKind()?;
    let id = package.Id()?;
    if package.IsFramework()?
        || package.IsResourcePackage()?
        || package.IsOptional()?
        || signature == PackageSignatureKind::System
        || is_essential(&id.Name()?.to_string())
    {
        return Ok(None);
    }
    let name = package.DisplayName()?.to_string();
    // Nom jamais traduit par Windows : rien d'utile à montrer.
    if name.trim().is_empty() || name.starts_with("ms-resource:") {
        return Ok(None);
    }
    let version = id.Version()?;
    let publisher = package.PublisherDisplayName().unwrap_or_default();
    Ok(Some(App {
        name,
        publisher: publisher.to_string(),
        version: format!("{}.{}.{}", version.Major, version.Minor, version.Build),
        id: id.FullName()?.to_string(),
        size: package
            .InstalledPath()
            .ok()
            .and_then(|folder| size_of(Path::new(&folder.to_string()))),
        logo: package.Logo().ok().and_then(|logo| logo_file(&logo)),
        from_store: signature == PackageSignatureKind::Store,
        component: package.GetAppListEntries()?.Size()? == 0,
    }))
}

fn size_of(folder: &Path) -> Option<u64> {
    let size = scan::scan(folder, &Progress::default())?.tree.size;
    (size > 0).then_some(size)
}

/// Sans elles, on ne pourrait plus rien installer, ou d'autres applications cesseraient
/// de marcher.
fn is_essential(name: &str) -> bool {
    const STARTS: [&str; 8] = [
        "microsoft.windowsstore",
        "microsoft.storepurchaseapp",
        "microsoft.desktopappinstaller",
        "microsoft.sechealthui",
        "microsoft.windowsappruntime",
        "microsoft.winappruntime",
        "microsoftcorporationii.winappruntime",
        "microsoftwindows.",
    ];
    let name = name.to_lowercase();
    STARTS.iter().any(|start| name.starts_with(start))
}

fn logo_file(logo: &Uri) -> Option<PathBuf> {
    let path = Uri::UnescapeComponent(&logo.Path().ok()?).ok()?.to_string();
    let path = PathBuf::from(path.trim_start_matches('/').replace('/', r"\"));
    if path.is_file() {
        return Some(path);
    }
    sized_logo(&path)
}

/// « Logo.png » n'existe souvent que par tailles : « Logo.scale-200.png ».
fn sized_logo(path: &Path) -> Option<PathBuf> {
    let start = format!("{}.", path.file_stem()?.to_str()?.to_lowercase());
    let files = std::fs::read_dir(path.parent()?).ok()?.flatten();
    let sized = files.filter(|file| {
        let name = file.file_name().to_string_lossy().to_lowercase();
        // « contrast » : versions en noir et blanc, pour les malvoyants.
        name.starts_with(&start) && name.ends_with(".png") && !name.contains("contrast")
    });
    let best = sized.max_by_key(|file| file.metadata().map_or(0, |m| m.len()))?;
    Some(best.path())
}

/// Retire l'application et ses données. Renvoie `true` si elle n'est plus là.
pub fn remove(id: &str) -> bool {
    let id = HSTRING::from(id);
    let Ok(manager) = PackageManager::new() else {
        return false;
    };
    // L'erreur éventuelle compte moins que le résultat, vérifié juste après.
    let _ = manager.RemovePackageAsync(&id).and_then(|work| work.join());
    let is_it = |p: Package| p.Id().and_then(|i| i.FullName()).is_ok_and(|n| n == id);
    manager
        .FindPackagesByUserSecurityId(&HSTRING::new())
        .is_ok_and(|packages| !packages.into_iter().any(is_it))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::TempDir;

    #[test]
    fn what_windows_needs_is_never_offered() {
        assert!(is_essential("Microsoft.WindowsStore"));
        assert!(is_essential("MicrosoftWindows.Client.CBS"));
        assert!(!is_essential("Microsoft.WindowsCalculator"));
        assert!(!is_essential("Studio.Exemple"));
    }

    #[test]
    fn the_sharpest_logo_is_found() {
        let dir = TempDir::new();
        dir.file("Logo.scale-100.png", &[1; 10]);
        let best = dir.file("Logo.scale-200.png", &[1; 40]);
        dir.file("Logo.scale-200_contrast-black.png", &[1; 90]);
        dir.file("Logo2.png", &[1; 90]);
        assert_eq!(sized_logo(&dir.0.join("Logo.png")), Some(best));
        assert_eq!(sized_logo(&dir.0.join("Absent.png")), None);
    }

    /// Lit la vraie liste de ce PC, sans afficher un nom et sans rien retirer.
    #[test]
    #[ignore]
    fn windows_gives_the_list() {
        let apps = list();
        println!("{} applications", apps.len());
        assert!(apps.iter().all(|a| !a.name.is_empty() && !a.id.is_empty()));
    }
}
