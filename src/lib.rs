//! regates.arthurp.fr : toutes les régates d'Arthur Puechberty.

pub mod assets;
pub mod cache;
pub mod collecte;
pub mod http;
pub mod lieu;
pub mod meteo;
pub mod contenu;
pub mod ffv;
pub mod model;
pub mod niveau;
pub mod stats;

use axum::{
    extract::Request,
    http::HeaderValue,
    middleware::{self, Next},
    response::Response,
    routing::get,
    Router,
};
use std::sync::Arc;
use tokio::sync::RwLock;

pub const CSP: &str = "default-src 'self'; img-src 'self' https://tile.openstreetmap.org data:; style-src 'self'; script-src 'self'; font-src 'self'; frame-ancestors 'none'";

/// Pages rendues (remplies plus tard par la construction du site).
#[derive(Default)]
pub struct Site;

/// État de la dernière collecte.
#[derive(Default)]
pub struct Health;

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

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/assets/{*path}", get(assets::servir))
        .with_state(state)
        .layer(middleware::from_fn(securite))
}
