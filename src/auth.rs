use crate::controllers;
use crate::controllers::session::{EPOCH_KEY, USER_ID_KEY};
use crate::controllers::util::RequestPartsExt;
use crate::middleware::context::RequestContext;
use crate::middleware::log_request::RequestLogExt;
use crate::models::token::{CrateScope, EndpointScope};
use crate::models::{ApiToken, User};
use crate::util::errors::{
    AppResult, BoxedAppError, InsecurelyGeneratedTokenRevoked, account_locked, custom, forbidden,
    internal,
};
use crate::util::token::HashedToken;
use axum::extract::{FromRequestParts, MatchedPath};
use crates_io_session::SessionExtension;
use diesel_async::AsyncPgConnection;
use http::request::Parts;
use http::{StatusCode, header};
use jiff::Timestamp;
use secrecy::{ExposeSecret, SecretString};
use std::fmt;
use tracing::instrument;

pub struct AuthHeader(SecretString);

impl AuthHeader {
    pub async fn optional_from_request_parts(parts: &Parts) -> Result<Option<Self>, BoxedAppError> {
        let Some(auth_header) = parts.headers.get(header::AUTHORIZATION) else {
            return Ok(None);
        };

        let auth_header = auth_header.to_str().map_err(|_| {
            let message = "Invalid `Authorization` header: Found unexpected non-ASCII characters";
            custom(StatusCode::UNAUTHORIZED, message)
        })?;

        let (scheme, token) = auth_header.split_once(' ').unwrap_or(("", auth_header));
        if !(scheme.eq_ignore_ascii_case("Bearer") || scheme.is_empty()) {
            let message = format!(
                "Invalid `Authorization` header: Found unexpected authentication scheme `{scheme}`"
            );
            return Err(custom(StatusCode::UNAUTHORIZED, message));
        }

        let token = SecretString::from(token.trim_ascii());
        Ok(Some(AuthHeader(token)))
    }

    pub async fn from_request_parts(parts: &Parts) -> Result<Self, BoxedAppError> {
        let auth = Self::optional_from_request_parts(parts).await?;
        auth.ok_or_else(|| {
            let message = "Missing `Authorization` header";
            custom(StatusCode::UNAUTHORIZED, message)
        })
    }

    pub fn token(&self) -> &SecretString {
        &self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for AuthHeader {
    type Rejection = BoxedAppError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Self::from_request_parts(parts).await
    }
}

#[derive(Debug, Clone)]
pub struct AuthCheck {
    allow_token: bool,
    endpoint_scope: Option<EndpointScope>,
    crate_name: Option<String>,
    allow_any_crate_scope: bool,
    allow_any_scope: bool,
    require_trustpub: bool,
    reject_legacy_tokens: bool,
}

impl AuthCheck {
    #[must_use]
    // #[must_use] can't be applied in the `Default` trait impl
    #[allow(clippy::should_implement_trait)]
    pub fn default() -> Self {
        Self {
            allow_token: true,
            endpoint_scope: None,
            crate_name: None,
            allow_any_crate_scope: false,
            allow_any_scope: false,
            require_trustpub: false,
            reject_legacy_tokens: false,
        }
    }

    #[must_use]
    pub fn only_cookie() -> Self {
        Self {
            allow_token: false,
            endpoint_scope: None,
            crate_name: None,
            allow_any_crate_scope: false,
            allow_any_scope: false,
            require_trustpub: false,
            reject_legacy_tokens: false,
        }
    }

    pub fn with_endpoint_scope(&self, endpoint_scope: EndpointScope) -> Self {
        Self {
            allow_token: self.allow_token,
            endpoint_scope: Some(endpoint_scope),
            crate_name: self.crate_name.clone(),
            allow_any_crate_scope: self.allow_any_crate_scope,
            allow_any_scope: self.allow_any_scope,
            require_trustpub: self.require_trustpub,
            reject_legacy_tokens: self.reject_legacy_tokens,
        }
    }

