//! Page d'une régate.

use crate::meteo::direction_texte;
use crate::model::{Entry, Source};
use crate::niveau::categorie;
use crate::pages::composants::*;
use crate::pages::graphiques::fleche;
use crate::stats::{nom_bateau, top_pourcent};
use maud::{html, Markup};
use serde_json::json;

const FFV: &str = "https://regates.ffvoile.fr";

/// Explication des codes de manche.
pub fn code_manche(c: &str) -> Option<&'static str> {
    Some(match c.trim_matches(|x| x == '[' || x == ']').to_uppercase().as_str() {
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

fn manche(m: &str) -> Markup {
    let retiree = m.starts_with('[') || m.starts_with('(');
    let brut = m.trim_matches(|x| x == '[' || x == ']' || x == '(' || x == ')');
    html! {
        @if let Some(t) = code_manche(brut) {
            abbr.manche.code.retiree[retiree] title=(t) { (brut) }
        } @else {
            span.manche.retiree[retiree].premier[brut == "1"] { (brut) }
        }
    }
}

pub fn page(e: &Entry, chemin: &str, precedentes: &[(&Entry, String)]) -> String {
    let cat = categorie(e);
    let detail = e.detail.as_ref();
    let comp = e.competition.as_ref();
    let titre = format!("{} {} — Arthur Puechberty", e.nom, e.annee);
    let description = format!("{} : {}, {}. {}.", e.nom, place(e), dates(e.debut, e.fin), cat.libelle());
    let contenu = html! {
        article.regate.sheet.fond-papier {
            div.section-top { a.kicker.retour href="/#regates" { "← Toutes les régates" } span.index-mark { "A/P — " (e.annee) } }
            header.regate-tete {
                p.surtitre { span.niveau.(cat.cle()) { (cat.libelle()) } " · " (dates(e.debut, e.fin)) }
                h1 { (e.nom) }
                @if let Some(n) = &e.niveau_nom { p.discret { (n) @if !e.grade.is_empty() { " · grade FFV " (e.grade) } } }
            }
            section.resultat {
                div.gros {
                    span.place { (place(e)) }
                    @if let Some(p) = top_pourcent(e) { span.top { "Top " (p) " %" } }
                }
                dl.faits {
                    div { dt { "Bateau" } dd { (nom_bateau(&e.bateau)) } }
                    @if let Some(n) = detail.and_then(|d| d.nom_bateau.as_ref()) { div { dt { "Nom du bateau" } dd { (n) } } }
                    @if let Some(r) = detail.and_then(|d| d.role.as_ref()) { div { dt { "Rôle à bord" } dd { (role(r)) } } }
                    @if let Some(v) = &e.no_voile { div { dt { "N° de voile" } dd { (v) } } }
                    @if let Some(p) = &e.points { div { dt { "Points" } dd { (p) } } }
                    @if let Some(f) = detail.and_then(|d| d.format.as_ref()) { div { dt { "Format" } dd { (f) } } }
                }
            }
            @if let Some(d) = detail.filter(|d| !d.manches.is_empty()) {
                section.bloc {
                    h2 { "Les manches" }
                    p.discret { (d.manches.len()) " courses. Chaque nombre est la place d'arrivée de la course ; le total le plus bas gagne." }
                    div.manches { @for m in &d.manches { (manche(m)) } }
                }
            }
            div.deux {
                @if let Some(l) = &e.lieu {
                    section.bloc {
                        h2 { "Le lieu" }
                        p { (l.libelle) @if let Some(v) = comp.and_then(|c| c.club_ville.as_ref()) { " · " (v) } }
                        div #carte .carte data-lat=(l.lat) data-lon=(l.lon) data-titre=(e.nom) {}
                    }
                }
                @if let Some(jours) = &e.meteo {
                    section.bloc {
                        h2 { "La météo" }
                        p.discret { "Conditions entre 10 h et 18 h, reconstituées par Open-Meteo (vent en nœuds)." }
                        ul.meteo {
                            @for j in jours {
                                li {
                                    span.jour { (j.date.format("%d/%m")) }
                                    (fleche(j.direction_deg))
                                    span { b { (format!("{:.0}", j.vent_moyen_kn)) " nœuds" } " de " (direction_texte(j.direction_deg)) }
                                    span.discret { "rafales " (format!("{:.0}", j.rafale_max_kn)) }
                                    span.discret { (format!("{:.0}", j.temp_c)) " °C" }
                                    @if let Some(v) = j.vagues_m { span.discret { "vagues " (format!("{:.1}", v).replace('.', ",")) " m" } }
                                }
                            }
                        }
                    }
                }
            }
            section.bloc.liens {
                h2 { "Pour aller plus loin" }
                ul {
                    @if let (Some(code), Some(nom)) = (&e.club_code, &e.club_nom) {
                        li { "Club organisateur : " a href={ (FFV) "/clubs/" (code) "/" } { (nom) } }
                    }
                    @if let Some(id) = e.competition_id { li { a href={ (FFV) "/competitions/" (id) "/" } { "La compétition sur le site de la FFVoile" } } }
                    @if let Some(id) = e.epreuve_id { li { a href={ (FFV) "/epreuves/" (id) "/resultats/" } { "Le classement officiel complet" } } }
                    @if let Some(s) = comp.and_then(|c| c.site.as_ref()) { li { a href=(s) rel="noopener" { "Site de la régate" } } }
                    @if let Some(s) = comp.and_then(|c| c.avis_de_course.as_ref()) { li { a href=(s) rel="noopener" { "Avis de course" } } }
                    @if let Source::Manuelle { lien: Some(l) } = &e.source { li { a href=(l) rel="noopener" { "Résultats officiels" } } }
                }
                @if !precedentes.is_empty() {
                    h3 { "Participations précédentes" }
                    div.liste { @for (p, href) in precedentes { (ligne(p, href)) } }
                }
                p.source { "Source : " (source(e)) }
            }
            @if let Some(l) = &e.lieu {
                (json_script("lieux", &json!([{ "lat": l.lat, "lon": l.lon, "titre": e.nom }])))
            }
            div.page-meta { span { "Régates / " (e.nom) } span { (e.annee) } }
        }
    };
    let mut evenement = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "SportsEvent",
        "name": e.nom,
        "url": format!("{}{chemin}", super::composants::SITE),
        "description": description,
        "sport": "Voile",
        "startDate": e.debut.to_string(),
        "endDate": e.fin.to_string(),
        "eventStatus": "https://schema.org/EventScheduled",
        "eventAttendanceMode": "https://schema.org/OfflineEventAttendanceMode",
        "inLanguage": "fr-FR",
        "competitor": super::composants::auteur(),
    });
    if let Some(l) = &e.lieu {
        evenement["location"] = serde_json::json!({ "@type": "Place", "name": l.libelle, "geo": { "@type": "GeoCoordinates", "latitude": l.lat, "longitude": l.lon } });
    }
    if let Some(nom) = &e.club_nom {
        evenement["organizer"] = serde_json::json!({ "@type": "SportsOrganization", "name": nom });
    }
    gabarit(Page { titre: &titre, description: &description, chemin, carte: e.lieu.is_some(), indexable: true, jsonld: Some(evenement) }, contenu)
}
