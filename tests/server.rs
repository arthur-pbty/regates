use axum::{body::Body, http::Request};
use regates::{app, AppState};
use tower::ServiceExt;

async fn get(path: &str) -> axum::response::Response {
    app(AppState::default())
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn sert_une_police_embarquee() {
    let r = get("/assets/fonts/dm-sans.woff2").await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["content-type"], "font/woff2");
    assert!(r.headers()["cache-control"].to_str().unwrap().contains("immutable"));
}

#[tokio::test]
async fn asset_inconnu_404() {
    assert_eq!(get("/assets/inexistant").await.status(), 404);
}

#[tokio::test]
async fn en_tetes_de_securite() {
    let r = get("/assets/fonts/dm-sans.woff2").await;
    assert_eq!(r.headers()["content-security-policy"], regates::CSP);
    assert!(regates::CSP.contains("img-src 'self' https://tile.openstreetmap.org data:"));
    assert_eq!(r.headers()["x-content-type-options"], "nosniff");
}

#[tokio::test]
async fn pages_legales() {
    for (chemin, titre) in [("/mentions-legales", "Mentions légales"), ("/confidentialite", "Confidentialité")] {
        let r = get(chemin).await;
        assert_eq!(r.status(), 200, "{chemin}");
        let corps = String::from_utf8(http_body_util::BodyExt::collect(r.into_body()).await.unwrap().to_bytes().to_vec()).unwrap();
        assert!(corps.contains(&format!("<h1>{titre}</h1>")), "{chemin}");
        assert!(corps.contains(r#"href="/mentions-legales""#) && corps.contains(r#"href="/confidentialite""#), "liens du pied absents sur {chemin}");
    }
}
