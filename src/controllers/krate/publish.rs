//! Functionality related to publishing a new crate or version of a crate.

use crate::auth::{
    self, AuthCheck, AuthHeader, AuthRejection, Authentication, record_auth_error,
    record_auth_success,
};
use crate::models::Email;
use crate::server::ServerContext;
use crate::worker::jobs::{
    self, AnalyzeCrateFile, BuildCrateZip, CheckTyposquat, GenerateOgImage,
    SendPublishNotificationsJob, UpdateDefaultVersion,
};
use axum::Json;
use axum::body::{Body, Bytes};
use crates_io_cargo_toml::{Dependency, DepsSet, TargetDepsSet};
use crates_io_tarball::{TarballCompatibility, TarballError, TarballPolicy, process_tarball};
use crates_io_validation::{
    MAX_VERSION_LENGTH, validate_crate_name, validate_dependency_name, validate_feature,
    validate_feature_name,
};
use crates_io_worker::BackgroundJob;
use diesel::dsl::{exists, now, select};
use diesel::prelude::*;
use diesel::sql_types::Timestamptz;
use diesel_async::{AsyncConnection, AsyncPgConnection, RunQueryDsl};
use futures_util::TryStreamExt;
use http::StatusCode;
use http::request::Parts;
use jiff::Timestamp;
use secrecy::ExposeSecret;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio_util::io::StreamReader;
use tracing::{error, instrument};
use url::Url;

use crate::models::{
    Category, Crate, DependencyKind, Keyword, NewCrate, NewVersion, NewVersionOwnerAction,
    VersionAction, VersionNotableFiles, default_versions::Version as DefaultVersion,
};

use crate::controllers::helpers::authorization::Rights;
use crate::licenses::parse_license_expr;
use crate::middleware::log_request::RequestLogExt;
use crate::models::token::EndpointScope;
use crate::rate_limiter::LimitedAction;
use crate::schema::*;
use crate::storage::StorageKey;
use crate::util::errors::{AppResult, BoxedAppError, bad_request, custom, forbidden, internal};
use crate::views::{
    EncodableCrate, EncodableCrateDependency, GoodCrate, PublishMetadata, PublishWarnings,
};
use crates_io_database::fns::canon_crate_name;
use crates_io_database::models::{TrustpubData, User, versions_published_by};
use crates_io_trustpub::access_token::AccessToken;

const MISSING_RIGHTS_ERROR_MESSAGE: &str = "this crate exists but you don't seem to be an owner. \
     If you believe this is a mistake, perhaps you need \
     to accept an invitation to be an owner before \
     publishing.";

const MAX_DESCRIPTION_LENGTH: usize = 1000;

enum AuthType {
    Regular(Box<Authentication>),
    TrustPub(Option<TrustpubData>),
}

impl AuthType {
    fn user(&self) -> Option<&User> {
        match self {
            AuthType::Regular(auth) => Some(auth.user()),
            AuthType::TrustPub(_) => None,
        }
    }

    fn user_id(&self) -> Option<i32> {
        self.user().map(|u| u.id)
    }

    fn trustpub_data(&self) -> Option<&TrustpubData> {
        match self {
            AuthType::Regular(_) => None,
            AuthType::TrustPub(data) => data.as_ref(),
        }
    }
}

