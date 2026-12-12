//! Météo historique (Open-Meteo) résumée par jour sur la plage 10 h – 18 h, heure de Paris.

use crate::http::Fetch;
use crate::model::{Lieu, MeteoJour};
use anyhow::{Context, Result};
use chrono::{NaiveDate, NaiveDateTime, Timelike};
use serde::Deserialize;

#[derive(Deserialize)]
struct Horaire {
    time: Vec<String>,
    #[serde(default)]
    wind_speed_10m: Vec<Option<f64>>,
    #[serde(default)]
    wind_gusts_10m: Vec<Option<f64>>,
    #[serde(default)]
    wind_direction_10m: Vec<Option<f64>>,
    #[serde(default)]
    temperature_2m: Vec<Option<f64>>,
    #[serde(default)]
    wave_height: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct Reponse {
    hourly: Horaire,
}

/// Index des heures 10 h – 18 h (incluses) du jour `jour`.
fn heures(h: &Horaire, jour: NaiveDate) -> Vec<usize> {
    h.time
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let t = NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M").ok()?;
            (t.date() == jour && (10..=18).contains(&t.hour())).then_some(i)
        })
        .collect()
}

/// Résumé jour par jour. `Ok(None)` si une valeur manque (jours pas encore publiés).
pub fn agreger(archive: &str, marine: Option<&str>, debut: NaiveDate, fin: NaiveDate) -> Result<Option<Vec<MeteoJour>>> {
    let a: Reponse = serde_json::from_str(archive).context("réponse météo")?;
    let m: Option<Reponse> = marine.and_then(|m| serde_json::from_str(m).ok());
    let mut jours = Vec::new();
    let mut jour = debut;
    while jour <= fin {
        let idx = heures(&a.hourly, jour);
        if idx.is_empty() {
            return Ok(None);
        }
        let val = |v: &Vec<Option<f64>>| idx.iter().map(|&i| v.get(i).copied().flatten()).collect::<Option<Vec<f64>>>();
        let (Some(vent), Some(raf), Some(dir), Some(temp)) =
            (val(&a.hourly.wind_speed_10m), val(&a.hourly.wind_gusts_10m), val(&a.hourly.wind_direction_10m), val(&a.hourly.temperature_2m))
        else {
            return Ok(None);
        };
        let n = idx.len() as f64;
        let (mut u, mut w) = (0.0, 0.0);
        for (s, d) in vent.iter().zip(&dir) {
            u += s * d.to_radians().sin();
            w += s * d.to_radians().cos();
        }
        let direction = if u == 0.0 && w == 0.0 { dir[0] } else { u.atan2(w).to_degrees().rem_euclid(360.0) };
        let vagues = m.as_ref().and_then(|m| {
            heures(&m.hourly, jour).iter().filter_map(|&i| m.hourly.wave_height.get(i).copied().flatten()).reduce(f64::max)
        });
        jours.push(MeteoJour {
            date: jour,
            vent_moyen_kn: vent.iter().sum::<f64>() / n,
            rafale_max_kn: raf.iter().copied().fold(f64::MIN, f64::max),
            direction_deg: direction,
            temp_c: temp.iter().sum::<f64>() / n,
            vagues_m: vagues,
        });
        jour = jour.succ_opt().expect("date valide");
    }
    Ok(Some(jours))
}

pub async fn meteo(src: &dyn Fetch, lieu: &Lieu, debut: NaiveDate, fin: NaiveDate) -> Result<Option<Vec<MeteoJour>>> {
    let pos = format!("latitude={:.4}&longitude={:.4}&start_date={debut}&end_date={fin}", lieu.lat, lieu.lon);
    let archive = src
        .get(&format!(
            "https://archive-api.open-meteo.com/v1/archive?{pos}&hourly=wind_speed_10m,wind_gusts_10m,wind_direction_10m,temperature_2m&wind_speed_unit=kn&timezone=Europe%2FParis"
        ))
        .await?;
    let marine = src.get(&format!("https://marine-api.open-meteo.com/v1/marine?{pos}&hourly=wave_height&timezone=Europe%2FParis")).await.ok();
    agreger(&archive, marine.as_deref(), debut, fin)
}

/// Direction d'où vient le vent, en 16 secteurs.
pub fn direction_texte(deg: f64) -> &'static str {
    direction_texte_l(deg, crate::Langue::Fr)
}

/// Rose des vents en 16 directions (« SO » en français, « SW » en anglais).
pub fn direction_texte_l(deg: f64, l: crate::Langue) -> &'static str {
    const S: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSO", "SO", "OSO", "O", "ONO", "NO", "NNO"];
    const EN: [&str; 16] = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
    let i = (((deg.rem_euclid(360.0) + 11.25) / 22.5) as usize) % 16;
    l.t(S[i], EN[i])
}
