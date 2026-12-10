//! Comprendre ce que le visiteur a tapé : une licence (seule ou dans une URL) ou un nom.

use regex::Regex;
use std::sync::OnceLock;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Requete {
    Licence(String),
    Nom(String),
    Vide,
}

fn re_licence() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?i)(?:^|[^0-9A-Za-z])(\d{7}[A-Z])(?:$|[^0-9A-Za-z])").expect("regex licence"))
}

/// Une licence FFVoile bien formée, en majuscules.
pub fn licence_valide(s: &str) -> Option<String> {
    let s = s.trim().to_uppercase();
    (s.len() == 8 && s[..7].bytes().all(|b| b.is_ascii_digit()) && s.as_bytes()[7].is_ascii_uppercase()).then_some(s)
}

pub fn analyser(q: &str) -> Requete {
    if let Some(m) = re_licence().captures(q) {
        return Requete::Licence(m[1].to_uppercase());
    }
    let nom = q.split_whitespace().collect::<Vec<_>>().join(" ");
    if nom.chars().count() < 2 {
        Requete::Vide
    } else {
        Requete::Nom(nom)
    }
}
