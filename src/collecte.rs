//! Collecte des données FFV, en réutilisant tout ce qui est déjà connu et terminé.

use crate::cache::Cache;
use crate::ffv;
use crate::model::{EpreuveDetail, Entry};
use anyhow::{Context, Result};
use chrono::{Datelike, Days, NaiveDate, Utc};
use std::collections::HashMap;

pub use crate::http::Fetch;

pub const API: &str = "https://regates.ffvoile.fr/api";
pub const LICENCE: &str = "1443697B";

/// Clé stable d'une entrée FFV.
fn cle(e: &Entry) -> Option<u64> {
    e.resultat_id.or(e.epreuve_id)
}

/// Une entrée terminée depuis plus d'une semaine ne change plus.
pub fn figee(e: &Entry, aujourd_hui: NaiveDate) -> bool {
    e.fin.checked_add_days(Days::new(7)).is_some_and(|f| f < aujourd_hui)
}

async fn completer(src: &dyn Fetch, e: &mut Entry) {
    if e.competition.is_none() {
        if let Some(id) = e.competition_id {
            match src.get(&format!("{API}/competitions/{id}/")).await.and_then(|j| ffv::parse_competition(&j)) {
                Ok(c) => e.competition = Some(c),
                Err(err) => eprintln!("compétition {id} : {err:#}"),
            }
        }
    }
    if e.detail.is_none() {
        if let Some(id) = e.epreuve_id {
            match src.get(&format!("{API}/epreuves/{id}/resultats/")).await.and_then(|j| ffv::extraire_ligne(&j, LICENCE)) {
                Ok(Some(d)) => e.detail = Some(d),
                // Arthur absent du classement détaillé : vérifié, rien à afficher, on ne redemande pas.
                Ok(None) => e.detail = Some(EpreuveDetail { nom_bateau: None, manches: vec![], nb_manches: None, role: None, format: None }),
                Err(err) => eprintln!("épreuve {id} : {err:#}"),
            }
        }
    }
}

pub async fn collecter_ffv(src: &dyn Fetch, ancien: Option<&Cache>, aujourd_hui: NaiveDate) -> Result<Cache> {
    let base = format!("{API}/licencies/{LICENCE}");
    let annees = ffv::parse_annees(&src.get(&format!("{base}/annees-pratique/")).await?)?;
    let courante = aujourd_hui.year();
    let anciennes: HashMap<u64, &Entry> = ancien.map(|c| c.entries.iter().filter_map(|e| Some((cle(e)?, e))).collect()).unwrap_or_default();
    let connues = |a: i32| ancien.is_some_and(|c| c.entries.iter().any(|e| e.annee == a && matches!(e.source, crate::model::Source::Ffv)));

    let mut entries = Vec::new();
    let mut classements = Vec::new();
    for annee in annees {
        if annee < courante - 1 && connues(annee) {
            let c = ancien.expect("cache connu");
            entries.extend(c.entries.iter().filter(|e| e.annee == annee && matches!(e.source, crate::model::Source::Ffv)).cloned());
            classements.extend(c.classements.iter().filter(|k| k.annee == annee).cloned());
            continue;
        }
        let json = src.get(&format!("{base}/resultats/?annee={annee}")).await.with_context(|| format!("résultats {annee}"))?;
        for mut e in ffv::parse_resultats(&json)? {
            if let Some(vieux) = cle(&e).and_then(|k| anciennes.get(&k)) {
                if figee(&e, aujourd_hui) {
                    e.competition = vieux.competition.clone();
                    e.detail = vieux.detail.clone();
                    e.lieu = vieux.lieu.clone();
                    e.meteo = vieux.meteo.clone();
                }
            }
            entries.push(e);
        }
        match src.get(&format!("{base}/classements/?annee={annee}")).await.and_then(|j| ffv::parse_classements(annee, &j)) {
            Ok(c) => classements.push(c),
            Err(err) => {
                eprintln!("classements {annee} : {err:#}");
                if let Some(c) = ancien.and_then(|c| c.classements.iter().find(|k| k.annee == annee)) {
                    classements.push(c.clone());
                }
            }
        }
    }
    for e in entries.iter_mut() {
        completer(src, e).await;
    }
    entries.sort_by(|a, b| b.debut.cmp(&a.debut).then(a.epreuve_id.cmp(&b.epreuve_id)));
    Ok(Cache { entries, classements, derniere_collecte: Some(Utc::now()) })
}

/// Collecte complète : FFV, régates manuelles, puis lieux et météo manquants.
pub async fn collecter(src: &dyn Fetch, ancien: Option<&Cache>, aujourd_hui: NaiveDate, contenu: &crate::contenu::Contenu) -> Result<Cache> {
    let mut c = collecter_ffv(src, ancien, aujourd_hui).await?;
    for m in &contenu.manuelles {
        let mut m = m.clone();
        let vieux = ancien.and_then(|a| a.entries.iter().find(|e| e.source == m.source && e.nom == m.nom && e.debut == m.debut));
        if let Some(v) = vieux {
            if v.lieu == m.lieu {
                m.meteo = v.meteo.clone();
            }
        }
        c.entries.push(m);
    }
    for e in c.entries.iter_mut() {
        if let Some(l) = e.competition_id.and_then(|id| contenu.lieux.get(&id)) {
            if e.lieu.as_ref() != Some(l) {
                e.lieu = Some(l.clone());
                e.meteo = None;
            }
        }
        if e.lieu.is_none() {
            e.lieu = crate::lieu::localiser(src, e, &contenu.lieux).await;
        }
        if e.meteo.is_none() && e.fin < aujourd_hui {
            if let Some(l) = &e.lieu {
                match crate::meteo::meteo(src, l, e.debut, e.fin).await {
                    Ok(m) => e.meteo = m,
                    Err(err) => eprintln!("météo {} : {err:#}", e.nom),
                }
            }
        }
    }
    c.entries.sort_by(|a, b| b.debut.cmp(&a.debut).then(a.epreuve_id.cmp(&b.epreuve_id)));
    Ok(c)
}
