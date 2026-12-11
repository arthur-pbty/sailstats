//! Lecture des réponses de l'API publique `regates.ffvoile.fr/api`.

use crate::model::*;
use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::Deserialize;

pub const API: &str = "https://regates.ffvoile.fr/api";

#[derive(Deserialize, Default)]
struct CodeNom {
    code: Option<String>,
    nom: Option<String>,
}

#[derive(Deserialize)]
struct Bateau {
    code: Option<String>,
    nom: Option<String>,
    pratique: Option<CodeNom>,
}

fn non_vide(s: Option<String>) -> Option<String> {
    s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Valeur JSON (chaîne avec espaces ou nombre) → entier.
fn entier(v: &Option<serde_json::Value>) -> Option<u32> {
    match v.as_ref()? {
        serde_json::Value::Number(n) => n.as_u64().map(|n| n as u32),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn texte(v: &Option<serde_json::Value>) -> Option<String> {
    match v.as_ref()? {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// `"2026-10-17T00:00:00.000Z"` → 2026-10-17.
pub fn date(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s.get(..10).unwrap_or(s), "%Y-%m-%d").with_context(|| format!("date illisible : {s}"))
}

pub fn parse_recherche(json: &str) -> Result<Vec<Candidat>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct L {
        nom: Option<String>,
        prenom: Option<String>,
        no_licence: Option<String>,
        annee_licence: Option<i32>,
        club: Option<CodeNom>,
        ligue: Option<CodeNom>,
    }
    #[derive(Deserialize)]
    struct Data {
        #[serde(default)]
        data: Vec<L>,
    }
    #[derive(Deserialize)]
    struct R {
        licencies: Option<Data>,
    }
    let r: R = serde_json::from_str(json).context("recherche")?;
    Ok(r.licencies
        .map(|d| d.data)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|l| {
            Some(Candidat {
                licence: non_vide(l.no_licence)?,
                nom: l.nom.unwrap_or_default().trim().to_string(),
                prenom: l.prenom.unwrap_or_default().trim().to_string(),
                club: l.club.and_then(|c| non_vide(c.nom)),
                ligue: l.ligue.and_then(|c| non_vide(c.nom)),
                annee_licence: l.annee_licence,
            })
        })
        .collect())
}

/// Identité sportive ; la date de naissance, la photo et les coordonnées ne sont pas lues.
pub fn parse_infos(json: &str) -> Result<Profil> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct I {
        nom: Option<String>,
        prenom: Option<String>,
        no_licence: Option<String>,
        club: Option<CodeNom>,
        ligue: Option<CodeNom>,
        cat_age: Option<CodeNom>,
    }
    let i: I = serde_json::from_str(json).context("infos du licencié")?;
    let mut p = Profil::nouveau(&non_vide(i.no_licence).context("licence absente")?);
    p.nom = i.nom.unwrap_or_default().trim().to_string();
    p.prenom = i.prenom.unwrap_or_default().trim().to_string();
    p.club = i.club.and_then(|c| non_vide(c.nom));
    p.ligue = i.ligue.and_then(|c| non_vide(c.nom));
    p.cat_age = i.cat_age.and_then(|c| non_vide(c.nom));
    Ok(p)
}

pub fn parse_annees(json: &str) -> Result<Vec<i32>> {
    #[derive(Deserialize)]
    struct A {
        value: serde_json::Value,
    }
    let v: Vec<A> = serde_json::from_str(json).context("années de pratique")?;
    Ok(v.iter().filter_map(|a| entier(&Some(a.value.clone())).map(|n| n as i32)).collect())
}

pub fn parse_resultats(json: &str) -> Result<Vec<Entry>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct R {
        annee: i32,
        competition_id: Option<u64>,
        epreuve_id: Option<u64>,
        resultat_id: Option<u64>,
        date_debut: String,
        date_fin: String,
        competition_nom: String,
        grade: Option<String>,
        niveau: Option<CodeNom>,
        bateau: Option<Bateau>,
        club_organisateur: Option<CodeNom>,
        ligue_club_organisateur: Option<CodeNom>,
        place: Option<serde_json::Value>,
        nb_classes: Option<serde_json::Value>,
        nb_points: Option<serde_json::Value>,
        no_voile: Option<String>,
    }
    let v: Vec<R> = serde_json::from_str(json).context("résultats du licencié")?;
    v.into_iter()
        .map(|r| {
            let (bateau, pratique, pratique_code) = match r.bateau {
                Some(b) => {
                    let p = b.pratique.unwrap_or_default();
                    (non_vide(b.nom).or(non_vide(b.code)).unwrap_or_default(), non_vide(p.nom), non_vide(p.code))
                }
                None => (String::new(), None, None),
            };
            let niveau = r.niveau.unwrap_or_default();
            let club = r.club_organisateur.unwrap_or_default();
            Ok(Entry {
                annee: r.annee,
                competition_id: r.competition_id,
                epreuve_id: r.epreuve_id,
                resultat_id: r.resultat_id,
                nom: r.competition_nom.split_whitespace().collect::<Vec<_>>().join(" "),
                debut: date(&r.date_debut)?,
                fin: date(&r.date_fin)?,
                grade: r.grade.unwrap_or_default().trim().to_string(),
                niveau_code: non_vide(niveau.code),
                niveau_nom: non_vide(niveau.nom),
                bateau,
                pratique,
                pratique_code,
                club_code: non_vide(club.code),
                club_nom: non_vide(club.nom),
                ligue_nom: r.ligue_club_organisateur.and_then(|l| non_vide(l.nom)),
                place: entier(&r.place).filter(|p| *p > 0),
                nb_classes: entier(&r.nb_classes).filter(|n| *n > 0),
                points: texte(&r.nb_points),
                no_voile: non_vide(r.no_voile),
                competition: None,
                lieu: None,
            })
        })
        .collect()
}

