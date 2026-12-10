use super::load_jwks::load_jwks;
use super::{OidcKey, OidcKeyStore};
use async_trait::async_trait;
use jsonwebtoken::Algorithm;
use jsonwebtoken::jwk::JwkSet;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::warn;

/// The main implementation of the [`OidcKeyStore`] trait.
///
/// This struct fetches OIDC keys from a remote provider and caches them. If
/// a key is not found in the cache, or is bound to a different algorithm than
/// requested, it will attempt to refresh the cached key set, unless the cache
/// has just recently been refreshed.
pub struct RealOidcKeyStore {
    issuer_uri: String,
    client: reqwest::Client,
    cache: RwLock<Cache>,
}

#[derive(Default)]
struct Cache {
    keys: HashMap<String, OidcKey>,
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
    /// This method clears the current cache and populates it with keys from
    /// the provided JWK Set. Keys without a key ID and keys that
    /// [`OidcKey::from_jwk()`] rejects, for example because of an unsupported
    /// algorithm, are skipped with a warning.
    /// The cache's last update timestamp is set to the current time.
    fn update(&mut self, jwks: &JwkSet) {
        self.keys.clear();
        for key in &jwks.keys {
            if let Some(key_id) = &key.common.key_id {
                match OidcKey::from_jwk(key) {
                    Ok(oidc_key) => {
                        self.keys.insert(key_id.clone(), oidc_key);
                    }
                    Err(err) => {
                        let algorithm = key.common.key_algorithm;
                        warn!(
                            oidc_key.id = %key_id,
                            oidc_key.algorithm = ?algorithm,
                            "Skipping unusable OIDC key {key_id} with algorithm {algorithm:?}: {err}",
                        );
                    }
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
    async fn get_oidc_key(
        &self,
        key_id: &str,
        algorithm: Algorithm,
    ) -> anyhow::Result<Option<OidcKey>> {
        // First, try to get the key with just a read lock. A key bound to a
        // different algorithm is treated like a missing key, so that the
        // refresh below picks up a changed `alg` in the key set.
        let cache = self.cache.read().await;
        if let Some(key) = cache.keys.get(key_id)
            && key.algorithm == algorithm
        {
            return Ok(Some(key.clone()));
        }

        // If that fails, drop the read lock before acquiring the write lock.
        drop(cache);

        let mut cache = self.cache.write().await;
        if cache.recently_updated() {
            // If we're in a cooldown from a previous refresh, return
            // whatever is in the cache, which will probably be None or
            // a key with a different algorithm given the previous check
            // under the read lock.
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

    /// The ECDSA P-256 example key from RFC 7515 Appendix A.3.
    fn ec_key(key_id: &str) -> Value {
        json!({
            "kty": "EC",
            "alg": "ES256",
            "kid": key_id,
            "crv": "P-256",
            "x": "f83OJ3D2xF1Bg8vub9tLe1gHMzV76e8Tus9uPHvRVEU",
            "y": "x_FEzRu9m36HLN_tue659LNpXW6pCyStikYjKIWI5a0",
        })
    }

    /// An ECDSA P-384 public key.
    fn ec_p384_key(key_id: &str) -> Value {
        json!({
            "kty": "EC",
            "alg": "ES384",
            "kid": key_id,
            "crv": "P-384",
            "x": "gEABw6nQMuAp7wKzeLdm8hSOnSVrtd5J3l_cCcMj-X7I64ejgKjyFFohI1VLsBzx",
            "y": "32NGAsk5kXz2LIl2y6FKWg_NwdUfrpcBUBCcHBafoUbvPITKu2YWNggCi35y82KM",
        })
    }

    /// The Ed25519 example key from RFC 8037 Appendix A.2.
    fn ed_key(key_id: &str) -> Value {
        json!({
            "kty": "OKP",
            "alg": "EdDSA",
            "kid": key_id,
            "crv": "Ed25519",
            "x": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo",
        })
    }

    /// The HMAC example key from RFC 7515 Appendix A.1.
    fn hmac_key(key_id: &str) -> Value {
        json!({
            "kty": "oct",
            "alg": "HS256",
            "kid": key_id,
            "k": "AyM1SysPpbyDfgZld3umj1qzKObwVMkoqQ-EstJQLr_T-1qS0gZH75aKtMN3Yj0iPS4hcgUuTwjAzZr1Z9CAow",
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

    fn cached_algorithms(cache: &Cache) -> Vec<(&str, Algorithm)> {
        let mut algorithms: Vec<_> = cache
            .keys
            .iter()
            .map(|(key_id, key)| (key_id.as_str(), key.algorithm))
            .collect();
        algorithms.sort_unstable_by_key(|(key_id, _)| *key_id);
        algorithms
    }

    #[test]
    fn test_update_key_algorithms() {
        let mut rs512 = rsa_key("rs512");
        rs512["alg"] = json!("RS512");

        let mut ps256 = rsa_key("ps256");
        ps256["alg"] = json!("PS256");

        let mut rsa_without_alg = rsa_key("rsa-without-alg");
        rsa_without_alg.as_object_mut().unwrap().remove("alg");

        let mut rsa_with_ec_alg = rsa_key("rsa-with-ec-alg");
        rsa_with_ec_alg["alg"] = json!("ES384");

        let jwks = jwks(vec![
            rsa_key("rs256"),
            rs512,
            ps256,
            rsa_without_alg,
            rsa_with_ec_alg,
            ec_key("es256"),
            ec_p384_key("es384"),
            ed_key("eddsa"),
            hmac_key("hs256"),
        ]);

        let mut cache = Cache::default();
        cache.update(&jwks);
        let expected = [
            ("es384", Algorithm::ES384),
            ("ps256", Algorithm::PS256),
            ("rs256", Algorithm::RS256),
            ("rs512", Algorithm::RS512),
        ];
        assert_eq!(cached_algorithms(&cache), expected);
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

    fn mock_jwks_endpoint(server: &mut mockito::ServerGuard, keys: Vec<Value>) -> mockito::Mock {
        server
            .mock("GET", "/.well-known/jwks")
            .with_header("content-type", "application/json")
            .with_body(json!({ "keys": keys }).to_string())
    }

    #[tokio::test]
    async fn test_get_oidc_key_with_changed_algorithm() -> anyhow::Result<()> {
        let mut server = mockito::Server::new_async().await;
        let issuer_uri = server.url();

        let config = json!({ "jwks_uri": format!("{issuer_uri}/.well-known/jwks") });
        let _config_mock = server
            .mock("GET", "/.well-known/openid-configuration")
            .with_header("content-type", "application/json")
            .with_body(config.to_string())
            .create_async()
            .await;

        let jwks_mock = mock_jwks_endpoint(&mut server, vec![rsa_key("a")])
            .create_async()
            .await;

        let store = RealOidcKeyStore::new(issuer_uri);
        let key = assert_some!(store.get_oidc_key("a", Algorithm::RS256).await?);
        assert_eq!(key.algorithm, Algorithm::RS256);

        // The provider now declares a different algorithm for the same key ID.
        jwks_mock.remove_async().await;
        let mut rs512 = rsa_key("a");
        rs512["alg"] = json!("RS512");
        let jwks_mock = mock_jwks_endpoint(&mut server, vec![rs512])
            .expect(1)
            .create_async()
            .await;

        // Move the cache out of the refresh cooldown.
        store.cache.write().await.last_update = None;

        let key = assert_some!(store.get_oidc_key("a", Algorithm::RS512).await?);
        assert_eq!(key.algorithm, Algorithm::RS512);
        jwks_mock.assert_async().await;

        Ok(())
    }
}
