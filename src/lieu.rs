//! Position d'une régate : correction manuelle, sinon OpenStreetMap (Nominatim), sinon Base Adresse Nationale.

use crate::http::Fetch;
use crate::model::{Entry, Lieu};
use serde::Deserialize;
use std::collections::HashMap;
use urlencoding::encode;

async fn nominatim(src: &dyn Fetch, q: &str, libelle: &str) -> Option<Lieu> {
    #[derive(Deserialize)]
    struct R {
        lat: String,
        lon: String,
    }
    let url = format!("https://nominatim.openstreetmap.org/search?format=jsonv2&limit=1&q={}", encode(q));
    let json = src.get(&url).await.map_err(|e| eprintln!("nominatim : {e:#}")).ok()?;
    let r: Vec<R> = serde_json::from_str(&json).ok()?;
    let r = r.into_iter().next()?;
    Some(Lieu { lat: r.lat.parse().ok()?, lon: r.lon.parse().ok()?, libelle: libelle.into(), source: "nominatim".into() })
}

async fn ban(src: &dyn Fetch, q: &str, libelle: &str) -> Option<Lieu> {
    #[derive(Deserialize)]
    struct Geo {
        coordinates: Vec<f64>,
    }
    #[derive(Deserialize)]
    struct F {
        geometry: Geo,
    }
    #[derive(Deserialize)]
    struct R {
        #[serde(default)]
        features: Vec<F>,
    }
    let url = format!("https://api-adresse.data.gouv.fr/search/?limit=1&q={}", encode(q));
    let json = src.get(&url).await.map_err(|e| eprintln!("BAN : {e:#}")).ok()?;
    let r: R = serde_json::from_str(&json).ok()?;
    let c = &r.features.first()?.geometry.coordinates;
    Some(Lieu { lat: *c.get(1)?, lon: *c.first()?, libelle: libelle.into(), source: "ban".into() })
}

pub fn titre(s: &str) -> String {
    s.split_whitespace()
        .map(|m| {
            let mut c = m.chars();
            c.next().map(|p| p.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub async fn localiser(src: &dyn Fetch, e: &Entry, corrections: &HashMap<u64, Lieu>) -> Option<Lieu> {
    if let Some(l) = e.competition_id.and_then(|id| corrections.get(&id)) {
        return Some(l.clone());
    }
    let c = e.competition.as_ref()?;
    let ville = c.club_ville.as_deref().map(titre);
    let libelle = c.plan_deau.clone().or(ville.clone()).unwrap_or_default();
    if let (Some(p), Some(v)) = (&c.plan_deau, &ville) {
        if let Some(l) = nominatim(src, &format!("{p}, {v}"), &libelle).await {
            return Some(l);
        }
    }
    if let Some(v) = &ville {
        let q = [c.club_adresse.as_deref(), c.club_cp.as_deref(), Some(v.as_str())].into_iter().flatten().collect::<Vec<_>>().join(" ");
        if let Some(l) = ban(src, &q, &libelle).await {
            return Some(l);
        }
        return nominatim(src, v, &libelle).await;
    }
    None
}
