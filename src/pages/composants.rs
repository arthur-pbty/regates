//! Briques communes : gabarit de page, dates et places (en français ou en anglais).

use crate::model::{Entry, Source};
use crate::niveau::categorie;
use crate::stats::{casse, nom_bateau_l};
use crate::Langue;
use chrono::{Datelike, NaiveDate};
use maud::{html, Markup, PreEscaped, DOCTYPE};

pub const SITE: &str = "https://regates.arthurp.fr";

const MOIS: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn mois(m: u32) -> &'static str {
    MOIS[(m as usize).saturating_sub(1) % 12]
}

/// « 14 – 16 mai 2026 », « 30 avril – 2 mai 2026 », « 6 septembre 2026 ».
pub fn dates(debut: NaiveDate, fin: NaiveDate) -> String {
    dates_l(debut, fin, Langue::Fr)
}

/// En anglais : « 14–16 May 2026 », « 30 April – 2 May 2026 ».
pub fn dates_l(debut: NaiveDate, fin: NaiveDate, l: Langue) -> String {
    if l == Langue::En {
        let m = |x: u32| MONTHS[(x as usize).saturating_sub(1) % 12];
        return if debut == fin {
            format!("{} {} {}", debut.day(), m(debut.month()), debut.year())
        } else if debut.month() == fin.month() && debut.year() == fin.year() {
            format!("{}–{} {} {}", debut.day(), fin.day(), m(fin.month()), fin.year())
        } else if debut.year() == fin.year() {
            format!("{} {} – {} {} {}", debut.day(), m(debut.month()), fin.day(), m(fin.month()), fin.year())
        } else {
            format!("{} {} {} – {} {} {}", debut.day(), m(debut.month()), debut.year(), fin.day(), m(fin.month()), fin.year())
        };
    }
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
    ordinal_l(n, Langue::Fr)
}

/// « 1er », « 2e » ; en anglais « 1st », « 2nd », « 3rd », « 11th ».
pub fn ordinal_l(n: u32, l: Langue) -> String {
    match l {
        Langue::Fr => if n == 1 { "1er".into() } else { format!("{}e", milliers(n as u64)) },
        Langue::En => {
            let suffixe = match (n % 10, n % 100) {
                (_, 11..=13) => "th",
                (1, _) => "st",
                (2, _) => "nd",
                (3, _) => "rd",
                _ => "th",
            };
            format!("{}{suffixe}", milliers_l(n as u64, l))
        }
    }
}

/// Nombre avec espaces fines comme séparateur de milliers.
pub fn milliers(n: u64) -> String {
    milliers_l(n, Langue::Fr)
}

/// Séparateur de milliers : espace fine en français, virgule en anglais.
pub fn milliers_l(n: u64, l: Langue) -> String {
    let sep = l.t("\u{202f}", ",");
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push_str(sep);
        }
        out.push(c);
    }
    out
}

/// « 1er sur 15 bateaux », ou « Classé » quand la place n'est pas exploitable.
pub fn place(e: &Entry) -> String {
    place_l(e, Langue::Fr)
}

pub fn place_l(e: &Entry, l: Langue) -> String {
    match (e.place, e.nb_classes, l) {
        (Some(p), Some(n), Langue::Fr) if p >= 1 && n >= 1 => format!("{} sur {} bateau{}", ordinal(p), milliers(n as u64), if n > 1 { "x" } else { "" }),
        (Some(p), Some(n), Langue::En) if p >= 1 && n >= 1 => format!("{} out of {} boat{}", ordinal_l(p, l), milliers_l(n as u64, l), if n > 1 { "s" } else { "" }),
        (Some(p), _, _) if p >= 1 => ordinal_l(p, l),
        _ => l.t("Classé", "Ranked").into(),
    }
}

pub fn role(r: &str) -> &str {
    role_l(r, Langue::Fr)
}

pub fn role_l(r: &str, l: Langue) -> &str {
    match (r, l) {
        ("Equipier", Langue::Fr) => "Équipier",
        ("Equipiere", Langue::Fr) => "Équipière",
        ("Equipier" | "Equipiere" | "Équipier" | "Équipière", Langue::En) => "Crew",
        ("Barreur" | "Barreuse", Langue::En) => "Helm",
        ("Skipper", _) => "Skipper",
        (other, _) => other,
    }
}

