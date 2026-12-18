use chrono::NaiveDate;
use regates::ffv::*;
use regates::model::Source;

fn fx(nom: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{nom}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn annees_de_pratique() {
    let a = parse_annees(&fx("annees.json")).unwrap();
    assert_eq!(a, vec![2026, 2025, 2024, 2023, 2022, 2021, 2020, 2019, 2018]);
}

#[test]
fn resultats_2026() {
    let r = parse_resultats(&fx("resultats_2026.json")).unwrap();
    assert_eq!(r.len(), 16);
    let e = &r[0];
    assert_eq!(e.nom, "Championnat du Monde SB20");
    assert_eq!(e.place, Some(48));
    assert_eq!(e.nb_classes, Some(66));
    assert_eq!(e.grade, "2");
    assert_eq!(e.niveau_code.as_deref(), Some("IN"));
    assert_eq!(e.debut, NaiveDate::from_ymd_opt(2026, 10, 17).unwrap());
    assert_eq!(e.fin, NaiveDate::from_ymd_opt(2026, 10, 23).unwrap());
    assert_eq!(e.no_voile.as_deref(), Some("FRA3580"));
    assert_eq!(e.ligue_nom.as_deref(), Some("SUD"));
    assert_eq!(e.bateau, "SB20");
    assert_eq!(e.annee, 2026);
    assert_eq!(e.competition_id, Some(138096));
    assert_eq!(e.source, Source::Ffv);
}

fn une_ligne(place: &str, nb: i64) -> String {
    format!(
        r#"[{{"annee":2024,"competitionId":1,"epreuveId":2,"resultatId":3,"dateDebut":"2024-05-01T00:00:00.000Z","dateFin":"2024-05-01T00:00:00.000Z","competitionNom":"Test","grade":"5C","niveau":null,"bateau":{{"code":"LAR","nom":"ILCA 6","pratique":{{"code":"D","nom":"Dériveurs"}}}},"clubOrganisateur":null,"ligueClubOrganisateur":null,"place":"{place}","nbClasses":{nb},"nbPoints":null,"noVoile":null}}]"#
    )
}

#[test]
fn places_espacees_ou_absentes() {
    assert_eq!(parse_resultats(&une_ligne("  1", 5)).unwrap()[0].place, Some(1));
    assert_eq!(parse_resultats(&une_ligne("DNF", 5)).unwrap()[0].place, None);
    assert_eq!(parse_resultats(&une_ligne("", 5)).unwrap()[0].place, None);
    let e = &parse_resultats(&une_ligne("2", 0)).unwrap()[0];
    assert_eq!(e.nb_classes, Some(0));
    assert_eq!(e.niveau_code, None);
    assert_eq!(e.club_nom, None);
}

#[test]
fn ligne_d_arthur_dans_l_epreuve() {
    let d = extraire_ligne(&fx("epreuve_289686.json"), "1443697B").unwrap().unwrap();
    assert_eq!(d.role.as_deref(), Some("Equipier"));
    assert_eq!(d.nom_bateau.as_deref(), Some("Hydrophobic"));
    assert_eq!(d.manches, vec!["DSQ", "1", "1", "11", "3", "1", "4", "1", "1", "1"]);
    assert_eq!(d.nb_manches, Some(10));
    assert_eq!(d.format.as_deref(), Some("Parcours Construit"));
}

#[test]
fn licence_absente() {
    assert_eq!(extraire_ligne(&fx("epreuve_289686.json"), "9999999Z").unwrap(), None);
}

#[test]
fn competition() {
    let c = parse_competition(&fx("competition_139390.json")).unwrap();
    assert_eq!(c.plan_deau.as_deref(), Some("Rade de Brest"));
    assert_eq!(c.club_ville.as_deref(), Some("CROZON"));
    assert_eq!(c.club_cp.as_deref(), Some("29160"));
    assert_eq!(c.site.as_deref(), Some("https://www.agpen.fr"));
    assert_eq!(c.avis_de_course, None);
}

#[test]
fn classements() {
    let c = parse_classements(2026, &fx("classements_2026.json")).unwrap();
    assert_eq!(c.annee, 2026);
    assert_eq!(c.national, Some((964, 32341)));
    assert!(c.par_bateau.contains(&("Open 5.70".to_string(), 20, 196)));
}

#[test]
fn liens_des_organisateurs_toujours_absolus() {
    assert_eq!(lien_web("www.gpen.fr").as_deref(), Some("http://www.gpen.fr"));
    assert_eq!(lien_web(" cntc.site ").as_deref(), Some("http://cntc.site"));
    assert_eq!(lien_web("https://www.cnbo.fr/").as_deref(), Some("https://www.cnbo.fr/"));
    assert_eq!(lien_web("HTTP://www.ycib.fr").as_deref(), Some("HTTP://www.ycib.fr"));
    assert_eq!(lien_web("//cfj2021.ffvoile.fr/").as_deref(), Some("https://cfj2021.ffvoile.fr/"));
    assert_eq!(lien_web(""), None);
    assert_eq!(lien_web("javascript:alert(1)"), None);
    assert_eq!(lien_web("mailto:club@exemple.fr"), None);
    assert_eq!(lien_web("pas un site"), None);
    assert_eq!(lien_web("/chemin/relatif"), None);
}

#[test]
fn liens_morts_des_organisateurs_corriges_ou_retires() {
    assert_eq!(lien_organisateur("www.gpen.fr").as_deref(), Some("https://agpen.fr/"));
    assert_eq!(lien_organisateur("http://www.cvcl.r").as_deref(), Some("http://www.cvcl.fr"));
    assert_eq!(lien_organisateur("https://cfj2021.ffvoile.fr/"), None);
    assert_eq!(lien_organisateur("https://www.agpen.fr").as_deref(), Some("https://www.agpen.fr"));
}
