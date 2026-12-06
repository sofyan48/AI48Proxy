//! Opt-in credential-scoped clients. Eviction drops only cache ownership, never active requests.
use crate::config::providers::AntigravityPool;
use anyhow::Result;
use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
};

type Key = (String, String, AntigravityPool);
#[derive(Default)]
struct PoolCache {
    clients: HashMap<Key, reqwest::Client>,
}
static CACHE: OnceLock<Mutex<PoolCache>> = OnceLock::new();

pub(super) fn client(
    builder: reqwest::ClientBuilder,
    pool: AntigravityPool,
    credential: &str,
    proxy: &str,
) -> Result<reqwest::Client> {
    // Anonymous selections must never share transports with another credential.
    if credential.is_empty() {
        return builder.build().map_err(Into::into);
    }
    let mut cache = CACHE
        .get_or_init(Default::default)
        .lock()
        .expect("pool cache");
    let key = (credential.to_owned(), proxy.to_owned(), pool);
    if let Some(client) = cache.clients.get(&key) {
        return Ok(client.clone());
    }
    let client = builder
        .pool_idle_timeout(pool.idle)
        .pool_max_idle_per_host(pool.max_idle_per_host)
        .http1_only()
        .build()?;
    cache
        .clients
        .retain(|(_, _, settings), _| *settings == pool);
    if cache.clients.len() < 1024 {
        cache.clients.insert(key, client.clone());
    }
    Ok(client)
}

pub(crate) fn invalidate(credential: &str) {
    if !credential.is_empty()
        && let Some(cache) = CACHE.get()
    {
        cache
            .lock()
            .expect("pool cache")
            .clients
            .retain(|(id, _, _), _| id != credential);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn antigravity_pool_eviction_is_credential_only() {
        let pool = AntigravityPool {
            idle: std::time::Duration::from_secs(30),
            max_idle_per_host: 2,
        };
        let id = uuid::Uuid::new_v4().to_string();
        let sibling = uuid::Uuid::new_v4().to_string();
        let active = client(reqwest::Client::builder(), pool, &id, "direct").unwrap();
        client(
            reqwest::Client::builder(),
            pool,
            &id,
            "http://proxy.invalid",
        )
        .unwrap();
        client(reqwest::Client::builder(), pool, &sibling, "direct").unwrap();
        invalidate("");
        invalidate(&id);
        let cache = CACHE.get().unwrap().lock().unwrap();
        assert!(!cache.clients.keys().any(|(key, _, _)| key == &id));
        assert!(cache.clients.keys().any(|(key, _, _)| key == &sibling));
        // Existing owners remain usable; eviction does not cancel active requests.
        assert!(active.get("http://localhost/").build().is_ok());
        drop(cache);
        invalidate(&sibling);
    }
}