    pub fn for_crate(&self, crate_name: &str) -> Self {
        Self {
            allow_token: self.allow_token,
            endpoint_scope: self.endpoint_scope,
            crate_name: Some(crate_name.to_string()),
            allow_any_crate_scope: self.allow_any_crate_scope,
            allow_any_scope: self.allow_any_scope,
            require_trustpub: self.require_trustpub,
            reject_legacy_tokens: self.reject_legacy_tokens,
        }
    }

    /// Allows tokens with any crate scope without specifying a particular crate.
    ///
    /// Use this for endpoints that deal with multiple crates at once, where the
    /// caller will handle crate scope filtering manually.
    pub fn allow_any_crate_scope(&self) -> Self {
        Self {
            allow_token: self.allow_token,
            endpoint_scope: self.endpoint_scope,
            crate_name: self.crate_name.clone(),
            allow_any_crate_scope: true,
            allow_any_scope: self.allow_any_scope,
            require_trustpub: self.require_trustpub,
            reject_legacy_tokens: self.reject_legacy_tokens,
        }
    }

    /// Allows API tokens regardless of their endpoint and crate scopes.
    ///
    /// Do not use this for regular endpoints. It bypasses the restrictions that
    /// users put on their tokens. Regular endpoints should declare the scope
    /// they require via [`with_endpoint_scope()`](Self::with_endpoint_scope).
    ///
    /// This is only meant for endpoints where a token acts on nothing but
    /// itself, such as a token revoking itself.
    pub fn allow_any_scope(&self) -> Self {
        Self {
            allow_token: self.allow_token,
            endpoint_scope: self.endpoint_scope,
            crate_name: self.crate_name.clone(),
            allow_any_crate_scope: self.allow_any_crate_scope,
            allow_any_scope: true,
            require_trustpub: self.require_trustpub,
            reject_legacy_tokens: self.reject_legacy_tokens,
        }
    }

    /// Rejects the request if `require_trustpub` is set, for crates that only
    /// accept Trusted Publishing tokens.
    pub fn require_trustpub(&self, require_trustpub: bool) -> Self {
        Self {
            allow_token: self.allow_token,
            endpoint_scope: self.endpoint_scope,
            crate_name: self.crate_name.clone(),
            allow_any_crate_scope: self.allow_any_crate_scope,
            allow_any_scope: self.allow_any_scope,
            require_trustpub,
            reject_legacy_tokens: self.reject_legacy_tokens,
        }
    }

    /// Rejects legacy (unscoped) API tokens, so that only scoped tokens with
    /// the endpoint scope are accepted. Cookie authentication is unaffected.
    pub fn reject_legacy_tokens(&self) -> Self {
        Self {
            allow_token: self.allow_token,
            endpoint_scope: self.endpoint_scope,
            crate_name: self.crate_name.clone(),
            allow_any_crate_scope: self.allow_any_crate_scope,
            allow_any_scope: self.allow_any_scope,
            require_trustpub: self.require_trustpub,
            reject_legacy_tokens: true,
        }
    }

    #[instrument(name = "auth.check", skip_all)]
    pub async fn check(
        &self,
        parts: &Parts,
        conn: &mut AsyncPgConnection,
    ) -> AppResult<Authentication> {
        debug_assert!(
            !self.reject_legacy_tokens || self.endpoint_scope.is_some(),
            "reject_legacy_tokens() requires with_endpoint_scope()"
        );

        let auth = authenticate(parts, conn).await?;
        let auth_type = auth.auth_type();

        let token_rejection = auth.api_token().and_then(|token| self.rejection(token));
        let trustpub_rejection = self
            .require_trustpub
            .then_some(AuthRejection::TrustpubRequired);
        if let Some(rejection) = token_rejection.or(trustpub_rejection) {
            record_auth_error(parts, auth_type, self.endpoint_scope, &rejection);
            return Err(rejection.reject(parts));
        }

        record_auth_success(parts, auth_type, self.endpoint_scope);
        Ok(auth)
    }

