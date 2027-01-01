/**
 * This file is auto-generated. Do not edit manually.
 *
 * Run `pnpm --filter @crates-io/api-client regenerate` to update this file.
 */

export interface paths {
    "/api/private/session": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        /** End the current session. */
        delete: operations["end_session"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/private/session/authorize": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /**
         * Complete authentication flow.
         * @description This route is called from the GitHub API OAuth flow after the user accepted or rejected
         *     the data access permissions. It will check the `state` parameter and then call the GitHub API
         *     to exchange the temporary `code` for an API token. Existing crates.io users are signed in.
         *     New users must complete signup when explicit signup is enabled and are created immediately
         *     otherwise.
         *
         *     see <https://developer.github.com/v3/oauth/#github-redirects-back-to-your-site>
         */
        post: operations["authorize_session"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/private/session/begin": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /**
         * Begin authentication flow.
         * @description This route will return an authorization URL for the GitHub OAuth flow including the crates.io
         *     `client_id` and a randomly generated `state` secret.
         *
         *     see <https://developer.github.com/v3/oauth/#redirect-users-to-request-github-access>
         */
        post: operations["begin_session"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/private/session/signup": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Load the GitHub account details for a pending signup.
         * @description The encrypted GitHub token remains in the signed session cookie and is never returned to the
         *     frontend. Missing, malformed, and expired signup state require restarting GitHub
         *     authentication.
         */
        get: operations["get_pending_signup"];
        put?: never;
        /** Complete a pending signup. */
        post: operations["complete_pending_signup"];
        /** Cancel a pending signup. */
        delete: operations["delete_pending_signup"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/categories": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List all categories. */
        get: operations["list_categories"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/categories/{category}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Get category metadata. */
        get: operations["find_category"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/category_slugs": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List all available category slugs. */
        get: operations["list_category_slugs"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/confirm/{email_token}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        /** Marks the email belonging to the given token as verified. */
        put: operations["confirm_user_email"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crate_owner_invitations": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * List crate owner invitations for a crate or user.
         * @description Only pending invitations that haven't expired are returned.
         *
         *     Listing the invitations of a user accepts cookie authentication or API
         *     tokens with the `crate-owner-invitations` scope. Legacy tokens without
         *     scopes are refused. Tokens with crate scopes only see invitations for
         *     matching crates.
         *
         *     Listing the invitations of a crate accepts cookie authentication or API
         *     tokens with the `change-owners` scope and a crate scope that matches the
         *     crate. Legacy tokens without scopes are refused.
         */
        get: operations["list_crate_owner_invitations"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crate_owner_invitations/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        /**
         * Accept, decline or revoke a crate owner invitation.
         * @description Only the invitee can accept or decline an invitation. This accepts cookie
         *     authentication or API tokens with the `crate-owner-invitations` scope and a
         *     crate scope that matches the invitation's crate.
         *
         *     Any user owner of the crate can revoke the invitation. This accepts cookie
         *     authentication or API tokens with the `change-owners` scope and a crate
         *     scope that matches the invitation's crate. Team owners are refused.
         *
         *     Legacy tokens without scopes are refused.
         */
        patch: operations["update_crate_owner_invitation"];
        trace?: never;
    };
    "/api/v1/crates": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Returns a list of crates.
         * @description Called in a variety of scenarios in the front end, including:
         *     - Alphabetical listing of crates
         *     - List of crates under a specific owner
         *     - Listing a user's followed crates
         *
         *     When sorting by relevance, only the first 1000 results can be accessed, even
         *     though `meta.total` may report a higher number of matching crates.
         */
        get: operations["list_crates"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/new": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Gets crate metadata (for the `new` crate).
         * @description This endpoint works around a small limitation in `axum` and is delegating
         *     to the `GET /api/v1/crates/{name}` endpoint internally.
         */
        get: operations["find_new_crate"];
        /**
         * Publishes a new crate/version.
         * @description Used by `cargo publish` to publish a new crate or to publish a new version of an
         *     existing crate.
         */
        put: operations["publish"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Gets crate metadata. */
        get: operations["find_crate"];
        put?: never;
        post?: never;
        /**
         * Delete a crate.
         * @description The crate is immediately deleted from the database, and with a small delay
         *     from the git and sparse index, and the crate file storage.
         *
         *     The crate can only be deleted by the owner of the crate, and only if the
         *     crate has been published for less than 72 hours, or if the crate has a
         *     single owner, has been downloaded less than 1000 times for each month it has
         *     been published, and is not depended upon by any other crate on crates.io.
         */
        delete: operations["delete_crate"];
        options?: never;
        head?: never;
        /** Updates crate settings. */
        patch: operations["update_crate"];
        trace?: never;
    };
    "/api/v1/crates/{name}/downloads": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Get the download counts for a crate.
         * @description This includes the per-day downloads for the last 90 days and for the
         *     latest 5 versions plus the sum of the rest.
         */
        get: operations["get_crate_downloads"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/follow": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        /** Follow a crate. */
        put: operations["follow_crate"];
        post?: never;
        /** Unfollow a crate. */
        delete: operations["unfollow_crate"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/following": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Check if a crate is followed. */
        get: operations["get_following_crate"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/owner_team": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Lists team owners of a crate. */
        get: operations["get_team_owners"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/owner_user": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Lists user owners of a crate. */
        get: operations["get_user_owners"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/owners": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Lists crate owners. */
        get: operations["list_owners"];
        /**
         * Adds crate owners.
         * @description Supported owner names:
         *     - `username` for a crates.io user, with confirmation for ambiguous or mismatched accounts.
         *     - `crates.io:username` for a crates.io user.
         *     - `github:username` for a GitHub user.
         *     - `github:org:team` for a GitHub organization team.
         */
        put: operations["add_owners"];
        post?: never;
        /**
         * Removes crate owners.
         * @description Supported owner names:
         *     - `username` for a crates.io or GitHub user, if the owner selection is unambiguous.
         *     - `crates.io:username` for a crates.io user.
         *     - `github:username` for a GitHub user.
         *     - `github:org:team` for a GitHub organization team.
         */
        delete: operations["remove_owners"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/reverse_dependencies": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Lists reverse dependencies of a crate. */
        get: operations["list_reverse_dependencies"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/versions": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List all versions of a crate. */
        get: operations["list_versions"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Get crate version metadata. */
        get: operations["find_version"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        /**
         * Update a crate version.
         * @description This endpoint allows updating the `yanked` state of a version, including a yank message.
         */
        patch: operations["update_version"];
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/authors": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Get crate version authors.
         * @deprecated
         * @description This endpoint was deprecated by [RFC #3052](https://github.com/rust-lang/rfcs/pull/3052)
         *     and returns an empty list for backwards compatibility reasons.
         */
        get: operations["get_version_authors"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/dependencies": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Get crate version dependencies.
         * @description This information can also be obtained directly from the index.
         *
         *     In addition to returning cached data from the index, this returns
         *     fields for `id`, `version_id`, and `downloads` (which appears to always
         *     be 0)
         */
        get: operations["get_version_dependencies"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/download": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Download a crate version.
         * @description This returns a URL to the location where the crate is stored.
         */
        get: operations["download_version"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/downloads": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Get the download counts for a crate version.
         * @description This includes the per-day downloads for the last 90 days.
         */
        get: operations["get_version_downloads"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/readme": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Get the readme of a crate version. */
        get: operations["get_version_readme"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/rebuild_docs": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Trigger a rebuild for the crate documentation on docs.rs. */
        post: operations["rebuild_version_docs"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/unyank": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        /** Unyank a crate version. */
        put: operations["unyank_version"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/crates/{name}/{version}/yank": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        /**
         * Yank a crate version.
         * @description This does not delete a crate version, it makes the crate
         *     version accessible only to crates that already have a
         *     `Cargo.lock` containing this version.
         *
         *     Notes:
         *
         *     Version deletion is not implemented to avoid breaking builds,
         *     and the goal of yanking a crate is to prevent crates
         *     beginning to depend on the yanked crate version.
         */
        delete: operations["yank_version"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/keywords": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List all keywords. */
        get: operations["list_keywords"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/keywords/{keyword}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Get keyword metadata. */
        get: operations["find_keyword"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/me": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Get the currently authenticated user. */
        get: operations["get_authenticated_user"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/me/crate_owner_invitations/accept/{token}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        /** Accept a crate owner invitation with a token. */
        put: operations["accept_crate_owner_invitation_with_token"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/me/crate_owner_invitations/{crate_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        /**
         * Accept or decline a crate owner invitation.
         * @deprecated
         * @description This endpoint is deprecated. Use `PATCH /api/v1/crate_owner_invitations/{id}` instead.
         */
        put: operations["handle_crate_owner_invitation"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/me/email_notifications": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        /**
         * Update email notification settings for the authenticated user.
         * @deprecated
         * @description This endpoint was implemented for an experimental feature that was never
         *     fully implemented. It is now deprecated and will be removed in the future.
         */
        put: operations["update_email_notifications"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/me/tokens": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List all API tokens of the authenticated user. */
        get: operations["list_api_tokens"];
        /** Create a new API token. */
        put: operations["create_api_token"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/me/tokens/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Find API token by id. */
        get: operations["find_api_token"];
        put?: never;
        post?: never;
        /** Revoke API token. */
        delete: operations["revoke_api_token"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/me/updates": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List versions of crates that the authenticated user follows. */
        get: operations["get_authenticated_user_updates"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/orgs/{org}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Find teams by organization that crates.io knows about.
         * @description Specify the organization with `service:org_name`. For example, to list all GitHub teams in the
         *     `rust-lang` organization, specify `github:rust-lang`. If there are no teams for the specified
         *     organization, this returns an empty list.
         */
        get: operations["find_teams"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/site_metadata": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Get crates.io metadata.
         * @description Returns the current deployed commit SHA1 (or `unknown`), and whether the
         *     system is in read-only mode.
         */
        get: operations["get_site_metadata"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/summary": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Get front page data.
         * @description This endpoint returns a summary of the most important data for the front
         *     page of crates.io.
         */
        get: operations["get_summary"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/teams/{team}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Find team by login. */
        get: operations["find_team"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/tokens/current": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        /**
         * Revoke the current API token.
         * @description This endpoint revokes the API token that is used to authenticate
         *     the request.
         *
         *     Any API token can be used, regardless of its endpoint and crate scopes.
         */
        delete: operations["revoke_current_api_token"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/trusted_publishing/github_configs": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List Trusted Publishing configurations for GitHub Actions. */
        get: operations["list_trustpub_github_configs"];
        put?: never;
        /** Create a new Trusted Publishing configuration for GitHub Actions. */
        post: operations["create_trustpub_github_config"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/trusted_publishing/github_configs/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        /** Delete Trusted Publishing configuration for GitHub Actions. */
        delete: operations["delete_trustpub_github_config"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/trusted_publishing/gitlab_configs": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** List Trusted Publishing configurations for GitLab CI/CD. */
        get: operations["list_trustpub_gitlab_configs"];
        put?: never;
        post: operations["create_trustpub_gitlab_config"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/trusted_publishing/gitlab_configs/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        /** Delete Trusted Publishing configuration for GitLab CI/CD. */
        delete: operations["delete_trustpub_gitlab_config"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/trusted_publishing/tokens": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        /** Exchange an OIDC token for a temporary access token. */
        post: operations["exchange_trustpub_token"];
        /**
         * Revoke a temporary access token.
         * @description The access token is expected to be passed in the `Authorization` header
         *     as a `Bearer` token, similar to how it is used in the publish endpoint.
         */
        delete: operations["revoke_trustpub_token"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/users/{id}/resend": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        /** Regenerate and send an email verification token. */
        put: operations["resend_email_verification"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/users/{id}/stats": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /**
         * Get user stats.
         * @description This currently only returns the total number of downloads for crates owned
         *     by the user.
         */
        get: operations["get_user_stats"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/api/v1/users/{user}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        /** Find user by login. */
        get: operations["find_user"];
        /**
         * Update user settings.
         * @description This endpoint allows users to update their email address and publish notifications settings.
         *
         *     The `id` parameter needs to match the ID of the currently authenticated user.
         */
        put: operations["update_user"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
}
export type webhooks = Record<string, never>;
export interface components {
    schemas: {
        /** @description The JSON envelope returned for API errors. */
        ApiErrorResponse: {
            /** @description The errors that prevented the request from succeeding. */
            errors: {
                /** @description A description of the error. */
                detail: string;
            }[];
        };
        /** @description The model representing a row in the `api_tokens` database table. */
        ApiToken: {
            /**
             * @description `None` or a list of crate scope patterns (see RFC #2947).
             * @example [
             *       "serde"
             *     ]
             */
            crate_scopes: string[] | null;
            /**
             * Format: date-time
             * @description The date and time when the token was created.
             * @example 2017-01-06T14:23:11Z
             */
            created_at: string;
            /**
             * @description A list of endpoint scopes or `None` for the `legacy` endpoint scope (see RFC #2947).
             * @example [
             *       "publish-update"
             *     ]
             */
            endpoint_scopes: components["schemas"]["EndpointScope"][] | null;
            /**
             * Format: date-time
             * @description The date and time when the token will expire, or `null`.
             * @example 2030-10-26T11:32:12Z
             */
            expired_at: string | null;
            /**
             * Format: int32
             * @description An opaque unique identifier for the token.
             * @example 42
             */
            id: number;
            /**
             * Format: date-time
             * @description The date and time when the token was last used.
             * @example 2021-10-26T11:32:12Z
             */
            last_used_at: string | null;
            /**
             * @description The name of the token.
             * @example Example API Token
             */
            name: string;
        };
        ApiTokenWithToken: components["schemas"]["ApiToken"] & {
            /**
             * @description The plaintext API token.
             *
             *     Only available when the token is created.
             * @example a1b2c3d4e5f6g7h8i9j0
             */
            token: string;
        };
        AuthenticatedUser: {
            /**
             * @description The user's avatar URL, if set.
             * @example https://avatars2.githubusercontent.com/u/1234567?v=4
             */
            avatar: string | null;
            /**
             * Format: date-time
             * @description The date and time the user was created.
             *
             *     For users created before June 19, 2026, the creation time will be the
             *     time the user's GitHub account was created. If the GitHub account was
             *     deleted before June 19, 2026, this field will be empty.
             */
            created_at: string | null;
            /**
             * @description The user's email address, if set.
             * @example kate@morgan.dev
             */
            email: string | null;
            /**
             * @description Whether the user's email address verification email has been sent.
             * @example true
             */
            email_verification_sent: boolean;
            /**
             * @description Whether the user's email address has been verified.
             * @example true
             */
            email_verified: boolean;
            /**
             * Format: int32
             * @description An opaque identifier for the user.
             * @example 42
             */
            id: number;
            /**
             * @description Whether the user is a crates.io administrator.
             * @example false
             */
            is_admin: boolean;
            /**
             * @description The user's login name.
             * @example ghost
             */
            login: string;
            /**
             * @description The user's display name, if set.
             * @example Kate Morgan
             */
            name: string | null;
            /**
             * @description Whether the user has opted in to receive publish notifications via email.
             * @example true
             */
            publish_notifications: boolean;
            /**
             * @deprecated
             * @description The user's GitHub profile URL.
             * @example https://github.com/ghost
             */
            url: string;
        };
        Category: {
            /**
             * @description The name of the category.
             * @example Game development
             */
            category: string;
            /**
             * Format: int32
             * @description The total number of crates that have this category.
             * @example 42
             */
            crates_cnt: number;
            /**
             * Format: date-time
             * @description The date and time this category was created.
             * @example 2019-12-13T13:46:41Z
             */
            created_at: string;
            /**
             * @description A description of the category.
             * @example Libraries for creating games.
             */
            description: string;
            /**
             * @description An opaque identifier for the category.
             * @example game-development
             */
            id: string;
            /**
             * @description The parent categories of this category.
             *
             *     This field is only present when the category details are queried,
             *     but not when listing categories.
             * @example []
             */
            parent_categories?: components["schemas"]["Category"][];
            /**
             * @description The "slug" of the category.
             *
             *     See <https://crates.io/category_slugs>.
             * @example game-development
             */
            slug: string;
            /**
             * @description The subcategories of this category.
             *
             *     This field is only present when the category details are queried,
             *     but not when listing categories.
             * @example []
             */
            subcategories?: components["schemas"]["Category"][];
        };
        Crate: {
            /**
             * @deprecated
             * @example []
             */
            badges: Record<string, never>[];
            /**
             * @description The list of categories belonging to this crate.
             * @example null
             */
            categories: string[] | null;
            /**
             * Format: date-time
             * @description The date and time this crate was created.
             * @example 2019-12-13T13:46:41Z
             */
            created_at: string;
            /**
             * @description The "default" version of this crate.
             *
             *     This version will be displayed by default on the crate's page.
             * @example 1.3.0
             */
            default_version: string | null;
            /**
             * @description Description of the crate.
             * @example A generic serialization/deserialization framework
             */
            description: string | null;
            /**
             * @description The URL to the crate's documentation, if set.
             * @example https://docs.rs/serde
             */
            documentation: string | null;
            /**
             * Format: int64
             * @description The total number of downloads for this crate.
             * @example 123456789
             */
            downloads: number;
            /**
             * @deprecated
             * @description Whether the crate name was an exact match.
             */
            exact_match: boolean;
            /**
             * @description The URL to the crate's homepage, if set.
             * @example https://serde.rs
             */
            homepage: string | null;
            /**
             * @description An opaque identifier for the crate.
             * @example serde
             */
            id: string;
            /**
             * @description The list of keywords belonging to this crate.
             * @example null
             */
            keywords: string[] | null;
            /** @description Links to other API endpoints related to this crate. */
            links: components["schemas"]["CrateLinks"];
            /**
             * @deprecated
             * @description The highest version number for this crate that is not a pre-release.
             * @example 1.3.0
             */
            max_stable_version: string | null;
            /**
             * @deprecated
             * @description The highest version number for this crate.
             * @example 2.0.0-beta.1
             */
            max_version: string;
            /**
             * @description The name of the crate.
             * @example serde
             */
            name: string;
            /**
             * @deprecated
             * @description The most recently published version for this crate.
             * @example 1.2.3
             */
            newest_version: string;
            /**
             * Format: int32
             * @description The total number of versions for this crate.
             * @example 13
             */
            num_versions: number;
            /**
             * Format: int64
             * @description The total number of downloads for this crate in the last 90 days.
             * @example 456789
             */
            recent_downloads: number | null;
            /**
             * @description The URL to the crate's repository, if set.
             * @example https://github.com/serde-rs/serde
             */
            repository: string | null;
            /** @description Whether this crate can only be published via Trusted Publishing. */
            trustpub_only: boolean;
            /**
             * Format: date-time
             * @description The date and time this crate was last updated.
             * @example 2019-12-13T13:46:41Z
             */
            updated_at: string;
            /**
             * @description The list of version IDs belonging to this crate.
             * @example null
             */
            versions: number[] | null;
            /** @description Whether all versions of this crate have been yanked. */
            yanked: boolean;
        };
        CrateLinks: {
            /**
             * @description The API path to this crate's team owners.
             * @example /api/v1/crates/serde/owner_team
             */
            owner_team: string;
            /**
             * @description The API path to this crate's user owners.
             * @example /api/v1/crates/serde/owner_user
             */
            owner_user: string;
            /**
             * @description The API path to this crate's owners.
             * @example /api/v1/crates/serde/owners
             */
            owners: string;
            /**
             * @description The API path to this crate's reverse dependencies.
             * @example /api/v1/crates/serde/reverse_dependencies
             */
            reverse_dependencies: string;
            /**
             * @description The API path to this crate's download statistics.
             * @example /api/v1/crates/serde/downloads
             */
            version_downloads: string;
            /**
             * @description The API path to this crate's versions.
             * @example /api/v1/crates/serde/versions
             */
            versions: string | null;
        };
        CrateOwnerInvitation: {
            /**
             * Format: int32
             * @description The ID of the crate that the user was invited to be an owner of.
             * @example 123
             */
            crate_id: number;
            /**
             * @description The name of the crate that the user was invited to be an owner of.
             * @example serde
             */
            crate_name: string;
            /**
             * Format: date-time
             * @description The date and time this invitation was created.
             * @example 2019-12-13T13:46:41Z
             */
            created_at: string;
            /**
             * Format: date-time
             * @description The date and time this invitation will expire.
             * @example 2020-01-13T13:46:41Z
             */
            expires_at: string;
            /**
             * Format: int64
             * @description An opaque identifier for the invitation. A new invitation for the same
             *     user and crate gets a new `id`.
             * @example 42
             */
            id: number;
            /**
             * Format: int32
             * @description The ID of the user who was invited to be a crate owner.
             * @example 42
             */
            invitee_id: number;
            /**
             * Format: int32
             * @description The ID of the user who sent the invitation.
             * @example 3
             */
            inviter_id: number;
            /** @description The state of the invitation. */
            state: components["schemas"]["CrateOwnerInvitationState"];
        };
        /**
         * @description The state of a crate owner invitation.
         * @enum {string}
         */
        CrateOwnerInvitationState: "pending" | "accepted" | "declined" | "revoked";
        Dependency: {
            /**
             * @description The name of the crate this dependency points to.
             * @example serde
             */
            crate_id: string;
            /**
             * @description Whether default features are enabled for this dependency.
             * @example true
             */
            default_features: boolean;
            /**
             * Format: int64
             * @description The total number of downloads for the crate this dependency points to.
             * @example 123456
             */
            downloads: number;
            /** @description The features explicitly enabled for this dependency. */
            features: string[];
            /**
             * Format: int32
             * @description An opaque identifier for the dependency.
             * @example 169
             */
            id: number;
            /**
             * @description The type of dependency this is (normal, dev, or build).
             * @example normal
             */
            kind: string;
            /** @description Whether this dependency is optional. */
            optional: boolean;
            /**
             * @description The version requirement for this dependency.
             * @example ^1
             */
            req: string;
            /** @description The target platform for this dependency, if any. */
            target: string | null;
            /**
             * Format: int32
             * @description The ID of the version this dependency belongs to.
             * @example 42
             */
            version_id: number;
        };
        /** @enum {string} */
        EndpointScope: "publish-new" | "publish-update" | "trusted-publishing" | "yank" | "change-owners" | "crate-owner-invitations";
        GitHubConfig: {
            /** @example regex */
            crate: string;
            /** Format: date-time */
            created_at: string;
            /** @example null */
            environment: string | null;
            /**
             * Format: int32
             * @example 42
             */
            id: number;
            /** @example regex */
            repository_name: string;
            /** @example rust-lang */
            repository_owner: string;
            /**
             * Format: int32
             * @example 5430905
             */
            repository_owner_id: number;
            /** @example ci.yml */
            workflow_filename: string;
        };
        GitLabConfig: {
            /** @example regex */
            crate: string;
            /** Format: date-time */
            created_at: string;
            /** @example null */
            environment: string | null;
            /**
             * Format: int32
             * @example 42
             */
            id: number;
            /** @example rust-lang */
            namespace: string;
            /** @example null */
            namespace_id: string | null;
            /** @example regex */
            project: string;
            /** @example .gitlab-ci.yml */
            workflow_filepath: string;
        };
        Keyword: {
            /**
             * Format: int32
             * @description The total number of crates that have this keyword.
             * @example 42
             */
            crates_cnt: number;
            /**
             * Format: date-time
             * @description The date and time this keyword was created.
             * @example 2017-01-06T14:23:11Z
             */
            created_at: string;
            /**
             * @description An opaque identifier for the keyword.
             * @example http
             */
            id: string;
            /**
             * @description The keyword itself.
             * @example http
             */
            keyword: string;
        };
        /** @description This type contains public data for an external account of a crates.io user. */
        LinkedAccount: {
            /** @description The stable GitHub account ID. */
            account_id: string;
            /** @description The GitHub avatar URL. */
            avatar: string | null;
            /** @description The GitHub username. */
            login: string;
            /** @enum {string} */
            provider: "github";
        };
        /** @description Metadata describing a binary target. */
        NotableBinaryFile: components["schemas"]["NotableFile"] & {
            /** @description The target name used by Cargo. */
            name: string;
        };
        /** @description Metadata describing a package source file. */
        NotableFile: {
            /**
             * @description Whether the file is present in the package source inventory.
             *
             *     This field is omitted if the file is present.
             */
            exists?: boolean;
            /**
             * @description The path relative to the package root.
             *
             *     If `exists` is `false`, the path may contain `..` or be absolute.
             */
            path: string;
        };
        /**
         * @description Notable files of a package, like its build script, targets, README, and
         *     changelog.
         */
        NotableFiles: {
            /** @description The package binary targets. */
            bins?: components["schemas"]["NotableBinaryFile"][];
            /** @description The package build script. */
            build?: components["schemas"]["NotableFile"];
            /** @description The package changelog, if detected. */
            changelog?: components["schemas"]["NotableFile"];
            /** @description The package library target, if declared or inferred. */
            lib?: components["schemas"]["NotableLibraryFile"];
            /** @description The package README, if declared or detected. */
            readme?: components["schemas"]["NotableFile"];
        };
        /** @description The stored outcome of package notable files analysis. */
        NotableFilesAnalysis: {
            /**
             * @description The status stored for a failed notable files analysis.
             * @enum {string}
             */
            status: "error";
        } | components["schemas"]["NotableFiles"];
        /** @description Metadata describing a library target. */
        NotableLibraryFile: components["schemas"]["NotableFile"] & {
            /**
             * @description Whether the library is a procedural macro.
             *
             *     This field is omitted if the library is not a procedural macro.
             */
            is_proc_macro?: boolean;
            /** @description The target name used by Cargo. */
            name: string;
        };
        /** @description A user or team that owns a crate. */
        Owner: {
            /**
             * @description The user's avatar URL.
             * @example https://avatars2.githubusercontent.com/u/1234567?v=4
             */
            avatar: string | null;
            /** @description Whether a linked GitHub username exactly matches the crates.io username. */
            github_username_matches: boolean;
            /**
             * Format: int32
             * @description The opaque identifier for the user.
             * @example 42
             */
            id: number;
            /** @enum {string} */
            kind: "user";
            /**
             * @description The crates.io username.
             * @example ghost
             */
            login: string;
            /**
             * @description The user's display name.
             * @example Kate Morgan
             */
            name: string | null;
            /**
             * @deprecated
             * @description The URL to the user's GitHub profile.
             * @example https://github.com/ghost
             */
            url: string;
        } | {
            /**
             * @description The team's avatar URL.
             * @example https://avatars2.githubusercontent.com/u/1234567?v=4
             */
            avatar: string | null;
            /**
             * Format: int32
             * @description The opaque identifier for the team.
             * @example 42
             */
            id: number;
            /** @enum {string} */
            kind: "team";
            /**
             * @description The team's login name.
             * @example github:rust-lang:crates-io
             */
            login: string;
            /**
             * @description The team's display name.
             * @example Crates.io team
             */
            name: string | null;
            /**
             * @description The URL to the team's GitHub profile.
             * @example https://github.com/rust-lang
             */
            url: string | null;
        };
        PublishWarnings: {
            /**
             * @deprecated
             * @example []
             */
            invalid_badges: string[];
            /** @example [] */
            invalid_categories: string[];
            /** @example [] */
            other: string[];
        };
        ReleaseTrackDetails: {
            /**
             * Format: int64
             * @description The number of versions in this release track, including yanked
             *     versions and pre-releases.
             * @example 42
             */
            count: number;
            /**
             * Format: date-time
             * @description When the first version in this release track was published.
             * @example 2019-12-13T13:46:41Z
             */
            first_published: string;
            highest: string;
            /**
             * Format: date-time
             * @description When the most recent version in this release track was published.
             * @example 2026-07-20T17:06:09Z
             */
            last_published: string;
            /** @description Whether all versions in this release track are yanked. */
            yanked: boolean;
        };
        /** @description Public GitHub account details displayed while a user completes signup. */
        SignupDetails: {
            /** @description The email address suggested by GitHub, if one is available. */
            email: string | null;
            /** @description The GitHub account login. */
            login: string;
            /** @description The GitHub account display name, if set. */
            name: string | null;
        };
        Slug: {
            /**
             * @description A description of the category.
             * @example Libraries for creating games.
             */
            description: string;
            /**
             * @description An opaque identifier for the category.
             * @example game-development
             */
            id: string;
            /**
             * @description The "slug" of the category.
             *
             *     See <https://crates.io/category_slugs>.
             * @example game-development
             */
            slug: string;
        };
        Team: {
            /**
             * @description The avatar URL of the team.
             * @example https://avatars2.githubusercontent.com/u/1234567?v=4
             */
            avatar: string | null;
            /**
             * Format: int32
             * @description An opaque identifier for the team.
             * @example 42
             */
            id: number;
            /**
             * @description The login name of the team.
             * @example github:rust-lang:crates-io
             */
            login: string;
            /**
             * @description The display name of the team.
             * @example Crates.io team
             */
            name: string | null;
            /**
             * @description The GitHub profile URL of the team.
             * @example https://github.com/rust-lang
             */
            url: string | null;
        };
        /** @description Data structure containing trusted publisher information extracted from JWT claims */
        TrustpubData: {
            /** @enum {string} */
            provider: "github";
            /** @description Repository (e.g. "octo-org/octo-repo") */
            repository: string;
            /** @description Workflow run ID */
            run_id: string;
            /** @description SHA of the commit */
            sha: string;
        } | {
            /** @description Job ID */
            job_id: string;
            /** @description Project path (e.g. "rust-lang/cargo") */
            project_path: string;
            /** @enum {string} */
            provider: "gitlab";
            /** @description SHA of the commit */
            sha: string;
        };
        User: {
            /**
             * @description The user's avatar URL, if set.
             * @example https://avatars2.githubusercontent.com/u/1234567?v=4
             */
            avatar: string | null;
            /**
             * Format: date-time
             * @description The date and time the user was created.
             *
             *     For users created before June 19, 2026, the creation time will be the
             *     time the user's GitHub account was created. If the GitHub account was
             *     deleted before June 19, 2026, this field will be empty.
             */
            created_at: string | null;
            /** @description Whether a linked GitHub username exactly matches the crates.io username. */
            github_username_matches: boolean;
            /**
             * Format: int32
             * @description An opaque identifier for the user.
             * @example 42
             */
            id: number;
            /**
             * @description The user's login name.
             * @example ghost
             */
            login: string;
            /**
             * @description The user's display name, if set.
             * @example Kate Morgan
             */
            name: string | null;
            /**
             * @deprecated
             * @description The user's GitHub profile URL.
             * @example https://github.com/ghost
             */
            url: string;
        };
        Version: {
            /** @description A list of actions performed on this version. */
            audit_actions: {
                /**
                 * @description The action that was performed.
                 * @example publish
                 */
                action: string;
                /**
                 * Format: date-time
                 * @description The date and time the action was performed.
                 * @example 2019-12-13T13:46:41Z
                 */
                time: string;
                /** @description The user who performed the action. */
                user: components["schemas"]["User"];
            }[];
            /**
             * @description The names of the binaries provided by this version, if any.
             * @example []
             */
            bin_names: (string | null)[] | null;
            /**
             * @description The SHA256 checksum of the compressed crate file encoded as a
             *     hexadecimal string.
             * @example e8dfc9d19bdbf6d17e22319da49161d5d0108e4188e8b680aef6299eed22df60
             */
            checksum: string;
            /**
             * @description The name of the crate.
             * @example serde
             */
            crate: string;
            /**
             * Format: int32
             * @description The size of the compressed crate file in bytes.
             * @example 1234
             */
            crate_size: number;
            /**
             * Format: date-time
             * @description The date and time this version was created.
             * @example 2019-12-13T13:46:41Z
             */
            created_at: string;
            /**
             * @description The description of this version of the crate.
             * @example A generic serialization/deserialization framework
             */
            description: string | null;
            /**
             * @description The API path to download the crate.
             * @example /api/v1/crates/serde/1.0.0/download
             */
            dl_path: string;
            /**
             * @description The URL to the crate's documentation, if set.
             * @example https://docs.rs/serde
             */
            documentation: string | null;
            /**
             * Format: int32
             * @description The total number of downloads for this version.
             * @example 123456
             */
            downloads: number;
            /**
             * @description The Rust Edition used to compile this version, if set.
             * @example 2021
             */
            edition: string | null;
            /** @description The features defined by this version. */
            features: {
                [key: string]: string[];
            };
            /**
             * @description Whether this version can be used as a library.
             * @example true
             */
            has_lib: boolean | null;
            /**
             * @description The URL to the crate's homepage, if set.
             * @example https://serde.rs
             */
            homepage: string | null;
            /**
             * Format: int32
             * @description An opaque identifier for the version.
             * @example 42
             */
            id: number;
            /**
             * @description The name of the native library this version links with, if any.
             * @example git2
             */
            lib_links: string | null;
            /**
             * @description The license of this version of the crate.
             * @example MIT
             */
            license: string | null;
            /**
             * @description Line count statistics for this version.
             *
             *     Status: **Unstable**
             *
             *     This field may be `null` until the version has been analyzed, which
             *     happens in an asynchronous background job.
             */
            linecounts: {
                [key: string]: unknown;
            } | null;
            /** @description Links to other API endpoints related to this version. */
            links: components["schemas"]["VersionLinks"];
            /**
             * @description Notable files of this version, like its build script, targets, README,
             *     and changelog.
             *
             *     Status: **Unstable**
             *
             *     This field is omitted if the version has not been analyzed.
             */
            notable_files?: components["schemas"]["NotableFilesAnalysis"];
            /**
             * @description The version number.
             * @example 1.0.0
             */
            num: string;
            published_by: components["schemas"]["User"] | null;
            /**
             * @description The API path to download the crate's README file as HTML code.
             * @example /api/v1/crates/serde/1.0.0/readme
             */
            readme_path: string;
            /**
             * @description The URL to the crate's repository, if set.
             * @example https://github.com/serde-rs/serde
             */
            repository: string | null;
            /**
             * @description The minimum version of the Rust compiler required to compile
             *     this version, if set.
             * @example 1.31
             */
            rust_version: string | null;
            trustpub_data: components["schemas"]["TrustpubData"] | null;
            /**
             * Format: date-time
             * @description The date and time this version was last updated (i.e. yanked or unyanked).
             * @example 2019-12-13T13:46:41Z
             */
            updated_at: string;
            /**
             * @description The message given when this version was yanked, if any.
             * @example Security vulnerability
             */
            yank_message: string | null;
            /**
             * @description Whether this version has been yanked.
             * @example false
             */
            yanked: boolean;
        };
        VersionDownload: {
            /**
             * @description The date this download count is for.
             * @example 2019-12-13
             */
            date: string;
            /**
             * Format: int32
             * @description The number of downloads for this version on the given date.
             * @example 123
             */
            downloads: number;
            /**
             * Format: int32
             * @description The ID of the version this download count is for.
             * @example 42
             */
            version: number;
        };
        VersionLinks: {
            /**
             * @deprecated
             * @description The API path to download this version's authors.
             * @example /api/v1/crates/serde/1.0.0/authors
             */
            authors: string;
            /**
             * @description The API path to download this version's dependencies.
             * @example /api/v1/crates/serde/1.0.0/dependencies
             */
            dependencies: string;
            /**
             * @description The API path to download this version's download numbers.
             * @example /api/v1/crates/serde/1.0.0/downloads
             */
            version_downloads: string;
        };
        VersionUpdate: {
            yank_message?: string | null;
            yanked?: boolean | null;
        };
    };
    responses: never;
    parameters: never;
    requestBodies: never;
    headers: never;
    pathItems: never;
}
export type $defs = Record<string, never>;
export interface operations {
    end_session: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    authorize_session: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    /**
                     * @description Temporary code received from the GitHub API.
                     * @example 901dd10e07c7e9fa1cd5
                     */
                    code: string;
                    /**
                     * @description State parameter received from the GitHub API.
                     * @example fYcUY3FMdUUz00FC7vLT7A
                     */
                    state: string;
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": ({
                        /** @description The crates that the authenticated user owns. */
                        owned_crates: {
                            /** @deprecated */
                            email_notifications: boolean;
                            /**
                             * Format: int32
                             * @description The opaque identifier of the crate.
                             * @example 123
                             */
                            id: number;
                            /**
                             * @description The name of the crate.
                             * @example serde
                             */
                            name: string;
                        }[];
                        /** @description The authenticated user. */
                        user: components["schemas"]["AuthenticatedUser"];
                    } & {
                        /** @enum {string} */
                        status: "signed_in";
                    }) | {
                        /** @enum {string} */
                        status: "signup_required";
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    begin_session: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example b84a63c4ea3fcb4ac84 */
                        state: string;
                        /** @example https://github.com/login/oauth/authorize?client_id=...&state=...&scope=read%3Aorg */
                        url: string;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_pending_signup: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        signup: components["schemas"]["SignupDetails"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    complete_pending_signup: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    /** @description User-controlled details for a pending signup. */
                    signup: {
                        /**
                         * Format: email
                         * @description The email address to associate with the new account.
                         * @example new-user@example.com
                         */
                        email: string;
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The crates that the authenticated user owns. */
                        owned_crates: {
                            /** @deprecated */
                            email_notifications: boolean;
                            /**
                             * Format: int32
                             * @description The opaque identifier of the crate.
                             * @example 123
                             */
                            id: number;
                            /**
                             * @description The name of the crate.
                             * @example serde
                             */
                            name: string;
                        }[];
                        /** @description The authenticated user. */
                        user: components["schemas"]["AuthenticatedUser"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    delete_pending_signup: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_categories: {
        parameters: {
            query?: {
                /**
                 * @description The sort order of the categories.
                 *
                 *     Valid values: `alpha`, and `crates`.
                 *
                 *     Defaults to `alpha`.
                 */
                sort?: string;
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The list of categories. */
                        categories: components["schemas"]["Category"][];
                        /** @description Pagination metadata for a category list response. */
                        meta: {
                            /**
                             * Format: int64
                             * @description The total number of categories.
                             * @example 123
                             */
                            total: number;
                        };
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_category: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the category */
                category: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        category: components["schemas"]["Category"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_category_slugs: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The list of category slugs. */
                        category_slugs: components["schemas"]["Slug"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    confirm_user_email: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Secret verification token sent to the user's email address */
                email_token: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_crate_owner_invitations: {
        parameters: {
            query?: {
                /**
                 * @description Filter crate owner invitations by crate name.
                 *
                 *     Only crate owners can query pending invitations for their crate.
                 */
                crate_name?: string;
                /**
                 * @description The ID of the user who was invited to be a crate owner.
                 *
                 *     This parameter needs to match the authenticated user's ID.
                 */
                invitee_id?: number;
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The list of crate owner invitations. */
                        crate_owner_invitations: components["schemas"]["CrateOwnerInvitation"][];
                        meta: {
                            /**
                             * @description Query parameter string to fetch the next page of results.
                             * @example ?seek=c0ffee
                             */
                            next_page: string | null;
                        };
                        /** @description The list of users referenced in the crate owner invitations. */
                        users: components["schemas"]["User"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    update_crate_owner_invitation: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the crate owner invitation */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    crate_owner_invitation: {
                        /** @description The new state of the invitation. */
                        state: components["schemas"]["CrateOwnerInvitationState"];
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The invitation in its final state. */
                        crate_owner_invitation: components["schemas"]["CrateOwnerInvitation"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_crates: {
        parameters: {
            query?: {
                /**
                 * @description The sort order of the crates.
                 *
                 *     Valid values: `alphabetical`, `relevance`, `downloads`,
                 *     `recent-downloads`, `recent-updates`, `new`.
                 *
                 *     Defaults to `relevance` if `q` is set, otherwise `alphabetical`.
                 */
                sort?: string;
                /** @description A search query string. */
                q?: string;
                /**
                 * @description Set to `yes` to include yanked crates.
                 * @example yes
                 */
                include_yanked?: string;
                /**
                 * @description If set, only return crates that belong to this category, or one
                 *     of its subcategories.
                 */
                category?: string;
                /**
                 * @description If set, only return crates matching all the given keywords.
                 *
                 *     This parameter expects a space-separated list of keywords.
                 */
                all_keywords?: string;
                /**
                 * @description If set, only return crates matching the given keyword
                 *     (ignored if `all_keywords` is set).
                 */
                keyword?: string;
                /**
                 * @description If set, only return crates with names that start with the given letter
                 *     (ignored if `all_keywords` or `keyword` are set).
                 */
                letter?: string;
                /**
                 * @description If set, only crates owned by the given crates.io user ID are returned
                 *     (ignored if `all_keywords`, `keyword`, or `letter` are set).
                 */
                user_id?: number;
                /**
                 * @description If set, only crates owned by the given crates.io team ID are returned.
                 *     If more than one `team_id` is specified, will return crates owned by any
                 *     of the given team IDs.
                 *     (ignored if `all_keywords`, `keyword`, `letter`, or `user_id` are set).
                 */
                team_id?: number[];
                /**
                 * @description If set, only crates owned by users the current user follows are returned
                 *     (ignored if `all_keywords`, `keyword`, `letter`, `user_id`,
                 *     or `team_id` are set).
                 *
                 *     The exact value of this parameter is ignored, but it must not be empty.
                 * @example yes
                 */
                following?: string;
                /**
                 * @description If set, only crates with the specified names are returned (ignored
                 *     if `all_keywords`, `keyword`, `letter`, `user_id`, `team_id`,
                 *     or `following` are set).
                 */
                "ids[]"?: string[];
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        crates: components["schemas"]["Crate"][];
                        /** @description Pagination metadata for a crate list response. */
                        meta: {
                            /**
                             * @description Query string to the next page of results, if any.
                             * @example ?page=3
                             */
                            next_page: string | null;
                            /**
                             * @description Query string to the previous page of results, if any.
                             * @example ?page=1
                             */
                            prev_page: string | null;
                            /**
                             * Format: int64
                             * @description The total number of crates that match the query.
                             * @example 123
                             */
                            total: number;
                        };
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_new_crate: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /**
                         * @description The categories of the crate.
                         * @example null
                         */
                        categories: components["schemas"]["Category"][] | null;
                        /** @description The crate metadata. */
                        crate: components["schemas"]["Crate"];
                        /**
                         * @description The keywords of the crate.
                         * @example null
                         */
                        keywords: components["schemas"]["Keyword"][] | null;
                        /**
                         * @description The versions of the crate.
                         * @example null
                         */
                        versions: components["schemas"]["Version"][] | null;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    publish: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        crate: components["schemas"]["Crate"];
                        warnings: components["schemas"]["PublishWarnings"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_crate: {
        parameters: {
            query?: {
                /**
                 * @description Additional data to include in the response.
                 *
                 *     Valid values: `versions`, `keywords`, `categories`, `badges`,
                 *     `downloads`, `default_version`, or `full`.
                 *
                 *     Defaults to `full` for backwards compatibility.
                 *
                 *     **Note**: `versions` and `default_version` share the same key `versions`, therefore `default_version` will be ignored if both are provided.
                 *
                 *     This parameter expects a comma-separated list of values.
                 */
                include?: string;
            };
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /**
                         * @description The categories of the crate.
                         * @example null
                         */
                        categories: components["schemas"]["Category"][] | null;
                        /** @description The crate metadata. */
                        crate: components["schemas"]["Crate"];
                        /**
                         * @description The keywords of the crate.
                         * @example null
                         */
                        keywords: components["schemas"]["Keyword"][] | null;
                        /**
                         * @description The versions of the crate.
                         * @example null
                         */
                        versions: components["schemas"]["Version"][] | null;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    delete_crate: {
        parameters: {
            query?: {
                message?: string;
            };
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    update_crate: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    /** @description The crate settings to update. */
                    crate: {
                        /** @description Whether this crate can only be published via Trusted Publishing. */
                        trustpub_only?: boolean | null;
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The updated crate metadata. */
                        crate: components["schemas"]["Crate"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_crate_downloads: {
        parameters: {
            query?: {
                /**
                 * @description Additional data to include in the response.
                 *
                 *     Valid values: `versions`.
                 *
                 *     Defaults to no additional data.
                 *
                 *     This parameter expects a comma-separated list of values.
                 */
                include?: string;
            };
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        meta: {
                            extra_downloads: {
                                /**
                                 * @description The date this download count is for.
                                 * @example 2019-12-13
                                 */
                                date: string;
                                /**
                                 * Format: int64
                                 * @description The number of downloads on the given date.
                                 * @example 123
                                 */
                                downloads: number;
                            }[];
                        };
                        /** @description The per-day download counts for the last 90 days. */
                        version_downloads: components["schemas"]["VersionDownload"][];
                        /**
                         * @description The versions referenced in the download counts, if `?include=versions`
                         *     was requested.
                         */
                        versions?: components["schemas"]["Version"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    follow_crate: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    unfollow_crate: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_following_crate: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description Whether the authenticated user is following the crate. */
                        following: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_team_owners: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        teams: components["schemas"]["Owner"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_user_owners: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        users: components["schemas"]["Owner"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_owners: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        users: components["schemas"]["Owner"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    add_owners: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    /**
                     * @description List of owner login names to add or remove.
                     *
                     *     For users, use `username`, `crates.io:username`, or `github:username`.
                     *     For GitHub teams, use the format `github:org:team` (e.g., `"github:rust-lang:owners"`).
                     * @example [
                     *       "octocat",
                     *       "crates.io:octocat",
                     *       "github:octocat",
                     *       "github:rust-lang:owners"
                     *     ]
                     */
                    owners: string[];
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /**
                         * @description A message describing the result of the operation.
                         * @example Crates.io user ghost has been invited to be an owner of crate serde
                         */
                        msg: string;
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    remove_owners: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    /**
                     * @description List of owner login names to add or remove.
                     *
                     *     For users, use `username`, `crates.io:username`, or `github:username`.
                     *     For GitHub teams, use the format `github:org:team` (e.g., `"github:rust-lang:owners"`).
                     * @example [
                     *       "octocat",
                     *       "crates.io:octocat",
                     *       "github:octocat",
                     *       "github:rust-lang:owners"
                     *     ]
                     */
                    owners: string[];
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /**
                         * @description A message describing the result of the operation.
                         * @example Crates.io user ghost has been invited to be an owner of crate serde
                         */
                        msg: string;
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_reverse_dependencies: {
        parameters: {
            query?: {
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The list of reverse dependencies of the crate. */
                        dependencies: components["schemas"]["Dependency"][];
                        meta: {
                            /**
                             * Format: int64
                             * @example 32
                             */
                            total: number;
                        };
                        /** @description The versions referenced in the `dependencies` field. */
                        versions: components["schemas"]["Version"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_versions: {
        parameters: {
            query?: {
                /**
                 * @description Additional data to include in the response.
                 *
                 *     Valid values: `release_tracks`.
                 *
                 *     Defaults to no additional data.
                 *
                 *     This parameter expects a comma-separated list of values.
                 */
                include?: string;
                /**
                 * @description The sort order of the versions.
                 *
                 *     Valid values: `date`, and `semver`.
                 *
                 *     Defaults to `semver`.
                 */
                sort?: string;
                /** @description If set, only versions with the specified semver strings are returned. */
                "nums[]"?: string[];
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        meta: {
                            /**
                             * @description Query string to the next page of results, if any.
                             * @example ?page=3
                             */
                            next_page: string | null;
                            /**
                             * @description Additional data about the crate's release tracks,
                             *     if `?include=release_tracks` is used.
                             */
                            release_tracks?: {
                                [key: string]: components["schemas"]["ReleaseTrackDetails"];
                            };
                            /**
                             * Format: int64
                             * @description The total number of versions belonging to the crate.
                             * @example 123
                             */
                            total: number;
                        };
                        versions: components["schemas"]["Version"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_version: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        version: components["schemas"]["Version"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    update_version: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    version: components["schemas"]["VersionUpdate"];
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        version: components["schemas"]["Version"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_version_authors: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_version_dependencies: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        dependencies: components["schemas"]["Dependency"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    download_version: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response (for `content-type: application/json`) */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /**
                         * @description The URL to the crate file.
                         * @example https://static.crates.io/crates/serde/serde-1.0.0.crate
                         */
                        url: string;
                    };
                };
            };
            /** @description Successful Response (default) */
            302: {
                headers: {
                    /** @description The URL to the crate file. */
                    location?: string;
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_version_downloads: {
        parameters: {
            query?: {
                /**
                 * @description Only return download counts before this date.
                 * @example 2024-06-28
                 */
                before_date?: string;
            };
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        version_downloads: components["schemas"]["VersionDownload"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_version_readme: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response (for `content-type: application/json`) */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /**
                         * @description The URL to the readme file.
                         * @example https://static.crates.io/readmes/serde/serde-1.0.0.html
                         */
                        url: string;
                    };
                };
            };
            /** @description Successful Response (default) */
            302: {
                headers: {
                    /** @description The URL to the readme file. */
                    location?: string;
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    rebuild_version_docs: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            201: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    unyank_version: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    yank_version: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Name of the crate */
                name: string;
                /**
                 * @description Version number
                 * @example 1.0.0
                 */
                version: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_keywords: {
        parameters: {
            query?: {
                /**
                 * @description The sort order of the keywords.
                 *
                 *     Valid values: `alpha`, and `crates`.
                 *
                 *     Defaults to `alpha`.
                 */
                sort?: string;
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The list of keywords. */
                        keywords: components["schemas"]["Keyword"][];
                        /** @description Pagination metadata for a keyword list response. */
                        meta: {
                            /**
                             * Format: int64
                             * @description The total number of keywords.
                             * @example 123
                             */
                            total: number;
                        };
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_keyword: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description The keyword to find */
                keyword: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        keyword: components["schemas"]["Keyword"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_authenticated_user: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The crates that the authenticated user owns. */
                        owned_crates: {
                            /** @deprecated */
                            email_notifications: boolean;
                            /**
                             * Format: int32
                             * @description The opaque identifier of the crate.
                             * @example 123
                             */
                            id: number;
                            /**
                             * @description The name of the crate.
                             * @example serde
                             */
                            name: string;
                        }[];
                        /** @description The authenticated user. */
                        user: components["schemas"]["AuthenticatedUser"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    accept_crate_owner_invitation_with_token: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Secret token sent to the user's email address */
                token: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        crate_owner_invitation: {
                            /**
                             * @description Whether the invitation was accepted.
                             * @example true
                             */
                            accepted: boolean;
                            /**
                             * Format: int32
                             * @description The opaque identifier for the crate this invitation is for.
                             * @example 42
                             */
                            crate_id: number;
                        };
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    handle_crate_owner_invitation: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the crate */
                crate_id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    crate_owner_invite: {
                        /**
                         * @description Whether the invitation was accepted.
                         * @example true
                         */
                        accepted: boolean;
                        /**
                         * Format: int32
                         * @description The opaque identifier for the crate this invitation is for.
                         * @example 42
                         */
                        crate_id: number;
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        crate_owner_invitation: {
                            /**
                             * @description Whether the invitation was accepted.
                             * @example true
                             */
                            accepted: boolean;
                            /**
                             * Format: int32
                             * @description The opaque identifier for the crate this invitation is for.
                             * @example 42
                             */
                            crate_id: number;
                        };
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    update_email_notifications: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_api_tokens: {
        parameters: {
            query?: {
                /**
                 * @description Include tokens that expired within the last `expired_days` days.
                 *
                 *     By default, expired tokens are excluded from the response.
                 */
                expired_days?: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        api_tokens: components["schemas"]["ApiToken"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    create_api_token: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    /** @description Properties for a new API token. */
                    api_token: {
                        crate_scopes?: string[] | null;
                        endpoint_scopes?: string[] | null;
                        /** Format: date-time */
                        expired_at?: string | null;
                        name: string;
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        api_token: components["schemas"]["ApiTokenWithToken"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_api_token: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the API token */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        api_token: components["schemas"]["ApiToken"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    revoke_api_token: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the API token */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": Record<string, never>;
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_authenticated_user_updates: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        meta: {
                            /** @description Whether there are more versions to be loaded. */
                            more: boolean;
                        };
                        /** @description The list of recent versions of crates that the authenticated user follows. */
                        versions: components["schemas"]["Version"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_teams: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /**
                 * @description Name of the organization
                 * @example github:rust-lang
                 */
                org: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        teams: components["schemas"]["Team"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_site_metadata: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description Optional banner message to display on all pages. */
                        banner_message?: string;
                        /**
                         * @description CDN base URL that e.g. crate files are served from.
                         * @example https://static.crates.io
                         */
                        cdn_base: string;
                        /**
                         * @description The SHA1 of the currently deployed commit.
                         * @example 0aebe2cdfacae1229b93853b1c58f9352195f081
                         */
                        commit: string;
                        /**
                         * @description The SHA1 of the currently deployed commit.
                         * @example 0aebe2cdfacae1229b93853b1c58f9352195f081
                         */
                        deployed_sha: string;
                        /** @description Whether the crates.io service is in read-only mode. */
                        read_only: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_summary: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description The 10 most recently updated crates. */
                        just_updated: components["schemas"]["Crate"][];
                        /** @description The 10 crates with the highest total number of downloads. */
                        most_downloaded: components["schemas"]["Crate"][];
                        /** @description The 10 crates with the highest number of downloads within the last 90 days. */
                        most_recently_downloaded: components["schemas"]["Crate"][];
                        /** @description The 10 most recently created crates. */
                        new_crates: components["schemas"]["Crate"][];
                        /**
                         * Format: int64
                         * @description The total number of crates on crates.io.
                         * @example 123456
                         */
                        num_crates: number;
                        /**
                         * Format: int64
                         * @description The total number of downloads across all crates.
                         * @example 123456789
                         */
                        num_downloads: number;
                        /** @description The 10 most popular categories. */
                        popular_categories: components["schemas"]["Category"][];
                        /** @description The 10 most popular keywords. */
                        popular_keywords: components["schemas"]["Keyword"][];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_team: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /**
                 * @description Name of the team
                 * @example github:rust-lang:crates-io
                 */
                team: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        team: components["schemas"]["Team"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    revoke_current_api_token: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_trustpub_github_configs: {
        parameters: {
            query?: {
                /** @description Name of the crate to list Trusted Publishing configurations for. */
                crate?: string;
                /** @description User ID to list Trusted Publishing configurations for all crates owned by the user. */
                user_id?: number;
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        github_configs: components["schemas"]["GitHubConfig"][];
                        /** @description Pagination metadata for a GitHub configuration list response. */
                        meta: {
                            /**
                             * @description Query string to the next page of results, if any.
                             * @example ?seek=abc123
                             */
                            next_page: string | null;
                            /**
                             * Format: int64
                             * @description The total number of GitHub configs belonging to the crate.
                             * @example 42
                             */
                            total: number;
                        };
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    create_trustpub_github_config: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    github_config: {
                        /** @example regex */
                        crate: string;
                        /** @example null */
                        environment?: string | null;
                        /** @example regex */
                        repository_name: string;
                        /** @example rust-lang */
                        repository_owner: string;
                        /** @example ci.yml */
                        workflow_filename: string;
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        github_config: components["schemas"]["GitHubConfig"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    delete_trustpub_github_config: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the Trusted Publishing configuration */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    list_trustpub_gitlab_configs: {
        parameters: {
            query?: {
                /** @description Name of the crate to list Trusted Publishing configurations for. */
                crate?: string;
                /** @description User ID to list Trusted Publishing configurations for all crates owned by the user. */
                user_id?: number;
                /**
                 * @description The page number to request.
                 *
                 *     This parameter is mutually exclusive with `seek` and not supported for
                 *     all requests.
                 */
                page?: number;
                /** @description The number of items to request per page. */
                per_page?: number;
                /**
                 * @description The seek key to request.
                 *
                 *     This parameter is mutually exclusive with `page` and not supported for
                 *     all requests.
                 *
                 *     The seek key can usually be found in the `meta.next_page` field of
                 *     paginated responses.
                 */
                seek?: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        gitlab_configs: components["schemas"]["GitLabConfig"][];
                        /** @description Pagination metadata for a GitLab configuration list response. */
                        meta: {
                            /**
                             * @description Query string to the next page of results, if any.
                             * @example ?seek=abc123
                             */
                            next_page: string | null;
                            /**
                             * Format: int64
                             * @description The total number of GitLab configs belonging to the crate.
                             * @example 42
                             */
                            total: number;
                        };
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    create_trustpub_gitlab_config: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    gitlab_config: {
                        /** @example regex */
                        crate: string;
                        /** @example null */
                        environment?: string | null;
                        /** @example rust-lang */
                        namespace: string;
                        /** @example regex */
                        project: string;
                        /** @example .gitlab-ci.yml */
                        workflow_filepath: string;
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        gitlab_config: components["schemas"]["GitLabConfig"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    delete_trustpub_gitlab_config: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the Trusted Publishing configuration */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    exchange_trustpub_token: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    jwt: string;
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        token: string;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    revoke_trustpub_token: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    resend_email_verification: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the user */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    get_user_stats: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the user */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /**
                         * Format: int64
                         * @description The total number of downloads for crates owned by the user.
                         * @example 123456789
                         */
                        total_downloads: number;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    find_user: {
        parameters: {
            query?: {
                /**
                 * @description Additional data to include in the response.
                 *
                 *     Valid values: `linked_accounts`.
                 *
                 *     Defaults to no additional data.
                 *
                 *     This parameter expects a comma-separated list of values.
                 */
                include?: string;
            };
            header?: never;
            path: {
                /** @description crates.io username */
                user: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @description Public linked accounts, if the client requested them. */
                        linked_accounts?: components["schemas"]["LinkedAccount"][];
                        user: components["schemas"]["User"];
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
    update_user: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description ID of the user */
                user: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": {
                    user: {
                        email?: string | null;
                        publish_notifications?: boolean | null;
                    };
                };
            };
        };
        responses: {
            /** @description Successful Response */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        /** @example true */
                        ok: boolean;
                    };
                };
            };
            /** @description Client Error */
            "4XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
            /** @description Server Error */
            "5XX": {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["ApiErrorResponse"];
                };
            };
        };
    };
}
type FlattenedDeepRequired<T> = {
    [K in keyof T]-?: FlattenedDeepRequired<T[K] extends unknown[] | undefined | null ? Extract<T[K], unknown[]>[number] : T[K]>;
};
type ReadonlyArray<T> = [
    Exclude<T, undefined>
] extends [
    unknown[]
] ? Readonly<Exclude<T, undefined>> : Readonly<Exclude<T, undefined>[]>;
export const pathsApiPrivateSessionAuthorizePostResponses200ContentApplicationJsonOneOf0StatusValues: ReadonlyArray<Extract<FlattenedDeepRequired<paths>["/api/private/session/authorize"]["post"]["responses"]["200"]["content"]["application/json"], {
    status: unknown;
}>["status"]> = ["signed_in"];
export const pathsApiPrivateSessionAuthorizePostResponses200ContentApplicationJsonOneOf1StatusValues: ReadonlyArray<Extract<FlattenedDeepRequired<paths>["/api/private/session/authorize"]["post"]["responses"]["200"]["content"]["application/json"], {
    status: unknown;
}>["status"]> = ["signup_required"];
export const crateOwnerInvitationStateValues: ReadonlyArray<FlattenedDeepRequired<components>["schemas"]["CrateOwnerInvitationState"]> = ["pending", "accepted", "declined", "revoked"];
export const endpointScopeValues: ReadonlyArray<FlattenedDeepRequired<components>["schemas"]["EndpointScope"]> = ["publish-new", "publish-update", "trusted-publishing", "yank", "change-owners", "crate-owner-invitations"];
export const linkedAccountOneOf0ProviderValues: ReadonlyArray<Extract<FlattenedDeepRequired<components>["schemas"]["LinkedAccount"], {
    provider: unknown;
}>["provider"]> = ["github"];
export const notableFilesAnalysisOneOf0StatusValues: ReadonlyArray<Extract<FlattenedDeepRequired<components>["schemas"]["NotableFilesAnalysis"], {
    status: unknown;
}>["status"]> = ["error"];
export const ownerOneOf0KindValues: ReadonlyArray<Extract<FlattenedDeepRequired<components>["schemas"]["Owner"], {
    kind: unknown;
}>["kind"]> = ["user"];
export const ownerOneOf1KindValues: ReadonlyArray<Extract<FlattenedDeepRequired<components>["schemas"]["Owner"], {
    kind: unknown;
}>["kind"]> = ["team"];
export const trustpubDataOneOf0ProviderValues: ReadonlyArray<Extract<FlattenedDeepRequired<components>["schemas"]["TrustpubData"], {
    provider: unknown;
}>["provider"]> = ["github"];
export const trustpubDataOneOf1ProviderValues: ReadonlyArray<Extract<FlattenedDeepRequired<components>["schemas"]["TrustpubData"], {
    provider: unknown;
}>["provider"]> = ["gitlab"];
