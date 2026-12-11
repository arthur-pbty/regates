//! Construction de toutes les pages à partir du cache et du contenu manuel.

use crate::cache::Cache;
use crate::contenu::Contenu;
use crate::model::Entry;
use crate::pages::{accueil, composants, regate};
use crate::stats::participations_precedentes;
use maud::html;
use std::collections::HashMap;

pub struct Site {
    pub accueil: String,
    pub regates: HashMap<String, String>,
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
    let mut regates = HashMap::new();
    for (i, e) in entries.iter().enumerate() {
        let prec: Vec<(&Entry, String)> = participations_precedentes(e, &entries, &contenu.alias).into_iter().map(|p| (p, href(p))).collect();
        regates.insert(s[i].clone(), regate::page(e, &format!("/regates/{}/", s[i]), &prec));
    }
    let mut sitemap = String::from(r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#);
    // lastmod : dernière collecte pour l'accueil, fin de la régate (résultats définitifs) pour chaque page.
    match cache.derniere_collecte {
        Some(d) => sitemap += &format!("<url><loc>{}/</loc><lastmod>{}</lastmod></url>", composants::SITE, d.date_naive()),
        None => sitemap += &format!("<url><loc>{}/</loc></url>", composants::SITE),
    }
    for (i, k) in s.iter().enumerate() {
        sitemap += &format!("<url><loc>{}/regates/{k}/</loc><lastmod>{}</lastmod></url>", composants::SITE, entries[i].fin);
    }
    sitemap += "</urlset>";
    Site { accueil: accueil::page(cache, contenu, &entries, &href), regates, sitemap, photo: contenu.photo }
}

fn simple(titre: &str, texte: &str) -> String {
    composants::gabarit(
        composants::Page { titre, description: texte, chemin: "/", carte: false, indexable: false, jsonld: None },
        html! { section.sheet.fond-papier.message { h1 { (titre) } p { (texte) } p { a href="/" { "Retour à l'accueil" } } } },
    )
}

pub fn page_collecte() -> String {
    simple("Collecte en cours", "Les résultats sont en train d'être récupérés auprès de la FFVoile. Revenez dans quelques minutes.")
}

impl Site {
    /// Adresses complètes des pages qui ont changé (ou sont nouvelles) par rapport à `ancien`.
    pub fn pages_modifiees(&self, ancien: Option<&Site>) -> Vec<String> {
        let mut urls = Vec::new();
        if ancien.is_none_or(|a| a.accueil != self.accueil) {
            urls.push(format!("{}/", composants::SITE));
        }
        let mut slugs: Vec<&String> = self.regates.keys().collect();
        slugs.sort();
        for k in slugs {
            if ancien.and_then(|a| a.regates.get(k)) != self.regates.get(k) {
                urls.push(format!("{}/regates/{k}/", composants::SITE));
            }
        }
        urls
    }
}

pub fn page_404() -> String {
    simple("Page introuvable", "Cette régate n'existe pas, ou son adresse a changé.")
}
