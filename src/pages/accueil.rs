//! Page d'accueil : qui je suis, chiffres, palmarès, progression, carte, toutes les régates, partenaires.

use crate::cache::Cache;
use crate::contenu::Contenu;
use crate::model::Entry;
use crate::niveau::{categorie, Categorie};
use crate::pages::composants::*;
use crate::pages::graphiques::progression;
use crate::stats::{chiffres, classes_pratiquees, meilleurs, nom_bateau_l, top_pourcent};
use crate::Langue;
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

fn repartition(v: &[(Categorie, usize)], l: Langue) -> Option<String> {
    let hauts: Vec<String> = v
        .iter()
        .filter(|(c, _)| matches!(c, Categorie::International | Categorie::ChampionnatDeFrance | Categorie::National))
        .map(|(c, n)| match l {
            Langue::Fr => format!("{n} en {}", c.libelle().to_lowercase().replace("france", "France")),
            Langue::En => format!("{n} {}", match c {
                Categorie::International => "international",
                Categorie::ChampionnatDeFrance => "at French championships",
                _ => "national",
            }),
        })
        .collect();
    (!hauts.is_empty()).then(|| format!("{} {}", l.t("dont", "including"), hauts.join(", ")))
}

pub fn page(cache: &Cache, contenu: &Contenu, entries: &[Entry], href: &dyn Fn(&Entry) -> String, l: Langue) -> String {
    let c = chiffres(entries);
    let p = &contenu.profil;
    let mut roles: Vec<String> = entries.iter().filter_map(|e| e.detail.as_ref()?.role.as_deref().map(|r| role_l(r, l).to_string())).collect::<BTreeSet<_>>().into_iter().collect();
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
            let x = e.lieu.as_ref()?;
            Some(json!({ "lat": x.lat, "lon": x.lon, "titre": format!("{} {}", e.nom, e.annee), "sous": place_l(e, l), "href": href(e) }))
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
    let premiere_annee = c.premiere_annee.map(|a| a.to_string()).unwrap_or_default();
    let phrase = match l {
        Langue::Fr => format!("{} régates depuis {premiere_annee} sur {} bateaux différents.", c.regates, classes.len()),
        Langue::En => format!("{} regattas since {premiere_annee} on {} different boats.", c.regates, classes.len()),
    };
    let description = match l {
        Langue::Fr => format!("Arthur Puechberty, régatier : {phrase} Tous les résultats officiels, avec le lieu et la météo de chaque régate."),
        Langue::En => format!("Arthur Puechberty, racing sailor: {phrase} Every official result, with the venue and weather of each regatta."),
    };

    let svg_progression = progression(&cache.classements, l);
    let total = 5 + usize::from(svg_progression.is_some()) + usize::from(!lieux.is_empty());
    let mut n = 1;
    let mut suivant = || { n += 1; n };
    let premiere = c.premiere_annee.map(|a| a.to_string()).unwrap_or_default();

    let couverture = html! {
        section.sheet.cover #qui aria-labelledby="titre-couverture" {
            div.cover-left {
                div.cover-issue { span { (l.t("Régates", "Regattas")) } span.slash {} span { (l.t("Régatier · ", "Racing sailor · ")) (p.club) } }
                div.cover-title {
                    h1 #titre-couverture { span { (l.t("Toutes mes", "All my")) } span { (l.t("régates.", "regattas.")) } }
                    span.turn { (l.t("depuis ", "since ")) (premiere) (l.t(", au fil de l'eau.", ", race after race.")) }
                }
                div.cover-desc {
                    span.star aria-hidden="true" { "✳" }
                    div {
                        p { b { (phrase) } (l.t(" Les résultats officiels de la FFVoile, avec le lieu et la météo de chaque course.", " Official results from the FFVoile (French Sailing Federation), with the venue and weather of each race.")) }
                        dl.faits {
                            div { dt { (l.t("Bateaux", "Boats")) } dd { (classes.iter().map(|b| b.replace(' ', "\u{a0}")).collect::<Vec<_>>().join(" · ")) } }
                            @if !roles.is_empty() { div { dt { (l.t("Rôles à bord", "Roles on board")) } dd { (roles.join(" · ")) } } }
                            div { dt { "Club" } dd { (p.club) " · " (p.ligue) } }
                        }
                        ul.reseaux { @for x in &p.liens { li { a href=(if x.url.ends_with("arthurp.fr") { l.site(&x.url) } else { x.url.clone() }) rel="noopener" { (if l == Langue::En && x.nom == "Me contacter" { "Contact me" } else { &x.nom }) } } } }
                    }
                }
            }
            div.cover-right {
                @if let Some(photo) = contenu.photo {
                    img.portrait src=(format!("/photo.jpg?v={}", crate::assets::empreinte(photo))) alt=(l.t(&p.photo_alt, "Arthur Puechberty trimming the sail of his boat")) width="480" height="640";
                } @else {
                    div.portrait.initiales aria-hidden="true" { (initiales) }
                }
                span.pastille aria-hidden="true" { (l.t("Voile", "Sailing")) br; "+" br; (premiere) }
            }
            div.page-meta { span { (p.nom) (l.t(" / toutes mes régates", " / all my regattas")) } span { (format!("01 — {total:02}")) } }
        }
    };

    let contenu_page = html! {
        (couverture)

        (feuille(l, "chiffres", "fond-menthe", l.t("Le bilan", "The summary"), suivant(), total, l.t("en chiffres", "in numbers"), html! {
            div.title-row { h2.heading { (l.t("En chiffres", "In numbers")) span.point { "." } } p { (l.t("Tout ce que disent ", "Everything ")) span.serif { (l.t("les résultats officiels.", "the official results say.")) } } }
            div.chiffres {
                (chiffre(c.regates.to_string(), l.t("régates", "regattas"), None))
                (chiffre(c.victoires.to_string(), l.t("victoires", "wins"), repartition(&c.victoires_par_categorie, l)))
                (chiffre(c.podiums.to_string(), "podiums", repartition(&c.podiums_par_categorie, l)))
                (chiffre(c.internationales.to_string(), l.t("compétitions internationales", "international events"), None))
                (chiffre(c.jours_sur_l_eau.to_string(), l.t("jours de course", "racing days"), None))
                (chiffre(milliers_l(c.concurrents as u64, l), l.t("bateaux affrontés", "boats raced against"), Some(l.t("total des adversaires sur toutes les régates", "total opponents across every regatta").into())))
            }
            p.lire { (l.t("Comment lire : « 1er sur 15 bateaux » veut dire que 14 équipages sont arrivés derrière. Le niveau va du club à l'international ; un championnat de France réunit les meilleurs du pays sur un bateau.", "How to read this: “1st out of 15 boats” means 14 crews finished behind. The level goes from club to international; a French championship brings together the best in the country on one type of boat.")) }
        }))

        (feuille(l, "palmares", "fond-papier", l.t("Les grands moments", "The big moments"), suivant(), total, l.t("meilleurs résultats", "best results"), html! {
            div.title-row { h2.heading { (l.t("Palmarès", "Highlights")) span.point { "." } } p { (l.t("Choisis automatiquement : ", "Picked automatically: ")) span.serif { (l.t("le niveau d'abord, puis la place.", "level first, then position.")) } } }
            div.palmares {
                @for e in meilleurs(entries, 6) {
                    a.carte-resultat.(categorie(e).cle()) href=(href(e)) {
                        span.niveau { (categorie(e).libelle_l(l)) }
                        b.place { (place_l(e, l)) }
                        span.nom { (e.nom) }
                        small { (e.annee) " · " (nom_bateau_l(&e.bateau, l)) @if let Some(x) = lieu_court(e) { " · " (x) } }
                        @if let Some(t) = top_pourcent(e) { span.top { "Top " (t) (l.t(" %", "%")) } }
                    }
                }
            }
        }))

        @if let Some(svg) = &svg_progression {
            (feuille(l, "progression", "fond-brume", l.t("Année après année", "Year after year"), suivant(), total, l.t("classement national", "national ranking"), html! {
                div.title-row { h2.heading { "Progression" span.point { "." } } p { (l.t("Classement individuel FFV de chaque année, ", "My individual FFV ranking each year, ")) span.serif { (l.t("tous bateaux confondus.", "all boats combined.")) } } }
                (svg)
                @if !meilleures_places.is_empty() {
                    h3 { (l.t("Meilleur classement par bateau", "Best ranking by boat")) }
                    ul.par-bateau {
                        @for (b, (pl, n, a)) in &meilleures_places {
                            li { b { (nom_bateau_l(b, l)) } " " (ordinal_l(*pl, l)) (l.t(" sur ", " out of ")) (milliers_l(*n as u64, l)) (l.t(" en ", " in ")) (a) }
                        }
                    }
                }
            }))
        }

        @if !lieux.is_empty() {
            (feuille(l, "carte-tout", "fond-papier", l.t("Les plans d'eau", "The venues"), suivant(), total, l.t("carte", "map"), html! {
                div.title-row { h2.heading { (l.t("Plans d'eau", "Venues")) span.point { "." } } p { (plans_deau.len()) (l.t(" lieux · ", " venues · ")) (milliers_l(c.km_aller_retour.round() as u64, l)) (l.t(" km parcourus pour courir ", " km travelled to race ")) span.serif { (l.t("(aller-retour depuis Cazaux, à vol d'oiseau).", "(round trips from Cazaux, as the crow flies).")) } } }
                div #carte .carte.grande {}
                (json_script("lieux", &json!(lieux)))
            }))
        }

        (feuille(l, "regates", "fond-papier", l.t("L'historique", "The history"), suivant(), total, l.t("toutes les régates", "all regattas"), html! {
            div.title-row { h2.heading { (l.t("Toutes les régates", "All regattas")) span.point { "." } } p { (l.t("Filtrez par année, bateau ", "Filter by year, boat ")) span.serif { (l.t("ou niveau de compétition.", "or level of competition.")) } } }
            form.filtres aria-label=(l.t("Filtrer les régates", "Filter the regattas")) hidden {
                label { (l.t("Année ", "Year ")) select name="annee" { option value="" { (l.t("Toutes", "All")) } @for a in &annees { option value=(a) { (a) } } } }
                label { (l.t("Bateau ", "Boat ")) select name="bateau" { option value="" { (l.t("Tous", "All")) } @for b in &bateaux_tries { option value=(b) { (nom_bateau_l(b, l)) } } } }
                label { (l.t("Niveau ", "Level ")) select name="categorie" { option value="" { (l.t("Tous", "All")) } @for k in Categorie::TOUTES { option value=(k.cle()) { (k.libelle_l(l)) } } } }
                output name="compte" {}
            }
            @for a in &annees {
                div.annee data-annee=(a) {
                    h3 { (a) }
                    div.liste { @for e in entries.iter().filter(|e| e.annee == *a) { (ligne(e, &href(e), l)) } }
                }
            }
        }))

        (feuille(l, "partenaires", "fond-jaune partenaires", l.t("Pour les partenaires", "For partners"), suivant(), total, l.t("partenaires", "partners"), html! {
            div.title-row { h2.heading { (l.t("Partenaires", "Partners")) span.point { "." } } p { (l.t("Mon engagement en chiffres, ", "My commitment in numbers, ")) span.serif { (l.t("mesuré sur les résultats officiels.", "measured on the official results.")) } } }
            div.chiffres {
                (chiffre(format!("{:.0}", c.regates as f64 / annees.len().max(1) as f64), l.t("régates par an en moyenne", "regattas a year on average"), None))
                (chiffre(regions.len().to_string(), l.t("régions où j'ai couru", "regions I have raced in"), Some(regions.iter().map(|r| titre(r)).collect::<Vec<_>>().join(", "))))
                (chiffre(c.internationales.to_string(), l.t("compétitions internationales", "international events"), None))
                (chiffre(classes.len().to_string(), l.t("bateaux différents", "different boats"), Some(classes.join(", "))))
            }
            table.par-annee {
                thead { tr { th { (l.t("Année", "Year")) } th { (l.t("Régates", "Regattas")) } th { (l.t("Jours de course", "Racing days")) } } }
                tbody { @for (a, n, j) in &par_annee { tr { td { (a) } td { (n) } td { (j) } } } }
            }
            p.actions {
                a.bouton href=(l.site("https://contact.arthurp.fr")) { (l.t("Me contacter", "Contact me")) }
                a.bouton.secondaire href=(l.t("https://portfolio.arthurp.fr/#partenariat", "https://portfolio.arthurp.fr/en/#partenariat")) { (l.t("Partenariats sur le portfolio", "Partnerships on my portfolio")) }
            }
        }))
    };
    let titre_page = l.t("Arthur Puechberty — toutes mes régates", "Arthur Puechberty — all my regattas");
    let jsonld = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "ProfilePage",
        "url": format!("{}{}", super::composants::SITE, l.t("/", "/en/")),
        "name": titre_page,
        "description": description,
        "inLanguage": l.t("fr-FR", "en-GB"),
        "mainEntity": super::composants::auteur(l),
    });
    gabarit(Page { langue: l, autre: l.t("/en/", "/"), titre: titre_page, description: &description, chemin: l.t("/", "/en/"), carte: !lieux.is_empty(), indexable: true, jsonld: Some(jsonld) }, contenu_page)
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
