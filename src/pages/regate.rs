//! Page d'une régate.

use crate::meteo::direction_texte_l;
use crate::model::{Entry, Source};
use crate::niveau::categorie;
use crate::pages::composants::*;
use crate::pages::graphiques::fleche;
use crate::stats::{nom_bateau_l, top_pourcent};
use crate::Langue;
use maud::{html, Markup};
use serde_json::json;

const FFV: &str = "https://regates.ffvoile.fr";

/// Explication des codes de manche.
pub fn code_manche(c: &str) -> Option<&'static str> {
    code_manche_l(c, Langue::Fr)
}

pub fn code_manche_l(c: &str, l: Langue) -> Option<&'static str> {
    let code = c.trim_matches(|x| x == '[' || x == ']').to_uppercase();
    if l == Langue::En {
        return Some(match code.as_str() {
            "DSQ" => "Disqualified",
            "DNF" => "Did not finish",
            "DNC" => "Did not come to the starting area",
            "DNS" => "Did not start",
            "OCS" => "On the course side at the start",
            "BFD" => "Disqualified (black flag)",
            "UFD" => "Disqualified (U flag)",
            "RET" => "Retired",
            "NSC" => "Did not sail the course",
            "DNE" => "Non-excludable disqualification",
            "RDG" => "Redress given",
            "DPI" => "Discretionary penalty",
            "SCP" => "Scoring penalty",
            "ZFP" => "20% penalty",
            _ => return None,
        });
    }
    Some(match code.as_str() {
        "DSQ" => "Disqualifié",
        "DNF" => "N'a pas fini",
        "DNC" => "N'a pas couru",
        "DNS" => "N'a pas pris le départ",
        "OCS" => "Départ anticipé",
        "BFD" => "Disqualifié (pavillon noir)",
        "UFD" => "Disqualifié (pavillon U)",
        "RET" => "Abandon",
        "NSC" => "N'a pas effectué le parcours",
        "DNE" => "Disqualification non retirable",
        "RDG" => "Réparation accordée",
        "DPI" => "Pénalité discrétionnaire",
        "SCP" => "Pénalité de score",
        "ZFP" => "Pénalité 20 %",
        _ => return None,
    })
}

fn manche(m: &str, l: Langue) -> Markup {
    let retiree = m.starts_with('[') || m.starts_with('(');
    let brut = m.trim_matches(|x| x == '[' || x == ']' || x == '(' || x == ')');
    html! {
        @if let Some(t) = code_manche_l(brut, l) {
            abbr.manche.code.retiree[retiree] title=(t) { (brut) }
        } @else {
            span.manche.retiree[retiree].premier[brut == "1"] { (brut) }
        }
    }
}

