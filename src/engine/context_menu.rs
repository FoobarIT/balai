//! « Supprimer avec Balai », au clic droit dans l'Explorateur, pour ce compte.

use super::winapi::UNBLOCK_OPTION;
use windows_registry::{CURRENT_USER, Key, Result};

/// Les fichiers, puis les dossiers. L'installateur utilise les mêmes clés.
const PLACES: [&str; 2] = [r"*\shell\Balai", r"Directory\shell\Balai"];

fn classes() -> Result<Key> {
    CURRENT_USER.create(r"Software\Classes")
}

fn command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" {UNBLOCK_OPTION} \"%1\"", exe.display()))
}

/// Faux aussi si l'entrée lance un Balai rangé ailleurs, peut-être disparu.
pub fn is_installed() -> bool {
    classes().is_ok_and(|classes| is_installed_in(&classes))
}

pub fn set_installed(installed: bool, label: &str) -> bool {
    classes().is_ok_and(|classes| {
        if installed {
            install_in(&classes, label).is_ok()
        } else {
            remove_from(&classes);
            !is_installed_in(&classes)
        }
    })
}

fn is_installed_in(classes: &Key) -> bool {
    let expected = command();
    PLACES.iter().all(|place| {
        let key = classes.open(format!(r"{place}\command"));
        let found = key.and_then(|key| key.get_string("")).ok();
        found.is_some() && found == expected
    })
}

fn install_in(classes: &Key, label: &str) -> Result<()> {
    let command = command().unwrap_or_default();
    let exe = std::env::current_exe().unwrap_or_default();
    for place in PLACES {
        let key = classes.create(place)?;
        key.set_string("", label)?;
        key.set_string("Icon", exe.display().to_string())?;
        // Balai s'occupe d'un élément à la fois.
        key.set_string("MultiSelectModel", "Single")?;
        key.create("command")?.set_string("", &command)?;
    }
    Ok(())
}

fn remove_from(classes: &Key) {
    for place in PLACES {
        let _ = classes.remove_tree(place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::util::testing::TestKey;

    #[test]
    fn the_entry_comes_and_goes() {
        let TestKey(_, classes) = &TestKey::new();
        assert!(!is_installed_in(classes));
        install_in(classes, "Supprimer avec Balai").unwrap();
        assert!(is_installed_in(classes));
        let key = classes.open(PLACES[1]).unwrap();
        assert_eq!(key.get_string("").unwrap(), "Supprimer avec Balai");

        // Un Balai déplacé depuis : l'entrée est à refaire.
        let key = classes.create(format!(r"{}\command", PLACES[0])).unwrap();
        key.set_string("", r#""Q:\balai.exe" --debloquer "%1""#)
            .unwrap();
        assert!(!is_installed_in(classes));

        remove_from(classes);
        assert!(classes.open(PLACES[0]).is_err() && classes.open(PLACES[1]).is_err());
    }
}
