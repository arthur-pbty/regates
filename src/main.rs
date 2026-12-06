use regates::{app, cache, contenu, planif, site, AppState};
use std::{env, net::SocketAddr, path::PathBuf};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let dir = PathBuf::from(env::var("DATA_DIR").unwrap_or_else(|_| "data".into()));
    std::fs::create_dir_all(&dir)?;
    let contenu = contenu::contenu()?;
    let state = AppState::default();
    if let Some(c) = cache::lire(&dir) {
        *state.site.write().await = Some(site::construire(&c, &contenu));
        state.health.write().await.derniere_reussite = c.derniere_collecte;
        println!("cache chargé : {} régates", c.entries.len());
    }
    if env::var("COLLECTE").as_deref() != Ok("0") {
        tokio::spawn(planif::boucle(state.clone(), dir));
    }
    let addr: SocketAddr = bind.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("regates prêt sur http://{addr}");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
