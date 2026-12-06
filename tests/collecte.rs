use async_trait::async_trait;
use chrono::NaiveDate;
use regates::cache::{self, Cache};
use regates::collecte::{collecter_ffv, Fetch};
use std::sync::Mutex;

fn fx(nom: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{nom}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[derive(Default)]
struct FauxFetch {
    appels: Mutex<Vec<String>>,
    panne_epreuves: bool,
    panne_annees: bool,
}

#[async_trait]
impl Fetch for FauxFetch {
    async fn get(&self, url: &str) -> anyhow::Result<String> {
        self.appels.lock().unwrap().push(url.to_string());
        if url.contains("/annees-pratique/") {
            anyhow::ensure!(!self.panne_annees, "panne");
            return Ok(r#"[{"value":"2026","name":"2026","order":1}]"#.into());
        }
        if url.contains("/resultats/?annee=2026") {
            return Ok(fx("resultats_2026.json"));
        }
        if url.contains("/classements/?annee=2026") {
            return Ok(fx("classements_2026.json"));
        }
        if url.ends_with("/competitions/139390/") {
            return Ok(fx("competition_139390.json"));
        }
        if url.ends_with("/epreuves/289686/resultats/") && !self.panne_epreuves {
            return Ok(fx("epreuve_289686.json"));
        }
        anyhow::bail!("introuvable : {url}")
    }
}

impl FauxFetch {
    fn appels_contenant(&self, motif: &str) -> usize {
        self.appels.lock().unwrap().iter().filter(|u| u.contains(motif)).count()
    }
}

fn jour(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn gpen(c: &Cache) -> &regates::model::Entry {
    c.entries.iter().find(|e| e.epreuve_id == Some(289686)).unwrap()
}

#[tokio::test]
async fn collecte_a_vide() {
    let f = FauxFetch::default();
    let c = collecter_ffv(&f, None, jour(2026, 12, 7)).await.unwrap();
    assert_eq!(c.entries.len(), 16);
    let g = gpen(&c);
    assert_eq!(g.detail.as_ref().unwrap().role.as_deref(), Some("Equipier"));
    assert_eq!(g.competition.as_ref().unwrap().plan_deau.as_deref(), Some("Rade de Brest"));
    assert_eq!(c.classements.len(), 1);
    assert!(c.derniere_collecte.is_some());
}

#[tokio::test]
async fn ne_redemande_pas_ce_qui_est_termine() {
    let premier = collecter_ffv(&FauxFetch::default(), None, jour(2026, 12, 7)).await.unwrap();
    let f = FauxFetch::default();
    let c = collecter_ffv(&f, Some(&premier), jour(2028, 1, 15)).await.unwrap();
    assert_eq!(c.entries.len(), 16);
    assert_eq!(f.appels_contenant("/resultats/?annee=2026"), 0);
    assert_eq!(f.appels_contenant("/competitions/139390/"), 0);
    assert_eq!(f.appels_contenant("/epreuves/289686/"), 0);
    assert_eq!(gpen(&c).detail, gpen(&premier).detail);
}

#[tokio::test]
async fn panne_sur_un_detail() {
    let f = FauxFetch { panne_epreuves: true, ..Default::default() };
    let c = collecter_ffv(&f, None, jour(2026, 12, 7)).await.unwrap();
    assert_eq!(c.entries.len(), 16);
    assert_eq!(gpen(&c).detail, None);
}

#[tokio::test]
async fn panne_sur_les_annees() {
    let f = FauxFetch { panne_annees: true, ..Default::default() };
    assert!(collecter_ffv(&f, None, jour(2026, 12, 7)).await.is_err());
}

#[tokio::test]
async fn cache_aller_retour() {
    let c = collecter_ffv(&FauxFetch::default(), None, jour(2026, 12, 7)).await.unwrap();
    let dir = std::env::temp_dir().join(format!("regates-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(cache::lire(&dir).is_none());
    cache::ecrire(&dir, &c).unwrap();
    assert_eq!(cache::lire(&dir).unwrap(), c);
    std::fs::remove_dir_all(&dir).unwrap();
}
