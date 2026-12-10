//! Accès réseau poli : un User-Agent neutre et un limiteur partagé par hôte (1 requête/s).

use anyhow::{bail, Context, Result};
use async_trait::async_trait;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::Instant;

pub const USER_AGENT: &str = "sailstats (sailstats.arthurp.fr)";

#[async_trait]
pub trait Fetch: Send + Sync {
    /// Corps de la réponse ; `Ok(None)` pour un 404 (ressource absente).
    async fn get(&self, url: &str) -> Result<Option<String>>;
}

/// Garantit un intervalle minimal entre deux passages, pour tous les appelants.
pub struct Limiteur {
    intervalle: Duration,
    prochain: Mutex<Option<Instant>>,
}

impl Limiteur {
    pub fn new(intervalle: Duration) -> Self {
        Limiteur { intervalle, prochain: Mutex::new(None) }
    }

    pub async fn attendre(&self) {
        let mut p = self.prochain.lock().await;
        let maintenant = Instant::now();
        let depart = match *p {
            Some(t) if t > maintenant => t,
            _ => maintenant,
        };
        *p = Some(depart + self.intervalle);
        drop(p);
        tokio::time::sleep_until(depart).await;
    }
}

pub struct ReqwestFetch {
    client: reqwest::Client,
    limiteur: Limiteur,
}

impl ReqwestFetch {
    pub fn new(limiteur: Limiteur) -> Result<Self> {
        let client = reqwest::Client::builder().user_agent(USER_AGENT).timeout(Duration::from_secs(30)).build().context("client HTTP")?;
        Ok(ReqwestFetch { client, limiteur })
    }
}

#[async_trait]
impl Fetch for ReqwestFetch {
    async fn get(&self, url: &str) -> Result<Option<String>> {
        self.limiteur.attendre().await;
        let r = self.client.get(url).send().await.with_context(|| format!("GET {url}"))?;
        let s = r.status();
        if s.as_u16() == 404 {
            return Ok(None);
        }
        if !s.is_success() {
            bail!("GET {url} : HTTP {s}");
        }
        Ok(Some(r.text().await.with_context(|| format!("lecture de {url}"))?))
    }
}
