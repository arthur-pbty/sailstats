//! Version anglaise : pages sous /en/, liens, redirections, hreflang et textes traduits.
mod commun;
use commun::*;
use sailstats::app;

#[tokio::test]
async fn accueil_anglais() {
    let a = app(etat(sailstats::db::Db::memoire(), &[]));
    let (statut, _, corps) = get(&a, "/en/").await;
    assert_eq!(statut, 200);
    assert!(corps.contains(r#"<html lang="en">"#));
    assert!(corps.contains("See my stats"));
    assert!(corps.contains(r#"action="/en/recherche""#));
    assert!(corps.contains(r#"<link rel="canonical" href="https://sailstats.arthurp.fr/en/">"#));
    assert!(corps.contains(r#"hreflang="x-default" href="https://sailstats.arthurp.fr/""#));
    assert!(corps.contains(r#"class="lang-switch" href="/""#));
    assert!(corps.contains("og/card-en"));
    assert!(corps.contains("https://devstats.arthurp.fr/en/"), "les autres sites pointent vers leur version anglaise");
    assert!(!corps.contains("Voir mes stats"));
    let (_, _, fr) = get(&a, "/").await;
    assert!(fr.contains(r#"<html lang="fr">"#) && fr.contains(r#"class="lang-switch" href="/en/""#));
}

#[tokio::test]
async fn redirections_et_legal() {
    let a = app(etat(sailstats::db::Db::memoire(), &[]));
    let (statut, loc, _) = get(&a, "/en").await;
    assert_eq!((statut, loc.as_str()), (308, "/en/"));
    assert_eq!(get(&a, "/en/legal-notice").await.0, 200);
    assert!(get(&a, "/en/privacy").await.2.contains("lang-hint-dismissed"));
    assert!(get(&a, "/confidentialite").await.2.contains("lang-hint-dismissed"));
    assert_eq!(get(&a, "/en/mentions-legales").await.1, "/en/legal-notice");
    let (statut, _, corps) = get(&a, "/en/nothing-here").await;
    assert_eq!(statut, 404);
    assert!(corps.contains("Page not found"));
    assert_eq!(get(&a, "/en/recherche?q=1443697B").await.1, "/en/p/1443697B");
    let (_, _, robots) = get(&a, "/robots.txt").await;
    assert!(robots.contains("Disallow: /en/p/"));
    let (_, _, sitemap) = get(&a, "/sitemap.xml").await;
    assert!(sitemap.contains("<loc>https://sailstats.arthurp.fr/en/a-propos</loc>"));
}

#[tokio::test]
async fn recherche_par_nom_en_anglais() {
    let a = app(etat(sailstats::db::Db::memoire(), &[]));
    let (statut, _, corps) = get(&a, "/en/recherche?q=Puechberty").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("Who are you") && corps.contains(r#"href="/en/p/"#));
    assert!(corps.contains(" found"));
}

#[tokio::test]
async fn profil_et_wrapped_en_anglais() {
    let a = app(etat(base_arthur(), &[]));
    let (statut, _, corps) = get(&a, "/en/p/1443697B").await;
    assert_eq!(statut, 200);
    assert!(corps.contains("Overview") && corps.contains("By class"));
    assert!(corps.contains(r#"href="/en/p/1443697B/wrapped/2025""#));
    assert!(corps.contains(r#"class="lang-switch" href="/p/1443697B""#));
    for mot in ["Statistiques générales", "Par classe", "Mettre à jour", "Toute la carrière"] {
        assert!(!corps.contains(mot), "reste en français : {mot}");
    }
    let (statut, _, w) = get(&a, "/en/p/1443697B/wrapped/2025").await;
    assert_eq!(statut, 200);
    assert!(w.contains(r#"<html lang="en">"#) && w.contains("Your story is ready") && w.contains("/en/p/1443697B/story/2025.png"));
    let (statut, ct, _) = get(&a, "/en/p/1443697B/story/2025.png").await;
    assert_eq!((statut, ct.as_str()), (200, "image/png"));
    let (_, _, fr) = get(&a, "/p/1443697B").await;
    assert!(fr.contains("Statistiques générales") && !fr.contains("Overview"));
}
