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
    /// Fausse : page d'erreur ou d'attente, sans adresse canonique et hors index.
    pub indexable: bool,
    /// Données structurées schema.org de la page (JSON-LD).
    pub jsonld: Option<serde_json::Value>,
}

/// Une feuille façon portfolio : marque « A/P — 0N » en haut, ligne de pied en bas.
pub fn feuille(id: &str, fond: &str, kicker: &str, numero: usize, total: usize, pied: &str, contenu: Markup) -> Markup {
    html! {
        section.sheet.(fond) id=(id) {
            div.section-top { span.kicker { (kicker) } span.index-mark { "A/P — " (format!("{numero:02}")) } }
            (contenu)
            div.page-meta { span { "Régates / " (pied) } span { (format!("{numero:02} — {total:02}")) } }
        }
    }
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
                @if p.indexable {
                    link rel="canonical" href={ (SITE) (p.chemin) };
                    meta property="og:url" content={ (SITE) (p.chemin) };
                } @else {
                    meta name="robots" content="noindex";
                }
                link rel="icon" href="/favicon.ico" sizes="any";
                meta property="og:title" content=(p.titre);
                meta property="og:description" content=(p.description);
                meta property="og:type" content="website";
                meta property="og:locale" content="fr_FR";
                meta property="og:site_name" content="Régates d'Arthur Puechberty";
                meta property="og:image" content={ (SITE) (crate::assets::url("og/card.jpg")) };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content="Arthur Puechberty, toutes mes régates depuis 2018";
                meta name="twitter:card" content="summary_large_image";
                @if let Some(j) = &p.jsonld { (jsonld(j)) }
                meta name="theme-color" content="#f8f7f2";
                link rel="preload" href=(crate::assets::url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(crate::assets::url("css/site.css"));
                @if p.carte { link rel="stylesheet" href=(crate::assets::url("vendor/leaflet/leaflet.css")); }
            }
            body {
                header.topbar {
                    a.brand href="https://portfolio.arthurp.fr" { "Arthur " b { "Puechberty." } }
                    a.brand-outil href="/" { "/ Régates" }
                    nav aria-label="Navigation principale" {
                        a href="/#chiffres" { "Chiffres" }
                        a href="/#palmares" { "Palmarès" }
                        a href="/#regates" { "Toutes les régates" }
                        a href="/#partenaires" { "Partenaires" }
                    }
                    (crate::pages::mes_sites::bouton())
                }
                main.page-stack #contenu { (contenu) }
                (crate::pages::mes_sites::mes_sites(SITE))
                footer.website-footer {
                    span { "© 2026 Arthur Puechberty" }
                    span { "Résultats officiels collectés chaque semaine depuis la FFVoile · météo Open-Meteo · cartes © OpenStreetMap" }
                    span.liens-legaux { a href="/mentions-legales" { "Mentions légales" } " · " a href="/confidentialite" { "Confidentialité" } }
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

/// Données structurées schema.org, échappées comme `json_script`.
pub fn jsonld(valeur: &serde_json::Value) -> Markup {
    let s = serde_json::to_string(valeur).expect("json").replace('<', "\\u003c");
    html! { script type="application/ld+json" { (PreEscaped(s)) } }
}

/// L'auteur des pages, pour les données structurées.
pub fn auteur() -> serde_json::Value {
    serde_json::json!({
        "@type": "Person",
        "name": "Arthur Puechberty",
        "url": "https://portfolio.arthurp.fr",
        "sameAs": ["https://github.com/arthur-pbty", "https://www.instagram.com/arthur.pbty", "https://links.arthurp.fr", "https://sailstats.arthurp.fr/p/1443697B"]
    })
}

/// JSON sûr à placer dans un `<script type="application/json">`.
pub fn json_script(id: &str, valeur: &serde_json::Value) -> Markup {
    let s = serde_json::to_string(valeur).expect("json").replace('<', "\\u003c");
    html! { script type="application/json" id=(id) { (PreEscaped(s)) } }
}