/// Publishes a new crate/version.
///
/// Used by `cargo publish` to publish a new crate or to publish a new version of an
/// existing crate.
#[utoipa::path(
    put,
    path = "/api/v1/crates/new",
    security(
        ("api_token" = []),
        ("trustpub_token" = []),
        ("cookie" = []),
    ),
    tag = "publish",
    responses(
        (status = 200, description = "Successful Response", body = inline(GoodCrate)),
        (status = "4XX", description = "Client Error", body = crate::util::errors::ApiErrorResponse<'_>),
        (status = "5XX", description = "Server Error", body = crate::util::errors::ApiErrorResponse<'_>),
    ),
)]
pub async fn publish(ctx: ServerContext, req: Parts, body: Body) -> AppResult<Json<GoodCrate>> {
    let stream = body.into_data_stream();
    let stream = stream.map_err(std::io::Error::other);
    let mut reader = StreamReader::new(stream);

    // The format of the req.body() of a publish request is as follows:
    //
    // metadata length
    // metadata in JSON about the crate being published
    // .crate tarball length
    // .crate tarball file

    const MAX_JSON_LENGTH: u32 = 1024 * 1024; // 1 MB
    let metadata = read_json_metadata(&mut reader, MAX_JSON_LENGTH).await?;

    validate_crate_name("crate", &metadata.name).map_err(bad_request)?;

    let semver = match semver::Version::parse(&metadata.vers) {
        Ok(parsed) => parsed,
        Err(_) => {
            return Err(bad_request(format_args!(
                "\"{}\" is an invalid semver version",
                metadata.vers
            )));
        }
    };

    // Convert the version back to a string to deal with any inconsistencies
    let version_string = semver.to_string();

    if version_string.chars().count() > MAX_VERSION_LENGTH {
        return Err(bad_request(format_args!(
            "the version number is too long (max {MAX_VERSION_LENGTH} characters)"
        )));
    }

    let request_log = req.request_log();
    request_log.add("crate_name", &*metadata.name);
    request_log.add("crate_version", &version_string);

    let nul_fields = [
        ("readme", contains_nul(metadata.readme.as_deref())),
        ("readme_file", contains_nul(metadata.readme_file.as_deref())),
    ]
    .into_iter()
    .filter_map(|(field, has_nul)| has_nul.then_some(field))
    .collect::<Vec<_>>();
    if !nul_fields.is_empty() {
        let fields = nul_fields.join(", ");
        return Err(bad_request(format_args!(
            "the following fields must not contain NUL characters: {fields}"
        )));
    }

    let mut conn = ctx.db_write().await?;

    ensure_name_available(&metadata.name, &conn).await?;

    // The authorization and the limits below depend on whether the crate exists,
    // but other requests can create or delete it during the upload. The
    // transaction must therefore either update this exact crate or, if there is
    // none, create a new one.
    let existing_crate: Option<Crate> = Crate::by_name(&metadata.name)
        .first::<Crate>(&mut conn)
        .await
        .optional()?;

    let auth_header = AuthHeader::optional_from_request_parts(&req).await?;
    let trustpub_token = auth_header
        .and_then(|auth| {
            let token = auth.token().expose_secret();
            if !token.starts_with(AccessToken::PREFIX) {
                return None;
            }

            Some(token.parse::<AccessToken>().map_err(|_| {
                let message = "Invalid `Authorization` header: Failed to parse token";
                custom(StatusCode::UNAUTHORIZED, message)
            }))
        })
        .transpose()?;

    let auth = if let Some(trustpub_token) = trustpub_token {
        request_log.add("auth_type", auth::AuthType::Trustpub);

        let Some(existing_crate) = &existing_crate else {
            let error = forbidden(
                "Trusted Publishing tokens do not support creating new crates. Publish the crate manually, first",
            );
            return Err(error);
        };

        let hashed_token = trustpub_token.sha256();

        let (crate_ids, trustpub_data): (Vec<Option<i32>>, Option<TrustpubData>) =
            trustpub_tokens::table
                .filter(trustpub_tokens::hashed_token.eq(hashed_token.as_slice()))
                .filter(trustpub_tokens::expires_at.gt(now))
                .select((trustpub_tokens::crate_ids, trustpub_tokens::trustpub_data))
                .get_result(&mut conn)
                .await
                .optional()?
                .ok_or_else(|| forbidden("Invalid authentication token"))?;

        if !crate_ids.contains(&Some(existing_crate.id)) {
            let crate_name = existing_crate.name.clone();
            let rejection = AuthRejection::TrustpubCrateMismatch { crate_name };
            record_auth_error(&req, auth::AuthType::Trustpub, None, &rejection);
            return Err(rejection.reject(&req));
        }

        record_auth_success(&req, auth::AuthType::Trustpub, None);

        AuthType::TrustPub(trustpub_data)
    } else {
        let endpoint_scope = match existing_crate {
            Some(_) => EndpointScope::PublishUpdate,
            None => EndpointScope::PublishNew,
        };

        let trustpub_only = existing_crate
            .as_ref()
            .is_some_and(|krate| krate.trustpub_only);

        let auth = AuthCheck::default()
            .with_endpoint_scope(endpoint_scope)
            .for_crate(&metadata.name)
            .require_trustpub(trustpub_only)
            .check(&req, &mut conn)
            .await?;

        AuthType::Regular(Box::new(auth))
    };

    let verified_email_address = if let Some(user) = auth.user() {
        let verified_email_address = Email::verified_for_user(&conn, user.id).await?;
        Some(verified_email_address.ok_or_else(|| verified_email_error(&ctx.config.domain_name))?)
    } else {
        None
    };

    if let Some(user_id) = auth.user_id() {
        // Use a different rate limit whether this is a new or an existing crate.
        let rate_limit_action = match existing_crate {
            Some(_) => LimitedAction::PublishUpdate,
            None => LimitedAction::PublishNew,
        };

        ctx.rate_limiter
            .check_rate_limit(user_id, rate_limit_action, &mut conn)
            .await?;
    }

    let max_upload_size = existing_crate
        .as_ref()
        .and_then(|c| c.max_upload_size())
        .unwrap_or(ctx.config.publish_limits.upload_size);

    let tarball_bytes = read_tarball_bytes(&mut reader, max_upload_size).await?;
    let content_length = tarball_bytes.len() as u64;

    let pkg_name = format!("{}-{version_string}", &*metadata.name);
    let max_unpack_size = std::cmp::max(
        ctx.config.publish_limits.unpack_size,
        max_upload_size as u64,
    );
    let policy = TarballPolicy {
        unpack_size: max_unpack_size,
        entries: Some(ctx.config.publish_limits.tarball_entries),
        metadata_file_size: ctx.config.publish_limits.metadata_file_size,
        compatibility: TarballCompatibility::Strict,
    };
    let tarball_info = process_tarball(&pkg_name, &*tarball_bytes, policy).await?;
    let notable_files = &tarball_info.notable_files;
    notable_files
        .require_existing_sources()
        .and_then(|()| notable_files.require_exact_readme(&tarball_info.manifest))
        .map_err(|error| bad_request(error.to_string()))?;

    // `unwrap()` is safe here since `process_tarball()` validates that
    // we only accept manifests with a `package` section and without
    // inheritance.
    let package = tarball_info.manifest.package.unwrap();
    if package.name != metadata.name {
        let message = format!(
            "metadata name `{}` does not match manifest name `{}`",
            metadata.name, package.name
        );
        return Err(bad_request(message));
    }

    let manifest_version = package.version.map(|it| it.as_local().unwrap()).unwrap();
    if manifest_version != metadata.vers {
        let message = format!(
            "metadata version `{}` does not match manifest version `{manifest_version}`",
            metadata.vers
        );
        return Err(bad_request(message));
    }

    let description = package.description.map(|it| it.as_local().unwrap());
    let mut license = package.license.map(|it| it.as_local().unwrap());
    let license_file = package.license_file.map(|it| it.as_local().unwrap());
    let homepage = package.homepage.map(|it| it.as_local().unwrap());
    let documentation = package.documentation.map(|it| it.as_local().unwrap());
    let repository = package.repository.map(|it| it.as_local().unwrap());
    let rust_version = package.rust_version.map(|rv| rv.as_local().unwrap());
    let edition = package.edition.map(|rv| rv.as_local().unwrap());
    let categories = package
        .categories
        .map(|it| it.as_local().unwrap())
        .unwrap_or_default();

    // Make sure required fields are provided
    fn empty(s: Option<&String>) -> bool {
        s.is_none_or(String::is_empty)
    }

    // It can have up to three elements per below conditions.
    let mut missing = Vec::with_capacity(3);
    if empty(description.as_ref()) {
        missing.push("description");
    }
    if empty(license.as_ref()) && empty(license_file.as_ref()) {
        missing.push("license");
    }
    if !missing.is_empty() {
        let message = missing_metadata_error_message(&missing);
        return Err(bad_request(&message));
    }

    let nul_fields = [
        ("description", contains_nul(description.as_deref())),
        ("homepage", contains_nul(homepage.as_deref())),
        ("documentation", contains_nul(documentation.as_deref())),
        ("repository", contains_nul(repository.as_deref())),
        ("links", contains_nul(package.links.as_deref())),
        ("categories", categories.iter().any(|c| c.contains('\0'))),
    ]
    .into_iter()
    .filter_map(|(field, has_nul)| has_nul.then_some(field))
    .collect::<Vec<_>>();
    if !nul_fields.is_empty() {
        let fields = nul_fields.join(", ");
        return Err(bad_request(format_args!(
            "the following `Cargo.toml` fields must not contain NUL characters: {fields}"
        )));
    }

    if let Some(description) = &description
        && description.len() > MAX_DESCRIPTION_LENGTH
    {
        return Err(bad_request(format!(
            "The `description` is too long. A maximum of {MAX_DESCRIPTION_LENGTH} characters are currently allowed."
        )));
    }

    if let Some(ref license) = license {
        parse_license_expr(license).map_err(|e| bad_request(format_args!(
            "unknown or invalid license expression; \
                see http://opensource.org/licenses for options, \
                and http://spdx.org/licenses/ for their identifiers\n\
                Note: If you have a non-standard license that is not listed by SPDX, \
                use the license-file field to specify the path to a file containing \
                the text of the license.\n\
                See https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields \
                for more information.\n\
                {e}"
        )))?;
    } else if license_file.is_some() {
        // If no license is given, but a license file is given, flag this
        // crate as having a nonstandard license. Note that we don't
        // actually do anything else with license_file currently.
        license = Some(String::from("non-standard"));
    }

    validate_url(homepage.as_deref(), "homepage")?;
    validate_url(documentation.as_deref(), "documentation")?;
    validate_url(repository.as_deref(), "repository")?;
    if let Some(ref rust_version) = rust_version {
        validate_rust_version(rust_version)?;
    }

    let keywords = package
        .keywords
        .map(|it| it.as_local().unwrap())
        .unwrap_or_default();

    if keywords.len() > 5 {
        return Err(bad_request("expected at most 5 keywords per crate"));
    }

    for keyword in keywords.iter() {
        if keyword.len() > 20 {
            return Err(bad_request(format!(
                "\"{keyword}\" is an invalid keyword (keywords must have less than 20 characters)"
            )));
        } else if !Keyword::valid_name(keyword) {
            return Err(bad_request(format!("\"{keyword}\" is an invalid keyword")));
        }
    }

    if categories.len() > 5 {
        return Err(bad_request("expected at most 5 categories per crate"));
    }

    let max_features = existing_crate
        .as_ref()
        .and_then(|c| c.max_features.map(|mf| mf as usize))
        .unwrap_or(ctx.config.publish_limits.features);

    let features = tarball_info.manifest.features.unwrap_or_default();
    let num_features = features.len();
    if num_features > max_features {
        return Err(bad_request(format!(
            "crates.io only allows a maximum number of {max_features} \
                features, but your crate is declaring {num_features} features.\n\
                \n\
                Take a look at https://blog.rust-lang.org/2023/10/26/broken-badges-and-23k-keywords.html \
                to understand why this restriction was introduced.\n\
                \n\
                If you have a use case that requires an increase of this limit, \
                please send us an email to help@crates.io to discuss the details."
        )));
    }

    for (key, values) in features.iter() {
        validate_feature_name(key).map_err(bad_request)?;

        let num_features = values.len();
        if num_features > max_features {
            return Err(bad_request(format!(
                "crates.io only allows a maximum number of {max_features} \
                    features or dependencies that another feature can enable, \
                    but the \"{key}\" feature of your crate is enabling \
                    {num_features} features or dependencies.\n\
                    \n\
                    Take a look at https://blog.rust-lang.org/2023/10/26/broken-badges-and-23k-keywords.html \
                    to understand why this restriction was introduced.\n\
                    \n\
                    If you have a use case that requires an increase of this limit, \
                    please send us an email to help@crates.io to discuss the details."
            )));
        }

        for value in values.iter() {
            validate_feature(value).map_err(bad_request)?;
        }
    }

    let deps = convert_dependencies(
        tarball_info.manifest.dependencies.as_ref(),
        tarball_info.manifest.dev_dependencies.as_ref(),
        tarball_info.manifest.build_dependencies.as_ref(),
        tarball_info.manifest.target.as_ref(),
    );

    let max_dependencies = ctx.config.publish_limits.dependencies;
    if deps.len() > max_dependencies {
        return Err(bad_request(format!(
            "crates.io only allows a maximum number of {max_dependencies} dependencies.\n\
                \n\
                If you have a use case that requires an increase of this limit, \
                please send us an email to help@crates.io to discuss the details."
        )));
    }

    for dep in &deps {
        validate_dependency(dep)?;
    }

    // Create a transaction on the database, if there are no errors,
    // commit the transactions to record a new or updated crate.
    conn.transaction(async |conn| {
        let name = metadata.name;
        let keywords = keywords.iter().map(|s| s.as_str()).collect::<Vec<_>>();
        let categories = categories.iter().map(|s| s.as_str()).collect::<Vec<_>>();

        let persist = NewCrate {
            name: &name,
            description: description.as_deref(),
            homepage: homepage.as_deref(),
            documentation: documentation.as_deref(),
            readme: metadata.readme.as_deref(),
            repository: repository.as_deref(),
            max_upload_size: None,
            max_features: None,
        };

        if is_reserved_name(persist.name, conn).await? {
            return Err(bad_request("cannot upload a crate with a reserved name"));
        }

        let krate = if let Some(existing_crate) = &existing_crate {
            let krate = persist.update(existing_crate.id, conn).await.optional()?;
            krate.ok_or_else(|| {
                let message = format!("crate `{name}` was deleted by another request during the upload");
                custom(StatusCode::CONFLICT, message)
            })?
        } else if let Some(user) = auth.user() {
            let krate = persist.create(conn, user.id).await.optional()?;
            let krate = krate.ok_or_else(|| {
                let message = format!("crate `{name}` was created by another request during the upload, please try again");
                custom(StatusCode::CONFLICT, message)
            })?;

            // The insert waits for concurrent deletions of the crate and then
            // reserves the name until this transaction ends. Checking after the
            // insert therefore can't miss a deletion, unlike checking before it.
            ensure_name_available(&name, conn).await?;

            krate
        } else {
            return Err(internal("Trusted Publishing does not support creating new crates"));
        };

        if let Some(user) = auth.user() {
            let owners = krate.owners(conn).await?;
            if Rights::get(user, &*ctx.github, &owners, &ctx.config.token_encryption).await? < Rights::Publish {
                return Err(custom(StatusCode::FORBIDDEN, MISSING_RIGHTS_ERROR_MESSAGE));
            }
        }

        if krate.name != *name {
            return Err(bad_request(format_args!(
                "crate was previously named `{}`",
                krate.name
            )));
        }

        if let Some(daily_version_limit) = ctx.config.rate_limits.new_versions_daily {
            let published_today = count_versions_published_today(krate.id, conn).await?;
            if published_today >= daily_version_limit as i64 {
                return Err(custom(
                    StatusCode::TOO_MANY_REQUESTS,
                    "You have published too many versions of this crate in the last 24 hours",
                ));
            }
        }

        let lib_name = tarball_info.manifest.lib.as_ref().map(|lib| {
            lib.name
                .clone()
                .unwrap_or_else(|| package.name.replace('-', "_"))
        });

        // https://doc.rust-lang.org/cargo/reference/cargo-targets.html#the-name-field says that
        // the `name` field is required for `bin` targets, so we can ignore `None` values via
        // `filter_map()` here.
        let bin_names = tarball_info.manifest.bin
            .iter()
            .filter_map(|bin| bin.name.as_deref())
            .collect::<Vec<_>>();

        let edition = edition.map(|edition| edition.as_str());

        let tar_sha256 = Sha256::digest(&tarball_bytes);
        let notable_files = VersionNotableFiles(tarball_info.notable_files.into());

        // Persist the new version of this crate
        let new_version = NewVersion::builder(krate.id, &version_string)
            .features(serde_json::to_value(&features)?)
            .maybe_license(license.as_deref())
            // Downcast is okay because the file length must be less than the max upload size
            // to get here, and max upload sizes are way less than i32 max
            .size(content_length as i32)
            .maybe_published_by(auth.user_id())
            .tar_sha256(tar_sha256.as_slice())
            .maybe_links(package.links.as_deref())
            .maybe_rust_version(rust_version.as_deref())
            .has_lib(tarball_info.manifest.lib.is_some())
            .maybe_lib_name(lib_name.as_deref())
            .bin_names(bin_names.as_slice())
            .notable_files(&notable_files)
            .maybe_edition(edition)
            .maybe_description(description.as_deref())
            .maybe_homepage(homepage.as_deref())
            .maybe_documentation(documentation.as_deref())
            .maybe_repository(repository.as_deref())
            .categories(&categories)
            .keywords(&keywords)
            .maybe_trustpub_data(auth.trustpub_data())
            .build();

        let version = new_version.save(conn).await.map_err(|error| {
            use diesel::result::{Error, DatabaseErrorKind};
            match error {
                Error::DatabaseError(DatabaseErrorKind::UniqueViolation, _) =>
                    duplicate_version_error(new_version.num_no_build),
                error => error.into(),
            }
        })?;

        if let Some(email_address) = verified_email_address {
            versions_published_by::insert(version.id, &email_address, conn).await?;
        }

        if let AuthType::Regular(auth) = &auth {
            NewVersionOwnerAction::builder()
                .version_id(version.id)
                .user_id(auth.user().id)
                .maybe_api_token_id(auth.api_token_id())
                .action(VersionAction::Publish)
                .build()
                .insert(conn)
                .await?;
        }

        // Link this new version to all dependencies
        add_dependencies(conn, &deps, version.id).await?;

        let existing_default_version = default_versions::table
            .inner_join(versions::table)
            .filter(default_versions::crate_id.eq(krate.id))
            .select((DefaultVersion::as_select(), default_versions::num_versions))
            .first::<(DefaultVersion, Option<i32>)>(conn)
            .await
            .optional()?;

        let num_versions = existing_default_version.as_ref().and_then(|t| t.1).unwrap_or_default();
        let mut default_version = None;
        // Upsert the `default_value` determined by the existing `default_value` and the
        // published version. Note that this could potentially write an outdated version
        // (although this should not happen regularly), as we might be comparing to an
        // outdated value. The initial record will be handled by the trigger function.
        //
        // Compared to only using a background job, this prevents us from getting into a
        // situation where a crate exists in the `crates` table but doesn't have a default
        // version in the `default_versions` table.
        if let Some((existing_default_version, _)) = &existing_default_version {
            let published_default_version = DefaultVersion {
                id: version.id,
                num: semver,
                yanked: false,
            };

            if existing_default_version < &published_default_version {
                diesel::update(default_versions::table)
                    .filter(default_versions::crate_id.eq(krate.id))
                    .set(default_versions::version_id.eq(version.id))
                    .execute(conn)
                    .await?;
            } else {
                default_version = Some(existing_default_version.num.to_string());
            }

            // Update the default version asynchronously in a background job
            // to ensure correctness and eventual consistency.
            UpdateDefaultVersion::new(krate.id).enqueue(conn).await?;
        }

        // Update all keywords for this crate
        Keyword::update_crate(conn, krate.id, &keywords).await?;

        // Update all categories for this crate, collecting any invalid categories
        // in order to be able to return an error to the user.
        let unknown_categories = Category::update_crate(conn, krate.id, &categories).await?;
        if !unknown_categories.is_empty() {
            let unknown_categories = unknown_categories.join(", ");
            let domain = &ctx.config.domain_name;
            return Err(bad_request(format!("The following category slugs are not currently supported on crates.io: {unknown_categories}\n\nSee https://{domain}/category_slugs for a list of supported slugs.")));
        }

        let top_versions = krate.top_versions(conn).await?;

        let downloads: i64 = crate_downloads::table.select(crate_downloads::downloads)
            .filter(crate_downloads::crate_id.eq(krate.id))
            .first(conn)
            .await?;

        let pkg_path_in_vcs = tarball_info.vcs_info.map(|info| info.path_in_vcs);

        if let Some(readme) = metadata.readme && !readme.is_empty() {
            jobs::RenderAndUploadReadme::new(
                version.id,
                readme,
                metadata
                    .readme_file
                    .unwrap_or_else(|| String::from("README.md")),
                repository,
                pkg_path_in_vcs,
            ).enqueue(conn).await?;
        }

        // Upload crate tarball
        let key = StorageKey::for_crate_file(&krate.name, &version_string);
        ctx.storage.upload(&key, tarball_bytes.into())
            .await
            .map_err(|e| internal(format!("failed to upload crate: {e}")))?;

        let sync_git_index = async {
            if ctx.config.sync_git_index {
                let git_index_job = jobs::SyncToGitIndex::new(&krate.name);
                git_index_job.enqueue(&*conn).await?;
            }
            Ok(())
        };

        let sparse_index_job = jobs::SyncToSparseIndex::new(&krate.name);
        let publish_notifications_job = SendPublishNotificationsJob::new(version.id);
        let crate_feed_job = jobs::rss::SyncCrateFeed::new(krate.name.clone());
        let updates_feed_job = jobs::rss::SyncUpdatesFeed;
        let analyze_crate_file_job = AnalyzeCrateFile::new(version.id);
        let build_crate_zip_job = BuildCrateZip::new(version.id);

        tokio::try_join!(
            sync_git_index,
            sparse_index_job.enqueue(&*conn),
            publish_notifications_job.enqueue(&*conn),
            build_crate_zip_job.enqueue(&*conn),
            enqueue_or_log(&crate_feed_job, &*conn),
            enqueue_or_log(&updates_feed_job, &*conn),
            enqueue_or_log(&analyze_crate_file_job, &*conn),
        )?;

        // Enqueue OG image generation job if not handled by UpdateDefaultVersion
        if existing_default_version.is_none() {
            let og_image_job = GenerateOgImage::new(krate.name.clone());
            if let Err(error) = og_image_job.enqueue(&*conn).await {
                error!("Failed to enqueue `GenerateOgImage` job: {error}");
            }
        };

        // Experiment: check new crates for potential typosquatting.
        if existing_crate.is_none() {
            let crates_feed_job = jobs::rss::SyncCratesFeed;
            let typosquat_job = CheckTyposquat::new(&krate.name);

            tokio::try_join!(
                enqueue_or_log(&crates_feed_job, &*conn),
                enqueue_or_log(&typosquat_job, &*conn),
            )?;
        }

        // The `other` field on `PublishWarnings` was introduced to handle a temporary warning
        // that is no longer needed. As such, crates.io currently does not return any `other`
        // warnings at this time, but if we need to, the field is available.
        let warnings = PublishWarnings {
            invalid_categories: vec![],
            invalid_badges: vec![],
            other: vec![],
        };

        Ok(Json(GoodCrate {
            krate: EncodableCrate::from_minimal(
                krate,
                default_version.or(Some(version_string)).as_deref(),
                num_versions,
                Some(false),
                Some(&top_versions),
                false,
                downloads,
                None,
            ),
            warnings,
        }))
    }).await
}

