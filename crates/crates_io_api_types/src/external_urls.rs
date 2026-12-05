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
    use claims::assert_some_eq;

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
        assert_eq!(
            remove_blocked_urls(Some(String::from("http://rust-ci.organists.com")),),
            Some(String::from("http://rust-ci.organists.com"))
        );
    }

    #[test]
    fn domain_blocked_url() {
        assert_eq!(
            remove_blocked_urls(Some(String::from(
                "http://rust-ci.org/crate/crate-0.1/doc/crate-0.1",
            ),),),
            None
        );
    }

    #[test]
    fn domain_blocked_subdomain() {
        assert_eq!(
            remove_blocked_urls(Some(String::from(
                "http://www.rust-ci.org/crate/crate-0.1/doc/crate-0.1",
            ),),),
            None
        );
    }

    #[test]
    fn domain_blocked_non_subdomain() {
        let input = Some(String::from("http://foorust-ci.org/"));
        let result = remove_blocked_urls(input);
        assert_some_eq!(result, "http://foorust-ci.org/");
    }

    #[test]
    fn domain_blocked_url_trailing_dot() {
        assert_eq!(
            remove_blocked_urls(Some(String::from(
                "http://rust-ci.org./crate/crate-0.1/doc/crate-0.1",
            ))),
            None
        );
        assert_eq!(
            remove_blocked_urls(Some(String::from("https://rust-ci.org.:8080/path?q=1"))),
            None
        );
        assert_eq!(
            remove_blocked_urls(Some(String::from("http://RUST-CI.ORG./crate/crate-0.1"))),
            None
        );
    }

    #[test]
    fn domain_blocked_subdomain_trailing_dot() {
        assert_eq!(
            remove_blocked_urls(Some(String::from(
                "http://www.rust-ci.org./crate/crate-0.1/doc/crate-0.1",
            ))),
            None
        );
        assert_eq!(
            remove_blocked_urls(Some(String::from("http://a.b.rust-ci.org./"))),
            None
        );
    }

    #[test]
    fn domain_blocked_multiple_trailing_dots() {
        assert!(domain_is_blocked("rust-ci.org.."));
        assert!(domain_is_blocked("www.rust-ci.org..."));
        assert_eq!(
            remove_blocked_urls(Some(String::from("http://rust-ci.org../foo"))),
            None
        );
        assert_eq!(
            remove_blocked_urls(Some(String::from("http://www.rust-ci.org.../foo"))),
            None
        );
    }

    #[test]
    fn domain_blocked_bare_dot_host() {
        assert!(!domain_is_blocked("."));
        assert!(!domain_is_blocked("..."));
        assert_some_eq!(
            remove_blocked_urls(Some(String::from("http://./"))),
            "http://./"
        );
    }

    #[test]
    fn domain_blocked_non_subdomain_trailing_dot() {
        assert_some_eq!(
            remove_blocked_urls(Some(String::from("http://foorust-ci.org./"))),
            "http://foorust-ci.org./"
        );
        assert_some_eq!(
            remove_blocked_urls(Some(String::from("http://rust-ci.organists.com./"))),
            "http://rust-ci.organists.com./"
        );
        assert_some_eq!(
            remove_blocked_urls(Some(String::from("https://crates.io./"))),
            "https://crates.io./"
        );
    }
}
