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
