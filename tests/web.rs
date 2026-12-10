mod commun;
use commun::get;
use sailstats::{app, AppState};

#[tokio::test]
async fn accueil_repond() {
    let app = app(AppState::test());
    let (statut, _, corps) = get(&app, "/").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("SAIL"));
    assert!(corps.contains(r#"action="/recherche""#));
}

#[tokio::test]
async fn assets_servis() {
    let app = app(AppState::test());
    let (statut, ct, _) = get(&app, "/assets/css/site.css").await;
    assert_eq!(statut, 200);
    assert!(ct.starts_with("text/css"));
}
