//! Lecture des réponses de l'API publique `regates.ffvoile.fr/api`.
//! Seules les données d'Arthur sont conservées.

use crate::model::*;
use anyhow::{Context, Result};
use chrono::NaiveDate;
use serde::Deserialize;

#[derive(Deserialize)]
struct CodeNom {
    code: Option<String>,
    nom: Option<String>,
}

#[derive(Deserialize)]
struct Bateau {
    nom: Option<String>,
    pratique: Option<CodeNom>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ResultatApi {
    annee: i32,
    competition_id: Option<u64>,
    epreuve_id: Option<u64>,
    resultat_id: Option<u64>,
    date_debut: String,
    date_fin: String,
    competition_nom: String,
    grade: Option<String>,
    niveau: Option<CodeNom>,
    bateau: Option<Bateau>,
    club_organisateur: Option<CodeNom>,
    ligue_club_organisateur: Option<CodeNom>,
    place: Option<serde_json::Value>,
    nb_classes: Option<u32>,
    nb_points: Option<serde_json::Value>,
    no_voile: Option<String>,
}

/// `"2026-10-17T00:00:00.000Z"` → 2026-10-17.
pub fn date(s: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(s.get(..10).unwrap_or(s), "%Y-%m-%d").with_context(|| format!("date illisible : {s}"))
}

/// Une valeur JSON (chaîne avec espaces ou nombre) → entier, sinon `None`.
fn entier(v: &Option<serde_json::Value>) -> Option<u32> {
    match v.as_ref()? {
        serde_json::Value::Number(n) => n.as_u64().map(|n| n as u32),
        serde_json::Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

fn texte(v: &Option<serde_json::Value>) -> Option<String> {
    match v.as_ref()? {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn non_vide(s: Option<String>) -> Option<String> {
    s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// Lien vers un site externe, toujours absolu : la FFVoile donne parfois `www.club.fr`
/// sans `http://`, que le navigateur prendrait pour un chemin relatif de la page.
/// Seuls les liens web passent (ni `javascript:`, ni `mailto:`, ni texte libre).
pub fn lien_web(s: &str) -> Option<String> {
    let s = s.trim();
    let min = s.to_ascii_lowercase();
    if min.starts_with("http://") || min.starts_with("https://") {
        return Some(s.to_string());
    }
    if let Some(reste) = s.strip_prefix("//") {
        return lien_web(reste).map(|l| l.replacen("http://", "https://", 1));
    }
    let hote = s.split(['/', '?', '#']).next().unwrap_or("");
    let hote_valide = hote.contains('.') && !hote.starts_with('.') && !hote.ends_with('.')
        && hote.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    hote_valide.then(|| format!("http://{s}"))
}

/// Lien d'un organisateur, sans les adresses mortes que la FFVoile publie encore :
/// remplacé par la bonne adresse si elle existe, retiré sinon.
pub fn lien_organisateur(s: &str) -> Option<String> {
    let l = lien_web(s)?;
    let hote = l.split("//").nth(1).unwrap_or("").split(['/', '?', '#']).next().unwrap_or("").to_ascii_lowercase();
    match hote.as_str() {
        "www.gpen.fr" | "gpen.fr" => Some("https://agpen.fr/".to_string()),
        "www.cvcl.r" | "cvcl.r" => Some("http://www.cvcl.fr".to_string()),
        "cfj2021.ffvoile.fr" => None,
        _ => Some(l),
    }
}

fn lien(s: Option<String>) -> Option<String> {
    s.and_then(|s| lien_web(&s))
}

pub fn parse_annees(json: &str) -> Result<Vec<i32>> {
    #[derive(Deserialize)]
    struct A {
        value: String,
    }
    let v: Vec<A> = serde_json::from_str(json).context("années de pratique")?;
    v.iter().map(|a| a.value.trim().parse().context("année")).collect()
}

pub fn parse_resultats(json: &str) -> Result<Vec<Entry>> {
    let v: Vec<ResultatApi> = serde_json::from_str(json).context("résultats du licencié")?;
    v.into_iter()
        .map(|r| {
            let (bateau, pratique) = match r.bateau {
                Some(b) => (b.nom.unwrap_or_default(), b.pratique.and_then(|p| p.nom)),
                None => (String::new(), None),
            };
            Ok(Entry {
                source: Source::Ffv,
                annee: r.annee,
                competition_id: r.competition_id,
                epreuve_id: r.epreuve_id,
                resultat_id: r.resultat_id,
                nom: r.competition_nom.trim().to_string(),
                debut: date(&r.date_debut)?,
                fin: date(&r.date_fin)?,
                grade: r.grade.unwrap_or_default().trim().to_string(),
                niveau_code: r.niveau.as_ref().and_then(|n| non_vide(n.code.clone())),
                niveau_nom: r.niveau.and_then(|n| non_vide(n.nom)),
                bateau,
                pratique,
                club_code: r.club_organisateur.as_ref().and_then(|c| non_vide(c.code.clone())),
                club_nom: r.club_organisateur.and_then(|c| non_vide(c.nom)),
                ligue_nom: r.ligue_club_organisateur.and_then(|l| non_vide(l.nom)),
                place: entier(&r.place),
                nb_classes: r.nb_classes,
                points: texte(&r.nb_points),
                no_voile: non_vide(r.no_voile),
                detail: None,
                competition: None,
                lieu: None,
                meteo: None,
            })
        })
        .collect()
}

pub fn parse_classements(annee: i32, json: &str) -> Result<ClassementAnnee> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Cl {
        place_non_filtree: Option<u32>,
        nb_classes: Option<u32>,
        bateau: Option<Bateau>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Tous {
        classement_individuel_national: Option<Cl>,
        #[serde(default)]
        classements_classes: Option<Vec<Cl>>,
    }
    let t: Tous = serde_json::from_str(json).context("classements")?;
    let national = t
        .classement_individuel_national
        .and_then(|c| Some((c.place_non_filtree?, c.nb_classes?)));
    let par_bateau = t
        .classements_classes
        .unwrap_or_default()
        .into_iter()
        .filter_map(|c| Some((c.bateau?.nom?, c.place_non_filtree?, c.nb_classes?)))
        .collect();
    Ok(ClassementAnnee { annee, national, par_bateau })
}

pub fn parse_competition(json: &str) -> Result<CompetitionInfo> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Adresse {
        adresse: Option<String>,
        code_postal: Option<String>,
        ville: Option<String>,
    }
    #[derive(Deserialize)]
    struct Club {
        adresse: Option<Adresse>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Contact {
        site_web: Option<String>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Comp {
        #[serde(rename = "planDEau")]
        plan_deau: Option<String>,
        club: Option<Club>,
        contact: Option<Contact>,
        site_inscription: Option<String>,
        site_avis_de_course: Option<String>,
    }
    let c: Comp = serde_json::from_str(json).context("compétition")?;
    let adr = c.club.and_then(|c| c.adresse);
    let site = lien(c.contact.and_then(|c| c.site_web)).or(lien(c.site_inscription));
    Ok(CompetitionInfo {
        plan_deau: non_vide(c.plan_deau),
        club_adresse: adr.as_ref().and_then(|a| non_vide(a.adresse.clone())),
        club_ville: adr.as_ref().and_then(|a| non_vide(a.ville.clone())),
        club_cp: adr.and_then(|a| non_vide(a.code_postal)),
        site,
        avis_de_course: lien(c.site_avis_de_course),
    })
}

/// Cherche le bateau dont l'équipage contient `licence` et renvoie sa ligne de résultat.
pub fn extraire_ligne(json: &str, licence: &str) -> Result<Option<EpreuveDetail>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Membre {
        no_licence: Option<String>,
        role: Option<CodeNom>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Detail {
        nom_bateau: Option<String>,
        detail_manches: Option<String>,
        #[serde(default)]
        equipe: Option<Vec<Membre>>,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Res {
        nb_manches: Option<u32>,
        #[serde(default)]
        details: Vec<Detail>,
    }
    #[derive(Deserialize)]
    struct Ep {
        forme: Option<CodeNom>,
        #[serde(default)]
        resultats: Vec<Res>,
    }
    let ep: Ep = serde_json::from_str(json).context("résultats de l'épreuve")?;
    let format = ep.forme.and_then(|f| non_vide(f.nom));
    for res in ep.resultats {
        for d in res.details {
            let Some(moi) = d.equipe.unwrap_or_default().into_iter().find(|m| m.no_licence.as_deref() == Some(licence)) else {
                continue;
            };
            let manches = d
                .detail_manches
                .unwrap_or_default()
                .trim()
                .trim_start_matches('(')
                .trim_end_matches(')')
                .split(',')
                .map(|m| m.trim().to_string())
                .filter(|m| !m.is_empty())
                .collect();
            return Ok(Some(EpreuveDetail {
                nom_bateau: non_vide(d.nom_bateau),
                manches,
                nb_manches: res.nb_manches,
                role: moi.role.and_then(|r| non_vide(r.nom)),
                format,
            }));
        }
    }
    Ok(None)
}
