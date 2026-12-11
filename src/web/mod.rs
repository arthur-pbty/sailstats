//! Serveur web : routes, en-têtes de sécurité, état partagé.

pub mod accueil;
pub mod composants;
pub mod graphiques;
pub mod layout;
pub mod legal;
pub mod limite_ip;
pub mod mes_sites;
pub mod profil;
pub mod recherche;
pub mod wrapped;

use crate::collecte::{self, FileCollecte, Refus};
use crate::db::Db;
use crate::ffv::{self, API};
use crate::http::Fetch;
use crate::model::{EtatCollecte, Profil};
use crate::recherche::{analyser, licence_valide, Requete};
use crate::stats::Donnees;
use axum::{
    extract::{Path, Query, Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use limite_ip::LimiteIp;
use maud::html;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

pub const CSP: &str = "default-src 'self'; img-src 'self' https://tile.openstreetmap.org data: blob:; style-src 'self'; script-src 'self'; font-src 'self'; connect-src 'self'; frame-ancestors 'none'";

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub file: FileCollecte,
    pub ffv: Arc<dyn Fetch>,
    pub exclus: Arc<HashSet<String>>,
    pub data_dir: PathBuf,
    pub limite: Arc<LimiteIp>,
}

/// Fetch qui ne répond jamais (tests).
struct Rien;
#[async_trait::async_trait]
impl Fetch for Rien {
    async fn get(&self, _: &str) -> anyhow::Result<Option<String>> {
        Ok(None)
    }
}

impl AppState {
    pub fn avec(db: Db, ffv: Arc<dyn Fetch>, osm: Arc<dyn Fetch>, exclus: HashSet<String>, data_dir: PathBuf, collecte_active: bool) -> Self {
        let file = if collecte_active { FileCollecte::demarrer(db.clone(), ffv.clone(), osm) } else { FileCollecte::en_attente(db.clone(), ffv.clone(), osm) };
        AppState { db, file, ffv, exclus: Arc::new(exclus), data_dir, limite: Arc::new(LimiteIp::default()) }
    }

    /// État de test : base en mémoire, aucun appel réseau.
    pub fn test() -> Self {
        Self::avec(Db::memoire(), Arc::new(Rien), Arc::new(Rien), HashSet::new(), std::env::temp_dir().join("sailstats-tests"), false)
    }
}

async fn securite(req: Request, next: Next) -> Response {
    let mut r = next.run(req).await;
    let h = r.headers_mut();
    h.insert("content-security-policy", HeaderValue::from_static(CSP));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert("referrer-policy", HeaderValue::from_static("strict-origin-when-cross-origin"));
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    r
}

pub fn html(code: StatusCode, corps: String) -> Response {
    let mut r = (code, Html(corps)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    r
}

fn page_404() -> Response {
    html(StatusCode::NOT_FOUND, profil::page_message("Introuvable — SailStats", "Page introuvable", html! { p { "Cette page n'existe pas." } }))
}

async fn accueil() -> Response {
    html(StatusCode::OK, accueil::page_accueil())
}

async fn mentions_legales() -> Response {
    html(StatusCode::OK, legal::mentions_legales())
}

async fn confidentialite() -> Response {
    html(StatusCode::OK, legal::confidentialite())
}

async fn a_propos() -> Response {
    html(
        StatusCode::OK,
        layout::page(
            layout::Page { titre: "À propos — SailStats", description: "D'où viennent les données de SailStats.", chemin: "/a-propos", ..Default::default() },
            html! {
                section.sheet {
                    div.section-top { span.kicker { "À propos" } span.index-mark { "i" } }
                    div.title-row { h2.heading { "À propos" span.point { "." } } p { "SailStats, fait par un régatier pour les régatiers." } }
                    div.texte {
                        p { "SailStats réunit les résultats publiés par la " a href="https://regates.ffvoile.fr" { "FFVoile" } " pour chaque licencié, toutes classes confondues, et en tire des statistiques, une carte et un Wrapped à partager. Le site n'est pas affilié à la FFVoile." }
                        h3 { "Les données" }
                        ul {
                            li { "Seuls les résultats sportifs publics sont utilisés : nom, club, ligue, catégorie d'âge, régates et classements. Ni date de naissance, ni photo, ni coordonnées ne sont conservées." }
                            li { "Les pages de profil ne sont pas référencées par les moteurs de recherche." }
                            li { "Les lieux sont estimés à partir de l'adresse du club organisateur (OpenStreetMap) ; les distances sont à vol d'oiseau." }
                            li { "Les championnats d'Europe et du Monde ne sont comptés que s'ils figurent dans les résultats FFVoile." }
                            li { "Les profils sont mis à jour automatiquement quand ils ont plus de 7 jours." }
                        }
                        h3 { "Retirer un profil" }
                        p { "Tu ne veux pas que ton profil apparaisse ? Écris via " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " en indiquant ton numéro de licence : il sera retiré." }
                    }
                }
            },
        ),
    )
}

#[derive(serde::Deserialize)]
struct Q {
    #[serde(default)]
    q: String,
}

async fn rechercher(State(s): State<AppState>, Query(q): Query<Q>) -> Response {
    match analyser(&q.q) {
        Requete::Licence(l) => Redirect::to(&format!("/p/{l}")).into_response(),
        Requete::Vide => Redirect::to("/").into_response(),
        Requete::Nom(nom) => {
            let url = format!("{API}/recherche/calendrier-resultats/?searchString={}&limit=20", urlencoding::encode(&nom));
            let r = s.ffv.get(&url).await;
            let corps = match r {
                Ok(Some(j)) => match ffv::parse_recherche(&j) {
                    Ok(c) => recherche::page_resultats(&nom, Ok(&c)),
                    Err(_) => recherche::page_resultats(&nom, Err("Réponse de la FFVoile illisible. Réessaie dans un instant.")),
                },
                Ok(None) => recherche::page_resultats(&nom, Ok(&[])),
                Err(e) => {
                    eprintln!("recherche « {nom} » : {e:#}");
                    recherche::page_resultats(&nom, Err("La FFVoile ne répond pas pour le moment. Réessaie dans un instant, ou utilise ton numéro de licence."))
                }
            };
            html(StatusCode::OK, corps)
        }
    }
}

enum Acces {
    Ok(String),
    Refuse(Response),
}

fn verifier(s: &AppState, licence: &str) -> Acces {
    let Some(l) = licence_valide(licence) else { return Acces::Refuse(page_404()) };
    if l != licence {
        return Acces::Refuse(Redirect::permanent(&format!("/p/{l}")).into_response());
    }
    if s.exclus.contains(&l) {
        return Acces::Refuse(html(StatusCode::NOT_FOUND, profil::page_message("Profil retiré — SailStats", "Profil retiré", html! { p { "Ce profil a été retiré à la demande du licencié." } })));
    }
    Acces::Ok(l)
}

/// Profil connu (en lançant une mise à jour s'il est ancien), ou nouvelle collecte.
fn obtenir(s: &AppState, licence: &str, ip: &str) -> Result<Profil, Response> {
    match s.db.profil(licence) {
        Some(p) => {
            let vieux = p.maj_le.is_none_or(|m| chrono::Utc::now() - m > chrono::Duration::days(collecte::FRAICHEUR_JOURS));
            if vieux && matches!(p.etat, EtatCollecte::Pret | EtatCollecte::Jamais | EtatCollecte::Echec(_) | EtatCollecte::Introuvable) {
                let _ = s.file.demander(licence, false);
                return Ok(s.db.profil(licence).unwrap_or(p));
            }
            Ok(p)
        }
        None => {
            if !s.limite.autoriser(ip) {
                return Err(html(StatusCode::TOO_MANY_REQUESTS, profil::page_message("Doucement — SailStats", "Beaucoup de recherches", html! { p { "Tu as lancé beaucoup de nouveaux profils en peu de temps. Réessaie dans une heure." } })));
            }
            match s.file.demander(licence, false) {
                Ok(_) => Ok(s.db.profil(licence).unwrap_or_else(|| Profil::nouveau(licence))),
                Err(_) => Err(html(StatusCode::SERVICE_UNAVAILABLE, profil::page_message("Beaucoup de monde — SailStats", "Beaucoup de monde", html! { p { "Beaucoup de régatiers consultent SailStats en ce moment. Réessaie dans quelques minutes." } }))),
            }
        }
    }
}

fn page_profil(s: &AppState, p: &Profil, saison: Option<i32>) -> Response {
    let entrees = s.db.entrees(&p.licence);
    if entrees.is_empty() {
        if p.etat == EtatCollecte::Introuvable || p.etat == EtatCollecte::Pret {
            return html(
                StatusCode::NOT_FOUND,
                profil::page_message("Aucun résultat — SailStats", "Aucun résultat FFVoile", html! { p { "Aucune régate n'est enregistrée à la FFVoile pour la licence " (p.licence) ". Vérifie le numéro, ou cherche par ton nom." } }),
            );
        }
        return html(StatusCode::OK, profil::page_attente(p, s.file.position(&p.licence)));
    }
    if saison.is_some_and(|a| !entrees.iter().any(|e| e.annee == a)) {
        return page_404();
    }
    let epreuves = collecte::epreuves(&s.db, &entrees);
    let d = Donnees { licence: &p.licence, entrees: &entrees, epreuves: &epreuves };
    html(StatusCode::OK, profil::page_profil(p, &d, saison, s.file.position(&p.licence)))
}

async fn route_profil(State(s): State<AppState>, Path(licence): Path<String>, h: HeaderMap) -> Response {
    let l = match verifier(&s, &licence) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    match obtenir(&s, &l, &limite_ip::ip(&h, None)) {
        Ok(p) => page_profil(&s, &p, None),
        Err(r) => r,
    }
}

async fn route_saison(State(s): State<AppState>, Path((licence, annee)): Path<(String, i32)>) -> Response {
    let l = match verifier(&s, &licence) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    match s.db.profil(&l) {
        Some(p) => page_profil(&s, &p, Some(annee)),
        None => Redirect::to(&format!("/p/{l}")).into_response(),
    }
}

async fn route_etat(State(s): State<AppState>, Path(licence): Path<String>) -> Response {
    let l = match verifier(&s, &licence) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    let p = s.db.profil(&l);
    let position = s.file.position(&l);
    let etat = p.as_ref().map(|p| p.etat.clone()).unwrap_or(EtatCollecte::Jamais);
    let mut r = Json(serde_json::json!({
        "etat": etat,
        "texte": profil::libelle_etat(&etat, position),
        "en_cours": profil::en_cours(&etat),
        "position": position,
        "entrees": s.db.entrees(&l).len(),
    }))
    .into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn route_maj(State(s): State<AppState>, Path(licence): Path<String>) -> Response {
    let l = match verifier(&s, &licence) { Acces::Ok(l) => l, Acces::Refuse(r) => return r };
    if s.db.profil(&l).is_none() {
        return Redirect::to(&format!("/p/{l}")).into_response();
    }
    match s.file.demander(&l, true) {
        Ok(_) => Redirect::to(&format!("/p/{l}")).into_response(),
        Err(Refus::TropRecent) => html(StatusCode::TOO_MANY_REQUESTS, profil::page_message("Déjà à jour — SailStats", "Déjà à jour", html! { p { "Ce profil a été mis à jour il y a moins de 24 heures. " a href={ "/p/" (l) } { "Revenir au profil" } } })),
        Err(Refus::FilePleine) => html(StatusCode::SERVICE_UNAVAILABLE, profil::page_message("Beaucoup de monde — SailStats", "Beaucoup de monde", html! { p { "Réessaie dans quelques minutes." } })),
    }
}

/// Profil prêt à afficher, ou réponse d'erreur.
fn profil_affichable(s: &AppState, licence: &str) -> Result<(Profil, Vec<crate::model::Entry>), Response> {
    let l = match verifier(s, licence) { Acces::Ok(l) => l, Acces::Refuse(r) => return Err(r) };
    let Some(p) = s.db.profil(&l) else { return Err(Redirect::to(&format!("/p/{l}")).into_response()) };
    let e = s.db.entrees(&l);
    if e.is_empty() {
        return Err(Redirect::to(&format!("/p/{l}")).into_response());
    }
    Ok((p, e))
}

/// `"2025"` → Some(2025) ; `"carriere"` → None ; sinon erreur.
pub fn cle_saison(cle: &str) -> Option<Option<i32>> {
    if cle == "carriere" { Some(None) } else { cle.parse().ok().filter(|a| (1900..3000).contains(a)).map(Some) }
}

async fn route_wrapped(State(s): State<AppState>, Path((licence, cle)): Path<(String, String)>) -> Response {
    let (p, entrees) = match profil_affichable(&s, &licence) { Ok(x) => x, Err(r) => return r };
    let Some(saison) = cle_saison(&cle) else { return page_404() };
    if saison.is_some_and(|a| !entrees.iter().any(|e| e.annee == a)) {
        return page_404();
    }
    let epreuves = collecte::epreuves(&s.db, &entrees);
    let d = Donnees { licence: &p.licence, entrees: &entrees, epreuves: &epreuves };
    let t = crate::stats::tableau(&d, saison);
    let prec = saison.map(|a| crate::stats::tableau(&d, Some(a - 1)));
    let e = wrapped::ecrans(&p, &t, prec.as_ref(), saison);
    html(StatusCode::OK, wrapped::page(&p, &e, &cle, saison))
}

async fn route_story(State(s): State<AppState>, Path((licence, fichier)): Path<(String, String)>) -> Response {
    let Some(cle) = fichier.strip_suffix(".png") else { return page_404() };
    let (p, entrees) = match profil_affichable(&s, &licence) { Ok(x) => x, Err(r) => return r };
    let Some(saison) = cle_saison(cle) else { return page_404() };
    if saison.is_some_and(|a| !entrees.iter().any(|e| e.annee == a)) {
        return page_404();
    }
    let version = p.maj_le.map(|m| m.timestamp()).unwrap_or(0);
    let dossier = s.data_dir.join("story");
    let chemin = dossier.join(format!("{}-{cle}-{version}-{}.png", p.licence, entrees.len()));
    let octets = match std::fs::read(&chemin) {
        Ok(o) => o,
        Err(_) => {
            let epreuves = collecte::epreuves(&s.db, &entrees);
            let d = Donnees { licence: &p.licence, entrees: &entrees, epreuves: &epreuves };
            let t = crate::stats::tableau(&d, saison);
            let svg = crate::story::svg(&p, &t, saison);
            let r = tokio::task::spawn_blocking(move || crate::story::png(&svg)).await;
            match r {
                Ok(Ok(o)) => {
                    let _ = std::fs::create_dir_all(&dossier);
                    let _ = std::fs::write(&chemin, &o);
                    o
                }
                _ => return html(StatusCode::INTERNAL_SERVER_ERROR, "erreur de rendu".into()),
            }
        }
    };
    ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=3600")], octets).into_response()
}

async fn healthz(State(s): State<AppState>) -> Response {
    let (ok, err) = s.file.sante();
    let base = s.db.ping();
    let ffv_ko = match (ok, err) {
        (_, None) => false,
        (Some(o), Some(e)) if o > e => false,
        (_, Some(e)) => chrono::Utc::now() - ok.unwrap_or(e) > chrono::Duration::hours(24),
    };
    let (code, texte) = if !base {
        (StatusCode::SERVICE_UNAVAILABLE, "base de données indisponible\n".to_string())
    } else if ffv_ko {
        (StatusCode::SERVICE_UNAVAILABLE, "la FFVoile ne répond plus depuis plus de 24 h\n".to_string())
    } else {
        (StatusCode::OK, "ok\n".to_string())
    };
    let mut r = (code, texte).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

async fn robots() -> Response {
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], "User-agent: *\nDisallow: /p/\nDisallow: /recherche\nSitemap: https://sailstats.arthurp.fr/sitemap.xml\n").into_response()
}

async fn favicon() -> Response {
    ([(header::CONTENT_TYPE, "image/svg+xml"), (header::CACHE_CONTROL, "public, max-age=604800")], include_str!("../../assets/favicon.svg")).into_response()
}

async fn favicon_ico() -> Response {
    (StatusCode::MOVED_PERMANENTLY, [(header::LOCATION, "/favicon.svg")]).into_response()
}

/// Date de démarrage du conteneur, c'est-à-dire du dernier déploiement : l'accueil et « À propos »
/// sont embarqués dans le binaire et ne changent qu'à une mise à jour.
static DEMARRAGE: std::sync::LazyLock<chrono::NaiveDate> = std::sync::LazyLock::new(|| chrono::Utc::now().date_naive());

async fn sitemap() -> Response {
    let d = *DEMARRAGE;
    let corps = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>{s}/</loc><lastmod>{d}</lastmod></url><url><loc>{s}/a-propos</loc><lastmod>{d}</lastmod></url></urlset>\n",
        s = crate::SITE
    );
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], corps).into_response()
}

pub fn app(state: AppState) -> Router {
    std::sync::LazyLock::force(&DEMARRAGE);
    Router::new()
        .route("/", get(accueil))
        .route("/a-propos", get(a_propos))
        .route("/mentions-legales", get(mentions_legales))
        .route("/confidentialite", get(confidentialite))
        .route("/recherche", get(rechercher))
        .route("/p/{licence}", get(route_profil))
        .route("/p/{licence}/saison/{annee}", get(route_saison))
        .route("/p/{licence}/etat", get(route_etat))
        .route("/p/{licence}/maj", post(route_maj))
        .route("/p/{licence}/wrapped/{cle}", get(route_wrapped))
        .route("/p/{licence}/story/{fichier}", get(route_story))
        .route("/healthz", get(healthz))
        .route("/robots.txt", get(robots))
        .route("/favicon.svg", get(favicon))
        .route("/favicon.ico", get(favicon_ico))
        .route("/sitemap.xml", get(sitemap))
        .route("/assets/{*path}", get(crate::assets::servir))
        .fallback(|| async { page_404() })
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
