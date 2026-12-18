//! Langue de l'interface. Le texte français sert de clé ; chaque fichier du dossier
//! `lang` donne ses traductions. Un texte sans traduction reste en français.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::OnceLock;

mod arabic;
mod chinese;
mod english;
mod german;
mod italian;
mod japanese;
mod korean;
mod spanish;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    French,
    English,
    German,
    Spanish,
    Italian,
    Arabic,
    Chinese,
    Japanese,
    Korean,
}

impl Lang {
    pub const ALL: [Self; 9] = [
        Self::French,
        Self::English,
        Self::German,
        Self::Spanish,
        Self::Italian,
        Self::Arabic,
        Self::Chinese,
        Self::Japanese,
        Self::Korean,
    ];

    /// Nom de la langue, dans cette langue.
    pub fn name(self) -> &'static str {
        match self {
            Self::French => "Français",
            Self::English => "English",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::Italian => "Italiano",
            Self::Arabic => "العربية",
            Self::Chinese => "简体中文",
            Self::Japanese => "日本語",
            Self::Korean => "한국어",
        }
    }

    /// Code gardé dans les réglages.
    pub fn code(self) -> &'static str {
        match self {
            Self::French => "fr",
            Self::English => "en",
            Self::German => "de",
            Self::Spanish => "es",
            Self::Italian => "it",
            Self::Arabic => "ar",
            Self::Chinese => "zh",
            Self::Japanese => "ja",
            Self::Korean => "ko",
        }
    }

    /// Numéro que Windows donne à cette langue, sans le pays.
    fn windows_number(self) -> u16 {
        match self {
            Self::Arabic => 0x01,
            Self::Chinese => 0x04,
            Self::German => 0x07,
            Self::English => 0x09,
            Self::Spanish => 0x0a,
            Self::French => 0x0c,
            Self::Italian => 0x10,
            Self::Japanese => 0x11,
            Self::Korean => 0x12,
        }
    }

    /// L'anglais remplace les langues que Balai ne connaît pas.
    pub fn from_windows(number: u16) -> Self {
        let known = Self::ALL.into_iter().find(|l| l.windows_number() == number);
        known.unwrap_or(Self::English)
    }

    /// Séparateurs des milliers et des décimales.
    pub fn separators(self) -> (char, char) {
        match self {
            Self::French => ('\u{a0}', ','),
            Self::German | Self::Spanish | Self::Italian => ('.', ','),
            _ => (',', '.'),
        }
    }

    /// Textes traduits, puis noms comptés (« 3 fichiers »). Rien pour le français.
    fn tables(self) -> (Texts, Nouns) {
        match self {
            Self::French => (&[], &[]),
            Self::English => (english::TEXTS, english::NOUNS),
            Self::German => (german::TEXTS, german::NOUNS),
            Self::Spanish => (spanish::TEXTS, spanish::NOUNS),
            Self::Italian => (italian::TEXTS, italian::NOUNS),
            Self::Arabic => (arabic::TEXTS, arabic::NOUNS),
            Self::Chinese => (chinese::TEXTS, chinese::NOUNS),
            Self::Japanese => (japanese::TEXTS, japanese::NOUNS),
            Self::Korean => (korean::TEXTS, korean::NOUNS),
        }
    }

    fn translations(self) -> &'static HashMap<&'static str, String> {
        static READY: [OnceLock<HashMap<&str, String>>; Lang::ALL.len()] =
            [const { OnceLock::new() }; Lang::ALL.len()];
        READY[self as usize].get_or_init(|| {
            let texts = self.tables().0.iter();
            texts
                .map(|&(french, text)| (french, self.oriented(text)))
                .collect()
        })
    }

    /// En arabe, « ( » s'ouvre vers la gauche : le dessin à afficher est celui de « ) ».
    fn oriented(self, text: &str) -> String {
        if self != Self::Arabic {
            return text.to_owned();
        }
        let mirrored = |c| match c {
            '(' => ')',
            ')' => '(',
            '«' => '»',
            '»' => '«',
            '›' => '‹',
            c => c,
        };
        text.chars().map(mirrored).collect()
    }
}

type Texts = &'static [(&'static str, &'static str)];
/// Nom français, puis ses formes : voir [`form`].
type Nouns = &'static [(&'static str, &'static [&'static str])];

thread_local! {
    /// Propre au fil de l'interface, le seul à afficher des textes.
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::French) };
}