pub fn lieu_court(e: &Entry) -> Option<String> {
    e.lieu.as_ref().map(|l| casse(&l.libelle)).filter(|s| !s.is_empty())
}

pub fn source(e: &Entry, l: Langue) -> &'static str {
    match e.source {
        Source::Ffv => "FFVoile",
        Source::Manuelle { .. } => l.t("saisie manuelle", "entered manually"),
    }
}

/// Une ligne de résultat compacte (listes, meilleurs résultats).
pub fn ligne(e: &Entry, href: &str, l: Langue) -> Markup {
    let cat = categorie(e);
    html! {
        a.ligne href=(href) data-annee=(e.annee) data-bateau=(e.bateau) data-categorie=(cat.cle()) {
            span.ligne-place { (match (e.place, e.nb_classes) { (Some(p), Some(_)) if p >= 1 => ordinal_l(p, l), _ => "—".into() }) }
            span.ligne-corps {
                b { (e.nom) }
                small { (dates_l(e.debut, e.fin, l)) " · " (nom_bateau_l(&e.bateau, l)) @if let Some(x) = lieu_court(e) { " · " (x) } }
            }
            span.ligne-niveau.(cat.cle()) { (cat.libelle_l(l)) }
            span.ligne-sur { @if let Some(n) = e.nb_classes { "/ " (n) } }
        }
    }
}

pub struct Page<'a> {
    pub langue: Langue,
    /// Chemin de la même page dans l'autre langue (pour hreflang et le bouton FR/EN).
    pub autre: &'a str,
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
pub fn feuille(l: Langue, id: &str, fond: &str, kicker: &str, numero: usize, total: usize, pied: &str, contenu: Markup) -> Markup {
    html! {
        section.sheet.(fond) id=(id) {
            div.section-top { span.kicker { (kicker) } span.index-mark { "A/P — " (format!("{numero:02}")) } }
            (contenu)
            div.page-meta { span { (l.t("Régates / ", "Regattas / ")) (pied) } span { (format!("{numero:02} — {total:02}")) } }
        }
    }
}

