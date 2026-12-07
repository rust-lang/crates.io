use url::Url;

/// Hosts in this list are known to not be hosting documentation,
/// and are possibly of malicious intent e.g. ad tracking networks, etc.
const DOMAIN_BLOCKLIST: &[&str] = &[
    "rust-ci.org",
    "rustless.org",
    "ironframework.io",
    "nebulanet.cc",
    "esp-rs.org",
    "ncollide.org",
    "trunkrs.dev",
];

/// Returns `None` if the documentation URL host matches a blocked host.
pub fn remove_blocked_urls(url: Option<String>) -> Option<String> {
    // Handles if documentation URL is None
    let url = url?;

    // Handles unsuccessful parsing of documentation URL
    let parsed_url = match Url::parse(&url) {
        Ok(parsed_url) => parsed_url,
        Err(_) => return None,
    };

    // Extract host string from documentation URL
    let url_host = parsed_url.host_str()?;

    // Match documentation URL host against blocked host array elements
    if domain_is_blocked(url_host) {
        None
    } else {
        Some(url)
    }
}

/// Returns `true` if `domain` matches a blocked host or any of its subdomains.
///
/// Trailing dots (DNS root labels) are stripped before matching.
fn domain_is_blocked(domain: &str) -> bool {
    let domain = domain.trim_end_matches('.');

    DOMAIN_BLOCKLIST
        .iter()
        .any(|blocked| &domain == blocked || domain_is_subdomain(domain, blocked))
}

fn domain_is_subdomain(potential_subdomain: &str, root: &str) -> bool {
    if !potential_subdomain.ends_with(root) {
        return false;
    }

    let root_with_prefix = format!(".{root}");
    potential_subdomain.ends_with(&root_with_prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url_is_blocked(url: &str) -> bool {
        remove_blocked_urls(Some(url.into())).is_none()
    }

    #[test]
    fn domain_blocked_no_url_provided() {
        assert_eq!(remove_blocked_urls(None), None);
    }

    #[test]
    fn domain_blocked_invalid_url() {
        assert_eq!(remove_blocked_urls(Some(String::from("not a url"))), None);
    }

    #[test]
    fn domain_blocked_url_contains_partial_match() {
        assert!(!url_is_blocked("http://rust-ci.organists.com"));
    }

    #[test]
    fn domain_blocked_url() {
        assert!(url_is_blocked("http://rust-ci.org/crate/crate-0.1"));
    }

    #[test]
    fn domain_blocked_subdomain() {
        assert!(url_is_blocked("http://www.rust-ci.org/crate/crate-0.1"));
    }

    #[test]
    fn domain_blocked_non_subdomain() {
        assert!(!url_is_blocked("http://foorust-ci.org/"));
    }

    #[test]
    fn domain_blocked_url_trailing_dot() {
        assert!(url_is_blocked("http://rust-ci.org./crate/crate-0.1"));
        assert!(url_is_blocked("https://rust-ci.org.:8080/path?q=1"));
        assert!(url_is_blocked("http://RUST-CI.ORG./crate/crate-0.1"));
    }

    #[test]
    fn domain_blocked_subdomain_trailing_dot() {
        assert!(url_is_blocked("http://www.rust-ci.org./crate/crate-0.1"));
        assert!(url_is_blocked("http://a.b.rust-ci.org./"));
    }

    #[test]
    fn domain_blocked_multiple_trailing_dots() {
        assert!(domain_is_blocked("rust-ci.org.."));
        assert!(domain_is_blocked("www.rust-ci.org..."));
        assert!(url_is_blocked("http://rust-ci.org../foo"));
        assert!(url_is_blocked("http://www.rust-ci.org.../foo"));
    }

    #[test]
    fn domain_blocked_bare_dot_host() {
        assert!(!domain_is_blocked("."));
        assert!(!domain_is_blocked("..."));
        assert!(!url_is_blocked("http://./"));
    }

    #[test]
    fn domain_blocked_non_subdomain_trailing_dot() {
        assert!(!url_is_blocked("http://foorust-ci.org./"));
        assert!(!url_is_blocked("http://rust-ci.organists.com./"));
        assert!(!url_is_blocked("https://crates.io./"));
    }
}
