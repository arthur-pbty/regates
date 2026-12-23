use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use regates::cache::Cache;
use regates::contenu::{charger_manuelles, contenu};
use regates::ffv::*;
use regates::model::Lieu;
use regates::site::{construire, slug, Site};
use regates::{app, AppState};
use tower::ServiceExt;

fn fx(nom: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{nom}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

const MANUELLE: &str = "[[regate]]\nnom = \"Championnat du monde Open Skiff\"\ndebut = \"2023-07-20\"\nfin = \"2023-07-27\"\nlieu = \"Rimini, Italie\"\nlat = 44.06\nlon = 12.57\nbateau = \"Open Skiff\"\nplace = 9\nnb_classes = 120\ncategorie = \"international\"\n";

fn site() -> Site {
    let mut entries = parse_resultats(&fx("resultats_2026.json")).unwrap();
    let g = entries.iter_mut().find(|e| e.epreuve_id == Some(289686)).unwrap();
    g.competition = Some(parse_competition(&fx("competition_139390.json")).unwrap());
    g.detail = extraire_ligne(&fx("epreuve_289686.json"), "1443697B").unwrap();
    g.lieu = Some(Lieu { lat: 48.30, lon: -4.40, libelle: "Rade de Brest".into(), source: "manuel".into() });
    g.meteo = regates::meteo::agreger(&fx("openmeteo_archive.json"), Some(&fx("openmeteo_marine.json")), g.debut, g.fin).unwrap();
    let mut c = contenu().unwrap();
    c.manuelles = charger_manuelles(MANUELLE).unwrap();
    entries.extend(c.manuelles.clone());
    let cache = Cache { entries, classements: vec![parse_classements(2026, &fx("classements_2026.json")).unwrap()], derniere_collecte: None };
    construire(&cache, &c)
}

const GPEN: &str = "2026-gpen-cf-monotypes-habitables";

#[test]
fn accueil() {
    let s = site();
    assert!(s.accueil.contains("Arthur Puechberty"));
    assert!(s.accueil.contains("17 régates"), "phrase factuelle absente");
    assert!(s.accueil.contains("Championnat de France"));
    assert!(!s.accueil.contains("de france"), "France sans majuscule");
    assert!(s.accueil.contains("en championnat de France"));
    assert!(s.accueil.contains(&format!("/regates/{GPEN}/")));
    let bateaux = s.accueil.split("<dt>Bateaux</dt><dd>").nth(1).unwrap().split("</dd>").next().unwrap();
    assert!(bateaux.split("\u{a0}· ").all(|b| !b.contains(' ')), "un nom de bateau peut être coupé en deux : {bateaux}");
}

#[test]
fn page_d_une_regate() {
    let s = site();
    let p = &s.regates[GPEN];
    for attendu in ["1er sur 15 bateaux", "Équipier", "Hydrophobic", "title=\"Disqualifié\"", "https://regates.ffvoile.fr/epreuves/289686/resultats/", "Rade de Brest", "https://www.agpen.fr", "Source\u{a0}: FFVoile"] {
        assert!(p.contains(attendu), "absent : {attendu}");
    }
}

fn evenement(page: &str) -> serde_json::Value {
    let debut = "<script type=\"application/ld+json\">";
    let s = &page[page.find(debut).expect("JSON-LD absent") + debut.len()..];
    serde_json::from_str(&s[..s.find("</script>").unwrap()]).unwrap()
}

/// Champs recommandés par Google pour les événements, sauf `offers` : une régate n'a pas de billetterie.
#[test]
fn donnees_structurees_completes() {
    let mut entries = parse_resultats(&fx("resultats_2026.json")).unwrap();
    let g = entries.iter_mut().find(|e| e.epreuve_id == Some(289686)).unwrap();
    g.competition = Some(parse_competition(&fx("competition_139390.json")).unwrap());
    g.lieu = Some(Lieu { lat: 48.30, lon: -4.40, libelle: "Rade de Brest".into(), source: "nominatim".into() });
    let ville = g.competition.as_ref().unwrap().club_ville.clone().unwrap();
    let cache = Cache { entries, classements: vec![], derniere_collecte: None };
    let v = evenement(&construire(&cache, &contenu().unwrap()).regates[GPEN]);
    assert!(v["image"][0].as_str().unwrap().starts_with("https://regates.arthurp.fr/assets/og/card.jpg"));
    assert_eq!(v["performer"]["name"], "Arthur Puechberty");
    assert!(v["organizer"]["url"].as_str().unwrap().starts_with("https://regates.ffvoile.fr/clubs/"));
    assert_eq!(v["location"]["address"]["addressLocality"].as_str().unwrap().to_lowercase(), ville.to_lowercase());
    assert_eq!(v["location"]["address"]["addressCountry"], "FR");
    assert!(v.get("offers").is_none());
}

/// Un lieu corrigé à la main peut être loin du club (Rimini) : son libellé sert d'adresse.
#[test]
fn adresse_d_un_lieu_manuel() {
    let s = site();
    let p = s.regates.values().find(|p| p.contains("Rimini, Italie")).unwrap();
    assert_eq!(evenement(p)["location"]["address"], "Rimini, Italie");
}

#[test]
fn rien_de_personnel_ni_d_inventé() {
    let s = site();
    let mut pages: Vec<&String> = s.regates.values().collect();
    pages.push(&s.accueil);
    pages.push(&s.sitemap);
    for p in pages {
        for interdit in ["dateDeNaissance", "photoUrl", "ffvoile.fr/ffv/images/licencies", "ANONYME", "objectif", "TP52"] {
            assert!(!p.contains(interdit), "trouvé : {interdit}");
        }
    }
}

#[test]
fn slugs_uniques() {
    let s = site();
    assert_eq!(s.regates.len(), 17);
    let e = parse_resultats(&fx("resultats_2026.json")).unwrap();
    assert_eq!(slug(&e[0]), "2026-championnat-du-monde-sb20");
}

#[test]
fn doublons_de_nom() {
    let mut entries = parse_resultats(&fx("resultats_2026.json")).unwrap();
    let mut double = entries[0].clone();
    double.epreuve_id = Some(1);
    double.resultat_id = Some(1);
    entries.push(double);
    let s = construire(&Cache { entries, classements: vec![], derniere_collecte: None }, &contenu().unwrap());
    assert_eq!(s.regates.len(), 17);
    assert!(s.regates.contains_key("2026-championnat-du-monde-sb20-2"));
}

async fn get(state: AppState, path: &str) -> (u16, String) {
    let r = app(state).oneshot(Request::get(path).body(Body::empty()).unwrap()).await.unwrap();
    let st = r.status().as_u16();
    (st, String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
}

#[tokio::test]
async fn collecte_en_cours() {
    let (st, body) = get(AppState::default(), "/").await;
    assert_eq!(st, 200);
    assert!(body.contains("Collecte en cours"));
}

#[tokio::test]
async fn routes() {
    let state = AppState::default();
    *state.site.write().await = Some(site());
    assert_eq!(get(state.clone(), "/").await.0, 200);
    assert_eq!(get(state.clone(), &format!("/regates/{GPEN}/")).await.0, 200);
    assert_eq!(get(state.clone(), "/regates/inconnue/").await.0, 404);
    assert_eq!(get(state.clone(), "/sitemap.xml").await.0, 200);
}

#[test]
fn liens_versionnes_pour_le_cache() {
    let s = site();
    let css = regates::assets::url("css/site.css");
    assert!(css.starts_with("/assets/css/site.css?v=") && css.len() > "/assets/css/site.css?v=".len());
    assert!(s.accueil.contains(&css), "CSS sans empreinte");
    assert!(s.accueil.contains("/assets/js/filtres.js?v="));
    assert!(s.accueil.contains("/photo.jpg?v="), "photo sans empreinte");
    assert_ne!(regates::assets::empreinte(b"a"), regates::assets::empreinte(b"b"));
}

/// URL du bloc « Mes sites » dans l'ordre, le site courant remplacé par « COURANT ».
fn mes_sites(html: &str) -> Vec<String> {
    let debut = html.find(r#"id="mes-sites""#).expect("bloc « Mes sites » absent");
    let fin = debut + html[debut..].find("</section>").unwrap();
    let bloc = &html[debut..fin];
    let mut vus = Vec::new();
    let mut i = 0;
    while let Some(p) = bloc[i..].find(|c| c == 'h' || c == 'a') {
        let r = &bloc[i + p..];
        if let Some(u) = r.strip_prefix(r#"href=""#) {
            vus.push(u[..u.find('"').unwrap()].trim_end_matches('/').to_string());
        } else if r.starts_with(r#"aria-current="page""#) {
            vus.push("COURANT".into());
        }
        i += p + 1;
    }
    vus
}

#[test]
fn mes_sites_et_theme_clair() {
    let attendu = ["https://arthurp.fr", "https://portfolio.arthurp.fr", "COURANT", "https://sailstats.arthurp.fr", "https://devstats.arthurp.fr", "https://homelab.arthurp.fr", "https://links.arthurp.fr", "https://contact.arthurp.fr", "https://clock.arthurp.fr", "https://gant.arthurp.fr", "https://plugins.arthurp.fr"];
    let s = site();
    assert_eq!(mes_sites(&s.accueil), attendu);
    assert!(s.accueil.contains(r##"href="#mes-sites""##), "bouton « Tous mes sites » absent");
    assert!(s.accueil.contains(r#"class="brand""#) && s.accueil.contains("Puechberty."), "logo du portfolio absent");
    let (_, page) = s.regates.iter().next().expect("au moins une régate");
    assert_eq!(mes_sites(page), attendu);
    let css = std::fs::read_to_string(format!("{}/assets/css/site.css", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(!css.contains("prefers-color-scheme"), "thème sombre encore présent");
}

#[test]
fn pas_de_debordement_sur_telephone() {
    let css = std::fs::read_to_string(format!("{}/assets/css/site.css", env!("CARGO_MANIFEST_DIR"))).unwrap();
    // La grille des feuilles doit pouvoir rétrécir sous la largeur de son contenu (menu des filtres, tableau).
    assert!(css.contains(".page-stack{grid-template-columns:minmax(0,1fr)}"), "grille des feuilles non rétrécissable");
    assert!(css.contains(".par-annee{min-width:0"), "tableau par année trop large sur téléphone");
}

#[test]
fn versions_anglaises() {
    let s = site();
    let a = &s.accueil_en;
    assert!(a.contains(r#"<html lang="en">"#));
    assert!(a.contains("17 regattas"), "phrase anglaise absente");
    assert!(a.contains(&format!("/en/regates/{GPEN}/")), "lien vers la page anglaise de la régate");
    assert!(a.contains(r#"hreflang="fr" href="https://regates.arthurp.fr/""#));
    assert!(a.contains("og/card-en.jpg"));
    for mot in ["Toutes les régates", "victoires", "Partenaires", "Mentions légales", " sur ", "Comment lire"] {
        assert!(!a.contains(mot), "« {mot} » encore en français sur l'accueil anglais");
    }
    let p = &s.regates_en[GPEN];
    for attendu in ["1st out of 15 boats", "Crew", "Hydrophobic", "title=\"Disqualified\"", "Rade de Brest", "Source: FFVoile", "knots", r#"href="/regates/2026-gpen-cf-monotypes-habitables/" hreflang="fr""#] {
        assert!(p.contains(attendu), "absent de la page anglaise : {attendu}");
    }
    assert_eq!(s.regates_en.len(), s.regates.len());
    let attendu = ["https://arthurp.fr/en", "https://portfolio.arthurp.fr/en", "COURANT", "https://sailstats.arthurp.fr/en", "https://devstats.arthurp.fr/en", "https://homelab.arthurp.fr/en", "https://links.arthurp.fr/en", "https://contact.arthurp.fr/en", "https://clock.arthurp.fr/en", "https://gant.arthurp.fr/en", "https://plugins.arthurp.fr/en"];
    assert_eq!(mes_sites(a), attendu);
    assert!(s.accueil.contains(r#"href="/en/" hreflang="en""#), "bouton EN absent de l'accueil français");
    assert!(s.sitemap.contains(&format!("<loc>https://regates.arthurp.fr/en/regates/{GPEN}/</loc>")));
    assert!(s.sitemap.contains("<loc>https://regates.arthurp.fr/en/privacy</loc>"));
    assert_eq!(s.sitemap.matches("<loc>").count(), 2 * (s.regates.len() + 3));
}

#[test]
fn indexnow_signale_les_deux_langues() {
    let s = site();
    let urls = s.pages_modifiees(None);
    assert!(urls.contains(&"https://regates.arthurp.fr/en/".to_string()));
    assert!(urls.contains(&format!("https://regates.arthurp.fr/en/regates/{GPEN}/")));
}

#[test]
fn dates_et_places_en_anglais() {
    use regates::pages::composants::{dates_l, ordinal_l};
    use regates::Langue;
    let d = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap();
    assert_eq!(dates_l(d("2026-05-14"), d("2026-05-16"), Langue::En), "14–16 May 2026");
    assert_eq!(dates_l(d("2026-04-30"), d("2026-05-02"), Langue::En), "30 April – 2 May 2026");
    assert_eq!(ordinal_l(1, Langue::En), "1st");
    assert_eq!(ordinal_l(2, Langue::En), "2nd");
    assert_eq!(ordinal_l(13, Langue::En), "13th");
    assert_eq!(ordinal_l(22, Langue::En), "22nd");
    assert_eq!(ordinal_l(1500, Langue::En), "1,500th");
}

#[tokio::test]
async fn routes_anglaises() {
    let state = AppState::default();
    *state.site.write().await = Some(site());
    let (st, body) = get(state.clone(), "/en/").await;
    assert_eq!(st, 200);
    assert!(body.contains(r#"<html lang="en">"#));
    assert_eq!(get(state.clone(), &format!("/en/regates/{GPEN}/")).await.0, 200);
    let (st, body) = get(state.clone(), "/en/regates/inconnue/").await;
    assert_eq!(st, 404);
    assert!(body.contains("Page not found"));
    assert_eq!(get(state.clone(), "/en/legal-notice").await.0, 200);
    assert_eq!(get(state.clone(), "/en/privacy").await.0, 200);
    let r = app(state.clone()).oneshot(Request::get("/en").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(r.status(), 308);
    assert_eq!(r.headers()["location"], "/en/");
    let r = app(state.clone()).oneshot(Request::get("/en/").body(Body::empty()).unwrap()).await.unwrap();
    assert_eq!(r.headers()["content-language"], "en");
    let (_, body) = get(AppState::default(), "/en/").await;
    assert!(body.contains("Collecting results"));
}
