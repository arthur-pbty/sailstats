//! Toutes les statistiques d'un profil, calculées à la volée à partir de ses entrées.

pub mod categorie;
pub mod geo;
pub mod manches;
pub mod rival;

use crate::model::{Entry, Epreuve, Lieu};
use categorie::{categorie, championnat_international, est_championnat_france, normaliser, Categorie, Inter};
use rival::{croisements, Coequipier, Rival};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct Donnees<'a> {
    pub licence: &'a str,
    pub entrees: &'a [Entry],
    pub epreuves: &'a HashMap<u64, Epreuve>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Resultat {
    pub nom: String,
    pub annee: i32,
    pub place: u32,
    pub sur: u32,
    pub bateau: String,
    pub categorie: Categorie,
    pub epreuve_id: Option<u64>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Generales {
    pub regates: usize,
    pub classees: usize,
    pub manches: u32,
    pub manches_non_classees: u32,
    pub victoires: usize,
    pub podiums: usize,
    pub top5: usize,
    pub top10: usize,
    pub pct_victoires: Option<f64>,
    pub pct_podiums: Option<f64>,
    pub place_moyenne: Option<f64>,
    /// 0 = premier, 1 = dernier.
    pub place_relative_moyenne: Option<f64>,
    pub place_moyenne_manche: Option<f64>,
    pub meilleur: Option<Resultat>,
    pub saisons: usize,
    pub premiere_annee: Option<i32>,
    pub annee_plus_active: Option<(i32, usize)>,
    /// Somme des flottes affrontées (bateaux, hors le sien).
    pub concurrents: u32,
    /// Régatiers différents croisés (si les classements complets sont connus).
    pub concurrents_differents: Option<usize>,
    pub jours_sur_l_eau: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ParClasse {
    pub nom: String,
    pub pratique: Option<String>,
    pub regates: usize,
    pub manches: u32,
    pub victoires: usize,
    pub podiums: usize,
    pub meilleure: Option<(u32, u32)>,
    pub place_moyenne: Option<f64>,
    pub place_relative_moyenne: Option<f64>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ParCategorie {
    pub categorie: Categorie,
    pub regates: usize,
    pub victoires: usize,
    pub podiums: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Recurrente {
    pub nom: String,
    pub fois: usize,
    pub annees: Vec<i32>,
    pub meilleure: Option<(u32, u32)>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Competitions {
    pub france: usize,
    pub europe: usize,
    pub monde: usize,
    pub podiums_france: usize,
    pub podiums_europe: usize,
    pub podiums_monde: usize,
    pub par_categorie: Vec<ParCategorie>,
    pub meilleures_championnat: Vec<Resultat>,
    pub plus_disputees: Vec<Recurrente>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct LieuAgrege {
    pub lieu: Lieu,
    pub regates: usize,
    pub noms: Vec<String>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Geo {
    pub lieux: Vec<LieuAgrege>,
    pub pays: Vec<String>,
    pub villes: usize,
    pub sites: usize,
    pub plus_frequente: Option<(String, usize)>,
    pub distance_km: f64,
    pub localisees: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Saison {
    pub annee: i32,
    pub regates: usize,
    pub manches: u32,
    pub victoires: usize,
    pub podiums: usize,
    pub place_relative_moyenne: Option<f64>,
    /// Place relative moyenne pondérée par le niveau (plus petit = meilleur), si ≥ 3 régates classées.
    pub score: Option<f64>,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Progression {
    pub saisons: Vec<Saison>,
    pub meilleure_saison: Option<i32>,
    /// 1er, 2e, 3e, 4–5, 6–10, au-delà.
    pub repartition: [usize; 6],
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Archetype {
    MachineAPodiums,
    GlobeTrotter,
    Marathonien,
    Polyvalent,
    Regulier,
}

impl Archetype {
    pub fn titre(&self) -> &'static str {
        match self {
            Archetype::MachineAPodiums => crate::langue::t("Machine à podiums", "Podium machine"),
            Archetype::GlobeTrotter => crate::langue::t("Globe-trotter", "Globetrotter"),
            Archetype::Marathonien => crate::langue::t("Marathonien des manches", "Race marathoner"),
            Archetype::Polyvalent => crate::langue::t("Couteau suisse", "Swiss army knife"),
            Archetype::Regulier => crate::langue::t("Régatier régulier", "Steady racer"),
        }
    }
    pub fn phrase(&self) -> &'static str {
        match self {
            Archetype::MachineAPodiums => crate::langue::t("Quand tu prends le départ, la boîte n'est jamais loin.", "When you start a race, the podium is never far away."),
            Archetype::GlobeTrotter => crate::langue::t("Ta remorque connaît plus de plans d'eau que ton GPS.", "Your trailer knows more sailing venues than your GPS."),
            Archetype::Marathonien => crate::langue::t("Une manche de plus ? Toujours partant.", "One more race? Always up for it."),
            Archetype::Polyvalent => crate::langue::t("Dériveur, quillard, catamaran : tu changes de bateau comme de chaussettes.", "Dinghy, keelboat, catamaran: you change boats like you change socks."),
            Archetype::Regulier => crate::langue::t("Saison après saison, tu es sur la ligne. Le vrai secret.", "Season after season, you're on the line. The real secret."),
        }
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Tableau {
    pub saison: Option<i32>,
    pub generales: Generales,
    pub classes: Vec<ParClasse>,
    pub competitions: Competitions,
    pub geo: Geo,
    pub progression: Progression,
    pub rival: Option<Rival>,
    pub coequipier: Option<Coequipier>,
    pub archetype: Archetype,
}

/// (place, flotte) si exploitable.
pub fn place(e: &Entry) -> Option<(u32, u32)> {
    match (e.place, e.nb_classes) {
        (Some(p), Some(n)) if p >= 1 && n >= 1 => Some((p, n.max(p))),
        (Some(p), None) if p >= 1 => Some((p, p)),
        _ => None,
    }
}

/// 0 = premier, 1 = dernier.
pub fn relative((p, n): (u32, u32)) -> f64 {
    if n <= 1 {
        0.0
    } else {
        (p - 1) as f64 / (n - 1) as f64
    }
}

fn moyenne(v: impl Iterator<Item = f64>) -> Option<f64> {
    let (s, n) = v.fold((0.0, 0usize), |(s, n), x| (s + x, n + 1));
    (n > 0).then(|| s / n as f64)
}

fn resultat(e: &Entry) -> Option<Resultat> {
    let (place, sur) = place(e)?;
    Some(Resultat { nom: e.nom.clone(), annee: e.annee, place, sur, bateau: e.bateau.clone(), categorie: categorie(e), epreuve_id: e.epreuve_id })
}

/// Plus impressionnant = plus grand : niveau × (1 − place relative), bonus podium.
fn impression(e: &Entry) -> f64 {
    match place(e) {
        Some(pn) => categorie(e).poids() * (1.0 - relative(pn)) * if pn.0 <= 3 { 1.5 } else { 1.0 },
        None => -1.0,
    }
}

/// Manches courues (codes compris) d'après le classement complet.
pub fn manches_de(d: &Donnees, e: &Entry) -> Option<Vec<String>> {
    let c = d.epreuves.get(&e.epreuve_id?)?.classement(e.resultat_id, d.licence)?;
    Some(c.ligne_de(d.licence)?.manches.clone())
}

fn nb_manches(d: &Donnees, e: &Entry) -> u32 {
    manches_de(d, e).map(|m| m.len() as u32).unwrap_or(0)
}

/// Nom de régate normalisé pour regrouper les éditions successives.
pub fn nom_normalise(nom: &str) -> String {
    let n = normaliser(nom);
    n.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|m| !m.is_empty() && !(m.len() == 4 && m.starts_with("20") && m.chars().all(|c| c.is_ascii_digit())))
        .collect::<Vec<_>>()
        .join(" ")
}

fn generales(d: &Donnees, v: &[&Entry]) -> Generales {
    let places: Vec<(u32, u32)> = v.iter().filter_map(|e| place(e)).collect();
    let classees = places.len();
    let compte = |max: u32| places.iter().filter(|(p, _)| *p <= max).count();
    let pct = |n: usize| (classees > 0).then(|| 100.0 * n as f64 / classees as f64);
    let mut par_annee: BTreeMap<i32, usize> = BTreeMap::new();
    for e in v {
        *par_annee.entry(e.annee).or_default() += 1;
    }
    let mut manches = 0;
    let mut non_classees = 0;
    let mut places_manches = vec![];
    for e in v {
        for m in manches_de(d, e).unwrap_or_default() {
            manches += 1;
            match manches::place(&m) {
                Some(p) => places_manches.push(p as f64),
                None => non_classees += 1,
            }
        }
    }
    let jours: BTreeSet<chrono::NaiveDate> = v.iter().flat_map(|e| e.debut.iter_days().take(e.jours() as usize)).collect();
    Generales {
        regates: v.len(),
        classees,
        manches,
        manches_non_classees: non_classees,
        victoires: compte(1),
        podiums: compte(3),
        top5: compte(5),
        top10: compte(10),
        pct_victoires: pct(compte(1)),
        pct_podiums: pct(compte(3)),
        place_moyenne: moyenne(places.iter().map(|(p, _)| *p as f64)),
        place_relative_moyenne: moyenne(places.iter().map(|pn| relative(*pn))),
        place_moyenne_manche: moyenne(places_manches.into_iter()),
        meilleur: v.iter().filter(|e| place(e).is_some()).max_by(|a, b| impression(a).total_cmp(&impression(b)).then(b.debut.cmp(&a.debut).reverse())).and_then(|e| resultat(e)),
        saisons: par_annee.len(),
        premiere_annee: par_annee.keys().next().copied(),
        annee_plus_active: par_annee.iter().max_by(|a, b| a.1.cmp(b.1).then(a.0.cmp(b.0))).map(|(a, n)| (*a, *n)),
        concurrents: places.iter().map(|(_, n)| n - 1).sum(),
        concurrents_differents: None,
        jours_sur_l_eau: jours.len() as i64,
    }
}

fn classes(d: &Donnees, v: &[&Entry]) -> Vec<ParClasse> {
    let mut g: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for e in v {
        let nom = if e.bateau.is_empty() { (crate::langue::t("Classe inconnue", "Unknown class")).to_string() } else { e.bateau.clone() };
        g.entry(nom).or_default().push(e);
    }
    let mut r: Vec<ParClasse> = g
        .into_iter()
        .map(|(nom, es)| {
            let places: Vec<(u32, u32)> = es.iter().filter_map(|e| place(e)).collect();
            ParClasse {
                pratique: es.iter().find_map(|e| e.pratique.clone()),
                regates: es.len(),
                manches: es.iter().map(|e| nb_manches(d, e)).sum(),
                victoires: places.iter().filter(|(p, _)| *p == 1).count(),
                podiums: places.iter().filter(|(p, _)| *p <= 3).count(),
                meilleure: places.iter().min_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1))).copied(),
                place_moyenne: moyenne(places.iter().map(|(p, _)| *p as f64)),
                place_relative_moyenne: moyenne(places.iter().map(|pn| relative(*pn))),
                nom,
            }
        })
        .collect();
    r.sort_by(|a, b| b.regates.cmp(&a.regates).then(a.nom.cmp(&b.nom)));
    r
}

fn competitions(v: &[&Entry]) -> Competitions {
    let podium = |e: &Entry| place(e).is_some_and(|(p, _)| p <= 3);
    let france: Vec<&&Entry> = v.iter().filter(|e| est_championnat_france(e)).collect();
    let inter = |i: Inter| v.iter().filter(move |e| championnat_international(e) == Some(i)).collect::<Vec<_>>();
    let (europe, monde) = (inter(Inter::Europe), inter(Inter::Monde));
    let par_categorie = Categorie::TOUTES
        .iter()
        .map(|c| {
            let es: Vec<&&Entry> = v.iter().filter(|e| categorie(e) == *c).collect();
            ParCategorie { categorie: *c, regates: es.len(), victoires: es.iter().filter(|e| place(e).is_some_and(|(p, _)| p == 1)).count(), podiums: es.iter().filter(|e| podium(e)).count() }
        })
        .filter(|p| p.regates > 0)
        .collect();
    let mut champ: Vec<&Entry> = france.iter().chain(europe.iter()).chain(monde.iter()).map(|e| **e).collect();
    champ.sort_by(|a, b| impression(b).total_cmp(&impression(a)));
    let mut rec: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for e in v {
        rec.entry(nom_normalise(&e.nom)).or_default().push(e);
    }
    let mut plus_disputees: Vec<Recurrente> = rec
        .into_values()
        .filter(|es| es.len() >= 2)
        .map(|es| Recurrente {
            nom: es.last().map(|e| e.nom.clone()).unwrap_or_default(),
            fois: es.len(),
            annees: es.iter().map(|e| e.annee).collect::<BTreeSet<_>>().into_iter().collect(),
            meilleure: es.iter().filter_map(|e| place(e)).min(),
        })
        .collect();
    plus_disputees.sort_by(|a, b| b.fois.cmp(&a.fois).then(a.nom.cmp(&b.nom)));
    plus_disputees.truncate(8);
    Competitions {
        france: france.len(),
        europe: europe.len(),
        monde: monde.len(),
        podiums_france: france.iter().filter(|e| podium(e)).count(),
        podiums_europe: europe.iter().filter(|e| podium(e)).count(),
        podiums_monde: monde.iter().filter(|e| podium(e)).count(),
        par_categorie,
        meilleures_championnat: champ.into_iter().filter_map(resultat).take(5).collect(),
        plus_disputees,
    }
}

/// Pays d'une entrée : celui du lieu, sinon celui du club organisateur, sinon France.
pub fn pays(e: &Entry) -> Option<String> {
    let p = e.lieu.as_ref().and_then(|l| l.pays.clone()).or_else(|| e.competition.as_ref().and_then(|c| c.club_pays.clone()))?;
    let p = crate::model::titre(&p);
    Some(if p.starts_with("France") || p.chars().any(|c| c.is_ascii_digit()) { "France".into() } else { p })
}

fn geo(v: &[&Entry]) -> Geo {
    let mut lieux: BTreeMap<String, LieuAgrege> = BTreeMap::new();
    let mut avec_date = vec![];
    for e in v {
        let Some(l) = &e.lieu else { continue };
        avec_date.push((e.debut, l.clone()));
        let cle = if l.libelle.is_empty() { format!("{:.2},{:.2}", l.lat, l.lon) } else { normaliser(&l.libelle) };
        let a = lieux.entry(cle).or_insert(LieuAgrege { lieu: l.clone(), regates: 0, noms: vec![] });
        a.regates += 1;
        a.noms.push(format!("{} {}", e.nom, e.annee));
    }
    let villes: BTreeSet<String> = v.iter().filter_map(|e| e.lieu.as_ref().and_then(|l| l.ville.clone()).or_else(|| e.competition.as_ref()?.club_ville.clone())).map(|s| normaliser(&s)).collect();
    let pays: BTreeSet<String> = v.iter().filter_map(|e| pays(e)).collect();
    let mut lieux: Vec<LieuAgrege> = lieux.into_values().collect();
    lieux.sort_by(|a, b| b.regates.cmp(&a.regates).then(a.lieu.libelle.cmp(&b.lieu.libelle)));
    Geo {
        plus_frequente: lieux.first().map(|l| (l.lieu.libelle.clone(), l.regates)),
        sites: lieux.len(),
        villes: villes.len(),
        pays: pays.into_iter().collect(),
        distance_km: geo::distance_km(&avec_date),
        localisees: avec_date.len(),
        lieux,
    }
}

fn progression(d: &Donnees) -> Progression {
    let mut par: BTreeMap<i32, Vec<&Entry>> = BTreeMap::new();
    for e in d.entrees {
        par.entry(e.annee).or_default().push(e);
    }
    let saisons: Vec<Saison> = par
        .into_iter()
        .map(|(annee, es)| {
            let places: Vec<(&Entry, (u32, u32))> = es.iter().filter_map(|e| Some((*e, place(e)?))).collect();
            let (ps, pp) = places.iter().fold((0.0, 0.0), |(s, w), (e, pn)| {
                let k = categorie(e).poids();
                (s + k * relative(*pn), w + k)
            });
            Saison {
                annee,
                regates: es.len(),
                manches: es.iter().map(|e| nb_manches(d, e)).sum(),
                victoires: places.iter().filter(|(_, (p, _))| *p == 1).count(),
                podiums: places.iter().filter(|(_, (p, _))| *p <= 3).count(),
                place_relative_moyenne: moyenne(places.iter().map(|(_, pn)| relative(*pn))),
                score: (places.len() >= 3 && pp > 0.0).then(|| ps / pp),
            }
        })
        .collect();
    let mut repartition = [0usize; 6];
    for e in d.entrees {
        if let Some((p, _)) = place(e) {
            repartition[match p {
                1 => 0,
                2 => 1,
                3 => 2,
                4..=5 => 3,
                6..=10 => 4,
                _ => 5,
            }] += 1;
        }
    }
    let meilleure_saison = saisons.iter().filter_map(|s| Some((s.annee, s.score?))).min_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|(a, _)| a);
    Progression { saisons, meilleure_saison, repartition }
}

fn archetype(g: &Generales, geo: &Geo, classes: usize) -> Archetype {
    if g.regates >= 5 && g.pct_podiums.unwrap_or(0.0) >= 40.0 {
        Archetype::MachineAPodiums
    } else if geo.pays.len() >= 2 || geo.sites >= 8 {
        Archetype::GlobeTrotter
    } else if g.manches >= 60 {
        Archetype::Marathonien
    } else if classes >= 3 {
        Archetype::Polyvalent
    } else {
        Archetype::Regulier
    }
}

/// Tableau de bord de la carrière (`saison = None`) ou d'une saison ; la progression couvre toujours toute la carrière.
pub fn tableau(d: &Donnees, saison: Option<i32>) -> Tableau {
    let v: Vec<&Entry> = d.entrees.iter().filter(|e| saison.is_none_or(|s| e.annee == s)).collect();
    let mut generales = generales(d, &v);
    let x = croisements(d, &v);
    generales.concurrents_differents = x.differents;
    let classes = classes(d, &v);
    let geo = geo(&v);
    let archetype = archetype(&generales, &geo, classes.len());
    Tableau { saison, competitions: competitions(&v), progression: progression(d), rival: x.rival, coequipier: x.coequipier, archetype, generales, classes, geo }
}