/// Enqueues a background job, logging any error instead of propagating it.
///
/// Used for jobs whose failure should not abort the publish flow.
async fn enqueue_or_log<J: BackgroundJob>(
    job: &J,
    conn: &AsyncPgConnection,
) -> QueryResult<Option<i64>> {
    job.enqueue(conn).await.or_else(|error| {
        error!("Failed to enqueue `{}` job: {error}", J::JOB_NAME);
        Ok(None)
    })
}

/// Counts the number of versions for `crate_id` that were published within
/// the last 24 hours.
async fn count_versions_published_today(
    crate_id: i32,
    mut conn: &AsyncPgConnection,
) -> QueryResult<i64> {
    use diesel::dsl::{IntervalDsl, now};

    versions::table
        .filter(versions::crate_id.eq(crate_id))
        .filter(versions::created_at.gt(now.into_sql::<Timestamptz>() - 24.hours()))
        .count()
        .get_result(&mut conn)
        .await
}

#[instrument(skip_all)]
async fn read_json_metadata<R: AsyncRead + Unpin>(
    reader: &mut R,
    max_length: u32,
) -> Result<PublishMetadata, BoxedAppError> {
    let json_len = reader
        .read_u32_le()
        .await
        .map_err(|e| map_body_read_error(e, "invalid metadata length"))?;

    if json_len > max_length {
        let message = "JSON metadata blob too large";
        return Err(custom(StatusCode::PAYLOAD_TOO_LARGE, message));
    }

    let mut json_bytes = vec![0; json_len as usize];
    reader.read_exact(&mut json_bytes).await.map_err(|e| {
        let message = format_args!("invalid metadata length for remaining payload: {json_len}");
        map_body_read_error(e, message)
    })?;

    serde_json::from_slice(&json_bytes)
        .map_err(|e| bad_request(format_args!("invalid upload request: {e}")))
}

