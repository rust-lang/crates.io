use crates_io_tarball::{TarballCompatibility, TarballError, TarballInfo, TarballPolicy};

pub const MANIFEST: &[u8] = b"[package]\nname = \"foo\"\nversion = \"0.0.1\"\n";
pub const STRICT: TarballPolicy = TarballPolicy {
    unpack_size: 512 * 1024 * 1024,
    entries: None,
    metadata_file_size: 1024 * 1024,
    compatibility: TarballCompatibility::Strict,
};
pub const LEGACY: TarballPolicy = TarballPolicy {
    compatibility: TarballCompatibility::Legacy,
    ..STRICT
};

pub fn describe_result(result: Result<TarballInfo, TarballError>) -> String {
    result.map_or_else(|error| error.to_string(), |_| "ok".to_string())
}
