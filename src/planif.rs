//! Planification de la collecte : chaque lundi à 6 h, heure de Paris.

use crate::{cache, collecte, contenu, http::Http, site, AppState};
use chrono::{DateTime, Datelike, Days, NaiveTime, TimeZone, Utc, Weekday};
use chrono_tz::{Europe::Paris, Tz};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub fn prochain_lundi_6h(maintenant: DateTime<Tz>) -> DateTime<Tz> {
    let six = NaiveTime::from_hms_opt(6, 0, 0).expect("heure valide");
    let mut jour = maintenant.date_naive();
    loop {
        if jour.weekday() == Weekday::Mon {
            if let Some(t) = Paris.from_local_datetime(&jour.and_time(six)).earliest() {
                if t > maintenant {
                    return t;
                }
            }
        }
        jour = jour.checked_add_days(Days::new(1)).expect("date valide");
    }
}

/// Après un échec, on réessaie une heure plus tard (sans dépasser le lundi suivant).
pub fn prochaine_tentative(maintenant: DateTime<Tz>, echec: bool) -> DateTime<Tz> {
    let lundi = prochain_lundi_6h(maintenant);
    if echec {
        lundi.min(maintenant + chrono::Duration::hours(1))
    } else {
        lundi
    }
}

/// Renvoie vrai si la collecte a réussi.
async fn une_collecte(state: &AppState, dir: &Path) -> bool {
    let ancien = cache::lire(dir);
    let resultat = async {
        let contenu = contenu::contenu()?;
        let c = collecte::collecter(&Http::new()?, ancien.as_ref(), Utc::now().with_timezone(&Paris).date_naive(), &contenu).await?;
        cache::ecrire(dir, &c)?;
        anyhow::Ok((site::construire(&c, &contenu), c.derniere_collecte))
    }
    .await;
    let mut h = state.health.write().await;
    match resultat {
        Ok((s, quand)) => {
            let modifiees = s.pages_modifiees(state.site.read().await.as_ref());
            *state.site.write().await = Some(s);
            tokio::spawn(crate::indexnow::envoyer(modifiees));
            h.derniere_reussite = quand;
            h.derniere_erreur = None;
            println!("collecte réussie");
            true
        }
        Err(e) => {
            eprintln!("collecte échouée : {e:#}");
            h.derniere_erreur = Some(format!("{e:#}"));
            false
        }
    }
}

/// Collecte tout de suite si le cache manque ou a plus de 7 jours, puis chaque lundi à 6 h ;
/// après un échec, nouvel essai une heure plus tard.
pub async fn boucle(state: AppState, dir: PathBuf) {
    let vieux = cache::lire(&dir).and_then(|c| c.derniere_collecte).is_none_or(|d| Utc::now() - d > chrono::Duration::days(7));
    let mut echec = vieux && !une_collecte(&state, &dir).await;
    loop {
        let maintenant = Utc::now().with_timezone(&Paris);
        let attente = (prochaine_tentative(maintenant, echec) - maintenant).to_std().unwrap_or(Duration::from_secs(3600));
        tokio::time::sleep(attente).await;
        echec = !une_collecte(&state, &dir).await;
    }
}