#[instrument(skip_all)]
async fn read_tarball_bytes<R: AsyncRead + Unpin>(
    reader: &mut R,
    max_length: u32,
) -> Result<Bytes, BoxedAppError> {
    let tarball_len = reader
        .read_u32_le()
        .await
        .map_err(|e| map_body_read_error(e, "invalid tarball length"))?;

    if tarball_len > max_length {
        let message = format!("max upload size is: {max_length}");
        return Err(custom(StatusCode::PAYLOAD_TOO_LARGE, message));
    }

    let mut tarball_bytes = vec![0; tarball_len as usize];
    reader.read_exact(&mut tarball_bytes).await.map_err(|e| {
        let message = format_args!("invalid tarball length for remaining payload: {tarball_len}");
        map_body_read_error(e, message)
    })?;

    Ok(Bytes::from(tarball_bytes))
}

/// Maps failures while reading the publish request body to client errors.
fn map_body_read_error(error: std::io::Error, incomplete_length: impl ToString) -> BoxedAppError {
    if error.kind() == std::io::ErrorKind::UnexpectedEof {
        bad_request(incomplete_length)
    } else {
        bad_request("failed to read request body")
    }
}

/// Returns an error if a crate with this name was deleted recently and the name
/// can't be reused yet.
async fn ensure_name_available(name: &str, mut conn: &AsyncPgConnection) -> AppResult<()> {
    let deleted_crate: Option<(String, Timestamp)> = deleted_crates::table
        .filter(canon_crate_name(deleted_crates::name).eq(canon_crate_name(name)))
        .filter(deleted_crates::available_at.gt(Timestamp::now()))
        .select((deleted_crates::name, deleted_crates::available_at))
        .first(&mut conn)
        .await
        .optional()?;

    if let Some((name, available_at)) = deleted_crate {
        let available_at = available_at.strftime("%FT%TZ");
        return Err(bad_request(format!(
            "A crate with the name `{name}` was recently deleted. Reuse of this name will be available after {available_at}."
        )));
    }

    Ok(())
}