pub fn page(e: &Entry, chemin: &str, autre: &str, precedentes: &[(&Entry, String)], l: Langue) -> String {
    let cat = categorie(e);
    let detail = e.detail.as_ref();
    let comp = e.competition.as_ref();
    let titre = format!("{} {} — Arthur Puechberty", e.nom, e.annee);
    let description = format!("{}{} {}, {}. {}.", e.nom, l.t(" :", ":"), place_l(e, l), dates_l(e.debut, e.fin, l), cat.libelle_l(l));
    let contenu = html! {
        article.regate.sheet.fond-papier {
            div.section-top { a.kicker.retour href=(l.t("/#regates", "/en/#regates")) { (l.t("← Toutes les régates", "← All regattas")) } span.index-mark { "A/P — " (e.annee) } }
            header.regate-tete {
                p.surtitre { span.niveau.(cat.cle()) { (cat.libelle_l(l)) } " · " (dates_l(e.debut, e.fin, l)) }
                h1 { (e.nom) }
                @if let Some(n) = &e.niveau_nom { p.discret { (n) @if !e.grade.is_empty() { (l.t(" · grade FFV ", " · FFV grade ")) (e.grade) } } }
            }
            section.resultat {
                div.gros {
                    span.place { (place_l(e, l)) }
                    @if let Some(p) = top_pourcent(e) { span.top { "Top " (p) (l.t(" %", "%")) } }
                }
                dl.faits {
                    div { dt { (l.t("Bateau", "Boat")) } dd { (nom_bateau_l(&e.bateau, l)) } }
                    @if let Some(n) = detail.and_then(|d| d.nom_bateau.as_ref()) { div { dt { (l.t("Nom du bateau", "Boat name")) } dd { (n) } } }
                    @if let Some(r) = detail.and_then(|d| d.role.as_ref()) { div { dt { (l.t("Rôle à bord", "Role on board")) } dd { (role_l(r, l)) } } }
                    @if let Some(v) = &e.no_voile { div { dt { (l.t("N° de voile", "Sail number")) } dd { (v) } } }
                    @if let Some(p) = &e.points { div { dt { "Points" } dd { (p) } } }
                    @if let Some(f) = detail.and_then(|d| d.format.as_ref()) { div { dt { "Format" } dd { (f) } } }
                }
            }
            @if let Some(d) = detail.filter(|d| !d.manches.is_empty()) {
                section.bloc {
                    h2 { (l.t("Les manches", "The races")) }
                    p.discret { (d.manches.len()) (l.t(" courses. Chaque nombre est la place d'arrivée de la course ; le total le plus bas gagne.", " races. Each number is the finishing position in that race; the lowest total wins.")) }
                    div.manches { @for m in &d.manches { (manche(m, l)) } }
                }
            }
            div.deux {
                @if let Some(x) = &e.lieu {
                    section.bloc {
                        h2 { (l.t("Le lieu", "The venue")) }
                        p { (x.libelle) @if let Some(v) = comp.and_then(|c| c.club_ville.as_ref()) { " · " (v) } }
                        div #carte .carte data-lat=(x.lat) data-lon=(x.lon) data-titre=(e.nom) {}
                    }
                }
                @if let Some(jours) = &e.meteo {
                    section.bloc {
                        h2 { (l.t("La météo", "The weather")) }
                        p.discret { (l.t("Conditions entre 10 h et 18 h, reconstituées par Open-Meteo (vent en nœuds).", "Conditions between 10 am and 6 pm, reconstructed by Open-Meteo (wind in knots).")) }
                        ul.meteo {
                            @for j in jours {
                                li {
                                    span.jour { (j.date.format("%d/%m")) }
                                    (fleche(j.direction_deg))
                                    span { b { (format!("{:.0}", j.vent_moyen_kn)) (l.t(" nœuds", " knots")) } (l.t(" de ", " from ")) (direction_texte_l(j.direction_deg, l)) }
                                    span.discret { (l.t("rafales ", "gusts ")) (format!("{:.0}", j.rafale_max_kn)) }
                                    span.discret { (format!("{:.0}", j.temp_c)) " °C" }
                                    @if let Some(v) = j.vagues_m { span.discret { (l.t("vagues ", "waves ")) (match l { Langue::Fr => format!("{:.1}", v).replace('.', ","), Langue::En => format!("{:.1}", v) }) " m" } }
                                }
                            }
                        }
                    }
                }
            }
            section.bloc.liens {
                h2 { (l.t("Pour aller plus loin", "Find out more")) }
                ul {
                    @if let (Some(code), Some(nom)) = (&e.club_code, &e.club_nom) {
                        li { (l.t("Club organisateur : ", "Organising club: ")) a href={ (FFV) "/clubs/" (code) "/" } { (nom) } }
                    }
                    @if let Some(id) = e.competition_id { li { a href={ (FFV) "/competitions/" (id) "/" } { (l.t("La compétition sur le site de la FFVoile", "The event on the FFVoile website")) } } }
                    @if let Some(id) = e.epreuve_id { li { a href={ (FFV) "/epreuves/" (id) "/resultats/" } { (l.t("Le classement officiel complet", "The full official results")) } } }
                    @if let Some(s) = comp.and_then(|c| c.site.as_deref()).and_then(crate::ffv::lien_organisateur) { li { a href=(s) rel="noopener" { (l.t("Site de la régate", "Regatta website")) } } }
                    @if let Some(s) = comp.and_then(|c| c.avis_de_course.as_deref()).and_then(crate::ffv::lien_organisateur) { li { a href=(s) rel="noopener" { (l.t("Avis de course", "Notice of race")) } } }
                    @if let Source::Manuelle { lien: Some(x) } = &e.source { li { a href=(x) rel="noopener" { (l.t("Résultats officiels", "Official results")) } } }
                }
                @if !precedentes.is_empty() {
                    h3 { (l.t("Participations précédentes", "Previous editions")) }
                    div.liste { @for (p, href) in precedentes { (ligne(p, href, l)) } }
                }
                p.source { (l.t("Source : ", "Source: ")) (source(e, l)) }
            }
            @if let Some(x) = &e.lieu {
                (json_script("lieux", &json!([{ "lat": x.lat, "lon": x.lon, "titre": e.nom }])))
            }
            div.page-meta { span { (l.t("Régates / ", "Regattas / ")) (e.nom) } span { (e.annee) } }
        }
    };
    let mut evenement = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "SportsEvent",
        "name": e.nom,
        "url": format!("{}{chemin}", super::composants::SITE),
        "description": description,
        "sport": l.t("Voile", "Sailing"),
        "startDate": e.debut.to_string(),
        "endDate": e.fin.to_string(),
        "eventStatus": "https://schema.org/EventScheduled",
        "eventAttendanceMode": "https://schema.org/OfflineEventAttendanceMode",
        "inLanguage": l.t("fr-FR", "en-GB"),
        "image": [format!("{}{}", super::composants::SITE, crate::assets::url(l.t("og/card.jpg", "og/card-en.jpg")))],
        "competitor": super::composants::auteur(l),
        "performer": super::composants::auteur(l),
    });
    if let Some(x) = &e.lieu {
        evenement["location"] = serde_json::json!({ "@type": "Place", "name": x.libelle, "geo": { "@type": "GeoCoordinates", "latitude": x.lat, "longitude": x.lon } });
        // Lieu trouvé à partir de la ville du club ; un lieu corrigé à la main peut en être loin.
        let ville = comp.and_then(|c| c.club_ville.as_deref()).filter(|_| x.source != "manuel");
        evenement["location"]["address"] = match ville {
            Some(v) => serde_json::json!({ "@type": "PostalAddress", "addressLocality": crate::lieu::titre(v), "addressCountry": "FR" }),
            None => serde_json::json!(x.libelle),
        };
    }
    if let Some(nom) = &e.club_nom {
        evenement["organizer"] = serde_json::json!({ "@type": "SportsOrganization", "name": nom });
        if let Some(code) = &e.club_code {
            evenement["organizer"]["url"] = serde_json::json!(format!("{FFV}/clubs/{code}/"));
        }
    }
    gabarit(Page { langue: l, autre, titre: &titre, description: &description, chemin, carte: e.lieu.is_some(), indexable: true, jsonld: Some(evenement) }, contenu)
}
