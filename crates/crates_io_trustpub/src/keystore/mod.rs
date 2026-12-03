mod r#impl;
pub mod load_jwks;

use async_trait::async_trait;
pub use r#impl::RealOidcKeyStore;
use jsonwebtoken::errors::Error;
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, DecodingKey};

/// An OIDC public key together with the signature algorithm it may be
/// used with.
#[derive(Clone)]
pub struct OidcKey {
    pub decoding_key: DecodingKey,
    pub algorithm: Algorithm,
}

impl OidcKey {
    pub fn from_jwk(jwk: &Jwk) -> Result<Self, Error> {
        let decoding_key = DecodingKey::from_jwk(jwk)?;
        let algorithm = Algorithm::RS256;
        Ok(Self {
            decoding_key,
            algorithm,
        })
    }
}

/// A trait for fetching OIDC keys from a key store.
///
/// The main implementation is [`RealOidcKeyStore`], but for testing purposes
/// there is also a mock implementation available.
#[cfg_attr(feature = "test-helpers", mockall::automock)]
#[async_trait]
pub trait OidcKeyStore: Send + Sync {
    /// Fetches an [`OidcKey`] from the key store using the provided `key_id`.
    ///
    /// If the key is not found on the server, it will return `None`. If there
    /// is an error while fetching the key, it will return an error.
    async fn get_oidc_key(&self, key_id: &str) -> anyhow::Result<Option<OidcKey>>;
}

#[cfg(feature = "test-helpers")]
impl MockOidcKeyStore {
    /// Creates a new instance of [`MockOidcKeyStore`] based on the RSA keys
    /// provided in the [`crate::test_keys`] module.
    pub fn with_test_key() -> Self {
        use crate::test_keys::{DECODING_KEY, KEY_ID};
        use mockall::predicate::*;

        let mut mock = Self::new();

        mock.expect_get_oidc_key()
            .with(eq(KEY_ID))
            .returning(|_| Ok(Some(DECODING_KEY.clone())));

        mock
    }
}