#[instrument(skip_all)]
async fn is_reserved_name(name: &str, mut conn: &AsyncPgConnection) -> QueryResult<bool> {
    select(exists(reserved_crate_names::table.filter(
        canon_crate_name(reserved_crate_names::name).eq(canon_crate_name(name)),
    )))
    .get_result(&mut conn)
    .await
}

fn validate_url(url: Option<&str>, field: &str) -> AppResult<()> {
    let Some(url) = url else {
        return Ok(());
    };

    // Manually check the string, as `Url::parse` may normalize relative URLs
    // making it difficult to ensure that both slashes are present.
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(bad_request(format_args!(
            "URL for field `{field}` must begin with http:// or https:// (url: {url})"
        )));
    }

    // Ensure the entire URL parses as well
    Url::parse(url)
        .map_err(|_| bad_request(format_args!("`{field}` is not a valid url: `{url}`")))?;
    Ok(())
}

fn contains_nul(value: Option<&str>) -> bool {
    value.is_some_and(|value| value.contains('\0'))
}

fn missing_metadata_error_message(missing: &[&str]) -> String {
    format!(
        "missing or empty metadata fields: {}. Please \
         see https://doc.rust-lang.org/cargo/reference/manifest.html for \
         more information on configuring these fields",
        missing.join(", ")
    )
}