pub fn set(lang: Lang) {
    CURRENT.set(lang);
}

pub fn current() -> Lang {
    CURRENT.get()
}

/// Traduit un texte. Ceux qui ne sont pas à nous (nom d'un dossier…) restent tels quels.
pub fn text(french: &str) -> &str {
    let translations = current().translations();
    translations.get(french).map_or(french, String::as_str)
}

/// Pour un texte assemblé sans traduction, comme « Images (3) ».
pub fn oriented(text: &str) -> String {
    current().oriented(text)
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

/// « 3 fichiers » dans la langue de l'interface ; `count` est le nombre déjà mis en forme.
pub fn counted(n: u64, count: &str, noun: &str) -> String {
    let lang = current();
    let known = lang.tables().1.iter().find(|(french, _)| *french == noun);
    match known {
        Some((_, forms)) => fill(form(lang, n, forms), &[&count]),
        // Le français ajoute un « s », sauf à « mois » qui en a déjà un.
        None if n > 1 && !noun.ends_with('s') => format!("{count} {noun}s"),
        None => format!("{count} {noun}"),
    }
}

/// Une seule forme en chinois, japonais et coréen ; singulier et pluriel ailleurs. En arabe :
/// un, deux, de trois à dix, puis au-delà.
fn form<'a>(lang: Lang, n: u64, forms: &[&'a str]) -> &'a str {
    let index = match (lang, n) {
        (_, 1) => 0,
        (Lang::Arabic, 2) => 1,
        (Lang::Arabic, _) if (3..=10).contains(&(n % 100)) => 2,
        _ => forms.len() - 1,
    };
    forms[index.min(forms.len() - 1)]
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
        let nouns = english::NOUNS
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>();
        for lang in Lang::ALL.into_iter().filter(|&l| l != Lang::French) {
            let translations = lang.translations();
            for text in &texts {
                let translated = translations.get(text.as_str());
                let translated =
                    translated.unwrap_or_else(|| panic!("{lang:?}, sans traduction : {text}"));
                let mut places = [text, translated].map(|t| places(t));
                places.iter_mut().for_each(|p| p.sort());
                assert_eq!(places[0], places[1], "{lang:?}, valeurs perdues : {text}");
            }
            for text in translations.keys() {
                let shown = texts.iter().any(|t| t == text);
                assert!(shown, "{lang:?}, n'est plus affiché : {text}");
            }
            assert_eq!(
                lang.tables().0.len(),
                translations.len(),
                "{lang:?}, doublon"
            );
            let names: Vec<&str> = lang.tables().1.iter().map(|(name, _)| *name).collect();
            assert_eq!(names, nouns, "{lang:?}");
        }
    }

    /// Numéros des valeurs attendues par ce texte.
    fn places(text: &str) -> Vec<usize> {
        let mut next = 0;
        let values = text.split('{').skip(1).map(|after| {
            let place = after.split('}').next().unwrap();
            place.parse().unwrap_or_else(|_| {
                next += 1;
                next - 1
            })
        });
        values.collect()
    }

    #[test]
    fn numbers_follow_each_language() {
        let count = |lang, n: u64| {
            set(lang);
            let text = counted(n, &n.to_string(), "fichier");
            set(Lang::French);
            text
        };
        assert_eq!(count(Lang::French, 1), "1 fichier");
        assert_eq!(count(Lang::French, 2), "2 fichiers");
        assert_eq!(count(Lang::English, 0), "0 files");
        assert_eq!(count(Lang::German, 1), "1 Datei");
        assert_eq!(
            count(Lang::Japanese, 1),
            count(Lang::Japanese, 5).replace('5', "1")
        );
        let arabic: Vec<String> = [1, 2, 3, 11].map(|n| count(Lang::Arabic, n)).into();
        let different: std::collections::HashSet<_> = arabic.iter().collect();
        assert_eq!(different.len(), 4, "{arabic:?}");
        assert_eq!(Lang::from_windows(0x0c), Lang::French);
        assert_eq!(Lang::from_windows(0x13), Lang::English, "langue inconnue");
    }

    #[test]
    fn values_can_change_places() {
        assert_eq!(fill("{} sur {}", &[&1, &"deux"]), "1 sur deux");
        assert_eq!(fill("{1} of {0}", &[&1, &"deux"]), "deux of 1");
    }
}
