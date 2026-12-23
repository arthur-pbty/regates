//! Mentions légales et confidentialité (texte commun aux sites d'arthurp.fr, adapté à Régates).

use crate::pages::composants::{gabarit, Page};
use crate::Langue;
use maud::{html, Markup};

fn page(l: Langue, autre: &str, titre: &str, description: &str, chemin: &str, h1: &str, corps: Markup) -> String {
    gabarit(
        Page { langue: l, autre, titre, description, chemin, carte: false, indexable: true, jsonld: None },
        html! {
            article.sheet.fond-papier.legal {
                div.section-top { a.kicker.retour href=(l.t("/", "/en/")) { (l.t("← Retour à l'accueil", "← Back to home")) } span.kicker { (l.t("Informations du site", "About this site")) } }
                h1 { (h1) }
                (corps)
            }
        },
    )
}

pub fn mentions_legales() -> String {
    page(
        Langue::Fr,
        "/en/legal-notice",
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
        Langue::Fr,
        "/en/privacy",
        "Confidentialité — Régates d'Arthur Puechberty",
        "Confidentialité sur regates.arthurp.fr : aucun cookie, mesure d'audience anonyme, cartes OpenStreetMap.",
        "/confidentialite",
        "Confidentialité",
        html! {
            h2 { "Cookies et publicité" }
            p { "Ce site ne dépose aucun cookie, ne contient aucune publicité, ne propose aucun formulaire et ne crée aucun compte. Les filtres de la liste des régates fonctionnent dans votre navigateur, sans rien enregistrer." }
            h2 { "Mesure d'audience" }
            p { "Les visites sont comptées avec Audience, un outil maison hébergé sur mon propre serveur : sans cookie, sans publicité ni revente, et sans enregistrer votre adresse IP. Elle sert seulement, en mémoire, à déduire le pays, à écarter les robots et les abus, et à reconnaître un même visiteur au cours de la journée ; le lendemain, plus rien ne permet de faire le lien. Les statistiques sont anonymes : page vue, date et heure, pays, langue, navigateur, système, type d'appareil, taille d'écran et site ou campagne d'origine, ainsi que les clics sur les liens (seulement le domaine visé), les téléchargements (seulement le nom du fichier) et les envois de formulaire (sans leur contenu). Elles sont effacées après 25 mois. Si votre navigateur demande à ne pas être suivi, rien n'est compté." }
            h2 { "Cartes" }
            p { "Les cartes affichent des tuiles chargées directement depuis les serveurs d'" a href="https://www.openstreetmap.org" { "OpenStreetMap" } ", qui reçoivent à cette occasion l'adresse IP du visiteur (voir la " a href="https://osmfoundation.org/wiki/Privacy_Policy" { "politique de confidentialité de la fondation OpenStreetMap" } ")." }
            h2 { "Météo et positions" }
            p { "La météo (Open-Meteo) et la position des plans d'eau (Nominatim, Base Adresse Nationale) sont récupérées par le serveur lors de la collecte hebdomadaire, puis gardées en cache. Votre navigateur ne contacte pas ces services et aucune donnée sur les visiteurs ne leur est transmise." }
            h2 { "Choix de langue" }
            p { "Si vous fermez le bandeau qui propose la version anglaise, ce choix est enregistré dans votre navigateur (stockage local) pour ne plus l'afficher. Il n'est jamais envoyé au serveur." }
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

pub fn legal_notice() -> String {
    page(
        Langue::En,
        "/mentions-legales",
        "Legal notice — Arthur Puechberty's regattas",
        "Legal notice for regates.arthurp.fr: publisher, hosting, data sources.",
        "/en/legal-notice",
        "Legal notice",
        html! {
            h2 { "Publisher" }
            p { "Arthur Puechberty" br; "This site presents Arthur Puechberty's racing results." br; "Contact: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } }
            h2 { "Hosting and domain name" }
            p { "This site is hosted on a personal computing infrastructure (self-hosted), run by the publisher in France." }
            p { "The domain name " strong { "arthurp.fr" } " is registered with " strong { "OVHcloud" } " as registrar. OVHcloud does not host the pages of this site." }
            h2 { "Data sources" }
            p { "Results are taken from the official rankings published by the " a href="https://regates.ffvoile.fr" { "French Sailing Federation" } " (FFVoile), completed by hand for a few regattas abroad. This site is not affiliated with the FFVoile." }
            p { "Weather: " a href="https://open-meteo.com" { "Open-Meteo" } " (CC BY 4.0 licence). Venue positions: " a href="https://nominatim.openstreetmap.org" { "Nominatim" } " and the Base Adresse Nationale. Map tiles: © " a href="https://www.openstreetmap.org/copyright" { "OpenStreetMap" } " contributors (ODbL licence)." }
            h2 { "Intellectual property" }
            p { "The text, photos and graphics specific to this site are reserved unless stated otherwise. Partners' trademarks and logos remain the property of their owners." }
            h2 { "External links" }
            p { "The site links to the FFVoile, regatta organisers, partners, social networks and the other arthurp.fr sites. Their content and privacy practices are the responsibility of their respective publishers." }
        },
    )
}

pub fn privacy() -> String {
    page(
        Langue::En,
        "/confidentialite",
        "Privacy — Arthur Puechberty's regattas",
        "Privacy on regates.arthurp.fr: no cookies, anonymous audience measurement, OpenStreetMap maps.",
        "/en/privacy",
        "Privacy",
        html! {
            h2 { "Cookies and advertising" }
            p { "This site sets no cookies, has no advertising, offers no forms and creates no accounts. The filters on the regatta list run in your browser and save nothing." }
            h2 { "Audience measurement" }
            p { "Visits are counted with Audience, a home-made tool hosted on my own server: no cookies, no advertising or resale, and your IP address is not stored. It is only used, in memory, to work out the country, to filter out bots and abuse, and to recognise the same visitor within a day; the next day, nothing can link their visits any more. Statistics are anonymous: page viewed, date and time, country, language, browser, operating system, device type, screen size and referring site or campaign, plus clicks on links (only the destination domain), downloads (only the file name) and form submissions (without their content). They are deleted after 25 months. If your browser asks not to be tracked, nothing is counted." }
            h2 { "Maps" }
            p { "Maps show tiles loaded directly from the " a href="https://www.openstreetmap.org" { "OpenStreetMap" } " servers, which receive the visitor's IP address in the process (see the " a href="https://osmfoundation.org/wiki/Privacy_Policy" { "OpenStreetMap Foundation privacy policy" } ")." }
            h2 { "Weather and positions" }
            p { "The weather (Open-Meteo) and venue positions (Nominatim, Base Adresse Nationale) are fetched by the server during the weekly collection, then cached. Your browser does not contact these services and no data about visitors is sent to them." }
            h2 { "Language choice" }
            p { "If you close the banner that suggests the French version, this choice is saved in your browser (local storage) so that it is not shown again. It is never sent to the server." }
            h2 { "Data shown" }
            p { "The results published here are those of Arthur Puechberty, the publisher of this site, as published by the FFVoile. No date of birth or contact details are included. Rankings may mention boat names; for any correction or removal request, write to the address below." }
            h2 { "Technical logs" }
            p { "Like any web server, the reverse proxy may briefly keep technical logs (IP address, date, page requested) to keep the site secure and working. They are never sold or used for any other purpose." }
            h2 { "Fonts" }
            p { "Fonts are served from this site: no request is made to Google Fonts or any other third-party service." }
            h2 { "External links" }
            p { "When you follow a link to the FFVoile, a social network or another external site, that service's privacy rules apply." }
            h2 { "Contact" }
            p { "Any questions: " a href="https://contact.arthurp.fr/en/" { "contact.arthurp.fr" } " or " a href="mailto:contact@arthurp.fr" { "contact@arthurp.fr" } "." }
        },
    )
}
