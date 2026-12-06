use async_trait::async_trait;
use chrono::NaiveDate;
use regates::collecte::Fetch;
use regates::lieu::localiser;
use regates::meteo::{agreger, direction_texte, meteo};
use regates::model::*;
use std::collections::HashMap;
use std::sync::Mutex;

fn fx(nom: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{nom}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

struct Faux {
    nominatim: String,
    ban: String,
    appels: Mutex<usize>,
}

#[async_trait]
impl Fetch for Faux {
    async fn get(&self, url: &str) -> anyhow::Result<String> {
        *self.appels.lock().unwrap() += 1;
        if url.contains("nominatim") {
            return Ok(self.nominatim.clone());
        }
        if url.contains("api-adresse") {
            return Ok(self.ban.clone());
        }
        if url.contains("archive-api") {
            return Ok(fx("openmeteo_archive.json"));
        }
        if url.contains("marine-api") {
            return Ok(fx("openmeteo_marine.json"));
        }
        anyhow::bail!("inattendu : {url}")
    }
}

fn faux(nominatim: &str, ban: &str) -> Faux {
    Faux { nominatim: nominatim.into(), ban: ban.into(), appels: Mutex::new(0) }
}

fn gpen() -> Entry {
    let mut e = regates::ffv::parse_resultats(&fx("resultats_2026.json")).unwrap().into_iter().find(|e| e.epreuve_id == Some(289686)).unwrap();
    e.competition = Some(regates::ffv::parse_competition(&fx("competition_139390.json")).unwrap());
    e
}

#[test]
fn agregation_10h_18h() {
    let archive = fx("openmeteo_archive.json");
    let jours = agreger(&archive, None, d(2026, 5, 14), d(2026, 5, 16)).unwrap().unwrap();
    assert_eq!(jours.len(), 3);
    assert_eq!(jours[0].date, d(2026, 5, 14));
    let v: serde_json::Value = serde_json::from_str(&archive).unwrap();
    let h = &v["hourly"];
    let idx: Vec<usize> = (10..=18).collect();
    let moy = idx.iter().map(|&i| h["wind_speed_10m"][i].as_f64().unwrap()).sum::<f64>() / 9.0;
    let raf = idx.iter().map(|&i| h["wind_gusts_10m"][i].as_f64().unwrap()).fold(f64::MIN, f64::max);
    let temp = idx.iter().map(|&i| h["temperature_2m"][i].as_f64().unwrap()).sum::<f64>() / 9.0;
    assert!((jours[0].vent_moyen_kn - moy).abs() < 1e-9);
    assert!((jours[0].rafale_max_kn - raf).abs() < 1e-9);
    assert!((jours[0].temp_c - temp).abs() < 1e-9);
    assert!((0.0..360.0).contains(&jours[0].direction_deg));
}

#[test]
fn vagues() {
    let j = agreger(&fx("openmeteo_archive.json"), Some(&fx("openmeteo_marine.json")), d(2026, 5, 14), d(2026, 5, 16)).unwrap().unwrap();
    assert!(j[0].vagues_m.is_some());
}

#[test]
fn moyenne_vectorielle_autour_du_nord() {
    let json = r#"{"hourly":{"time":["2026-01-01T10:00","2026-01-01T11:00"],"wind_speed_10m":[10,10],"wind_gusts_10m":[12,12],"wind_direction_10m":[350,10],"temperature_2m":[5,5]}}"#;
    let j = agreger(json, None, d(2026, 1, 1), d(2026, 1, 1)).unwrap().unwrap();
    let dir = j[0].direction_deg;
    assert!(dir < 1.0 || dir > 359.0, "{dir}");
}

#[test]
fn donnees_pas_encore_publiees() {
    let mut v: serde_json::Value = serde_json::from_str(&fx("openmeteo_archive.json")).unwrap();
    v["hourly"]["wind_speed_10m"][12] = serde_json::Value::Null;
    assert_eq!(agreger(&v.to_string(), None, d(2026, 5, 14), d(2026, 5, 16)).unwrap(), None);
}

#[test]
fn jours_absents_de_la_reponse() {
    assert_eq!(agreger(&fx("openmeteo_archive.json"), None, d(2025, 1, 1), d(2025, 1, 2)).unwrap(), None);
}

#[test]
fn directions() {
    assert_eq!(direction_texte(225.0), "SO");
    assert_eq!(direction_texte(0.0), "N");
    assert_eq!(direction_texte(350.0), "N");
    assert_eq!(direction_texte(90.0), "E");
}

#[tokio::test]
async fn correction_manuelle_sans_reseau() {
    let f = faux("[]", "{}");
    let mut c = HashMap::new();
    c.insert(139390, Lieu { lat: 48.3, lon: -4.4, libelle: "Rade de Brest".into(), source: "manuel".into() });
    let l = localiser(&f, &gpen(), &c).await.unwrap();
    assert_eq!(l.source, "manuel");
    assert_eq!(*f.appels.lock().unwrap(), 0);
}

#[tokio::test]
async fn repli_sur_la_ban() {
    let f = faux(&fx("nominatim_vide.json"), &fx("ban.json"));
    let l = localiser(&f, &gpen(), &HashMap::new()).await.unwrap();
    assert_eq!(l.source, "ban");
    assert!((l.lat - 48.24782).abs() < 1e-4 && (l.lon + 4.487778).abs() < 1e-4);
}

#[tokio::test]
async fn introuvable() {
    let f = faux("[]", r#"{"features":[]}"#);
    assert!(localiser(&f, &gpen(), &HashMap::new()).await.is_none());
}

#[tokio::test]
async fn meteo_complete() {
    let f = faux("[]", "{}");
    let l = Lieu { lat: 48.3, lon: -4.4, libelle: "x".into(), source: "manuel".into() };
    let j = meteo(&f, &l, d(2026, 5, 14), d(2026, 5, 16)).await.unwrap().unwrap();
    assert_eq!(j.len(), 3);
}