fn duplicate_version_error(version: &str) -> BoxedAppError {
    bad_request(format!("crate version `{version}` is already uploaded"))
}

fn validate_rust_version(value: &str) -> AppResult<()> {
    match semver::VersionReq::parse(value) {
        // Exclude semver operators like `^` and pre-release identifiers
        Ok(_) if value.chars().all(|c| c.is_ascii_digit() || c == '.') => Ok(()),
        Ok(_) | Err(..) => Err(bad_request(
            "failed to parse `Cargo.toml` manifest file\n\ninvalid `rust-version` value",
        )),
    }
}

fn verified_email_error(domain: &str) -> BoxedAppError {
    bad_request(format!(
        "A verified email address is required to publish crates to crates.io. \
        Visit https://{domain}/settings/profile to set and verify your email address.",
    ))
}

fn convert_dependencies(
    normal_deps: Option<&DepsSet>,
    dev_deps: Option<&DepsSet>,
    build_deps: Option<&DepsSet>,
    targets: Option<&TargetDepsSet>,
) -> Vec<EncodableCrateDependency> {
    use DependencyKind as Kind;

    let mut result = vec![];

    let mut add = |deps_set: &DepsSet, kind: Kind, target: Option<&str>| {
        for (name, dep) in deps_set {
            result.push(convert_dependency(name, dep, kind, target));
        }
    };

    if let Some(deps) = normal_deps {
        add(deps, Kind::Normal, None);
    }
    if let Some(deps) = dev_deps {
        add(deps, Kind::Dev, None);
    }
    if let Some(deps_set) = build_deps {
        add(deps_set, Kind::Build, None);
    }
    if let Some(target_deps_set) = targets {
        for (target, deps) in target_deps_set {
            add(&deps.dependencies, Kind::Normal, Some(target));
            add(&deps.dev_dependencies, Kind::Dev, Some(target));
            add(&deps.build_dependencies, Kind::Build, Some(target));
        }
    }

    result
}

