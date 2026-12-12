//! Niveau FFV → catégorie lisible ; repérage des championnats.

use crate::model::Entry;
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Categorie {
    International,
    ChampionnatDeFrance,
    National,
    Interregional,
    Regional,
    Departemental,
    Club,
}

impl Categorie {
    pub const TOUTES: [Categorie; 7] = [
        Categorie::International,
        Categorie::ChampionnatDeFrance,
        Categorie::National,
        Categorie::Interregional,
        Categorie::Regional,
        Categorie::Departemental,
        Categorie::Club,
    ];

    pub fn libelle(&self) -> &'static str {
        match self {
            Categorie::International => "International",
            Categorie::ChampionnatDeFrance => crate::langue::t("Championnat de France", "French Championship"),
            Categorie::National => "National",
            Categorie::Interregional => crate::langue::t("Interrégional", "Interregional"),
            Categorie::Regional => crate::langue::t("Régional", "Regional"),
            Categorie::Departemental => crate::langue::t("Départemental", "Departmental"),
            Categorie::Club => "Club",
        }
    }

    pub fn cle(&self) -> &'static str {
        match self {
            Categorie::International => "international",
            Categorie::ChampionnatDeFrance => "france",
            Categorie::National => "national",
            Categorie::Interregional => "interregional",
            Categorie::Regional => "regional",
            Categorie::Departemental => "departemental",
            Categorie::Club => "club",
        }
    }

    /// Poids du niveau dans les scores (meilleure saison, meilleur résultat).
    pub fn poids(&self) -> f64 {
        match self {
            Categorie::International => 3.0,
            Categorie::ChampionnatDeFrance => 2.5,
            Categorie::National => 2.0,
            Categorie::Interregional => 1.5,
            _ => 1.0,
        }
    }
}

pub fn categorie(e: &Entry) -> Categorie {
    match e.niveau_code.as_deref() {
        Some("IN" | "IE") => Categorie::International,
        Some("FP" | "FCP" | "FJ" | "FA") => Categorie::ChampionnatDeFrance,
        Some("N") => Categorie::National,
        Some("IL") => Categorie::Interregional,
        Some("L") => Categorie::Regional,
        Some("D") => Categorie::Departemental,
        Some("CL") => Categorie::Club,
        _ => match e.grade.as_str() {
            "W" | "1" | "2" => Categorie::International,
            "3" => Categorie::National,
            "4" => Categorie::Interregional,
            "5A" => Categorie::Regional,
            "5B" => Categorie::Departemental,
            _ => Categorie::Club,
        },
    }
}

pub fn est_championnat_france(e: &Entry) -> bool {
    categorie(e) == Categorie::ChampionnatDeFrance
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inter {
    Europe,
    Monde,
}

/// Minuscules sans accents.
pub fn normaliser(s: &str) -> String {
    s.nfd().filter(|c| c.is_ascii()).collect::<String>().to_lowercase()
}

/// Championnat d'Europe ou du Monde : niveau international ET nom de championnat (approximatif).
pub fn championnat_international(e: &Entry) -> Option<Inter> {
    if categorie(e) != Categorie::International {
        return None;
    }
    let n = normaliser(&e.nom);
    let mots: Vec<&str> = n.split(|c: char| !c.is_ascii_alphanumeric()).filter(|m| !m.is_empty()).collect();
    let a = |m: &str| mots.contains(&m);
    let championnat = mots.iter().any(|m| m.starts_with("championnat") || m.starts_with("championship") || *m == "chpt" || *m == "ch");
    if a("worlds") || a("mondiaux") || (championnat && (a("monde") || a("world") || a("mondial"))) {
        Some(Inter::Monde)
    } else if a("euros") || (championnat && mots.iter().any(|m| m.starts_with("europ"))) {
        Some(Inter::Europe)
    } else {
        None
    }
}
