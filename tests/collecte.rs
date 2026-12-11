use async_trait::async_trait;
use sailstats::collecte::{FileCollecte, Refus};
use sailstats::db::{Db, Table};
use sailstats::http::Fetch;
use sailstats::model::EtatCollecte;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Faux serveur : URL (sans hôte) → réponse ; appels comptés ; échec après N appels si demandé.
#[derive(Default)]
struct Faux {
    pages: HashMap<String, String>,
    appels: Mutex<Vec<String>>,
    echec_apres: Option<usize>,
    n: AtomicUsize,
}

#[async_trait]
impl Fetch for Faux {
    async fn get(&self, url: &str) -> anyhow::Result<Option<String>> {
        let chemin = url.split("/api").nth(1).unwrap_or(url).to_string();
        self.appels.lock().unwrap().push(chemin.clone());
        let n = self.n.fetch_add(1, Ordering::SeqCst);
        if self.echec_apres.is_some_and(|max| n >= max) {
            anyhow::bail!("HTTP 503");
        }
        if url.contains("nominatim") {
            return Ok(Some(r#"[{"lat":"44.66","lon":"-1.17","address":{"city":"Arcachon","country":"France"}}]"#.into()));
        }
        Ok(self.pages.get(&chemin).cloned().or_else(|| if chemin.contains("/epreuves/") || chemin.contains("/competitions/") || chemin.contains("/classements/") { Some("{}".into()) } else { None }))
    }
}

fn faux() -> Faux {
    let mut p = HashMap::new();
    p.insert("/licencies/1443697B/infos/".into(), fx("infos_1443697B.json"));
    p.insert("/licencies/1443697B/annees-pratique/".into(), r#"[{"value":"2025"}]"#.into());
    p.insert("/licencies/1443697B/resultats/?annee=2025".into(), fx("resultats_1443697B_2025.json"));
    p.insert("/competitions/130099/".into(), fx("competition_130099.json"));
    p.insert("/epreuves/274527/resultats/".into(), fx("epreuve_274527.json"));
    Faux { pages: p, ..Default::default() }
}

async fn attendre_fin(db: &Db, licence: &str) -> EtatCollecte {
    for _ in 0..2000 {
        if let Some(p) = db.profil(licence) {
            if matches!(p.etat, EtatCollecte::Pret | EtatCollecte::Echec(_) | EtatCollecte::Introuvable) {
                return p.etat;
            }
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    panic!("collecte jamais terminée : {:?}", db.profil(licence).map(|p| p.etat));
}

#[tokio::test]
async fn collecte_complete() {
    let db = Db::memoire();
    let f = Arc::new(faux());
    let file = FileCollecte::demarrer(db.clone(), f.clone(), f.clone());
    file.demander("1443697B", false).unwrap();
    assert_eq!(attendre_fin(&db, "1443697B").await, EtatCollecte::Pret);
    let p = db.profil("1443697B").unwrap();
    assert_eq!(p.nom, "PUECHBERTY");
    assert!(p.maj_le.is_some());
    let e = db.entrees("1443697B");
    assert_eq!(e.len(), 18);
    assert!(db.json_cache(Table::Epreuve, 274527).is_some());
    let noel = e.iter().find(|x| x.epreuve_id == Some(274527)).unwrap();
    assert!(noel.lieu.is_some() && noel.competition.is_some());
}

#[tokio::test]
async fn deuxieme_collecte_reutilise_le_cache() {
    let db = Db::memoire();
    let f = Arc::new(faux());
    let file = FileCollecte::demarrer(db.clone(), f.clone(), f.clone());
    file.demander("1443697B", false).unwrap();
    attendre_fin(&db, "1443697B").await;
    let mut p = db.profil("1443697B").unwrap();
    p.maj_le = Some(chrono::Utc::now() - chrono::Duration::days(30));
    db.ecrire_profil(&p);
    f.appels.lock().unwrap().clear();
    file.demander("1443697B", false).unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    attendre_fin(&db, "1443697B").await;
    let appels = f.appels.lock().unwrap().clone();
    assert!(!appels.iter().any(|a| a.contains("/epreuves/274527/")), "{appels:?}");
    assert!(!appels.iter().any(|a| a.contains("nominatim")));
}

#[tokio::test]
async fn echec_garde_les_donnees_rapides() {
    let db = Db::memoire();
    let mut f = faux();
    f.echec_apres = Some(4); // infos, années, résultats 2025, classements 2025 puis panne
    let f = Arc::new(f);
    let file = FileCollecte::demarrer(db.clone(), f.clone(), f.clone());
    file.demander("1443697B", false).unwrap();
    assert!(matches!(attendre_fin(&db, "1443697B").await, EtatCollecte::Echec(_)));
    assert_eq!(db.entrees("1443697B").len(), 18);
}

#[tokio::test]
async fn licence_inconnue() {
    let db = Db::memoire();
    let f = Arc::new(faux());
    let file = FileCollecte::demarrer(db.clone(), f.clone(), f.clone());
    file.demander("9999999Z", false).unwrap();
    assert_eq!(attendre_fin(&db, "9999999Z").await, EtatCollecte::Introuvable);
}

#[tokio::test]
async fn file_pleine_et_trop_recent() {
    let db = Db::memoire();
    let f = Arc::new(Faux::default());
    let file = FileCollecte::en_attente(db.clone(), f.clone(), f.clone());
    for i in 0..50 {
        file.demander(&format!("{:07}A", i), false).unwrap();
    }
    assert_eq!(file.demander("0000999A", false), Err(Refus::FilePleine));
    assert_eq!(file.position("0000003A"), Some(4));
    // une demande déjà en file ne prend pas de place en plus
    assert!(file.demander("0000003A", false).is_ok());
    let mut p = sailstats::model::Profil::nouveau("1443697B");
    p.maj_le = Some(chrono::Utc::now());
    p.etat = EtatCollecte::Pret;
    db.ecrire_profil(&p);
    let file2 = FileCollecte::en_attente(db.clone(), f.clone(), f.clone());
    assert_eq!(file2.demander("1443697B", true), Err(Refus::TropRecent));
}

#[tokio::test]
async fn reprise_apres_redemarrage() {
    let db = Db::memoire();
    let mut p = sailstats::model::Profil::nouveau("1443697B");
    p.etat = EtatCollecte::Detail { faits: 3, total: 18 };
    db.ecrire_profil(&p);
    let f = Arc::new(faux());
    let _file = FileCollecte::demarrer(db.clone(), f.clone(), f.clone());
    assert_eq!(attendre_fin(&db, "1443697B").await, EtatCollecte::Pret);
}
