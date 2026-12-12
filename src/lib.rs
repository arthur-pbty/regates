//! regates.arthurp.fr : toutes les régates d'Arthur Puechberty.

pub mod assets;
pub mod cache;
pub mod collecte;
pub mod http;
pub mod indexnow;
pub mod langue;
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

pub use langue::Langue;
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
    html_l(Langue::Fr, code, corps)
}

/// Page HTML avec son en-tête Content-Language.
fn html_l(l: Langue, code: StatusCode, corps: String) -> Response {
    let mut r = (code, Html(corps)).into_response();
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=600"));
    r.headers_mut().insert(header::CONTENT_LANGUAGE, HeaderValue::from_static(l.code()));
    r
}

async fn accueil_l(s: AppState, l: Langue) -> Response {
    match s.site.read().await.as_ref() {
        Some(site) => html_l(l, StatusCode::OK, l.t(&site.accueil, &site.accueil_en).to_string()),
        None => html_l(l, StatusCode::OK, site::page_collecte_l(l)),
    }
}

async fn accueil(State(s): State<AppState>) -> Response {
    accueil_l(s, Langue::Fr).await
}

async fn accueil_en(State(s): State<AppState>) -> Response {
    accueil_l(s, Langue::En).await
}

async fn regate_l(s: AppState, slug: String, l: Langue) -> Response {
    let page = s.site.read().await.as_ref().and_then(|site| match l {
        Langue::Fr => site.regates.get(&slug).cloned(),
        Langue::En => site.regates_en.get(&slug).cloned(),
    });
    match page {
        Some(p) => html_l(l, StatusCode::OK, p),
        None => html_l(l, StatusCode::NOT_FOUND, site::page_404_l(l)),
    }
}

async fn regate(State(s): State<AppState>, Path(slug): Path<String>) -> Response {
    regate_l(s, slug, Langue::Fr).await
}

async fn regate_en(State(s): State<AppState>, Path(slug): Path<String>) -> Response {
    regate_l(s, slug, Langue::En).await
}

async fn sans_barre(Path(slug): Path<String>) -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, format!("/regates/{slug}/"))]).into_response()
}

async fn sans_barre_en(Path(slug): Path<String>) -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, format!("/en/regates/{slug}/"))]).into_response()
}

async fn vers_en() -> Response {
    (StatusCode::PERMANENT_REDIRECT, [(header::LOCATION, "/en/")]).into_response()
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

async fn legal_notice() -> Response {
    html_l(Langue::En, StatusCode::OK, pages::legal::legal_notice())
}

async fn privacy() -> Response {
    html_l(Langue::En, StatusCode::OK, pages::legal::privacy())
}

async fn introuvable(uri: axum::http::Uri) -> Response {
    let l = if uri.path().starts_with("/en/") { Langue::En } else { Langue::Fr };
    html_l(l, StatusCode::NOT_FOUND, site::page_404_l(l))
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(accueil))
        .route("/regates/{slug}/", get(regate))
        .route("/regates/{slug}", get(sans_barre))
        .route("/mentions-legales", get(mentions_legales))
        .route("/confidentialite", get(confidentialite))
        .route("/en", get(vers_en))
        .route("/en/", get(accueil_en))
        .route("/en/regates/{slug}/", get(regate_en))
        .route("/en/regates/{slug}", get(sans_barre_en))
        .route("/en/legal-notice", get(legal_notice))
        .route("/en/privacy", get(privacy))
        .route("/sitemap.xml", get(sitemap))
        .route("/healthz", get(healthz))
        .route("/photo.jpg", get(photo))
        .route("/favicon.ico", get(favicon))
        .route("/assets/{*path}", get(assets::servir))
        .fallback(introuvable)
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