pub fn gabarit(p: Page, contenu: Markup) -> String {
    let l = p.langue;
    let accueil = l.t("/", "/en/");
    let (fr, en) = match l { Langue::Fr => (p.chemin, p.autre), Langue::En => (p.autre, p.chemin) };
    let doc = html! {
        (DOCTYPE)
        html lang=(l.code()) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                script defer src="/_a/v.js" data-website-id="6bec703e-1a40-403b-b69f-9caae213ad2f" data-domains="regates.arthurp.fr" {}
                title { (p.titre) }
                meta name="description" content=(p.description);
                @if p.indexable {
                    link rel="canonical" href={ (SITE) (p.chemin) };
                    link rel="alternate" hreflang="fr" href={ (SITE) (fr) };
                    link rel="alternate" hreflang="en" href={ (SITE) (en) };
                    link rel="alternate" hreflang="x-default" href={ (SITE) (fr) };
                    meta property="og:url" content={ (SITE) (p.chemin) };
                } @else {
                    meta name="robots" content="noindex";
                }
                link rel="icon" href="/favicon.ico" sizes="any";
                meta property="og:title" content=(p.titre);
                meta property="og:description" content=(p.description);
                meta property="og:type" content="website";
                meta property="og:locale" content=(l.t("fr_FR", "en_GB"));
                meta property="og:locale:alternate" content=(l.t("en_GB", "fr_FR"));
                meta property="og:site_name" content=(l.t("Régates d'Arthur Puechberty", "Arthur Puechberty's regattas"));
                meta property="og:image" content={ (SITE) (crate::assets::url(l.t("og/card.jpg", "og/card-en.jpg"))) };
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content=(l.t("Arthur Puechberty, toutes mes régates depuis 2018", "Arthur Puechberty, all my regattas since 2018"));
                meta name="twitter:card" content="summary_large_image";
                @if let Some(j) = &p.jsonld { (jsonld(j)) }
                meta name="theme-color" content="#f8f7f2";
                link rel="preload" href=(crate::assets::url("fonts/dm-sans.woff2")) as="font" type="font/woff2" crossorigin;
                link rel="stylesheet" href=(crate::assets::url("css/site.css"));
                @if p.carte { link rel="stylesheet" href=(crate::assets::url("vendor/leaflet/leaflet.css")); }
            }
            body {
                a.skip-link href="#contenu" { (l.t("Aller au contenu principal", "Skip to main content")) }
                header.topbar {
                    a.brand href=(l.site("https://portfolio.arthurp.fr")) { "Arthur " b { "Puechberty." } }
                    a.brand-outil href=(accueil) { (l.t("/ Régates", "/ Regattas")) }
                    nav aria-label=(l.t("Navigation principale", "Main navigation")) {
                        a href={ (accueil) "#chiffres" } { (l.t("Chiffres", "Numbers")) }
                        a href={ (accueil) "#palmares" } { (l.t("Palmarès", "Highlights")) }
                        a href={ (accueil) "#regates" } { (l.t("Toutes les régates", "All regattas")) }
                        a href={ (accueil) "#partenaires" } { (l.t("Partenaires", "Partners")) }
                    }
                    div.topbar-actions {
                        @match l {
                            Langue::Fr => a.lang-switch href=(en) hreflang="en" lang="en" title="Read this page in English" { "EN" },
                            Langue::En => a.lang-switch href=(fr) hreflang="fr" lang="fr" title="Lire cette page en français" { "FR" },
                        }
                        (crate::pages::mes_sites::bouton(l))
                    }
                }
                main.page-stack #contenu { (contenu) }
                (crate::pages::mes_sites::mes_sites(SITE, l))
                footer.website-footer {
                    span { "© 2026 Arthur Puechberty" }
                    span { (l.t("Résultats officiels collectés chaque semaine depuis la FFVoile · météo Open-Meteo · cartes © OpenStreetMap", "Official results collected every week from the FFVoile · weather by Open-Meteo · maps © OpenStreetMap")) }
                    span.liens-legaux { a href=(l.t("/mentions-legales", "/en/legal-notice")) { (l.t("Mentions légales", "Legal notice")) } " · " a href=(l.t("/confidentialite", "/en/privacy")) { (l.t("Confidentialité", "Privacy")) } }
                }
                @match l {
                    Langue::Fr => aside.lang-hint data-lang-hint="en" hidden lang="en" { p { "This page is also available in English." } a href=(en) hreflang="en" { "Read in English" } button type="button" aria-label="Close" { "×" } },
                    Langue::En => aside.lang-hint data-lang-hint="fr" hidden lang="fr" { p { "Cette page existe aussi en français." } a href=(fr) hreflang="fr" { "Lire en français" } button type="button" aria-label="Fermer" { "×" } },
                }
                @if p.carte {
                    script src=(crate::assets::url("vendor/leaflet/leaflet.js")) {}
                    script src=(crate::assets::url("js/cartes.js")) {}
                }
                script src=(crate::assets::url("js/filtres.js")) {}
            }
        }
    };
    crate::langue::insecables(&doc.into_string())
}

/// Données structurées schema.org, échappées comme `json_script`.
pub fn jsonld(valeur: &serde_json::Value) -> Markup {
    let s = serde_json::to_string(valeur).expect("json").replace('<', "\\u003c");
    html! { script type="application/ld+json" { (PreEscaped(s)) } }
}

/// L'auteur des pages, pour les données structurées.
pub fn auteur(l: Langue) -> serde_json::Value {
    serde_json::json!({
        "@type": "Person",
        "name": "Arthur Puechberty",
        "url": l.site("https://portfolio.arthurp.fr"),
        "sameAs": ["https://github.com/arthur-pbty", "https://www.instagram.com/arthur.pbty", "https://links.arthurp.fr", "https://sailstats.arthurp.fr/p/1443697B"]
    })
}

/// JSON sûr à placer dans un `<script type="application/json">`.
pub fn json_script(id: &str, valeur: &serde_json::Value) -> Markup {
    let s = serde_json::to_string(valeur).expect("json").replace('<', "\\u003c");
    html! { script type="application/json" id=(id) { (PreEscaped(s)) } }
}
