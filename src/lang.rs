//! Langue de l'interface. Le texte français sert de clé ; `english.rs` donne la
//! traduction. Un texte sans traduction reste en français.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;

mod english;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    French,
    English,
}

thread_local! {
    /// Propre au fil de l'interface, le seul à afficher des textes.
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::French) };
}

static ENGLISH: LazyLock<HashMap<&str, &str>> =
    LazyLock::new(|| english::TEXTS.iter().copied().collect());

pub fn set(lang: Lang) {
    CURRENT.set(lang);
}

pub fn current() -> Lang {
    CURRENT.get()
}

/// Traduit un texte. Ceux qui ne sont pas à nous (nom d'un dossier…) restent tels quels.
pub fn text(french: &str) -> &str {
    match current() {
        Lang::French => french,
        Lang::English => ENGLISH.get(french).copied().unwrap_or(french),
    }
}

/// Remplace chaque `{}` par la valeur suivante, et `{2}` par la troisième.
pub fn fill(template: &str, values: &[&dyn Display]) -> String {
    let mut result = String::new();
    let mut rest = template;
    let mut next = 0;
    while let Some((before, after)) = rest.split_once('{') {
        let Some((place, after)) = after.split_once('}') else {
            break;
        };
        result += before;
        let index = place.parse().unwrap_or_else(|_| {
            next += 1;
            next - 1
        });
        if let Some(value) = values.get(index) {
            result += &value.to_string();
        }
        rest = after;
    }
    result + rest
}

/// `tr!("Bonjour")` ou `tr!("{} sur {}", a, b)`.
#[macro_export]
macro_rules! tr {
    ($text:literal) => { $crate::lang::text($text) };
    ($text:literal, $($value:expr),+ $(,)?) => {
        $crate::lang::fill($crate::lang::text($text), &[$(&$value as &dyn std::fmt::Display),+])
    };
}

/// Signale un texte affiché ailleurs : il faudra le passer à [`text`].
#[macro_export]
macro_rules! msg {
    ($text:literal) => {
        $text
    };
}

/// Nom anglais au singulier et au pluriel.
pub fn english_noun(noun: &str) -> (&str, &str) {
    match noun {
        "fichier" => ("file", "files"),
        "dossier" => ("folder", "folders"),
        "lien" => ("link", "links"),
        "autre" => ("other", "others"),
        "copie" => ("copy", "copies"),
        "logiciel" => ("app", "apps"),
        "composant" => ("component", "components"),
        "ligne" => ("entry", "entries"),
        "raccourci" => ("shortcut", "shortcuts"),
        "programme" => ("program", "programs"),
        _ => (noun, noun),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Textes marqués `tr!` ou `msg!` dans tout le code.
    fn marked_texts(folder: &std::path::Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                marked_texts(&path, found);
                continue;
            }
            if path.ends_with("lang.rs") {
                continue;
            }
            let code = std::fs::read_to_string(&path).unwrap().replace('\r', "");
            for mark in ["tr!(", "msg!("] {
                for after in code.split(mark).skip(1) {
                    if let Some(text) = after.trim_start().strip_prefix('"') {
                        found.push(read_literal(text));
                    }
                }
            }
        }
    }

    fn read_literal(code: &str) -> String {
        let mut text = String::new();
        let mut chars = code.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => match chars.next() {
                    Some('n') => text.push('\n'),
                    // Texte coupé sur deux lignes de code.
                    Some('\n') => while chars.next_if(|c| c.is_whitespace()).is_some() {},
                    other => text.extend(other),
                },
                _ => text.push(c),
            }
        }
        text
    }

    #[test]
    fn every_text_is_translated() {
        let mut texts = Vec::new();
        let code = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        marked_texts(&code, &mut texts);
        assert!(texts.len() > 250, "textes mal repérés");
        for text in &texts {
            let english = ENGLISH.get(text.as_str());
            let english = english.unwrap_or_else(|| panic!("sans traduction : {text}"));
            let places = |t: &str| t.matches('{').count();
            assert_eq!(places(text), places(english), "valeurs perdues : {text}");
        }
        for (text, _) in english::TEXTS {
            assert!(
                texts.iter().any(|t| t == text),
                "n'est plus affiché : {text}"
            );
        }
    }

    #[test]
    fn values_can_change_places() {
        assert_eq!(fill("{} sur {}", &[&1, &"deux"]), "1 sur deux");
        assert_eq!(fill("{1} of {0}", &[&1, &"deux"]), "deux of 1");
    }
}
