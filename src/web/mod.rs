//! Serveur web : routes, en-têtes de sécurité, état partagé.

pub mod accueil;
pub mod layout;
pub mod mes_sites;

use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};

pub const CSP: &str = "default-src 'self'; img-src 'self' https://tile.openstreetmap.org data: blob:; style-src 'self'; script-src 'self'; font-src 'self'; frame-ancestors 'none'";

#[derive(Clone)]
pub struct AppState {}

impl AppState {
    /// État de test : base en mémoire, aucun appel réseau.
    pub fn test() -> Self {
        AppState {}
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

async fn accueil(State(_s): State<AppState>) -> Response {
    html(StatusCode::OK, accueil::page_accueil())
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(accueil))
        .route("/assets/{*path}", get(crate::assets::servir))
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
