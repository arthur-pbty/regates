//! Collecte réelle unique, pour essayer le site en local : `cargo run --example collecte -- <dossier>`.
use regates::{cache, collecte, contenu, http::Http};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "data".into()));
    std::fs::create_dir_all(&dir)?;
    let ancien = cache::lire(&dir);
    let debut = std::time::Instant::now();
    let c = collecte::collecter(&Http::new()?, ancien.as_ref(), chrono::Local::now().date_naive(), &contenu::contenu()?).await?;
    cache::ecrire(&dir, &c)?;
    let avec = |f: fn(&regates::model::Entry) -> bool| c.entries.iter().filter(|e| f(e)).count();
    println!(
        "{} entrées en {:?} — détail {} · compétition {} · lieu {} · météo {}",
        c.entries.len(),
        debut.elapsed(),
        avec(|e| e.detail.is_some()),
        avec(|e| e.competition.is_some()),
        avec(|e| e.lieu.is_some()),
        avec(|e| e.meteo.is_some())
    );
    Ok(())
}
