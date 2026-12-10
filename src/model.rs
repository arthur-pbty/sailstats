//! Modèle de données : un profil, ses épreuves courues, et les données partagées (compétitions, épreuves, lieux).

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum EtatCollecte {
    Jamais,
    EnFile,
    Rapide,
    Detail { faits: u32, total: u32 },
    Pret,
    Echec(String),
    Introuvable,
}

/// Identité sportive seulement : ni date de naissance, ni coordonnées, ni photo.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Profil {
    pub licence: String,
    pub nom: String,
    pub prenom: String,
    pub club: Option<String>,
    pub ligue: Option<String>,
    pub cat_age: Option<String>,
    pub maj_le: Option<DateTime<Utc>>,
    pub etat: EtatCollecte,
}

impl Profil {
    pub fn nouveau(licence: &str) -> Self {
        Profil { licence: licence.into(), nom: String::new(), prenom: String::new(), club: None, ligue: None, cat_age: None, maj_le: None, etat: EtatCollecte::Jamais }
    }
    /// « Arthur Puechberty » à partir de « ARTHUR » / « PUECHBERTY ».
    pub fn nom_complet(&self) -> String {
        let n = format!("{} {}", titre(&self.prenom), titre(&self.nom));
        if n.trim().is_empty() { self.licence.clone() } else { n.trim().to_string() }
    }
    pub fn initiales(&self) -> String {
        [&self.prenom, &self.nom].iter().filter_map(|s| s.chars().next()).collect::<String>().to_uppercase()
    }
}

/// « JEAN-PIERRE DE LA TOUR » → « Jean-Pierre De La Tour ».
pub fn titre(s: &str) -> String {
    let mut out = String::new();
    let mut debut = true;
    for c in s.trim().chars() {
        if debut { out.extend(c.to_uppercase()) } else { out.extend(c.to_lowercase()) }
        debut = c == ' ' || c == '-' || c == '\'';
    }
    out
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Candidat {
    pub licence: String,
    pub nom: String,
    pub prenom: String,
    pub club: Option<String>,
    pub ligue: Option<String>,
    pub annee_licence: Option<i32>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct CompetitionInfo {
    pub plan_deau: Option<String>,
    pub club_adresse: Option<String>,
    pub club_ville: Option<String>,
    pub club_cp: Option<String>,
    pub club_pays: Option<String>,
    pub site: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Lieu {
    pub lat: f64,
    pub lon: f64,
    pub libelle: String,
    pub ville: Option<String>,
    pub pays: Option<String>,
}

/// Un membre d'équipage : `cle` = licence FFV, sinon `ws:<World Sailing>`, sinon `nom:<NOM Prénom>` (étrangers).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Equipier {
    pub cle: String,
    pub nom: String,
}

/// Une ligne du classement complet d'une épreuve (un bateau).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LigneEpreuve {
    pub place: Option<u32>,
    pub manches: Vec<String>,
    pub nom_bateau: Option<String>,
    pub equipage: Vec<Equipier>,
}

/// Un classement (fichier de résultats) d'une épreuve ; une épreuve peut en publier plusieurs.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Classement {
    pub resultat_id: Option<u64>,
    pub nb_manches: Option<u32>,
    pub lignes: Vec<LigneEpreuve>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Epreuve {
    pub id: u64,
    pub format: Option<String>,
    pub classements: Vec<Classement>,
}

impl Epreuve {
    /// Le classement de ce résultat s'il existe, sinon le premier qui contient la licence.
    pub fn classement(&self, resultat_id: Option<u64>, licence: &str) -> Option<&Classement> {
        resultat_id
            .and_then(|r| self.classements.iter().find(|c| c.resultat_id == Some(r) && c.ligne_de(licence).is_some()))
            .or_else(|| self.classements.iter().find(|c| c.ligne_de(licence).is_some()))
    }
}

impl Classement {
    /// Ligne du bateau dont l'équipage contient cette licence.
    pub fn ligne_de(&self, licence: &str) -> Option<&LigneEpreuve> {
        self.lignes.iter().find(|l| l.equipage.iter().any(|m| m.cle == licence))
    }
}

/// Une épreuve courue par le licencié (ligne de `/licencies/{n}/resultats/`).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub annee: i32,
    pub competition_id: Option<u64>,
    pub epreuve_id: Option<u64>,
    pub resultat_id: Option<u64>,
    pub nom: String,
    pub debut: NaiveDate,
    pub fin: NaiveDate,
    pub grade: String,
    pub niveau_code: Option<String>,
    pub niveau_nom: Option<String>,
    pub bateau: String,
    pub pratique: Option<String>,
    pub pratique_code: Option<String>,
    pub club_code: Option<String>,
    pub club_nom: Option<String>,
    pub ligue_nom: Option<String>,
    pub place: Option<u32>,
    pub nb_classes: Option<u32>,
    pub points: Option<String>,
    pub no_voile: Option<String>,
    pub competition: Option<CompetitionInfo>,
    pub lieu: Option<Lieu>,
}

impl Entry {
    pub fn vide() -> Self {
        let d = NaiveDate::from_ymd_opt(2000, 1, 1).expect("date");
        Entry {
            annee: 2000, competition_id: None, epreuve_id: None, resultat_id: None, nom: String::new(), debut: d, fin: d,
            grade: String::new(), niveau_code: None, niveau_nom: None, bateau: String::new(), pratique: None, pratique_code: None,
            club_code: None, club_nom: None, ligue_nom: None, place: None, nb_classes: None, points: None, no_voile: None,
            competition: None, lieu: None,
        }
    }
    /// Clé stable de l'entrée.
    pub fn cle(&self) -> String {
        match (self.resultat_id, self.epreuve_id) {
            (Some(r), _) => format!("r{r}"),
            (None, Some(e)) => format!("e{e}"),
            _ => format!("{}-{}-{}", self.annee, self.debut, self.nom),
        }
    }
    pub fn jours(&self) -> i64 {
        (self.fin - self.debut).num_days().max(0) + 1
    }
}