    fn rejection(&self, token: &ApiToken) -> Option<AuthRejection> {
        if !self.allow_token {
            Some(AuthRejection::CookieRequired)
        } else if self.rejects_legacy_token(token.endpoint_scopes.as_ref()) {
            Some(match self.endpoint_scope {
                Some(scope) => AuthRejection::LegacyTokenRejected(scope),
                // Without an endpoint scope, scoped tokens are rejected too.
                None => AuthRejection::CookieRequired,
            })
        } else if !self.endpoint_scope_matches(token.endpoint_scopes.as_ref()) {
            Some(AuthRejection::EndpointScopeMismatch)
        } else if !self.crate_scope_matches(token.crate_scopes.as_ref()) {
            Some(AuthRejection::CrateScopeMismatch)
        } else {
            None
        }
    }

    fn rejects_legacy_token(&self, token_scopes: Option<&Vec<EndpointScope>>) -> bool {
        self.reject_legacy_tokens && token_scopes.is_none()
    }

    fn endpoint_scope_matches(&self, token_scopes: Option<&Vec<EndpointScope>>) -> bool {
        if self.allow_any_scope {
            return true;
        }

        match (&token_scopes, &self.endpoint_scope) {
            // The token is a legacy token.
            (None, _) => true,

            // The token is NOT a legacy token, and the endpoint only allows legacy tokens.
            (Some(_), None) => false,

            // The token is NOT a legacy token, and the endpoint allows a certain endpoint scope or a legacy token.
            (Some(token_scopes), Some(endpoint_scope)) => token_scopes.contains(endpoint_scope),
        }
    }

    fn crate_scope_matches(&self, token_scopes: Option<&Vec<CrateScope>>) -> bool {
        if self.allow_any_scope {
            return true;
        }

        match (&token_scopes, &self.crate_name) {
            // The token is a legacy token.
            (None, _) => true,

            // The token does not have any crate scopes.
            (Some(token_scopes), _) if token_scopes.is_empty() => true,

            // The token has crate scopes, but the endpoint does not deal with crates.
            // However, if allow_any_crate_scope is set, we allow it (caller handles filtering).
            (Some(_), None) => self.allow_any_crate_scope,

            // The token is NOT a legacy token, and the endpoint allows a certain endpoint scope or a legacy token.
            (Some(token_scopes), Some(crate_name)) => token_scopes
                .iter()
                .any(|token_scope| token_scope.matches(crate_name)),
        }
    }
}

/// The reasons an authenticated request can be rejected.
#[derive(Clone, Debug)]
pub enum AuthRejection {
    CookieRequired,
    LegacyTokenRejected(EndpointScope),
    EndpointScopeMismatch,
    CrateScopeMismatch,
    TrustpubRequired,
    TrustpubCrateMismatch { crate_name: String },
}

impl AuthRejection {
    /// Adds the cause of the rejection to the request log and returns the
    /// error response.
    pub fn reject(self, parts: &Parts) -> BoxedAppError {
        parts.request_log().add("cause", self.cause());
        let domain = &parts.server_context().config.domain_name;
        self.into_error(domain)
    }

    fn error_type(&self) -> &'static str {
        match self {
            AuthRejection::CookieRequired => "cookie_required",
            AuthRejection::LegacyTokenRejected(_) => "legacy_token_rejected",
            AuthRejection::EndpointScopeMismatch => "endpoint_scope_mismatch",
            AuthRejection::CrateScopeMismatch => "crate_scope_mismatch",
            AuthRejection::TrustpubRequired => "trustpub_required",
            AuthRejection::TrustpubCrateMismatch { .. } => "trustpub_crate_mismatch",
        }
    }

    fn cause(&self) -> &'static str {
        match self {
            AuthRejection::CookieRequired => {
                "API Token authentication was explicitly disallowed for this API"
            }
            AuthRejection::LegacyTokenRejected(_) => "Legacy API token rejected",
            AuthRejection::EndpointScopeMismatch => "Endpoint scope mismatch",
            AuthRejection::CrateScopeMismatch => "Crate scope mismatch",
            AuthRejection::TrustpubRequired => "Crate requires Trusted Publishing",
            AuthRejection::TrustpubCrateMismatch { .. } => {
                "Trusted Publishing token crate mismatch"
            }
        }
    }

    fn into_error(self, domain: &str) -> BoxedAppError {
        match self {
            AuthRejection::CookieRequired => {
                forbidden("this action can only be performed on the crates.io website")
            }
            AuthRejection::LegacyTokenRejected(scope) => forbidden(format!(
                "This endpoint requires a scoped API token. Create a new token with the `{}` \
                scope at https://{domain}/settings/tokens/new",
                scope.as_str()
            )),
            AuthRejection::EndpointScopeMismatch | AuthRejection::CrateScopeMismatch => forbidden(
                "this token does not have the required permissions to perform this action",
            ),
            AuthRejection::TrustpubRequired => forbidden(
                "New versions of this crate can only be published using Trusted Publishing (see https://crates.io/docs/trusted-publishing).",
            ),
            AuthRejection::TrustpubCrateMismatch { crate_name } => forbidden(format!(
                "The provided access token is not valid for crate `{crate_name}`"
            )),
        }
    }
}

