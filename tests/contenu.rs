use regates::contenu::*;
use regates::model::Source;

const OPEN_SKIFF: &str = r#"
[[regate]]
nom = "Championnat du monde Open Skiff"
debut = "2023-07-20"
fin = "2023-07-27"
lieu = "Rimini"
lat = 44.06
lon = 12.57
bateau = "Open Skiff"
place = 9
nb_classes = 120
categorie = "international"
"#;

#[test]
fn regate_manuelle() {
    let v = charger_manuelles(OPEN_SKIFF).unwrap();
    assert_eq!(v.len(), 1);
    let e = &v[0];
    assert_eq!(e.grade, "2");
    assert_eq!(e.niveau_code.as_deref(), Some("IE"));
    assert_eq!(e.annee, 2023);
    assert_eq!(e.place, Some(9));
    assert_eq!(e.source, Source::Manuelle { lien: None });
    let l = e.lieu.as_ref().unwrap();
    assert_eq!((l.lat, l.lon, l.source.as_str()), (44.06, 12.57, "manuel"));
}

#[test]
fn categorie_inconnue() {
    let err = charger_manuelles(&OPEN_SKIFF.replace("international", "galactique")).unwrap_err();
    assert!(format!("{err:#}").contains("Championnat du monde Open Skiff"), "{err:#}");
}

#[test]
fn corrections_de_lieux() {
    let m = charger_lieux("[139390]\nlat = 48.30\nlon = -4.40\nlibelle = \"Rade de Brest\"\n").unwrap();
    assert_eq!(m.len(), 1);
    assert_eq!(m[&139390].libelle, "Rade de Brest");
    assert_eq!(m[&139390].source, "manuel");
}

#[test]
fn fichiers_vides() {
    assert!(charger_manuelles("").unwrap().is_empty());
    assert!(charger_lieux("").unwrap().is_empty());
    assert!(charger_alias("").unwrap().0.is_empty());
}

#[test]
fn alias() {
    let a = charger_alias("groupes = [[\"Coupe A\", \"Coupe B\"]]\n").unwrap();
    assert_eq!(a.0, vec![vec!["Coupe A".to_string(), "Coupe B".to_string()]]);
}

#[test]
fn contenu_du_depot() {
    let c = contenu().unwrap();
    assert_eq!(c.profil.nom, "Arthur Puechberty");
    assert!(c.profil.liens.iter().all(|l| !l.url.contains("tiktok")));
}
