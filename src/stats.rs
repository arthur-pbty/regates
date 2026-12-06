//! Chiffres calculés à partir des entrées affichées (rien d'autre).

use crate::model::Entry;
use crate::niveau::{categorie, rang_grade, Categorie};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const CAZAUX: (f64, f64) = (44.5333, -1.15);

/// Groupes de noms qui désignent la même régate d'une année à l'autre.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Alias(pub Vec<Vec<String>>);

#[derive(Clone, Debug, PartialEq)]
pub struct Chiffres {
    pub regates: usize,
    pub victoires: usize,
    pub podiums: usize,
    pub internationales: usize,
    pub jours_sur_l_eau: usize,
    pub concurrents: u32,
    pub bateaux: Vec<String>,
    pub km_aller_retour: f64,
    pub victoires_par_categorie: Vec<(Categorie, usize)>,
    pub podiums_par_categorie: Vec<(Categorie, usize)>,
    pub premiere_annee: Option<i32>,
}

/// Place exploitable : une place et au moins un classé.
fn place_valide(e: &Entry) -> Option<(u32, u32)> {
    match (e.place, e.nb_classes) {
        (Some(p), Some(n)) if p >= 1 && n >= 1 => Some((p, n)),
        _ => None,
    }
}

pub fn est_victoire(e: &Entry) -> bool {
    matches!(place_valide(e), Some((1, _)))
}

pub fn est_podium(e: &Entry) -> bool {
    matches!(place_valide(e), Some((p, _)) if p <= 3)
}

fn par_categorie(entries: &[Entry], f: fn(&Entry) -> bool) -> Vec<(Categorie, usize)> {
    Categorie::TOUTES
        .iter()
        .map(|c| (*c, entries.iter().filter(|e| f(e) && categorie(e) == *c).count()))
        .filter(|(_, n)| *n > 0)
        .collect()
}

pub fn chiffres(entries: &[Entry]) -> Chiffres {
    let mut jours = BTreeSet::new();
    for e in entries {
        let mut j = e.debut;
        while j <= e.fin {
            jours.insert(j);
            j = j.succ_opt().expect("date valide");
        }
    }
    let mut bateaux: Vec<String> = Vec::new();
    for e in entries {
        if !e.bateau.is_empty() && !bateaux.contains(&e.bateau) {
            bateaux.push(e.bateau.clone());
        }
    }
    Chiffres {
        regates: entries.len(),
        victoires: entries.iter().filter(|e| est_victoire(e)).count(),
        podiums: entries.iter().filter(|e| est_podium(e)).count(),
        internationales: entries.iter().filter(|e| categorie(e) == Categorie::International).count(),
        jours_sur_l_eau: jours.len(),
        concurrents: entries.iter().map(|e| e.nb_classes.unwrap_or(0).saturating_sub(1)).sum(),
        bateaux,
        km_aller_retour: entries
            .iter()
            .filter_map(|e| e.lieu.as_ref())
            .map(|l| 2.0 * haversine_km(CAZAUX, (l.lat, l.lon)))
            .sum(),
        victoires_par_categorie: par_categorie(entries, est_victoire),
        podiums_par_categorie: par_categorie(entries, est_podium),
        premiere_annee: entries.iter().map(|e| e.annee).min(),
    }
}

/// « Top X % » seulement quand c'est exact et dans la première moitié.
pub fn top_pourcent(e: &Entry) -> Option<u32> {
    let (p, n) = place_valide(e)?;
    let pct = (p * 100).div_ceil(n);
    (pct <= 50).then_some(pct)
}

/// Meilleurs résultats : niveau d'abord, puis place relative, puis taille de la flotte.
pub fn meilleurs(entries: &[Entry], n: usize) -> Vec<&Entry> {
    let mut v: Vec<&Entry> = entries.iter().filter(|e| matches!(place_valide(e), Some((_, nb)) if nb >= 3)).collect();
    v.sort_by(|a, b| {
        let (pa, na) = place_valide(a).unwrap();
        let (pb, nb) = place_valide(b).unwrap();
        rang_grade(&a.grade)
            .cmp(&rang_grade(&b.grade))
            .then((pa as f64 / na as f64).total_cmp(&(pb as f64 / nb as f64)))
            .then(nb.cmp(&na))
    });
    v.truncate(n);
    v
}

pub fn haversine_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let r = 6371.0;
    let (la1, la2) = (a.0.to_radians(), b.0.to_radians());
    let dla = (b.0 - a.0).to_radians();
    let dlo = (b.1 - a.1).to_radians();
    let h = (dla / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlo / 2.0).sin().powi(2);
    2.0 * r * h.sqrt().asin()
}

fn sans_accent(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' | 'á' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' => 'i',
        'ô' | 'ö' | 'ó' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ç' => 'c',
        'ÿ' => 'y',
        'œ' => 'o',
        c => c,
    }
}

/// Nom comparable d'une année à l'autre : minuscules, sans accents ni années.
pub fn normaliser(nom: &str) -> String {
    let bas: String = nom.to_lowercase().chars().map(sans_accent).map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    bas.split_whitespace()
        .filter(|m| !(m.len() == 4 && m.starts_with("20") && m.chars().all(|c| c.is_ascii_digit())))
        .collect::<Vec<_>>()
        .join(" ")
}

fn groupe<'a>(nom: &str, alias: &'a Alias) -> Option<&'a Vec<String>> {
    let n = normaliser(nom);
    alias.0.iter().find(|g| g.iter().any(|a| normaliser(a) == n))
}

pub fn participations_precedentes<'a>(e: &Entry, all: &'a [Entry], alias: &Alias) -> Vec<&'a Entry> {
    let n = normaliser(&e.nom);
    let g = groupe(&e.nom, alias);
    let mut v: Vec<&Entry> = all
        .iter()
        .filter(|o| o.annee < e.annee)
        .filter(|o| normaliser(&o.nom) == n || g.is_some_and(|g| g.iter().any(|a| normaliser(a) == normaliser(&o.nom))))
        .collect();
    v.sort_by(|a, b| b.annee.cmp(&a.annee).then(b.debut.cmp(&a.debut)));
    v
}