fn convert_dependency(
    name: &str,
    dep: &Dependency,
    kind: DependencyKind,
    target: Option<&str>,
) -> EncodableCrateDependency {
    let details = dep.detail();

    // Normalize version requirement with a `parse()` and `to_string()` cycle.
    //
    // If the value can't be parsed the `validate_dependency()` fn will return
    // an error later in the call chain. Parsing the value twice is a bit
    // wasteful, but we can clean this up later.
    let req = semver::VersionReq::parse(dep.req())
        .map(|req| req.to_string())
        .unwrap_or_else(|_| dep.req().to_string());

    let (crate_name, explicit_name_in_toml) = match details.and_then(|it| it.package.clone()) {
        None => (name.to_string(), None),
        Some(package) => (package, Some(name.to_string())),
    };

    let optional = details.and_then(|it| it.optional).unwrap_or(false);
    let default_features = details.and_then(|it| it.default_features).unwrap_or(true);
    let features = details
        .and_then(|it| it.features.clone())
        .unwrap_or_default();
    let registry = details.and_then(|it| it.registry.clone());

    EncodableCrateDependency {
        name: crate_name,
        version_req: req,
        optional,
        default_features,
        features,
        target: target.map(ToString::to_string),
        kind: Some(kind),
        explicit_name_in_toml,
        registry,
    }
}

pub fn validate_dependency(dep: &EncodableCrateDependency) -> AppResult<()> {
    validate_crate_name("dependency", &dep.name).map_err(bad_request)?;

    for feature in &dep.features {
        validate_feature(feature).map_err(bad_request)?;
    }

    if let Some(registry) = &dep.registry
        && !registry.is_empty()
    {
        return Err(bad_request(format_args!(
            "Dependency `{}` is hosted on another registry. Cross-registry dependencies are not permitted on crates.io.",
            dep.name
        )));
    }

    match semver::VersionReq::parse(&dep.version_req) {
        Err(_) => {
            return Err(bad_request(format_args!(
                "\"{}\" is an invalid version requirement",
                dep.version_req
            )));
        }
        Ok(req) if req == semver::VersionReq::STAR => {
            return Err(bad_request(format_args!(
                "wildcard (`*`) dependency constraints are not allowed \
                on crates.io. Crate with this problem: `{}` See https://doc.rust-lang.org/cargo/faq.html#can-\
                libraries-use--as-a-version-for-their-dependencies for more \
                information",
                dep.name
            )));
        }
        _ => {}
    }

    if let Some(toml_name) = &dep.explicit_name_in_toml {
        validate_dependency_name(toml_name).map_err(bad_request)?;
    }

    Ok(())
}

