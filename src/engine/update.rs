//! Recherche d'une version plus récente, uniquement quand l'utilisateur le demande.

use super::winapi;

const HOST: &str = "github.com";
const LATEST: &str = "/FoobarIT/balai/releases/latest";
/// Page où télécharger la dernière version.
pub const DOWNLOAD_PAGE: &str = "https://github.com/FoobarIT/balai/releases/latest";

#[derive(Clone, PartialEq, Debug)]
pub enum Outcome {
    UpToDate,
    /// Numéro de la version plus récente.
    Newer(String),
    /// Pas d'Internet, ou réponse incompréhensible.
    Unreachable,
}

/// Demande à GitHub le numéro de la dernière version. Rien n'est téléchargé.
pub fn check() -> Outcome {
    // GitHub renvoie vers la page de la dernière version : son adresse contient le numéro.
    match winapi::redirection(HOST, LATEST) {
        Some(address) => compare(&address, env!("CARGO_PKG_VERSION")),
        None => Outcome::Unreachable,
    }
}

fn compare(address: &str, current: &str) -> Outcome {
    let latest = address
        .rsplit_once("/releases/tag/v")
        .and_then(|(_, version)| numbers(version));
    match (latest, numbers(current)) {
        (Some(latest), Some(current)) if latest > current => {
            let [major, minor, patch] = latest;
            Outcome::Newer(format!("{major}.{minor}.{patch}"))
        }
        (Some(_), Some(_)) => Outcome::UpToDate,
        _ => Outcome::Unreachable,
    }
}

/// « 0.3.0 » donne [0, 3, 0] ; toute autre forme est refusée.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let parts: Result<Vec<u32>, _> = version.split('.').map(str::parse).collect();
    parts.ok()?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAG: &str = "https://github.com/FoobarIT/balai/releases/tag/v";

    #[test]
    fn versions_are_compared_as_numbers() {
        let compare = |latest: &str, current| compare(&format!("{TAG}{latest}"), current);
        assert_eq!(compare("0.3.0", "0.3.0"), Outcome::UpToDate);
        assert_eq!(compare("0.2.0", "0.3.0"), Outcome::UpToDate);
        assert_eq!(compare("0.3.1", "0.3.0"), Outcome::Newer("0.3.1".into()));
        assert_eq!(compare("0.10.0", "0.9.5"), Outcome::Newer("0.10.0".into()));
    }

    #[test]
    fn an_unexpected_answer_never_announces_a_version() {
        for address in [
            "",
            "https://github.com/login",
            "https://github.com/FoobarIT/balai/releases",
            &format!("{TAG}0.4"),
            &format!("{TAG}0.4.0-beta"),
        ] {
            assert_eq!(compare(address, "0.3.0"), Outcome::Unreachable, "{address}");
        }
    }

    /// Interroge vraiment GitHub.
    #[test]
    #[ignore]
    fn github_answers() {
        let address = winapi::redirection(HOST, LATEST).expect("pas de réponse");
        println!("{address}");
        assert_ne!(check(), Outcome::Unreachable);
        assert_eq!(winapi::redirection("balai.invalid", "/"), None);
    }
}
