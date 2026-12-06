//! Sert le site à partir d'un cache existant, sans collecte : `cargo run --example servir -- <dossier> <adresse>`.
use regates::{app, cache, contenu, site, AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "data".into()));
    let addr = std::env::args().nth(2).unwrap_or_else(|| "127.0.0.1:8096".into());
    let state = AppState::default();
    if let Some(c) = cache::lire(&dir) {
        *state.site.write().await = Some(site::construire(&c, &contenu::contenu()?));
    }
    let l = tokio::net::TcpListener::bind(&addr).await?;
    println!("http://{addr}");
    axum::serve(l, app(state)).await?;
    Ok(())
}
