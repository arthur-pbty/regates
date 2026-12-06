//! Cache des données collectées, dans `DATA_DIR/cache.json`.

use crate::model::{ClassementAnnee, Entry};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Cache {
    pub entries: Vec<Entry>,
    pub classements: Vec<ClassementAnnee>,
    pub derniere_collecte: Option<DateTime<Utc>>,
}

pub fn lire(dir: &Path) -> Option<Cache> {
    let s = std::fs::read_to_string(dir.join("cache.json")).ok()?;
    match serde_json::from_str(&s) {
        Ok(c) => Some(c),
        Err(e) => {
            eprintln!("cache illisible, ignoré : {e}");
            None
        }
    }
}

pub fn ecrire(dir: &Path, c: &Cache) -> Result<()> {
    let tmp = dir.join("cache.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(c)?).with_context(|| format!("écriture de {}", tmp.display()))?;
    std::fs::rename(&tmp, dir.join("cache.json")).context("remplacement du cache")
}
