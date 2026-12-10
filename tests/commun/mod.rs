#![allow(dead_code)]
use axum::{body::Body, http::Request, Router};
use http_body_util::BodyExt;
use tower::ServiceExt;

pub async fn get(app: &Router, uri: &str) -> (u16, String, String) {
    requete(app, Request::get(uri).body(Body::empty()).unwrap()).await
}

pub async fn requete(app: &Router, req: Request<Body>) -> (u16, String, String) {
    let r = app.clone().oneshot(req).await.unwrap();
    let statut = r.status().as_u16();
    let entete = r.headers().get("content-type").or(r.headers().get("location")).map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
    let corps = r.into_body().collect().await.unwrap().to_bytes();
    (statut, entete, String::from_utf8_lossy(&corps).into_owned())
}

use async_trait::async_trait;
use sailstats::db::Db;
use sailstats::http::Fetch;
use sailstats::AppState;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub fn fx(n: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Faux serveur FFV : chemin après `/api` → réponse ; le reste en 404.
pub struct Pages(pub HashMap<String, String>);

#[async_trait]
impl Fetch for Pages {
    async fn get(&self, url: &str) -> anyhow::Result<Option<String>> {
        let chemin = url.split("/api").nth(1).unwrap_or(url);
        Ok(self.0.get(chemin).cloned())
    }
}

pub fn pages() -> Arc<Pages> {
    let mut p = HashMap::new();
    p.insert("/recherche/calendrier-resultats/?searchString=Puechberty&limit=20".to_string(), fx("recherche_puechberty.json"));
    p.insert("/recherche/calendrier-resultats/?searchString=zzzz%20inconnu&limit=20".to_string(), r#"{"licencies":{"data":[]}}"#.to_string());
    Arc::new(Pages(p))
}

/// État de test : collecte en attente (jamais exécutée), base fournie.
pub fn etat(db: Db, exclus: &[&str]) -> AppState {
    let f = pages();
    AppState::avec(db, f.clone(), f, exclus.iter().map(|s| s.to_string()).collect::<HashSet<_>>(), std::env::temp_dir().join("sailstats-tests"), false)
}

/// Base contenant le profil 1443697B (saison 2025) prêt.
pub fn base_arthur() -> Db {
    let db = Db::memoire();
    let mut p = sailstats::ffv::parse_infos(&fx("infos_1443697B.json")).unwrap();
    p.etat = sailstats::model::EtatCollecte::Pret;
    p.maj_le = Some(chrono::Utc::now());
    db.ecrire_profil(&p);
    let mut v = sailstats::ffv::parse_resultats(&fx("resultats_1443697B_2025.json")).unwrap();
    v[0].lieu = Some(sailstats::model::Lieu { lat: 44.66, lon: -1.17, libelle: "Bassin d Arcachon".into(), ville: Some("Arcachon".into()), pays: Some("France".into()) });
    db.remplacer_entrees_annee("1443697B", 2025, &v);
    let ep = sailstats::ffv::parse_epreuve(&fx("epreuve_274527.json")).unwrap();
    db.ecrire_json_cache(sailstats::db::Table::Epreuve, 274527, &serde_json::to_string(&ep).unwrap());
    db
}
