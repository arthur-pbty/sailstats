use sailstats::ffv;
use sailstats::recherche::{analyser, Requete};

fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn analyser_url_de_profil() {
    assert_eq!(analyser("https://regates.ffvoile.fr/profil/1443697B"), Requete::Licence("1443697B".into()));
}

#[test]
fn analyser_licence_minuscule_et_espaces() {
    assert_eq!(analyser(" 1443697b "), Requete::Licence("1443697B".into()));
}

#[test]
fn analyser_nom_nettoye() {
    assert_eq!(analyser("  Puechberty   Arthur "), Requete::Nom("Puechberty Arthur".into()));
    assert_eq!(analyser("Éloïse"), Requete::Nom("Éloïse".into()));
}

#[test]
fn analyser_trop_court() {
    assert_eq!(analyser("a"), Requete::Vide);
    assert_eq!(analyser("   "), Requete::Vide);
}

#[test]
fn recherche_homonymes() {
    let c = ffv::parse_recherche(&fx("recherche_puechberty.json")).unwrap();
    let l: Vec<&str> = c.iter().map(|c| c.licence.as_str()).collect();
    assert!(l.contains(&"1443697B") && l.contains(&"1479226L"));
    let arthur = c.iter().find(|c| c.licence == "1443697B").unwrap();
    assert_eq!(arthur.club.as_deref(), Some("CV CAZAUX LAC"));
    assert_eq!(arthur.annee_licence, Some(2026));
}

#[test]
fn infos_sans_donnees_personnelles() {
    let p = ffv::parse_infos(&fx("infos_1443697B.json")).unwrap();
    assert_eq!(p.licence, "1443697B");
    assert_eq!(p.prenom, "ARTHUR");
    assert_eq!(p.cat_age.as_deref(), Some("Junior"));
    let j = serde_json::to_string(&p).unwrap();
    assert!(!j.contains("2007-04-16") && !j.contains("photo") && !j.contains(".jpg"));
}

#[test]
fn annees() {
    let a = ffv::parse_annees(&fx("annees_1443697B.json")).unwrap();
    assert!(a.contains(&2025) && a.contains(&2018));
}

#[test]
fn resultats_2025() {
    let r = ffv::parse_resultats(&fx("resultats_1443697B_2025.json")).unwrap();
    assert_eq!(r.len(), 18);
    let noel = r.iter().find(|e| e.epreuve_id == Some(274527)).unwrap();
    assert_eq!(noel.place, Some(3));
    assert_eq!(noel.nb_classes, Some(16));
    assert_eq!(noel.niveau_code.as_deref(), Some("CL"));
    assert_eq!(noel.pratique_code.as_deref(), Some("H"));
}

#[test]
fn competition_avec_pays() {
    let c = ffv::parse_competition(&fx("competition_130099.json")).unwrap();
    assert_eq!(c.plan_deau.as_deref(), Some("Bassin d'Arcachon"));
    assert_eq!(c.club_ville.as_deref(), Some("ARCACHON"));
    assert_eq!(c.club_pays.as_deref(), Some("FRANCE"));
}

#[test]
fn epreuve_equipage() {
    let e = ffv::parse_epreuve(&fx("epreuve_274527.json")).unwrap();
    assert_eq!(e.id, 274527);
    let c = e.classement(Some(212082), "1443697B").unwrap();
    let premier = c.lignes.iter().find(|l| l.place == Some(1)).unwrap();
    assert!(premier.equipage.iter().any(|m| m.cle == "0387583H"));
    assert_eq!(c.ligne_de("1443697B").unwrap().place, Some(3));
}

#[test]
fn epreuve_manches_brutes_et_etrangers() {
    let e = ffv::parse_epreuve(&fx("epreuve_276628.json")).unwrap();
    let c = &e.classements[0];
    assert_eq!(c.nb_manches, Some(7));
    let w = c.ligne_de("1434549X").unwrap();
    assert_eq!(w.manches, ["2", "2", "1", "BFD", "7", "4", "8"]);
    let premier = &c.lignes.iter().find(|l| l.place == Some(1)).unwrap().equipage[0];
    assert_eq!(premier.cle, "ws:GBRAM139");
}

#[test]
fn apostrophes_retablies() {
    assert_eq!(ffv::apostrophes("Bassin d Arcachon"), "Bassin d'Arcachon");
    assert_eq!(ffv::apostrophes("Lac de l Eau d Heure"), "Lac de l'Eau d'Heure");
    assert_eq!(ffv::apostrophes("Baie de Quiberon"), "Baie de Quiberon");
    assert_eq!(ffv::apostrophes("Plan d eau du Lac"), "Plan d'eau du Lac");
}