/// Records a successful authentication check in the `crates_io.auth.checks`
/// metric.
///
/// `endpoint_scope` is the scope the endpoint required, not the scopes of the
/// token.
pub fn record_auth_success(
    parts: &Parts,
    auth_type: AuthType,
    endpoint_scope: Option<EndpointScope>,
) {
    record_check(parts, auth_type, endpoint_scope, None);
}

/// Records a rejected authentication check in the `crates_io.auth.checks`
/// metric.
///
/// `endpoint_scope` is the scope the endpoint required, not the scopes of the
/// token.
pub fn record_auth_error(
    parts: &Parts,
    auth_type: AuthType,
    endpoint_scope: Option<EndpointScope>,
    rejection: &AuthRejection,
) {
    let error_type = rejection.error_type();
    record_check(parts, auth_type, endpoint_scope, Some(error_type));
}

fn record_check(
    parts: &Parts,
    auth_type: AuthType,
    endpoint_scope: Option<EndpointScope>,
    error_type: Option<&'static str>,
) {
    let route = parts.extensions.get::<MatchedPath>();
    let route = route.map(MatchedPath::as_str);
    let endpoint_scope = endpoint_scope.map(EndpointScope::as_str);

    let metrics = &parts.server_context().metrics;
    metrics.auth_check(
        &parts.method,
        route,
        auth_type.as_str(),
        endpoint_scope,
        error_type,
    );
}

/// The way a request was authenticated, as recorded in the request log and
/// metrics.
#[derive(Clone, Copy, Debug)]
pub enum AuthType {
    Cookie,
    /// An API token without endpoint scopes.
    LegacyToken,
    /// An API token with endpoint scopes.
    ScopedToken,
    Trustpub,
}

impl AuthType {
    pub fn as_str(self) -> &'static str {
        match self {
            AuthType::Cookie => "cookie",
            AuthType::LegacyToken => "legacy_token",
            AuthType::ScopedToken => "scoped_token",
            AuthType::Trustpub => "trustpub",
        }
    }
}

impl fmt::Display for AuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug)]
pub enum Authentication {
    Cookie(CookieAuthentication),
    Token(TokenAuthentication),
}

#[derive(Debug)]
pub struct CookieAuthentication {
    user: User,
}

#[derive(Debug)]
pub struct TokenAuthentication {
    token: ApiToken,
    user: User,
}

impl Authentication {
    pub fn user_id(&self) -> i32 {
        self.user().id
    }

    pub fn api_token_id(&self) -> Option<i32> {
        self.api_token().map(|token| token.id)
    }

    fn auth_type(&self) -> AuthType {
        match self {
            Authentication::Cookie(_) => AuthType::Cookie,
            Authentication::Token(auth) if auth.token.endpoint_scopes.is_none() => {
                AuthType::LegacyToken
            }
            Authentication::Token(_) => AuthType::ScopedToken,
        }
    }

    pub fn api_token(&self) -> Option<&ApiToken> {
        match self {
            Authentication::Token(token) => Some(&token.token),
            _ => None,
        }
    }

    pub fn user(&self) -> &User {
        match self {
            Authentication::Cookie(cookie) => &cookie.user,
            Authentication::Token(token) => &token.user,
        }
    }
}

