use chrono::NaiveDate;
use regates::model::*;
use regates::niveau::*;
use regates::stats::*;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

#[allow(clippy::too_many_arguments)]
fn entree(nom: &str, annee: i32, debut: NaiveDate, fin: NaiveDate, place: Option<u32>, nb: u32, grade: &str, niveau: Option<&str>, comp: u64) -> Entry {
    Entry {
        source: Source::Ffv,
        annee,
        competition_id: Some(comp),
        epreuve_id: Some(comp * 10),
        resultat_id: None,
        nom: nom.into(),
        debut,
        fin,
        grade: grade.into(),
        niveau_code: niveau.map(Into::into),
        niveau_nom: None,
        bateau: "Open 5.70".into(),
        pratique: None,
        club_code: None,
        club_nom: None,
        ligue_nom: None,
        place,
        nb_classes: Some(nb),
        points: None,
        no_voile: None,
        detail: None,
        competition: None,
        lieu: None,
        meteo: None,
    }
}

fn simple(place: Option<u32>, nb: u32, grade: &str, comp: u64) -> Entry {
    entree("R", 2026, d(2026, 5, 1), d(2026, 5, 1), place, nb, grade, None, comp)
}

#[test]
fn victoires_et_podiums() {
    let v = vec![simple(Some(1), 10, "5A", 1), simple(Some(3), 10, "5A", 2), simple(Some(4), 10, "5A", 3), simple(None, 10, "5A", 4), simple(Some(1), 0, "5A", 5)];
    let c = chiffres(&v);
    assert_eq!(c.regates, 5);
    assert_eq!(c.victoires, 1);
    assert_eq!(c.podiums, 2);
}

#[test]
fn jours_sur_l_eau_dedoublonnes() {
    let a = entree("GPEN", 2026, d(2026, 5, 14), d(2026, 5, 16), Some(1), 15, "3", None, 7);
    let b = entree("GPEN bis", 2026, d(2026, 5, 14), d(2026, 5, 16), Some(2), 10, "3", None, 7);
    let m = entree("Mondial", 2026, d(2026, 10, 17), d(2026, 10, 23), Some(48), 66, "2", None, 8);
    assert_eq!(chiffres(&[a, b, m]).jours_sur_l_eau, 10);
}

#[test]
fn concurrents() {
    assert_eq!(chiffres(&[simple(Some(1), 15, "3", 1), simple(Some(2), 66, "2", 2), simple(Some(1), 0, "5C", 3)]).concurrents, 14 + 65);
}

#[test]
fn distances() {
    let crozon = (48.247, -4.49);
    let km = haversine_km(CAZAUX, crozon);
    assert!((485.0..=495.0).contains(&km), "{km}");
    let mut a = simple(Some(1), 15, "3", 1);
    a.lieu = Some(Lieu { lat: crozon.0, lon: crozon.1, libelle: "Crozon".into(), source: "manuel".into() });
    let b = simple(Some(1), 15, "3", 2);
    assert!((chiffres(&[a, b]).km_aller_retour - 2.0 * km).abs() < 1e-6);
}

#[test]
fn pourcentages() {
    assert_eq!(top_pourcent(&simple(Some(1), 15, "3", 1)), Some(7));
    assert_eq!(top_pourcent(&simple(Some(48), 66, "2", 1)), None);
    assert_eq!(top_pourcent(&simple(Some(33), 66, "2", 1)), Some(50));
    assert_eq!(top_pourcent(&simple(None, 66, "2", 1)), None);
    assert_eq!(top_pourcent(&simple(Some(1), 0, "2", 1)), None);
}

#[test]
fn meilleurs_resultats() {
    let club = simple(Some(1), 3, "5C", 1);
    let france = simple(Some(1), 15, "3", 2);
    let duel = simple(Some(1), 2, "2", 3);
    let v = vec![club, france, duel];
    let m = meilleurs(&v, 5);
    assert_eq!(m.len(), 2);
    assert_eq!(m[0].competition_id, Some(2));
    assert_eq!(m[1].competition_id, Some(1));
}

#[test]
fn categories() {
    let fj = entree("x", 2026, d(2026, 1, 1), d(2026, 1, 1), Some(1), 5, "3", Some("FJ"), 1);
    assert_eq!(categorie(&fj), Categorie::ChampionnatDeFrance);
    let inn = entree("x", 2026, d(2026, 1, 1), d(2026, 1, 1), Some(1), 5, "2", Some("IN"), 1);
    assert_eq!(categorie(&inn), Categorie::International);
    assert_eq!(categorie(&simple(Some(1), 5, "5C", 1)), Categorie::Club);
    assert_eq!(Categorie::ChampionnatDeFrance.libelle(), "Championnat de France");
    assert!(rang_grade("2") < rang_grade("5A"));
    assert_eq!(rang_grade("?"), 9);
}

#[test]
fn participations_d_une_meme_regate() {
    let e26 = entree("Régate de Ligue N°1 2026", 2026, d(2026, 2, 1), d(2026, 2, 1), Some(3), 10, "5A", None, 1);
    let e25 = entree("Regate de ligue n°1 2025", 2025, d(2025, 2, 1), d(2025, 2, 1), Some(5), 10, "5A", None, 2);
    let e27 = entree("Régate de Ligue N°1 2027", 2027, d(2027, 2, 1), d(2027, 2, 1), Some(1), 10, "5A", None, 3);
    let autre = entree("Coupe Région", 2024, d(2024, 2, 1), d(2024, 2, 1), Some(1), 10, "5A", None, 4);
    let all = vec![e26.clone(), e25, e27, autre];
    let p = participations_precedentes(&e26, &all, &Alias::default());
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].annee, 2025);
    let alias = Alias(vec![vec!["Régate de Ligue N°1".into(), "Coupe Région".into()]]);
    assert_eq!(participations_precedentes(&e26, &all, &alias).len(), 2);
}
