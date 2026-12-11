mod commun;
use axum::body::Body;
use axum::http::Request;
use commun::*;
use sailstats::app;
use sailstats::db::Db;

#[tokio::test]
async fn accueil_repond() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, _, corps) = get(&app, "/").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("SAIL"));
    assert!(corps.contains(r#"action="/recherche""#));
}

#[tokio::test]
async fn assets_servis() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, ct, _) = get(&app, "/assets/css/site.css").await;
    assert_eq!(statut, 200);
    assert!(ct.starts_with("text/css"));
}

#[tokio::test]
async fn recherche_licence_redirige() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, loc, _) = get(&app, "/recherche?q=1443697b").await;
    assert_eq!(statut, 303);
    assert_eq!(loc, "/p/1443697B");
    let (statut, loc, _) = get(&app, "/recherche?q=https%3A%2F%2Fregates.ffvoile.fr%2Fprofil%2F1443697B").await;
    assert_eq!((statut, loc.as_str()), (303, "/p/1443697B"));
}

#[tokio::test]
async fn recherche_par_nom_liste_les_homonymes() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, _, corps) = get(&app, "/recherche?q=Puechberty").await;
    assert_eq!(statut, 200);
    assert_eq!(corps.matches("class=\"candidat\"").count(), 3, "{corps}");
    assert!(corps.contains("/p/1479226L") && corps.contains("CV CAZAUX LAC"));
    assert!(corps.contains("Arthur Puechberty"));
}

#[tokio::test]
async fn recherche_sans_resultat() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, _, corps) = get(&app, "/recherche?q=zzzz+inconnu").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("Aucun licencié trouvé"));
}

#[tokio::test]
async fn tableau_de_bord() {
    let app = app(etat(base_arthur(), &[]));
    let (statut, _, corps) = get(&app, "/p/1443697B").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("noindex"));
    assert!(corps.contains("Victoires"));
    assert!(corps.contains(r#"id="carte""#));
    assert!(corps.contains("Arthur Puechberty"));
    assert!(corps.contains("/p/1443697B/wrapped/2025"));
    assert!(!corps.contains("2007-04-16"));
    let (statut, _, saison) = get(&app, "/p/1443697B/saison/2025").await;
    assert_eq!(statut, 200);
    assert!(saison.contains("Saison 2025"));
}

#[tokio::test]
async fn profil_inconnu_page_d_attente() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, _, corps) = get(&app, "/p/9999999Z").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("data-etat"), "{corps}");
    let (statut, ct, json) = get(&app, "/p/9999999Z/etat").await;
    assert_eq!(statut, 200);
    assert!(ct.starts_with("application/json"));
    assert!(json.contains("\"position\":1"), "{json}");
}

#[tokio::test]
async fn licence_mal_formee() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, _, _) = get(&app, "/p/abc").await;
    assert_eq!(statut, 404);
}

#[tokio::test]
async fn licence_exclue() {
    let app = app(etat(base_arthur(), &["1443697B"]));
    let (statut, _, corps) = get(&app, "/p/1443697B").await;
    assert_eq!(statut, 404);
    assert!(corps.contains("retiré"));
}

#[tokio::test]
async fn limite_par_ip() {
    let app = app(etat(Db::memoire(), &[]));
    for i in 0..10 {
        let r = Request::get(format!("/p/{:07}A", i)).header("x-forwarded-for", "203.0.113.9, 10.0.0.1").body(Body::empty()).unwrap();
        assert_eq!(requete(&app, r).await.0, 200);
    }
    let r = Request::get("/p/0000011A").header("x-forwarded-for", "203.0.113.9").body(Body::empty()).unwrap();
    assert_eq!(requete(&app, r).await.0, 429);
    let r = Request::get("/p/0000012A").header("x-forwarded-for", "198.51.100.1").body(Body::empty()).unwrap();
    assert_eq!(requete(&app, r).await.0, 200);
}

#[tokio::test]
async fn introuvable() {
    let db = Db::memoire();
    let mut p = sailstats::model::Profil::nouveau("1234567X");
    p.etat = sailstats::model::EtatCollecte::Introuvable;
    p.maj_le = Some(chrono::Utc::now());
    db.ecrire_profil(&p);
    let app = app(etat(db, &[]));
    let (statut, _, corps) = get(&app, "/p/1234567X").await;
    assert_eq!(statut, 404);
    assert!(corps.contains("Aucun résultat FFVoile"));
}

#[tokio::test]
async fn sante() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, _, corps) = get(&app, "/healthz").await;
    assert_eq!((statut, corps.as_str()), (200, "ok\n"));
    let (statut, _, robots) = get(&app, "/robots.txt").await;
    assert_eq!(statut, 200);
    assert!(robots.contains("Disallow: /p/"));
}

#[tokio::test]
async fn profil_en_echec_ancien_retente() {
    let db = base_arthur();
    let mut p = db.profil("1443697B").unwrap();
    p.etat = sailstats::model::EtatCollecte::Echec("HTTP 503".into());
    p.maj_le = Some(chrono::Utc::now() - chrono::Duration::days(10));
    db.ecrire_profil(&p);
    let app = app(etat(db.clone(), &[]));
    let (statut, _, _) = get(&app, "/p/1443697B").await;
    assert_eq!(statut, 200);
    assert_eq!(db.profil("1443697B").unwrap().etat, sailstats::model::EtatCollecte::EnFile);
}

#[tokio::test]
async fn favicon() {
    let app = app(etat(Db::memoire(), &[]));
    let (statut, _, corps) = get(&app, "/favicon.svg").await;
    assert_eq!(statut, 200);
    assert!(corps.starts_with("<svg"));
    let (statut, _, _) = get(&app, "/favicon.ico").await;
    assert_eq!(statut, 301);
    let (_, _, accueil) = get(&app, "/").await;
    assert!(accueil.contains(r#"<link rel="icon" href="/favicon.svg" type="image/svg+xml">"#));
}

#[tokio::test]
async fn pages_legales() {
    let app = app(etat(Db::memoire(), &[]));
    for (chemin, titre) in [("/mentions-legales", "Mentions légales"), ("/confidentialite", "Confidentialité")] {
        let (statut, _, corps) = get(&app, chemin).await;
        assert_eq!(statut, 200, "{chemin}");
        assert!(corps.contains(titre), "{chemin}");
        assert!(corps.contains(r#"href="/mentions-legales""#) && corps.contains(r#"href="/confidentialite""#), "liens du pied absents sur {chemin}");
    }
}