#[instrument(skip_all)]
async fn authenticate_via_cookie(
    parts: &Parts,
    conn: &mut AsyncPgConnection,
) -> AppResult<Option<CookieAuthentication>> {
    let session = parts
        .extensions()
        .get::<SessionExtension>()
        .expect("missing cookie session");

    let user_id_from_session = session.get(USER_ID_KEY).and_then(|s| s.parse::<i32>().ok());
    let Some(id) = user_id_from_session else {
        return Ok(None);
    };

    parts.request_log().add("uid", id);

    let user = User::find(conn, id).await.map_err(|err| {
        parts.request_log().add("cause", err);
        internal("user_id from cookie not found in database")
    })?;

    ensure_not_locked(&user)?;

    // Check the session cookie epoch against the current user epoch.
    let epoch = parse_epoch_from_session(session, parts)?;
    if let Err(e) = ensure_valid_epoch(&user, epoch) {
        parts.request_log().add(
            "cause",
            format!(
                "user epoch rejected: session cookie had epoch {epoch}, but user epoch is {}",
                user.session_epoch
            ),
        );
        return Err(e);
    }

    Ok(Some(CookieAuthentication { user }))
}

#[instrument(skip_all)]
async fn authenticate_via_token(
    parts: &Parts,
    conn: &mut AsyncPgConnection,
) -> AppResult<Option<TokenAuthentication>> {
    let Some(auth_header) = AuthHeader::optional_from_request_parts(parts).await? else {
        return Ok(None);
    };

    let token = auth_header.token().expose_secret();
    let token = HashedToken::parse(token).map_err(|_| InsecurelyGeneratedTokenRevoked::boxed())?;

    let token = ApiToken::find_by_api_token(conn, &token)
        .await
        .inspect_err(|err| parts.request_log().add("cause", err))?
        .ok_or_else(|| {
            parts.request_log().add("cause", "API token not found");
            forbidden("authentication failed")
        })?;

    parts.request_log().add("uid", token.user_id);
    parts.request_log().add("tokenid", token.id);

    let user = User::find(conn, token.user_id).await.map_err(|err| {
        parts.request_log().add("cause", err);
        internal("user_id from token not found in database")
    })?;

    ensure_not_locked(&user)?;

    Ok(Some(TokenAuthentication { user, token }))
}

#[instrument(skip_all)]
async fn authenticate(parts: &Parts, conn: &mut AsyncPgConnection) -> AppResult<Authentication> {
    controllers::util::verify_origin(parts)?;

    match authenticate_via_cookie(parts, conn).await {
        Ok(None) => {}
        Ok(Some(auth)) => {
            let auth = Authentication::Cookie(auth);
            parts.request_log().add("auth_type", auth.auth_type());
            return Ok(auth);
        }
        Err(err) => return Err(err),
    }

    match authenticate_via_token(parts, conn).await {
        Ok(None) => {}
        Ok(Some(auth)) => {
            let auth = Authentication::Token(auth);
            parts.request_log().add("auth_type", auth.auth_type());
            return Ok(auth);
        }
        Err(err) => return Err(err),
    }

    // Unable to authenticate the user
    let cause = "no cookie session or auth header found";
    parts.request_log().add("cause", cause);

    return Err(forbidden("this action requires authentication"));
}

/// Rejects active account locks for authentication and session authorization.
pub fn ensure_not_locked(user: &User) -> AppResult<()> {
    if let Some(reason) = &user.account_lock_reason {
        let still_locked = user
            .account_lock_until
            .map(|until| until > Timestamp::now())
            .unwrap_or(true);

        if still_locked {
            return Err(account_locked(reason, user.account_lock_until));
        }
    }

    Ok(())
}

/// Parses the epoch out of the session cookie.
///
/// If no epoch exists, we'll treat it as epoch 0 for compatibility with older
/// session cookies.
///
/// If the epoch exists but is invalid, we'll fail authentication, and may want
/// to investigate further, since the session cookie is signed.
fn parse_epoch_from_session(session: &SessionExtension, parts: &Parts) -> AppResult<i32> {
    Ok(session
        .get(EPOCH_KEY)
        .map(|epoch_str| {
            epoch_str.parse().map_err(|_| {
                parts
                    .request_log()
                    .add("cause", format!("cannot parse epoch: {epoch_str}"));
                forbidden("this action requires authentication")
            })
        })
        .transpose()?
        .unwrap_or(0))
}

