//! Construction de toutes les pages à partir du cache et du contenu manuel.

use crate::cache::Cache;
use crate::contenu::Contenu;
use crate::model::Entry;
use crate::pages::{accueil, composants, regate};
use crate::stats::participations_precedentes;
use crate::Langue;
use maud::html;
use std::collections::HashMap;

pub struct Site {
    pub accueil: String,
    pub regates: HashMap<String, String>,
    /// Les mêmes pages en anglais (/en/ et /en/regates/<slug>/).
    pub accueil_en: String,
    pub regates_en: HashMap<String, String>,
    pub sitemap: String,
    pub photo: Option<&'static [u8]>,
}

fn sans_accent(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        c => c,
    }
}

/// `2026-gpen-cf-monotypes-habitables` (sans suffixe de doublon).
pub fn slug(e: &Entry) -> String {
    let nom: String = e.nom.to_lowercase().chars().map(sans_accent).map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' }).collect();
    format!("{}-{}", e.annee, nom.split_whitespace().collect::<Vec<_>>().join("-"))
}

/// Slugs uniques, dans un ordre stable (date puis épreuve).
fn slugs(entries: &[Entry]) -> Vec<String> {
    let mut ordre: Vec<usize> = (0..entries.len()).collect();
    ordre.sort_by(|&a, &b| entries[a].debut.cmp(&entries[b].debut).then(entries[a].epreuve_id.cmp(&entries[b].epreuve_id)).then(a.cmp(&b)));
    let mut vus: HashMap<String, usize> = HashMap::new();
    let mut res = vec![String::new(); entries.len()];
    for i in ordre {
        let base = slug(&entries[i]);
        let n = vus.entry(base.clone()).or_insert(0);
        *n += 1;
        res[i] = if *n == 1 { base } else { format!("{base}-{n}") };
    }
    res
}

pub fn construire(cache: &Cache, contenu: &Contenu) -> Site {
    let mut entries = cache.entries.clone();
    entries.sort_by(|a, b| b.debut.cmp(&a.debut).then(a.epreuve_id.cmp(&b.epreuve_id)));
    let s = slugs(&entries);
    let index: HashMap<*const Entry, usize> = entries.iter().enumerate().map(|(i, e)| (e as *const Entry, i)).collect();
    let href = |e: &Entry| format!("/regates/{}/", s[index[&(e as *const Entry)]]);
    let href_en = |e: &Entry| format!("/en/regates/{}/", s[index[&(e as *const Entry)]]);
    let mut regates = HashMap::new();
    let mut regates_en = HashMap::new();
    for (i, e) in entries.iter().enumerate() {
        let precedentes = participations_precedentes(e, &entries, &contenu.alias);
        let prec: Vec<(&Entry, String)> = precedentes.iter().map(|p| (*p, href(p))).collect();
        let prec_en: Vec<(&Entry, String)> = precedentes.iter().map(|p| (*p, href_en(p))).collect();
        let (fr, en) = (format!("/regates/{}/", s[i]), format!("/en/regates/{}/", s[i]));
        regates.insert(s[i].clone(), regate::page(e, &fr, &en, &prec, Langue::Fr));
        regates_en.insert(s[i].clone(), regate::page(e, &en, &fr, &prec_en, Langue::En));
    }
    let site = composants::SITE;
    let alternes = |fr: &str, en: &str| format!(r#"<xhtml:link rel="alternate" hreflang="fr" href="{site}{fr}"/><xhtml:link rel="alternate" hreflang="en" href="{site}{en}"/><xhtml:link rel="alternate" hreflang="x-default" href="{site}{fr}"/>"#);
    let mut sitemap = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">"#);
    // lastmod : dernière collecte pour l'accueil, fin de la régate (résultats définitifs) pour chaque page.
    let lastmod = cache.derniere_collecte.map(|d| format!("<lastmod>{}</lastmod>", d.date_naive())).unwrap_or_default();
    for chemin in ["/", "/en/"] {
        sitemap += &format!("<url><loc>{site}{chemin}</loc>{lastmod}{}</url>", alternes("/", "/en/"));
    }
    for (i, k) in s.iter().enumerate() {
        let (fr, en) = (format!("/regates/{k}/"), format!("/en/regates/{k}/"));
        for chemin in [&fr, &en] {
            sitemap += &format!("<url><loc>{site}{chemin}</loc><lastmod>{}</lastmod>{}</url>", entries[i].fin, alternes(&fr, &en));
        }
    }
    for (fr, en) in [("/mentions-legales", "/en/legal-notice"), ("/confidentialite", "/en/privacy")] {
        for chemin in [fr, en] {
            sitemap += &format!("<url><loc>{site}{chemin}</loc>{}</url>", alternes(fr, en));
        }
    }
    sitemap += "</urlset>";
    Site {
        accueil: accueil::page(cache, contenu, &entries, &href, Langue::Fr),
        accueil_en: accueil::page(cache, contenu, &entries, &href_en, Langue::En),
        regates,
        regates_en,
        sitemap,
        photo: contenu.photo,
    }
}

fn simple(l: Langue, titre: &str, texte: &str) -> String {
    composants::gabarit(
        composants::Page { langue: l, autre: l.t("/en/", "/"), titre, description: texte, chemin: l.t("/", "/en/"), carte: false, indexable: false, jsonld: None },
        html! { section.sheet.fond-papier.message { h1 { (titre) } p { (texte) } p { a href=(l.t("/", "/en/")) { (l.t("Retour à l'accueil", "Back to home")) } } } },
    )
}

pub fn page_collecte() -> String {
    page_collecte_l(Langue::Fr)
}

pub fn page_collecte_l(l: Langue) -> String {
    match l {
        Langue::Fr => simple(l, "Collecte en cours", "Les résultats sont en train d'être récupérés auprès de la FFVoile. Revenez dans quelques minutes."),
        Langue::En => simple(l, "Collecting results", "The results are being fetched from the FFVoile. Please come back in a few minutes."),
    }
}

impl Site {
    /// Adresses complètes des pages qui ont changé (ou sont nouvelles) par rapport à `ancien`.
    pub fn pages_modifiees(&self, ancien: Option<&Site>) -> Vec<String> {
        let mut urls = Vec::new();
        if ancien.is_none_or(|a| a.accueil != self.accueil) {
            urls.push(format!("{}/", composants::SITE));
            urls.push(format!("{}/en/", composants::SITE));
        }
        let mut slugs: Vec<&String> = self.regates.keys().collect();
        slugs.sort();
        for k in slugs {
            if ancien.and_then(|a| a.regates.get(k)) != self.regates.get(k) {
                urls.push(format!("{}/regates/{k}/", composants::SITE));
                urls.push(format!("{}/en/regates/{k}/", composants::SITE));
            }
        }
        urls
    }
}

pub fn page_404() -> String {
    page_404_l(Langue::Fr)
}

pub fn page_404_l(l: Langue) -> String {
    match l {
        Langue::Fr => simple(l, "Page introuvable", "Cette régate n'existe pas, ou son adresse a changé."),
        Langue::En => simple(l, "Page not found", "This regatta does not exist, or its address has changed."),
    }
}
