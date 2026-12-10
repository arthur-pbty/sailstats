use chrono::NaiveDate;
use sailstats::model::*;
use sailstats::stats::{self, categorie::*, geo, manches, Archetype, Donnees};
use std::collections::HashMap;

const MOI: &str = "1111111A";

fn e(annee: i32, id: u64, place: Option<u32>, sur: Option<u32>) -> Entry {
    let d = NaiveDate::from_ymd_opt(annee, 3, 1 + (id % 25) as u32).unwrap();
    Entry { annee, epreuve_id: Some(id), resultat_id: Some(id), nom: format!("Régate {id}"), debut: d, fin: d, bateau: "ILCA 6".into(), place, nb_classes: sur, niveau_code: Some("L".into()), ..Entry::vide() }
}

fn m(cle: &str) -> Equipier {
    Equipier { cle: cle.into(), nom: format!("Nom {cle}") }
}

fn ligne(place: u32, manches: &[&str], equipage: &[&str]) -> LigneEpreuve {
    LigneEpreuve { place: Some(place), manches: manches.iter().map(|s| s.to_string()).collect(), nom_bateau: None, equipage: equipage.iter().map(|c| m(c)).collect() }
}

fn ep(id: u64, lignes: Vec<LigneEpreuve>) -> Epreuve {
    Epreuve { id, format: None, classements: vec![Classement { resultat_id: Some(id), nb_manches: None, lignes }] }
}

fn tab(entrees: &[Entry], epreuves: &HashMap<u64, Epreuve>, saison: Option<i32>) -> stats::Tableau {
    stats::tableau(&Donnees { licence: MOI, entrees, epreuves }, saison)
}

#[test]
fn generales_places() {
    let v = [e(2025, 1, Some(1), Some(10)), e(2025, 2, Some(3), Some(20)), e(2025, 3, Some(5), Some(5)), e(2025, 4, None, None)];
    let t = tab(&v, &HashMap::new(), None);
    let g = &t.generales;
    assert_eq!((g.regates, g.classees, g.victoires, g.podiums, g.top5, g.top10), (4, 3, 1, 2, 3, 3));
    assert_eq!(g.pct_victoires.unwrap().round(), 33.0);
    assert_eq!(g.pct_podiums.unwrap().round(), 67.0);
    assert_eq!(g.place_moyenne.unwrap(), 3.0);
    // place relative : 0, 2/19, 1 → moyenne ≈ 0.368
    assert!((g.place_relative_moyenne.unwrap() - 0.368).abs() < 0.01);
    assert_eq!(g.concurrents, 9 + 19 + 4);
    assert_eq!(g.saisons, 1);
}

#[test]
fn place_moyenne_en_manche() {
    let v = [e(2025, 1, Some(2), Some(3))];
    let mut eps = HashMap::new();
    eps.insert(1, ep(1, vec![ligne(1, &["1", "1", "1"], &["X"]), ligne(2, &["1", "(DNF)", "3"], &[MOI]), ligne(3, &["2", "2", "2"], &["Y"])]));
    let t = tab(&v, &eps, None);
    assert_eq!(t.generales.manches, 3);
    assert_eq!(t.generales.place_moyenne_manche, Some(2.0));
    assert_eq!(t.generales.manches_non_classees, 1);
    assert_eq!(t.generales.concurrents_differents, Some(2));
}

#[test]
fn codes_de_manche() {
    assert_eq!(manches::place("3"), Some(3));
    assert_eq!(manches::place("(3)"), Some(3));
    assert_eq!(manches::place("[14]"), Some(14));
    assert_eq!(manches::place("12.0"), Some(12));
    for c in ["DNF", "(DNS)", "UFD", "", "BFD"] {
        assert_eq!(manches::place(c), None, "{c}");
    }
}

#[test]
fn championnats_internationaux() {
    let mut x = e(2025, 1, Some(5), Some(50));
    x.niveau_code = Some("IN".into());
    x.nom = "Championnat d'Europe ILCA 6".into();
    assert_eq!(championnat_international(&x), Some(Inter::Europe));
    x.nom = "ILCA 6 Youth World Championship".into();
    assert_eq!(championnat_international(&x), Some(Inter::Monde));
    x.nom = "Europa Cup ILCA n°3".into();
    assert_eq!(championnat_international(&x), None);
    x.nom = "Coupe internationale".into();
    assert_eq!(championnat_international(&x), None);
    x.niveau_code = Some("FJ".into());
    assert!(est_championnat_france(&x));
}

