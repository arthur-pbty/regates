//! regates.arthurp.fr : toutes les régates d'Arthur Puechberty.

pub mod assets;
pub mod cache;
pub mod collecte;
pub mod http;
pub mod indexnow;
pub mod lieu;
pub mod meteo;
pub mod contenu;
pub mod ffv;
pub mod model;
pub mod niveau;
pub mod pages;
pub mod planif;
pub mod site;
pub mod stats;

use axum::{
    extract::{Path, Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
    Router,
};
use std::sync::Arc;
use tokio::sync::RwLock;

pub const CSP: &str = "default-src 'self'; img-src 'self' https://tile.openstreetmap.org data:; style-src 'self'; script-src 'self'; font-src 'self'; frame-ancestors 'none'";

pub use site::Site;

/// État de la dernière collecte.
#[derive(Default, Clone, Debug)]
pub struct Health {
    pub derniere_reussite: Option<chrono::DateTime<chrono::Utc>>,
    pub derniere_erreur: Option<String>,
}

async fn healthz(State(s): State<AppState>) -> Response {
    let h = s.health.read().await;
    let mut r = match h.derniere_reussite {
        Some(d) if chrono::Utc::now() - d < chrono::Duration::days(15) => (StatusCode::OK, format!("ok {}\n", d.to_rfc3339())).into_response(),
        Some(d) => (StatusCode::SERVICE_UNAVAILABLE, format!("dernière collecte réussie trop ancienne : {} ({})\n", d.to_rfc3339(), h.derniere_erreur.as_deref().unwrap_or("pas d'erreur connue"))).into_response(),
        None => (StatusCode::SERVICE_UNAVAILABLE, format!("aucune collecte réussie ({})\n", h.derniere_erreur.as_deref().unwrap_or("en cours"))).into_response(),
    };
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

#[derive(Clone, Default)]
pub struct AppState {
    pub site: Arc<RwLock<Option<Site>>>,
    pub health: Arc<RwLock<Health>>,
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

fn html(code: StatusCode, corps: String) -> Response {
    let mut r = (code, Html(corps)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=600"));
    r
}

async fn accueil(State(s): State<AppState>) -> Response {
    match s.site.read().await.as_ref() {
        Some(site) => html(StatusCode::OK, site.accueil.clone()),
        None => html(StatusCode::OK, site::page_collecte()),
    }
}

async fn regate(State(s): State<AppState>, Path(slug): Path<String>) -> Response {
    match s.site.read().await.as_ref().and_then(|site| site.regates.get(&slug).cloned()) {
        Some(p) => html(StatusCode::OK, p),
        None => html(StatusCode::NOT_FOUND, site::page_404()),
    }
}

async fn sans_barre(Path(slug): Path<String>) -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, format!("/regates/{slug}/"))]).into_response()
}

async fn sitemap(State(s): State<AppState>) -> Response {
    let corps = s.site.read().await.as_ref().map(|x| x.sitemap.clone()).unwrap_or_default();
    ([(header::CONTENT_TYPE, "application/xml; charset=utf-8")], corps).into_response()
}

async fn photo(State(s): State<AppState>) -> Response {
    match s.site.read().await.as_ref().and_then(|x| x.photo) {
        Some(p) => ([(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "public, max-age=86400")], p).into_response(),
        None => html(StatusCode::NOT_FOUND, site::page_404()),
    }
}

async fn favicon() -> Response {
    assets::servir(Path("favicon.ico".to_string())).await
}

async fn mentions_legales() -> Response {
    html(StatusCode::OK, pages::legal::mentions_legales())
}

async fn confidentialite() -> Response {
    html(StatusCode::OK, pages::legal::confidentialite())
}

async fn introuvable() -> Response {
    html(StatusCode::NOT_FOUND, site::page_404())
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(accueil))
        .route("/regates/{slug}/", get(regate))
        .route("/regates/{slug}", get(sans_barre))
        .route("/mentions-legales", get(mentions_legales))
        .route("/confidentialite", get(confidentialite))
        .route("/sitemap.xml", get(sitemap))
        .route("/healthz", get(healthz))
        .route("/photo.jpg", get(photo))
        .route("/favicon.ico", get(favicon))
        .route("/assets/{*path}", get(assets::servir))
        .fallback(introuvable)
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
