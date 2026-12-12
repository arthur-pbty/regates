//! Traduction du niveau FFV en catégorie lisible par tout le monde.

use crate::model::Entry;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Categorie {
    International,
    ChampionnatDeFrance,
    National,
    Interregional,
    Regional,
    Departemental,
    Club,
}

impl Categorie {
    pub const TOUTES: [Categorie; 7] = [
        Categorie::International,
        Categorie::ChampionnatDeFrance,
        Categorie::National,
        Categorie::Interregional,
        Categorie::Regional,
        Categorie::Departemental,
        Categorie::Club,
    ];

    pub fn libelle(&self) -> &'static str {
        self.libelle_l(crate::Langue::Fr)
    }

    pub fn libelle_l(&self, l: crate::Langue) -> &'static str {
        match self {
            Categorie::International => "International",
            Categorie::ChampionnatDeFrance => l.t("Championnat de France", "French championship"),
            Categorie::National => "National",
            Categorie::Interregional => l.t("Interrégional", "Interregional"),
            Categorie::Regional => l.t("Régional", "Regional"),
            Categorie::Departemental => l.t("Départemental", "Departmental"),
            Categorie::Club => "Club",
        }
    }

    /// Identifiant court pour les filtres et les classes CSS.
    pub fn cle(&self) -> &'static str {
        match self {
            Categorie::International => "international",
            Categorie::ChampionnatDeFrance => "france",
            Categorie::National => "national",
            Categorie::Interregional => "interregional",
            Categorie::Regional => "regional",
            Categorie::Departemental => "departemental",
            Categorie::Club => "club",
        }
    }
}

pub fn categorie(e: &Entry) -> Categorie {
    match e.niveau_code.as_deref() {
        Some("IN" | "IE") => Categorie::International,
        Some("FP" | "FCP" | "FJ" | "FA") => Categorie::ChampionnatDeFrance,
        Some("N") => Categorie::National,
        Some("IL") => Categorie::Interregional,
        Some("L") => Categorie::Regional,
        Some("D") => Categorie::Departemental,
        Some("CL") => Categorie::Club,
        _ => match e.grade.as_str() {
            "W" | "1" | "2" => Categorie::International,
            "3" => Categorie::National,
            "4" => Categorie::Interregional,
            "5A" => Categorie::Regional,
            "5B" => Categorie::Departemental,
            _ => Categorie::Club,
        },
    }
}

/// Importance du grade FFV : plus petit = plus haut niveau.
pub fn rang_grade(grade: &str) -> u8 {
    match grade.trim() {
        "W" => 0,
        "1" => 1,
        "2" => 2,
        "3" => 3,
        "4" => 4,
        "5A" => 5,
        "5B" => 6,
        "5C" => 7,
        _ => 9,
    }
}
