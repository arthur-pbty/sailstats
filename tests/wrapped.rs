mod commun;
use chrono::NaiveDate;
use commun::*;
use sailstats::model::*;
use sailstats::stats::{tableau, Donnees};
use sailstats::web::wrapped::ecrans;
use std::collections::HashMap;

fn e(annee: i32, id: u64, place: u32) -> Entry {
    let d = NaiveDate::from_ymd_opt(annee, 4, 1 + id as u32 % 20).unwrap();
    Entry { annee, epreuve_id: Some(id), resultat_id: Some(id), nom: format!("Régate {id}"), debut: d, fin: d, bateau: "ILCA 6".into(), place: Some(place), nb_classes: Some(20), ..Entry::vide() }
}

fn profil() -> Profil {
    let mut p = Profil::nouveau("1111111A");
    p.nom = "DUPONT".into();
    p.prenom = "MARIE".into();
    p.club = Some("CV TEST".into());
    p
}

fn cles(v: &[sailstats::web::wrapped::Ecran]) -> Vec<&str> {
    v.iter().map(|e| e.cle).collect()
}

#[test]
fn saison_sans_rival_ni_precedente() {
    let v = [e(2025, 1, 1), e(2025, 2, 5)];
    let eps = HashMap::new();
    let d = Donnees { licence: "1111111A", entrees: &v, epreuves: &eps };
    let t = tableau(&d, Some(2025));
    let x = ecrans(&profil(), &t, None, Some(2025));
    let c = cles(&x);
    assert_eq!(c.first(), Some(&"intro"));
    assert_eq!(c.last(), Some(&"recap"));
    assert!(!c.contains(&"rival"));
    assert!(!c.contains(&"progression"));
    let reg = x.iter().find(|e| e.cle == "regates").unwrap();
    assert_eq!(reg.chiffre.as_deref(), Some("2"));
    assert!(!reg.detail.as_deref().unwrap_or("").contains("2024"));
}

#[test]
fn saison_comparee_a_la_precedente() {
    let v = [e(2024, 1, 10), e(2025, 2, 1), e(2025, 3, 2), e(2025, 4, 3)];
    let eps = HashMap::new();
    let d = Donnees { licence: "1111111A", entrees: &v, epreuves: &eps };
    let t = tableau(&d, Some(2025));
    let p = tableau(&d, Some(2024));
    let x = ecrans(&profil(), &t, Some(&p), Some(2025));
    let reg = x.iter().find(|e| e.cle == "regates").unwrap();
    assert!(reg.detail.as_deref().unwrap().contains("+2 régates par rapport à 2024"), "{:?}", reg.detail);
    assert!(cles(&x).contains(&"progression"));
}

#[test]
fn carriere() {
    let v = [e(2024, 1, 10), e(2025, 2, 1)];
    let eps = HashMap::new();
    let d = Donnees { licence: "1111111A", entrees: &v, epreuves: &eps };
    let t = tableau(&d, None);
    let x = ecrans(&profil(), &t, None, None);
    let c = cles(&x);
    assert_eq!(c.first(), Some(&"intro"));
    assert!(c.contains(&"saisons"));
    assert_eq!(c.last(), Some(&"recap"));
}

#[tokio::test]
async fn page_wrapped() {
    let app = sailstats::app(etat(base_arthur(), &[]));
    let (statut, _, corps) = get(&app, "/p/1443697B/wrapped/2025").await;
    assert_eq!(statut, 200);
    assert!(corps.contains(r#"property="og:image" content="https://sailstats.arthurp.fr/p/1443697B/story/2025.png""#), "{corps}");
    assert!(corps.contains("data-ecran=\"intro\""));
    let (statut, _, _) = get(&app, "/p/1443697B/wrapped/carriere").await;
    assert_eq!(statut, 200);
    let (statut, _, _) = get(&app, "/p/1443697B/wrapped/2019").await;
    assert_eq!(statut, 404);
}
