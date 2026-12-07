use super::OidcKeyStore;
use super::load_jwks::load_jwks;
use async_trait::async_trait;
use jsonwebtoken::DecodingKey;
use jsonwebtoken::jwk::JwkSet;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::warn;

/// The main implementation of the [`OidcKeyStore`] trait.
///
/// This struct fetches OIDC keys from a remote provider and caches them. If
/// a key is not found in the cache, it will attempt to refresh the cached
/// key set, unless the cache has just recently been refreshed.
pub struct RealOidcKeyStore {
    issuer_uri: String,
    client: reqwest::Client,
    cache: RwLock<Cache>,
}

#[derive(Default)]
struct Cache {
    keys: HashMap<String, DecodingKey>,
    last_update: Option<Instant>,
}

impl Cache {
    /// Returns true if the cache was updated within the minimum refresh interval.
    fn recently_updated(&self) -> bool {
        const MIN_AGE_BEFORE_REFRESH: Duration = Duration::from_secs(60);

        self.last_update
            .is_some_and(|last_update| last_update.elapsed() < MIN_AGE_BEFORE_REFRESH)
    }

    /// Updates the key cache with a new JWK Set, replacing all existing keys.
    ///
    /// This method clears the current cache and populates it with decoding keys
    /// from the provided JWK Set. Keys without a key ID and keys that cannot be
    /// turned into a decoding key, for example because of an unsupported
    /// algorithm, are skipped with a warning.
    /// The cache's last update timestamp is set to the current time.
    fn update(&mut self, jwks: &JwkSet) {
        self.keys.clear();
        for key in &jwks.keys {
            if let Some(key_id) = &key.common.key_id {
                match DecodingKey::from_jwk(key) {
                    Ok(decoding_key) => {
                        self.keys.insert(key_id.clone(), decoding_key);
                    }
                    Err(err) => warn!("Skipping unusable OIDC key {key_id}: {err}"),
                }
            } else {
                warn!("OIDC key without a key ID found, skipping.");
            }
        }

        self.last_update = Some(Instant::now());
    }
}

impl RealOidcKeyStore {
    /// Creates a new instance of [`RealOidcKeyStore`].
    pub fn new(issuer_uri: String) -> Self {
        let client = reqwest::Client::builder()
            .user_agent(crates_io_version::user_agent())
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap();

        Self {
            issuer_uri,
            client,
            cache: RwLock::new(Cache::default()),
        }
    }
}

#[async_trait]
impl OidcKeyStore for RealOidcKeyStore {
    async fn get_oidc_key(&self, key_id: &str) -> anyhow::Result<Option<DecodingKey>> {
        // First, try to get the key with just a read lock.
        let cache = self.cache.read().await;
        if let Some(key) = cache.keys.get(key_id) {
            return Ok(Some(key.clone()));
        }

        // If that fails, drop the read lock before acquiring the write lock.
        drop(cache);

        let mut cache = self.cache.write().await;
        if cache.recently_updated() {
            // If we're in a cooldown from a previous refresh, return
            // whatever is in the cache, which will probably be None
            // given the previous check under the read lock.
            return Ok(cache.keys.get(key_id).cloned());
        }

        // Load the keys from the OIDC provider.
        let jwks = load_jwks(&self.client, &self.issuer_uri).await?;
        cache.update(&jwks);

        Ok(cache.keys.get(key_id).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_some;
    use serde_json::{Value, json};

    fn rsa_key(key_id: &str) -> Value {
        json!({
            "kty": "RSA",
            "alg": "RS256",
            "use": "sig",
            "kid": key_id,
            "e": "AQAB",
            "n": "hu2WuyS2Iza1itnQ5dR4NpZAcQSUkeCnzFUPD8jf4c-hhsE6J3Ui01FYfQcynwpZ8XE4apr-msCmVYL9mVfRQVLTsq6JsmaJnS0ZmGMwPBS4F5l8aiaorfI0CAG6Qxh89qkXYeDyE8hD5Tom_oXYW0CDjytu8Zjx13ECd4EKB6Igg5F24Q4M7WDOgQSp0hmkD51vNaeKVhLBZH4bJgyg5tOxCP5feiEF2xpRE52uNfnbVZs_N5y-Aye4yVMbgJR_Ih-sPuGjIYw5io-8uJt_eHHqtCFm6bSme0_3sKSrG0s0deFLrwbSzXgK0puVqlJnpsYlo3k6NeeQ6XPLZzBugQ",
        })
    }

    /// An ML-DSA key as specified in RFC 9964, which `jsonwebtoken` can
    /// parse but not turn into a `DecodingKey`.
    fn ml_dsa_key(key_id: &str) -> Value {
        json!({
            "kty": "AKP",
            "alg": "ML-DSA-44",
            "kid": key_id,
            "pub": "unused",
        })
    }

    fn jwks(keys: Vec<Value>) -> JwkSet {
        serde_json::from_value(json!({ "keys": keys })).unwrap()
    }

    fn cached_key_ids(cache: &Cache) -> Vec<&str> {
        let mut key_ids: Vec<_> = cache.keys.keys().map(String::as_str).collect();
        key_ids.sort_unstable();
        key_ids
    }

    #[test]
    fn test_update_with_unusable_key() {
        let jwks = jwks(vec![rsa_key("a"), ml_dsa_key("mldsa"), rsa_key("b")]);

        let mut cache = Cache::default();
        cache.update(&jwks);
        assert_eq!(cached_key_ids(&cache), ["a", "b"]);
        assert_some!(cache.last_update);
    }

    #[test]
    fn test_update_with_only_unusable_keys() {
        let jwks = jwks(vec![ml_dsa_key("mldsa")]);

        let mut cache = Cache::default();
        cache.update(&jwks);
        assert!(cache.keys.is_empty());
        assert_some!(cache.last_update);
    }

    #[test]
    fn test_update_with_empty_key_set() {
        let jwks = jwks(vec![]);

        let mut cache = Cache::default();
        cache.update(&jwks);
        assert!(cache.keys.is_empty());
        assert_some!(cache.last_update);
    }
}