#[instrument(skip_all)]
pub async fn add_dependencies(
    conn: &mut AsyncPgConnection,
    deps: &[EncodableCrateDependency],
    version_id: i32,
) -> AppResult<()> {
    use diesel::insert_into;

    let crate_ids = crates::table
        .select((crates::name, crates::id))
        .filter(crates::name.eq_any(deps.iter().map(|d| &d.name)))
        .load_stream::<(String, i32)>(conn)
        .await?
        .try_fold(HashMap::new(), |mut map, (name, id)| {
            map.insert(name, id);
            futures_util::future::ready(Ok(map))
        })
        .await?;

    let new_dependencies = deps
        .iter()
        .map(|dep| {
            // Match only identical names to ensure the index always references the original crate name
            let Some(&crate_id) = crate_ids.get(&dep.name) else {
                return Err(bad_request(format_args!(
                    "no known crate named `{}`",
                    dep.name
                )));
            };

            Ok((
                dependencies::version_id.eq(version_id),
                dependencies::crate_id.eq(crate_id),
                dependencies::req.eq(dep.version_req.to_string()),
                dependencies::kind.eq(dep.kind.unwrap_or(DependencyKind::Normal)),
                dependencies::optional.eq(dep.optional),
                dependencies::default_features.eq(dep.default_features),
                dependencies::features.eq(&dep.features),
                dependencies::target.eq(dep.target.as_deref()),
                dependencies::explicit_name.eq(dep.explicit_name_in_toml.as_deref()),
            ))
        })
        .collect::<Result<Vec<_>, _>>()?;

    insert_into(dependencies::table)
        .values(&new_dependencies)
        .execute(conn)
        .await?;

    Ok(())
}

impl From<TarballError> for BoxedAppError {
    fn from(error: TarballError) -> Self {
        match error {
            TarballError::Malformed(_err) => {
                bad_request("uploaded tarball is malformed or too large when decompressed")
            }
            TarballError::IO(_) => bad_request("uploaded tarball is malformed"),
            TarballError::TooManyEntries { max } => {
                bad_request(format!("uploaded tarball contains more than {max} entries"))
            }
            TarballError::InvalidPath(path) => bad_request(format!("invalid path found: {path}")),
            error @ (TarballError::UnsupportedPathCharacter { .. }
            | TarballError::TrailingDotOrSpace(_)
            | TarballError::PathComponentTooLong(_)
            | TarballError::PathTooLong(_)
            | TarballError::Decode(_)
            | TarballError::UnexpectedEntry { .. }
            | TarballError::TrailingData
            | TarballError::DuplicatePath(_)
            | TarballError::FileDirectoryConflict(_)
            | TarballError::MetadataFileTooLarge { .. }) => bad_request(error.to_string()),
            TarballError::MissingManifest => {
                bad_request("uploaded tarball is missing a `Cargo.toml` manifest file")
            }
            TarballError::IncorrectlyCasedManifest(name) => bad_request(format!(
                "uploaded tarball is missing a `Cargo.toml` manifest file; `{name}` was found, but must be named `Cargo.toml` with that exact casing",
                name = name.to_string_lossy(),
            )),
            TarballError::TooManyManifests(paths) => {
                let paths = paths
                    .into_iter()
                    .map(|path| {
                        path.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned()
                    })
                    .collect::<Vec<_>>()
                    .join("`, `");
                bad_request(format!(
                    "uploaded tarball contains more than one `Cargo.toml` manifest file; found `{paths}`"
                ))
            }
            TarballError::InvalidManifest(err) => bad_request(format!(
                "failed to parse `Cargo.toml` manifest file\n\n{err}"
            )),
            TarballError::InvalidNotableFiles(err) => bad_request(err.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{missing_metadata_error_message, validate_url};
    use claims::assert_err;

    #[test]
    fn deny_relative_urls() {
        assert_err!(validate_url(Some("https:/example.com/home"), "homepage"));
    }

    #[test]
    fn missing_metadata_error_message_test() {
        assert_eq!(
            missing_metadata_error_message(&["a"]),
            "missing or empty metadata fields: a. Please see https://doc.rust-lang.org/cargo/reference/manifest.html for more information on configuring these fields"
        );
        assert_eq!(
            missing_metadata_error_message(&["a", "b"]),
            "missing or empty metadata fields: a, b. Please see https://doc.rust-lang.org/cargo/reference/manifest.html for more information on configuring these fields"
        );
        assert_eq!(
            missing_metadata_error_message(&["a", "b", "c"]),
            "missing or empty metadata fields: a, b, c. Please see https://doc.rust-lang.org/cargo/reference/manifest.html for more information on configuring these fields"
        );
    }
}
