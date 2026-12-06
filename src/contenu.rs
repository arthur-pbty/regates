//! Contenu saisi à la main dans le dépôt (dossier `content/`), embarqué dans le binaire.

use crate::model::{Entry, Lieu, Source};
use crate::stats::Alias;
use anyhow::{anyhow, Context, Result};
use chrono::{Datelike, NaiveDate};
use include_dir::{include_dir, Dir};
use serde::Deserialize;
use std::collections::HashMap;

static CONTENT: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/content");

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Lien {
    pub nom: String,
    pub url: String,
}

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Profil {
    pub nom: String,
    pub club: String,
    pub ligue: String,
    pub photo_alt: String,
    #[serde(default)]
    pub liens: Vec<Lien>,
}

pub struct Contenu {
    pub profil: Profil,
    pub manuelles: Vec<Entry>,
    pub lieux: HashMap<u64, Lieu>,
    pub alias: Alias,
    pub photo: Option<&'static [u8]>,
}

pub fn charger_profil(toml: &str) -> Result<Profil> {
    toml::from_str(toml).context("content/profil.toml")
}

#[derive(Deserialize)]
struct Manuelle {
    nom: String,
    debut: NaiveDate,
    fin: NaiveDate,
    lieu: String,
    lat: f64,
    lon: f64,
    bateau: String,
    place: Option<u32>,
    nb_classes: Option<u32>,
    categorie: String,
    lien: Option<String>,
}

#[derive(Deserialize, Default)]
struct Manuelles {
    #[serde(default)]
    regate: Vec<Manuelle>,
}

/// (grade, code niveau, libellé) pour une catégorie saisie à la main.
fn niveau(categorie: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match categorie {
        "international" => ("2", "IE", "Internationale"),
        "france" => ("3", "FP", "Championnat de France"),
        "national" => ("3", "N", "Nationale"),
        "interregional" => ("4", "IL", "Interrégionale"),
        "regional" => ("5A", "L", "Régionale ou ligue"),
        "departemental" => ("5B", "D", "Départementale ou interclubs"),
        "club" => ("5C", "CL", "Club ou locale"),
        _ => return None,
    })
}

pub fn charger_manuelles(toml: &str) -> Result<Vec<Entry>> {
    let m: Manuelles = toml::from_str(toml).context("content/regates-manuelles.toml")?;
    m.regate
        .into_iter()
        .map(|r| {
            let (grade, code, nom_niveau) = niveau(&r.categorie).ok_or_else(|| {
                anyhow!(
                    "régate manuelle « {} » : catégorie « {} » inconnue (international, france, national, interregional, regional, departemental, club)",
                    r.nom,
                    r.categorie
                )
            })?;
            Ok(Entry {
                source: Source::Manuelle { lien: r.lien },
                annee: r.debut.year(),
                competition_id: None,
                epreuve_id: None,
                resultat_id: None,
                nom: r.nom,
                debut: r.debut,
                fin: r.fin,
                grade: grade.into(),
                niveau_code: Some(code.into()),
                niveau_nom: Some(nom_niveau.into()),
                bateau: r.bateau,
                pratique: None,
                club_code: None,
                club_nom: None,
                ligue_nom: None,
                place: r.place,
                nb_classes: r.nb_classes,
                points: None,
                no_voile: None,
                detail: None,
                competition: None,
                lieu: Some(Lieu { lat: r.lat, lon: r.lon, libelle: r.lieu, source: "manuel".into() }),
                meteo: None,
            })
        })
        .collect()
}

pub fn charger_lieux(toml: &str) -> Result<HashMap<u64, Lieu>> {
    #[derive(Deserialize)]
    struct L {
        lat: f64,
        lon: f64,
        libelle: String,
    }
    let m: HashMap<String, L> = toml::from_str(toml).context("content/lieux.toml")?;
    m.into_iter()
        .map(|(k, l)| {
            let id = k.trim().parse().with_context(|| format!("content/lieux.toml : « {k} » n'est pas un numéro de compétition"))?;
            Ok((id, Lieu { lat: l.lat, lon: l.lon, libelle: l.libelle, source: "manuel".into() }))
        })
        .collect()
}

pub fn charger_alias(toml: &str) -> Result<Alias> {
    #[derive(Deserialize, Default)]
    struct A {
        #[serde(default)]
        groupes: Vec<Vec<String>>,
    }
    let a: A = toml::from_str(toml).context("content/alias.toml")?;
    Ok(Alias(a.groupes))
}

fn fichier(nom: &str) -> &'static str {
    CONTENT.get_file(nom).and_then(|f| f.contents_utf8()).unwrap_or("")
}

pub fn contenu() -> Result<Contenu> {
    Ok(Contenu {
        profil: charger_profil(fichier("profil.toml"))?,
        manuelles: charger_manuelles(fichier("regates-manuelles.toml"))?,
        lieux: charger_lieux(fichier("lieux.toml"))?,
        alias: charger_alias(fichier("alias.toml"))?,
        photo: CONTENT.get_file("photo.jpg").map(|f| f.contents()),
    })
}
