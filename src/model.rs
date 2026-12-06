//! Modèle de données commun : une entrée = une épreuve courue par Arthur.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Source {
    Ffv,
    Manuelle { lien: Option<String> },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct EpreuveDetail {
    pub nom_bateau: Option<String>,
    pub manches: Vec<String>,
    pub nb_manches: Option<u32>,
    pub role: Option<String>,
    pub format: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct CompetitionInfo {
    pub plan_deau: Option<String>,
    pub club_adresse: Option<String>,
    pub club_ville: Option<String>,
    pub club_cp: Option<String>,
    pub site: Option<String>,
    pub avis_de_course: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Lieu {
    pub lat: f64,
    pub lon: f64,
    pub libelle: String,
    pub source: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MeteoJour {
    pub date: NaiveDate,
    pub vent_moyen_kn: f64,
    pub rafale_max_kn: f64,
    pub direction_deg: f64,
    pub temp_c: f64,
    pub vagues_m: Option<f64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ClassementAnnee {
    pub annee: i32,
    pub national: Option<(u32, u32)>,
    pub par_bateau: Vec<(String, u32, u32)>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub source: Source,
    pub annee: i32,
    pub competition_id: Option<u64>,
    pub epreuve_id: Option<u64>,
    pub resultat_id: Option<u64>,
    pub nom: String,
    pub debut: NaiveDate,
    pub fin: NaiveDate,
    pub grade: String,
    pub niveau_code: Option<String>,
    pub niveau_nom: Option<String>,
    pub bateau: String,
    pub pratique: Option<String>,
    pub club_code: Option<String>,
    pub club_nom: Option<String>,
    pub ligue_nom: Option<String>,
    pub place: Option<u32>,
    pub nb_classes: Option<u32>,
    pub points: Option<String>,
    pub no_voile: Option<String>,
    pub detail: Option<EpreuveDetail>,
    pub competition: Option<CompetitionInfo>,
    pub lieu: Option<Lieu>,
    pub meteo: Option<Vec<MeteoJour>>,
}
