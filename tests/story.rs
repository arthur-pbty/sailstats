mod commun;
use chrono::NaiveDate;
use commun::*;
use sailstats::model::*;
use sailstats::stats::{tableau, Donnees};
use sailstats::story::{png, svg, tronquer};
use std::collections::HashMap;

fn e(annee: i32, id: u64, place: u32, bateau: &str) -> Entry {
    let d = NaiveDate::from_ymd_opt(annee, 4, 1 + id as u32 % 20).unwrap();
    Entry { annee, epreuve_id: Some(id), resultat_id: Some(id), nom: "Championnat de France Espoirs Glisse Extrême Solitaire Double Équipage".into(), debut: d, fin: d, bateau: bateau.into(), place: Some(place), nb_classes: Some(20), ..Entry::vide() }
}

fn profil(nom: &str) -> Profil {
    let mut p = Profil::nouveau("1111111A");
    p.nom = nom.into();
    p.prenom = "MARIE-CHARLOTTE".into();
    p
}

#[test]
fn tronquer_par_caractere() {
    let t = tronquer("Championnat de France Espoirs Glisse Extrême", 20);
    assert_eq!(t.chars().count(), 20);
    assert!(t.ends_with('…'));
    assert_eq!(tronquer("Court", 20), "Court");
    assert_eq!(tronquer("ééééééééééé", 5), "éééé…");
}

#[test]
fn png_1080_par_1920() {
    let v = [e(2025, 1, 1, "ILCA 6"), e(2025, 2, 3, "Open 5.70")];
    let eps = HashMap::new();
    let t = tableau(&Donnees { licence: "1111111A", entrees: &v, epreuves: &eps }, Some(2025));
    let octets = png(&svg(&profil("DUPONT"), &t, Some(2025))).unwrap();
    let dec = png::Decoder::new(std::io::Cursor::new(octets)).read_info().unwrap();
    assert_eq!((dec.info().width, dec.info().height), (1080, 1920));
}

#[test]
fn noms_longs_tronques() {
    let long = "DE LA ROCHEFOUCAULD-MONTMORENCY-LAVAL DE SAINT-EXUPÉRY DE BOURBON-PARME";
    let v = [e(2025, 1, 1, "Intersérie Dériveur TEMPS COMPENSE très long nom de classe")];
    let eps = HashMap::new();
    let t = tableau(&Donnees { licence: "1111111A", entrees: &v, epreuves: &eps }, None);
    let s = svg(&profil(long), &t, None);
    for texte in s.split("<text").skip(1) {
        let contenu = texte.split('>').nth(1).unwrap_or("").split('<').next().unwrap_or("");
        assert!(contenu.chars().count() <= 40, "texte trop long : {contenu}");
    }
    assert!(png(&s).is_ok());
}

#[test]
fn pas_de_chiffre_nul() {
    let v = [e(2025, 1, 8, "ILCA 6")]; // ni victoire ni podium
    let eps = HashMap::new();
    let t = tableau(&Donnees { licence: "1111111A", entrees: &v, epreuves: &eps }, Some(2025));
    let s = svg(&profil("DUPONT"), &t, Some(2025));
    assert!(!s.contains("VICTOIRE") && !s.contains("PODIUM"), "{s}");
    assert!(s.contains("RÉGATE"));
}

#[tokio::test]
async fn route_story() {
    let app = sailstats::app(etat(base_arthur(), &[]));
    let (statut, ct, _) = get(&app, "/p/1443697B/story/2025.png").await;
    assert_eq!(statut, 200);
    assert_eq!(ct, "image/png");
    let (statut, _, _) = get(&app, "/p/1443697B/story/carriere.png").await;
    assert_eq!(statut, 200);
    let (statut, _, _) = get(&app, "/p/1443697B/story/1990.png").await;
    assert_eq!(statut, 404);
}

#[test]
fn classes_sans_double_ellipse() {
    let v: Vec<Entry> = ["ILCA 6", "Open 5.70", "Intersérie Dériveur TEMPS COMPENSE", "SB20", "590"].iter().enumerate().map(|(i, b)| e(2025, i as u64 + 1, 4, b)).collect();
    let eps = HashMap::new();
    let t = tableau(&Donnees { licence: "1111111A", entrees: &v, epreuves: &eps }, None);
    let s = svg(&profil("DUPONT"), &t, None);
    assert!(!s.contains("……"));
    assert!(s.contains(" · +"));
}
