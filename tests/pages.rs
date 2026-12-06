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
}

#[test]
fn page_d_une_regate() {
    let s = site();
    let p = &s.regates[GPEN];
    for attendu in ["1er sur 15 bateaux", "Équipier", "Hydrophobic", "title=\"Disqualifié\"", "https://regates.ffvoile.fr/epreuves/289686/resultats/", "Rade de Brest", "https://www.agpen.fr", "Source : FFVoile"] {
        assert!(p.contains(attendu), "absent : {attendu}");
    }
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
