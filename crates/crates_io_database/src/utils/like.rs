/// Escapes the special characters of SQL `LIKE` patterns, so that the string
/// only matches literally.
pub fn escape_like(value: &str) -> String {
    value
        .replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_")
}
