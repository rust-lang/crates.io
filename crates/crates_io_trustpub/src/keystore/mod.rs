mod r#impl;
pub mod load_jwks;

use async_trait::async_trait;
pub use r#impl::RealOidcKeyStore;
use jsonwebtoken::errors::{Error, ErrorKind};
use jsonwebtoken::jwk::Jwk;
use jsonwebtoken::{Algorithm, AlgorithmFamily, DecodingKey};

/// An OIDC public key together with the signature algorithm it may be
/// used with.
#[derive(Clone)]
pub struct OidcKey {
    pub key: DecodingKey,
    pub algorithm: Algorithm,
}

impl OidcKey {
    /// Creates an [`OidcKey`] from a JWK, bound to the algorithm declared in
    /// its `alg` parameter (see RFC 8725, section 3.1).
    ///
    /// Keys without an `alg`, with a symmetric algorithm, or with an
    /// algorithm that does not match the key type are rejected.
    pub fn from_jwk(jwk: &Jwk) -> Result<Self, Error> {
        let key_algorithm = jwk.common.key_algorithm;
        let key_algorithm = key_algorithm.ok_or(ErrorKind::MissingAlgorithm)?;
        let algorithm = Algorithm::try_from(key_algorithm)?;

        let key = DecodingKey::from_jwk(jwk)?;
        let family = algorithm.family();
        if family == AlgorithmFamily::Hmac || family != key.family() {
            return Err(ErrorKind::InvalidAlgorithm.into());
        }

        Ok(Self { key, algorithm })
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
