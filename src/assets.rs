//! Fichiers statiques embarqués dans le binaire (CSS, JS, polices, Leaflet).

use axum::{
    body::Body,
    extract::Path,
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
};
use include_dir::{include_dir, Dir};

static ASSETS: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/assets");

/// Type MIME avec jeu de caractères pour les formats texte.
pub fn mime(path: &str) -> String {
    if path.ends_with(".woff2") {
        return "font/woff2".into();
    }
    let raw = mime_guess::from_path(path).first_or_octet_stream();
    match raw.essence_str() {
        "text/css" | "text/javascript" | "application/javascript" | "text/plain" => {
            format!("{}; charset=utf-8", raw.essence_str())
        }
        other => other.to_owned(),
    }
}

pub async fn servir(Path(path): Path<String>) -> Response {
    let Some(file) = ASSETS.get_file(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut r = Response::new(Body::from(file.contents()));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_str(&mime(&path)).expect("mime valide"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=31536000, immutable"));
    r
}
