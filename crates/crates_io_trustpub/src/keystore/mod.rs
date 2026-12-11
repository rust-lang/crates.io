mod r#impl;
pub mod load_jwks;

use async_trait::async_trait;
pub use r#impl::RealOidcKeyStore;
use jsonwebtoken::errors::{Error, ErrorKind};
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
    /// Creates an [`OidcKey`] from a JWK, bound to the algorithm declared in
    /// its `alg` parameter (see RFC 8725, section 3.1).
    ///
    /// Keys without an `alg`, with an algorithm outside of the allowlist
    /// below, or with an algorithm that does not match the key type are
    /// rejected.
    pub fn from_jwk(jwk: &Jwk) -> Result<Self, Error> {
        let Some(key_algorithm) = jwk.common.key_algorithm else {
            return Err(ErrorKind::MissingAlgorithm.into());
        };

        use Algorithm::{ES384, PS256, PS384, PS512, RS256, RS384, RS512};
        let algorithm = match Algorithm::try_from(key_algorithm)? {
            algorithm @ (RS256 | RS384 | RS512 | PS256 | PS384 | PS512 | ES384) => algorithm,
            _ => return Err(ErrorKind::InvalidAlgorithm.into()),
        };

        let decoding_key = DecodingKey::from_jwk(jwk)?;
        if algorithm.family() != decoding_key.family() {
            return Err(ErrorKind::InvalidAlgorithm.into());
        }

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
    /// The `algorithm` is the one declared in the token header. A cached key
    /// bound to a different algorithm triggers a refresh of the key set, just
    /// like a missing key. The returned key may still be bound to a different
    /// algorithm, in which case token validation rejects the token.
    ///
    /// If the key is not found on the server, it will return `None`. If there
    /// is an error while fetching the key, it will return an error.
    async fn get_oidc_key(
        &self,
        key_id: &str,
        algorithm: Algorithm,
    ) -> anyhow::Result<Option<OidcKey>>;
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
            .with(eq(KEY_ID), always())
            .returning(|_, _| Ok(Some(DECODING_KEY.clone())));

        mock
    }
}
