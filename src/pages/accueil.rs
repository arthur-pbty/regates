//! Page d'accueil : qui je suis, chiffres, palmarès, progression, carte, toutes les régates, partenaires.

use crate::cache::Cache;
use crate::contenu::Contenu;
use crate::model::Entry;
use crate::niveau::{categorie, Categorie};
use crate::pages::composants::*;
use crate::pages::graphiques::progression;
use crate::stats::{chiffres, classes_pratiquees, meilleurs, nom_bateau, top_pourcent};
use maud::{html, Markup};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn chiffre(valeur: String, libelle: &str, detail: Option<String>) -> Markup {
    html! {
        div.chiffre {
            b { (valeur) }
            span { (libelle) }
            @if let Some(d) = detail { small { (d) } }
        }
    }
}

fn repartition(v: &[(Categorie, usize)]) -> Option<String> {
    let hauts: Vec<String> = v
        .iter()
        .filter(|(c, _)| matches!(c, Categorie::International | Categorie::ChampionnatDeFrance | Categorie::National))
        .map(|(c, n)| format!("{n} en {}", c.libelle().to_lowercase().replace("france", "France")))
        .collect();
    (!hauts.is_empty()).then(|| format!("dont {}", hauts.join(", ")))
}

pub fn page(cache: &Cache, contenu: &Contenu, entries: &[Entry], href: &dyn Fn(&Entry) -> String) -> String {
    let c = chiffres(entries);
    let p = &contenu.profil;
    let mut roles: Vec<String> = entries.iter().filter_map(|e| e.detail.as_ref()?.role.as_deref().map(|r| role(r).to_string())).collect::<BTreeSet<_>>().into_iter().collect();
    roles.sort_by_key(|r| if r.starts_with("Skip") { 0 } else { 1 });
    let initiales: String = p.nom.split_whitespace().filter_map(|m| m.chars().next()).collect();
    let mut annees: Vec<i32> = entries.iter().map(|e| e.annee).collect::<BTreeSet<_>>().into_iter().collect();
    annees.reverse();
    let classes = classes_pratiquees(entries, &cache.classements);
    let bateaux_tries = {
        let mut b = c.bateaux.clone();
        b.sort();
        b
    };
    let lieux: Vec<serde_json::Value> = entries
        .iter()
        .filter_map(|e| {
            let l = e.lieu.as_ref()?;
            Some(json!({ "lat": l.lat, "lon": l.lon, "titre": format!("{} {}", e.nom, e.annee), "sous": place(e), "href": href(e) }))
        })
        .collect();
    let plans_deau: BTreeSet<String> = entries.iter().filter_map(lieu_court).collect();
    let regions: BTreeSet<String> = entries.iter().filter_map(|e| e.ligue_nom.clone()).collect();
    let mut meilleures_places: BTreeMap<String, (u32, u32, i32)> = BTreeMap::new();
    for cl in &cache.classements {
        for (b, pl, n) in &cl.par_bateau {
            let m = meilleures_places.entry(b.clone()).or_insert((*pl, *n, cl.annee));
            if *pl < m.0 {
                *m = (*pl, *n, cl.annee);
            }
        }
    }
    let par_annee: Vec<(i32, usize, usize)> = annees
        .iter()
        .map(|a| {
            let es: Vec<Entry> = entries.iter().filter(|e| e.annee == *a).cloned().collect();
            (*a, es.len(), chiffres(&es).jours_sur_l_eau)
        })
        .collect();
    let phrase = format!(
        "{} régates depuis {} sur {} bateaux différents.",
        c.regates,
        c.premiere_annee.map(|a| a.to_string()).unwrap_or_default(),
        classes.len()
    );
    let description = format!("Arthur Puechberty, régatier : {phrase} Tous les résultats officiels, avec le lieu et la météo de chaque régate.");

    let contenu_page = html! {
        section #qui .qui {
            div.qui-texte {
                p.surtitre { "Régatier · " (p.club) " · " (p.ligue) }
                h1 { (p.nom) span.point { "." } }
                p.phrase { (phrase) }
                dl.faits {
                    div { dt { "Bateaux" } dd { (classes.join(" · ")) } }
                    @if !roles.is_empty() { div { dt { "Rôles à bord" } dd { (roles.join(" · ")) } } }
                    div { dt { "Club" } dd { (p.club) } }
                }
                ul.reseaux { @for l in &p.liens { li { a href=(l.url) rel="noopener" { (l.nom) } } } }
            }
            @if let Some(photo) = contenu.photo {
                img.portrait src=(format!("/photo.jpg?v={}", crate::assets::empreinte(photo))) alt=(p.photo_alt) width="480" height="640";
            } @else {
                div.portrait.initiales aria-hidden="true" { (initiales) }
            }
        }

        section #chiffres .bloc {
            h2 { "En chiffres" }
            div.chiffres {
                (chiffre(c.regates.to_string(), "régates", None))
                (chiffre(c.victoires.to_string(), "victoires", repartition(&c.victoires_par_categorie)))
                (chiffre(c.podiums.to_string(), "podiums", repartition(&c.podiums_par_categorie)))
                (chiffre(c.internationales.to_string(), "compétitions internationales", None))
                (chiffre(c.jours_sur_l_eau.to_string(), "jours de course", None))
                (chiffre(milliers(c.concurrents as u64), "bateaux affrontés", Some("total des adversaires sur toutes les régates".into())))
            }
            p.lire { "Comment lire : « 1er sur 15 bateaux » veut dire que 14 équipages sont arrivés derrière. Le niveau va du club à l'international ; un championnat de France réunit les meilleurs du pays sur un bateau." }
        }

        section #palmares .bloc {
            h2 { "Meilleurs résultats" }
            p.discret { "Choisis automatiquement : le niveau de la compétition d'abord, puis la place." }
            div.palmares {
                @for e in meilleurs(entries, 6) {
                    a.carte-resultat.(categorie(e).cle()) href=(href(e)) {
                        span.niveau { (categorie(e).libelle()) }
                        b.place { (place(e)) }
                        span.nom { (e.nom) }
                        small { (e.annee) " · " (nom_bateau(&e.bateau)) @if let Some(l) = lieu_court(e) { " · " (l) } }
                        @if let Some(t) = top_pourcent(e) { span.top { "Top " (t) " %" } }
                    }
                }
            }
        }

        @if let Some(svg) = progression(&cache.classements) {
            section #progression .bloc {
                h2 { "Progression au classement national" }
                p.discret { "Classement individuel FFV de chaque année, tous bateaux confondus (le 1er est en haut)." }
                (svg)
                @if !meilleures_places.is_empty() {
                    h3 { "Meilleur classement par bateau" }
                    ul.par-bateau {
                        @for (b, (pl, n, a)) in &meilleures_places {
                            li { b { (nom_bateau(b)) } " " (ordinal(*pl)) " sur " (milliers(*n as u64)) " en " (a) }
                        }
                    }
                }
            }
        }

        @if !lieux.is_empty() {
            section #carte-tout .bloc {
                h2 { "Tous les plans d'eau" }
                p.discret { (plans_deau.len()) " lieux · " (milliers(c.km_aller_retour.round() as u64)) " km parcourus pour courir (aller-retour depuis Cazaux, à vol d'oiseau)." }
                div #carte .carte.grande {}
                (json_script("lieux", &json!(lieux)))
            }
        }

        section #regates .bloc {
            h2 { "Toutes les régates" }
            form.filtres aria-label="Filtrer les régates" hidden {
                label { "Année " select name="annee" { option value="" { "Toutes" } @for a in &annees { option value=(a) { (a) } } } }
                label { "Bateau " select name="bateau" { option value="" { "Tous" } @for b in &bateaux_tries { option value=(b) { (nom_bateau(b)) } } } }
                label { "Niveau " select name="categorie" { option value="" { "Tous" } @for k in Categorie::TOUTES { option value=(k.cle()) { (k.libelle()) } } } }
                output name="compte" {}
            }
            @for a in &annees {
                div.annee data-annee=(a) {
                    h3 { (a) }
                    div.liste { @for e in entries.iter().filter(|e| e.annee == *a) { (ligne(e, &href(e))) } }
                }
            }
        }

        section #partenaires .bloc.partenaires {
            h2 { "Pour les partenaires" }
            p { "Mon engagement en chiffres, mesuré sur les résultats officiels ci-dessus." }
            div.chiffres {
                (chiffre(format!("{:.0}", c.regates as f64 / annees.len().max(1) as f64), "régates par an en moyenne", None))
                (chiffre(regions.len().to_string(), "régions où j'ai couru", Some(regions.iter().map(|r| titre(r)).collect::<Vec<_>>().join(", "))))
                (chiffre(c.internationales.to_string(), "compétitions internationales", None))
                (chiffre(classes.len().to_string(), "bateaux différents", Some(classes.join(", "))))
            }
            table.par-annee {
                thead { tr { th { "Année" } th { "Régates" } th { "Jours de course" } } }
                tbody { @for (a, n, j) in &par_annee { tr { td { (a) } td { (n) } td { (j) } } } }
            }
            p.actions {
                a.bouton href="https://contact.arthurp.fr" { "Me contacter" }
                a.bouton.secondaire href="https://portfolio.arthurp.fr/#partenariats" { "Partenariats sur le portfolio" }
            }
        }
    };
    gabarit(Page { titre: "Arthur Puechberty — toutes mes régates", description: &description, chemin: "/", carte: !lieux.is_empty() }, contenu_page)
}

fn titre(s: &str) -> String {
    s.split(['-', ' '])
        .filter(|m| !m.is_empty())
        .map(|m| {
            let mut c = m.chars();
            c.next().map(|p| p.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
