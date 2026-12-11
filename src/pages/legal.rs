//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté à Régates).

use crate::pages::composants::{gabarit, Page};
use maud::{html, Markup};

fn page(titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    gabarit(
        Page { titre, description, chemin, carte: false, indexable: true, jsonld: None },
        html! {
            article.sheet.fond-papier.legal {
                div.section-top { a.kicker.retour href="/" { "← Retour à l'accueil" } span.kicker { "Informations du site" } }
                h1 { (h1) }
                (corps)
            }
        },
    )
}

pub fn mentions_legales() -> String {
    page(
        "Mentions légales — Régates d'Arthur Puechberty",
        "Mentions légales de regates.arthurp.fr : éditeur, hébergement, sources des données.",
        "/mentions-legales",
        "Mentions légales",
        html! {
            h2 { "Éditeur du site" }
            p { "Arthur Puechberty" br; "Ce site présente les résultats en régate d'Arthur Puechberty." br; "Contact : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
            h2 { "Hébergement et nom de domaine" }
            p { "Ce site est hébergé sur une infrastructure informatique personnelle (auto-hébergement), administrée par l'éditeur du site en France." }
            p { "Le nom de domaine " strong { "arthurp.fr" } " est enregistré auprès d'" strong { "OVHcloud" } " en qualité de bureau d'enregistrement. OVHcloud n'héberge pas les pages de ce site." }
            h2 { "Sources des données" }
            p { "Les résultats sont repris des classements officiels publiés par la " a href="https://regates.ffvoile.fr" { "Fédération Française de Voile" } " (FFVoile), complétés à la main pour quelques régates à l'étranger. Ce site n'est pas affilié à la FFVoile." }
            p { "Météo : " a href="https://open-meteo.com" { "Open-Meteo" } " (licence CC BY 4.0). Positions des plans d'eau : " a href="https://nominatim.openstreetmap.org" { "Nominatim" } " et la Base Adresse Nationale. Fonds de carte : © les contributeurs d'" a href="https://www.openstreetmap.org/copyright" { "OpenStreetMap" } " (licence ODbL)." }
            h2 { "Propriété intellectuelle" }
            p { "Les textes, photos et éléments graphiques propres à ce site sont réservés, sauf mention contraire. Les marques et logos des partenaires restent la propriété de leurs titulaires." }
            h2 { "Liens externes" }
            p { "Le site propose des liens vers la FFVoile, des organisateurs de régates, des partenaires, des réseaux sociaux et les autres sites d'arthurp.fr. Leur contenu et leurs pratiques de confidentialité relèvent de leurs éditeurs respectifs." }
        },
    )
}

pub fn confidentialite() -> String {
    page(
        "Confidentialité — Régates d'Arthur Puechberty",
        "Confidentialité sur regates.arthurp.fr : aucun cookie, aucune statistique, cartes OpenStreetMap.",
        "/confidentialite",
        "Confidentialité",
        html! {
            h2 { "Aucune collecte" }
            p { "Ce site ne dépose aucun cookie, ne contient aucun outil de statistiques ni de publicité, ne propose aucun formulaire et ne crée aucun compte. Les filtres de la liste des régates fonctionnent dans votre navigateur, sans rien enregistrer." }
            h2 { "Cartes" }
            p { "Les cartes affichent des tuiles chargées directement depuis les serveurs d'" a href="https://www.openstreetmap.org" { "OpenStreetMap" } ", qui reçoivent à cette occasion l'adresse IP du visiteur (voir la " a href="https://osmfoundation.org/wiki/Privacy_Policy" { "politique de confidentialité de la fondation OpenStreetMap" } ")." }
            h2 { "Météo et positions" }
            p { "La météo (Open-Meteo) et la position des plans d'eau (Nominatim, Base Adresse Nationale) sont récupérées par le serveur lors de la collecte hebdomadaire, puis gardées en cache. Votre navigateur ne contacte pas ces services et aucune donnée sur les visiteurs ne leur est transmise." }
            h2 { "Données affichées" }
            p { "Les résultats publiés ici sont ceux d'Arthur Puechberty, l'éditeur du site, tels que publiés par la FFVoile. Aucune date de naissance ni coordonnée n'est reprise. Les classements peuvent citer des noms de bateaux ; pour toute demande de correction ou de retrait, écrire à l'adresse ci-dessous." }
            h2 { "Journaux techniques" }
            p { "Comme tout serveur web, le reverse proxy peut conserver brièvement des journaux techniques (adresse IP, date, page demandée) pour assurer la sécurité et le bon fonctionnement du site. Ils ne sont ni revendus ni exploités à d'autres fins." }
            h2 { "Polices de caractères" }
            p { "Les polices sont servies depuis ce site : aucune requête n'est faite à Google Fonts ni à un autre service tiers." }
            h2 { "Liens externes" }
            p { "En suivant un lien vers la FFVoile, un réseau social ou un site externe, ce sont les règles de confidentialité de ce service qui s'appliquent." }
            h2 { "Contact" }
            p { "Pour toute question : " a href="https://contact.arthurp.fr" { "contact.arthurp.fr" } " ou " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
        },
    )
}
