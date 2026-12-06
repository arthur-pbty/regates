use axum::{body::Body, http::Request};
use chrono::{Duration, TimeZone, Utc};
use chrono_tz::Europe::Paris;
use regates::planif::prochain_lundi_6h;
use regates::{app, AppState, Health};
use tower::ServiceExt;

#[test]
fn prochaines_collectes() {
    let dim = Paris.with_ymd_and_hms(2026, 12, 6, 23, 0, 0).unwrap();
    assert_eq!(prochain_lundi_6h(dim), Paris.with_ymd_and_hms(2026, 12, 7, 6, 0, 0).unwrap());
    let lun5 = Paris.with_ymd_and_hms(2026, 12, 7, 5, 0, 0).unwrap();
    assert_eq!(prochain_lundi_6h(lun5), Paris.with_ymd_and_hms(2026, 12, 7, 6, 0, 0).unwrap());
    let lun7 = Paris.with_ymd_and_hms(2026, 12, 7, 7, 0, 0).unwrap();
    assert_eq!(prochain_lundi_6h(lun7), Paris.with_ymd_and_hms(2026, 12, 14, 6, 0, 0).unwrap());
    // Passage à l'heure d'hiver le dimanche 25 octobre 2026.
    let hiver = Paris.with_ymd_and_hms(2026, 10, 25, 12, 0, 0).unwrap();
    assert_eq!(prochain_lundi_6h(hiver), Paris.with_ymd_and_hms(2026, 10, 26, 6, 0, 0).unwrap());
}

async fn sante(h: Health) -> u16 {
    let s = AppState::default();
    *s.health.write().await = h;
    app(s).oneshot(Request::get("/healthz").body(Body::empty()).unwrap()).await.unwrap().status().as_u16()
}

#[tokio::test]
async fn page_de_sante() {
    assert_eq!(sante(Health::default()).await, 503);
    assert_eq!(sante(Health { derniere_reussite: Some(Utc::now() - Duration::days(2)), derniere_erreur: None }).await, 200);
    assert_eq!(sante(Health { derniere_reussite: Some(Utc::now() - Duration::days(16)), derniere_erreur: Some("panne".into()) }).await, 503);
}
