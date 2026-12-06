//! Briques communes : gabarit de page, dates et places en français.

use crate::model::{Entry, Source};
use crate::niveau::categorie;
use crate::stats::{casse, nom_bateau};
use chrono::{Datelike, NaiveDate};
use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const SITE: &str = "https://regates.arthurp.fr";

const MOIS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

pub fn mois(m: u32) -> &'static str {
    MOIS[(m as usize).saturating_sub(1) % 12]
}

/// « 14 – 16 mai 2026 », « 30 avril – 2 mai 2026 », « 6 septembre 2026 ».
pub fn dates(debut: NaiveDate, fin: NaiveDate) -> String {
    if debut == fin {
        format!("{} {} {}", debut.day(), mois(debut.month()), debut.year())
    } else if debut.month() == fin.month() && debut.year() == fin.year() {
        format!("{} – {} {} {}", debut.day(), fin.day(), mois(fin.month()), fin.year())
    } else if debut.year() == fin.year() {
        format!("{} {} – {} {} {}", debut.day(), mois(debut.month()), fin.day(), mois(fin.month()), fin.year())
    } else {
        format!("{} {} {} – {} {} {}", debut.day(), mois(debut.month()), debut.year(), fin.day(), mois(fin.month()), fin.year())
    }
}

pub fn ordinal(n: u32) -> String {
    if n == 1 { "1er".into() } else { format!("{}e", milliers(n as u64)) }
}

/// Nombre avec espaces fines comme séparateur de milliers.
pub fn milliers(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(c);
    }
    out
}

/// « 1er sur 15 bateaux », ou « Classé » quand la place n'est pas exploitable.
pub fn place(e: &Entry) -> String {
    match (e.place, e.nb_classes) {
        (Some(p), Some(n)) if p >= 1 && n >= 1 => format!("{} sur {} bateau{}", ordinal(p), milliers(n as u64), if n > 1 { "x" } else { "" }),
        (Some(p), _) if p >= 1 => ordinal(p),
        _ => "Classé".into(),
    }
}

pub fn role(r: &str) -> &str {
    match r {
        "Equipier" => "Équipier",
        "Equipiere" => "Équipière",
        other => other,
    }
}

pub fn lieu_court(e: &Entry) -> Option<String> {
    e.lieu.as_ref().map(|l| casse(&l.libelle)).filter(|s| !s.is_empty())
}

pub fn source(e: &Entry) -> &'static str {
    match e.source {
        Source::Ffv => "FFVoile",
        Source::Manuelle { .. } => "saisie manuelle",
    }
}

/// Une ligne de résultat compacte (listes, meilleurs résultats).
pub fn ligne(e: &Entry, href: &str) -> Markup {
    let cat = categorie(e);
    html! {
        a.ligne href=(href) data-annee=(e.annee) data-bateau=(e.bateau) data-categorie=(cat.cle()) {
            span.ligne-place { (match (e.place, e.nb_classes) { (Some(p), Some(_)) if p >= 1 => ordinal(p), _ => "—".into() }) }
            span.ligne-corps {
                b { (e.nom) }
                small { (dates(e.debut, e.fin)) " · " (nom_bateau(&e.bateau)) @if let Some(l) = lieu_court(e) { " · " (l) } }
            }
            span.ligne-niveau.(cat.cle()) { (cat.libelle()) }
            span.ligne-sur { @if let Some(n) = e.nb_classes { "/ " (n) } }
        }
    }
}

pub struct Page<'a> {
    pub titre: &'a str,
    pub description: &'a str,
    pub chemin: &'a str,
    pub carte: bool,
}

pub fn gabarit(p: Page, contenu: Markup) -> String {
    let doc = html! {
        (DOCTYPE)
        html lang="fr" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (p.titre) }
                meta name="description" content=(p.description);
                link rel="canonical" href={ (SITE) (p.chemin) };
                meta property="og:title" content=(p.titre);
                meta property="og:description" content=(p.description);
                meta property="og:type" content="website";
                meta name="theme-color" content="#f9f6ee" media="(prefers-color-scheme: light)";
                meta name="theme-color" content="#151a1f" media="(prefers-color-scheme: dark)";
                link rel="preload" href=(crate::assets::url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(crate::assets::url("css/site.css"));
                @if p.carte { link rel="stylesheet" href=(crate::assets::url("vendor/leaflet/leaflet.css")); }
            }
            body {
                header.entete {
                    a.marque href="/" { "Arthur Puechberty" span { " / Régates" } }
                    nav aria-label="Navigation" {
                        a href="/#qui" { "Qui je suis" }
                        a href="/#chiffres" { "Chiffres" }
                        a href="/#palmares" { "Palmarès" }
                        a href="/#regates" { "Toutes les régates" }
                        a href="/#partenaires" { "Partenaires" }
                    }
                }
                main { (contenu) }
                footer.pied {
                    div {
                        b { "Arthur Puechberty" }
                        span { "Résultats officiels collectés chaque semaine depuis la FFVoile. Météo : Open-Meteo. Cartes : © OpenStreetMap." }
                    }
                    nav aria-label="Mes autres sites" {
                        a href="https://arthurp.fr" { "arthurp.fr" }
                        a href="https://portfolio.arthurp.fr" { "Portfolio" }
                        a href="https://links.arthurp.fr" { "Liens" }
                        a href="https://contact.arthurp.fr" { "Contact" }
                    }
                }
                @if p.carte {
                    script src=(crate::assets::url("vendor/leaflet/leaflet.js")) {}
                    script src=(crate::assets::url("js/cartes.js")) {}
                }
                script src=(crate::assets::url("js/filtres.js")) {}
            }
        }
    };
    doc.into_string()
}

/// JSON sûr à placer dans un `<script type="application/json">`.
pub fn json_script(id: &str, valeur: &serde_json::Value) -> Markup {
    let s = serde_json::to_string(valeur).expect("json").replace('<', "\\u003c");
    html! { script type="application/json" id=(id) { (PreEscaped(s)) } }
}