/// Rejects session cookies from older epochs than the current user session
/// epoch.
fn ensure_valid_epoch(user: &User, epoch: i32) -> AppResult<()> {
    if epoch != user.session_epoch {
        Err(forbidden("this action requires authentication"))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cs(scope: &str) -> CrateScope {
        CrateScope::try_from(scope).unwrap()
    }

    #[test]
    fn regular_endpoint() {
        let auth_check = AuthCheck::default();

        assert!(auth_check.endpoint_scope_matches(None));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishNew])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishUpdate])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::Yank])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::ChangeOwners])));

        assert!(auth_check.crate_scope_matches(None));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("tokio-console")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("tokio-*")])));
    }

    #[test]
    fn any_scope_endpoint() {
        let auth_check = AuthCheck::default().allow_any_scope();

        assert!(auth_check.endpoint_scope_matches(None));
        assert!(auth_check.endpoint_scope_matches(Some(&vec![])));
        assert!(auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishNew])));
        assert!(auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::Yank])));

        assert!(auth_check.crate_scope_matches(None));
        assert!(auth_check.crate_scope_matches(Some(&vec![])));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-console")])));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-*")])));
    }

    #[test]
    fn publish_new_endpoint() {
        let auth_check = AuthCheck::default()
            .with_endpoint_scope(EndpointScope::PublishNew)
            .for_crate("tokio-console");

        assert!(auth_check.endpoint_scope_matches(None));
        assert!(auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishNew])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishUpdate])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::Yank])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::ChangeOwners])));

        assert!(auth_check.crate_scope_matches(None));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-console")])));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-*")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("anyhow")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("actix-*")])));
    }

    #[test]
    fn publish_update_endpoint() {
        let auth_check = AuthCheck::default()
            .with_endpoint_scope(EndpointScope::PublishUpdate)
            .for_crate("tokio-console");

        assert!(auth_check.endpoint_scope_matches(None));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishNew])));
        assert!(auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishUpdate])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::Yank])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::ChangeOwners])));

        assert!(auth_check.crate_scope_matches(None));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-console")])));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-*")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("anyhow")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("actix-*")])));
    }

    #[test]
    fn yank_endpoint() {
        let auth_check = AuthCheck::default()
            .with_endpoint_scope(EndpointScope::Yank)
            .for_crate("tokio-console");

        assert!(auth_check.endpoint_scope_matches(None));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishNew])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishUpdate])));
        assert!(auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::Yank])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::ChangeOwners])));

        assert!(auth_check.crate_scope_matches(None));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-console")])));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-*")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("anyhow")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("actix-*")])));
    }

    #[test]
    fn owner_change_endpoint() {
        let auth_check = AuthCheck::default()
            .with_endpoint_scope(EndpointScope::ChangeOwners)
            .for_crate("tokio-console");

        assert!(auth_check.endpoint_scope_matches(None));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishNew])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::PublishUpdate])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::Yank])));
        assert!(auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::ChangeOwners])));

        assert!(auth_check.crate_scope_matches(None));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-console")])));
        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-*")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("anyhow")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("actix-*")])));
    }

    #[test]
    fn legacy_tokens_rejected() {
        let auth_check = AuthCheck::default().with_endpoint_scope(EndpointScope::ChangeOwners);
        assert!(!auth_check.rejects_legacy_token(None));

        let auth_check = auth_check.reject_legacy_tokens().for_crate("tokio-console");

        assert!(auth_check.rejects_legacy_token(None));
        assert!(!auth_check.rejects_legacy_token(Some(&vec![EndpointScope::ChangeOwners])));
        assert!(!auth_check.rejects_legacy_token(Some(&vec![EndpointScope::Yank])));

        assert!(auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::ChangeOwners])));
        assert!(!auth_check.endpoint_scope_matches(Some(&vec![EndpointScope::Yank])));

        assert!(auth_check.crate_scope_matches(Some(&vec![cs("tokio-*")])));
        assert!(!auth_check.crate_scope_matches(Some(&vec![cs("anyhow")])));
    }
}
