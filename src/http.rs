//! Accès réseau poli : un User-Agent neutre, un délai d'une seconde entre deux requêtes vers le même hôte.

use anyhow::{Context, Result};
use async_trait::async_trait;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

pub const USER_AGENT: &str = "regates.arthurp.fr (site personnel de résultats de voile)";
const PAUSE: Duration = Duration::from_secs(1);

#[async_trait]
pub trait Fetch: Send + Sync {
    async fn get(&self, url: &str) -> Result<String>;
}

pub struct Http {
    client: reqwest::Client,
    derniers: Mutex<HashMap<String, Instant>>,
}

impl Http {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(20))
            .build()
            .context("client HTTP")?;
        Ok(Self { client, derniers: Mutex::new(HashMap::new()) })
    }
}

fn hote(url: &str) -> String {
    url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or("").to_string()
}

#[async_trait]
impl Fetch for Http {
    async fn get(&self, url: &str) -> Result<String> {
        {
            let mut d = self.derniers.lock().await;
            let h = hote(url);
            if let Some(t) = d.get(&h) {
                let ecoule = t.elapsed();
                if ecoule < PAUSE {
                    tokio::time::sleep(PAUSE - ecoule).await;
                }
            }
            d.insert(h, Instant::now());
        }
        let r = self.client.get(url).send().await.with_context(|| format!("GET {url}"))?;
        let r = r.error_for_status().with_context(|| format!("GET {url}"))?;
        r.text().await.with_context(|| format!("lecture de {url}"))
    }
}