pub fn parse_competition(json: &str) -> Result<CompetitionInfo> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Adresse {
        adresse: Option<String>,
        code_postal: Option<String>,
        ville: Option<String>,
        pays: Option<String>,
    }
    #[derive(Deserialize)]
    struct Club {
        adresse: Option<Adresse>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Contact {
        site_web: Option<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Comp {
        #[serde(rename = "planDEau")]
        plan_deau: Option<String>,
        club: Option<Club>,
        contact: Option<Contact>,
    }
    let c: Comp = serde_json::from_str(json).context("compétition")?;
    let adr = c.club.and_then(|c| c.adresse);
    Ok(CompetitionInfo {
        plan_deau: non_vide(c.plan_deau).map(|p| apostrophes(&p)),
        club_adresse: adr.as_ref().and_then(|a| non_vide(a.adresse.clone())),
        club_ville: adr.as_ref().and_then(|a| non_vide(a.ville.clone())),
        club_cp: adr.as_ref().and_then(|a| non_vide(a.code_postal.clone())),
        club_pays: adr.and_then(|a| non_vide(a.pays)),
        site: non_vide(c.contact.and_then(|c| c.site_web)),
    })
}

pub fn parse_epreuve(json: &str) -> Result<Epreuve> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Membre {
        nom: Option<String>,
        prenom: Option<String>,
        no_licence: Option<String>,
        world_sailing_id: Option<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Detail {
        nom_bateau: Option<String>,
        place: Option<serde_json::Value>,
        detail_manches: Option<String>,
        #[serde(default)]
        equipe: Option<Vec<Membre>>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Res {
        resultat_id: Option<u64>,
        nb_manches: Option<u32>,
        #[serde(default)]
        details: Option<Vec<Detail>>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Ep {
        epreuve_id: u64,
        forme: Option<CodeNom>,
        #[serde(default)]
        resultats: Option<Vec<Res>>,
    }
    let ep: Ep = serde_json::from_str(json).context("résultats de l'épreuve")?;
    let classements = ep
        .resultats
        .unwrap_or_default()
        .into_iter()
        .map(|r| Classement {
            resultat_id: r.resultat_id,
            nb_manches: r.nb_manches,
            lignes: r
                .details
                .unwrap_or_default()
                .into_iter()
                .map(|d| LigneEpreuve {
                    place: entier(&d.place).filter(|p| *p > 0),
                    manches: decouper_manches(d.detail_manches.as_deref().unwrap_or("")),
                    nom_bateau: non_vide(d.nom_bateau),
                    equipage: d
                        .equipe
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(|m| {
                            let nom = format!("{} {}", titre(m.prenom.as_deref().unwrap_or("")), titre(m.nom.as_deref().unwrap_or(""))).trim().to_string();
                            let cle = non_vide(m.no_licence)
                                .or_else(|| non_vide(m.world_sailing_id).map(|w| format!("ws:{w}")))
                                .or_else(|| (!nom.is_empty()).then(|| format!("nom:{}", nom.to_uppercase())))?;
                            Some(Equipier { cle, nom })
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    Ok(Epreuve { id: ep.epreuve_id, format: ep.forme.and_then(|f| non_vide(f.nom)), classements })
}

/// « Bassin d Arcachon » → « Bassin d'Arcachon » (la FFV supprime les apostrophes).
pub fn apostrophes(s: &str) -> String {
    let mots: Vec<&str> = s.split(' ').collect();
    let mut out = String::new();
    for (i, m) in mots.iter().enumerate() {
        out.push_str(m);
        let suivant = mots.get(i + 1).and_then(|n| n.chars().next());
        let elide = matches!(m.to_lowercase().as_str(), "d" | "l" | "qu" | "j" | "n" | "s");
        if elide && suivant.is_some_and(|c| "aeiouyhàâéèêëîïôöûüAEIOUYHÀÂÉÈÊËÎÏÔÖÛÜ".contains(c)) {
            out.push('\'');
        } else if i + 1 < mots.len() {
            out.push(' ');
        }
    }
    out
}

/// `"(1, 2, BFD)"` → `["1", "2", "BFD"]`.
pub fn decouper_manches(s: &str) -> Vec<String> {
    let s = s.trim();
    let s = s.strip_prefix('(').and_then(|x| x.strip_suffix(')')).unwrap_or(s);
    s.split(',').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect()
}