#[test]
fn distance_cazaux_arcachon() {
    let l = |lat, lon| Lieu { lat, lon, libelle: String::new(), ville: None, pays: None };
    let d1 = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let d2 = NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
    // ordre chronologique même si donné à l'envers
    let km = geo::distance_km(&[(d2, l(44.6611, -1.1683)), (d1, l(44.5333, -1.15))]);
    assert!((km - 14.3).abs() < 2.0, "{km}");
}

#[test]
fn rival_et_coequipier() {
    let v = [e(2024, 1, Some(2), Some(3)), e(2025, 2, Some(1), Some(3)), e(2025, 3, Some(3), Some(3))];
    let mut eps = HashMap::new();
    eps.insert(1, ep(1, vec![ligne(1, &[], &["R"]), ligne(2, &[], &[MOI, "C"]), ligne(3, &[], &["Z"])]));
    eps.insert(2, ep(2, vec![ligne(1, &[], &[MOI, "C"]), ligne(2, &[], &["R"]), ligne(3, &[], &["Q"])]));
    eps.insert(3, ep(3, vec![ligne(1, &[], &["R"]), ligne(2, &[], &["Q"]), ligne(3, &[], &[MOI])]));
    let t = tab(&v, &eps, None);
    let r = t.rival.unwrap();
    assert_eq!((r.cle.as_str(), r.rencontres, r.devant, r.derriere), ("R", 3, 1, 2));
    let c = t.coequipier.unwrap();
    assert_eq!((c.cle.as_str(), c.regates), ("C", 2));
}

#[test]
fn saison_filtre_mais_progression_complete() {
    let v = [e(2024, 1, Some(1), Some(5)), e(2025, 2, Some(2), Some(5)), e(2025, 3, Some(4), Some(5))];
    let t = tab(&v, &HashMap::new(), Some(2025));
    assert_eq!(t.generales.regates, 2);
    assert_eq!(t.generales.victoires, 0);
    assert_eq!(t.progression.saisons.len(), 2);
}

#[test]
fn repartition_et_meilleure_saison() {
    let mut v = vec![];
    for (i, p) in [1, 2, 3, 4, 7, 15].iter().enumerate() {
        v.push(e(2024, i as u64 + 1, Some(*p), Some(20)));
    }
    for i in 0..3 {
        v.push(e(2025, 10 + i, Some(1), Some(20)));
    }
    let t = tab(&v, &HashMap::new(), None);
    assert_eq!(t.progression.repartition, [4, 1, 1, 1, 1, 1]);
    assert_eq!(t.progression.meilleure_saison, Some(2025));
}

#[test]
fn classes_et_meilleur_resultat() {
    let mut a = e(2025, 1, Some(1), Some(16));
    a.niveau_code = Some("CL".into());
    let mut b = e(2025, 2, Some(1), Some(20));
    b.niveau_code = Some("FP".into());
    b.bateau = "Open 5.70".into();
    let mut c = e(2025, 3, Some(60), Some(100));
    c.niveau_code = Some("IN".into());
    let t = tab(&[a, b, c], &HashMap::new(), None);
    assert_eq!(t.classes.len(), 2);
    assert_eq!(t.classes[0].nom, "ILCA 6");
    assert_eq!(t.classes[0].regates, 2);
    assert_eq!(t.generales.meilleur.as_ref().unwrap().epreuve_id, Some(2));
    assert_eq!(t.competitions.france, 1);
}

#[test]
fn archetype_podiums() {
    let v: Vec<Entry> = (1..=5).map(|i| e(2025, i, Some(if i < 3 { 1 } else { 8 }), Some(10))).collect();
    assert_eq!(tab(&v, &HashMap::new(), None).archetype, Archetype::MachineAPodiums);
    let v: Vec<Entry> = (1..=5).map(|i| e(2025, i, Some(8), Some(10))).collect();
    assert_eq!(tab(&v, &HashMap::new(), None).archetype, Archetype::Regulier);
}

#[test]
fn profil_vide_sans_panique() {
    let t = tab(&[], &HashMap::new(), None);
    assert_eq!(t.generales.regates, 0);
    assert!(t.generales.meilleur.is_none() && t.rival.is_none());
}

#[test]
fn fixture_reelle() {
    let json = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/resultats_1443697B_2025.json")).unwrap();
    let v = sailstats::ffv::parse_resultats(&json).unwrap();
    let t = stats::tableau(&Donnees { licence: "1443697B", entrees: &v, epreuves: &HashMap::new() }, None);
    assert_eq!(t.generales.regates, 18);
    assert!(t.generales.victoires >= 7);
    assert_eq!(t.competitions.france, 2);
}
