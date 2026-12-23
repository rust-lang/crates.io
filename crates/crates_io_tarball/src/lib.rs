#![doc = include_str!("../README.md")]

#[cfg(any(feature = "builder", test))]
pub use crate::builder::TarballBuilder;
use crate::limit_reader::LimitErrorReader;
use crate::manifest::validate_manifest;
pub use crate::vcs_info::CargoVcsInfo;
use crates_io_cargo_toml::notable_files::{self, NotableFiles};
pub use crates_io_cargo_toml::{Manifest, StringOrBool};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Included, Unbounded};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use tar_codec::{
    Archive, DecodeError, DecodePolicy, Member, MemberPayload, PaxDecodePolicy,
    PaxVendorExtensionPolicy, SpecialKind, TarArchive, TrailingDataPolicy,
};
use tar_framing::{FrameError, FrameErrorInner};
use tokio::io::{AsyncReadExt, BufReader};
use tracing::{instrument, warn};

#[cfg(any(feature = "builder", test))]
mod builder;
mod limit_reader;
mod manifest;
mod vcs_info;

const DEFAULT_BUF_SIZE: usize = 128 * 1024;

/// Visible characters that new publishes must not use in paths.
///
/// Windows treats `\` as a path separator and `:` as part of a drive prefix or
/// an alternate data stream name. It does not allow `<>"|?*` in file names.
const UNSUPPORTED_PATH_CHARS: [char; 8] = ['\\', ':', '<', '>', '"', '|', '?', '*'];

/// Maximum length in bytes of a single path component. This matches
/// `NAME_MAX` on Linux and macOS, and such names also fit the 255 UTF-16 code
/// unit limit of NTFS.
const MAX_PATH_COMPONENT_LEN: usize = 255;

/// Maximum length in bytes of an entry path, including the package directory.
const MAX_PATH_LEN: usize = 511;

/// Validation rules and resource limits applied while processing a crate tarball.
#[derive(Clone, Copy, Debug)]
pub struct TarballPolicy {
    /// Maximum size in bytes of a crate tarball once decompressed.
    pub unpack_size: u64,
    /// Maximum number of archive entries, including directory entries.
    ///
    /// Metadata headers consumed by the tar parser are not counted. `None`
    /// disables the limit.
    pub entries: Option<usize>,
    /// Maximum size in bytes of the `Cargo.toml` and `.cargo_vcs_info.json`
    /// entries.
    pub metadata_file_size: u64,
    pub compatibility: TarballCompatibility,
}

impl TarballPolicy {
    /// Returns a rule violation in strict mode, or logs it in legacy mode.
    fn enforce_rule(&self, pkg_name: &str, error: TarballError) -> Result<(), TarballError> {
        match self.compatibility {
            TarballCompatibility::Strict => Err(error),
            TarballCompatibility::Legacy => {
                warn!("Accepting tarball `{pkg_name}` despite validation error: {error}");
                Ok(())
            }
        }
    }
}

/// How validation rule violations are handled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TarballCompatibility {
    /// Rejects the tarball. Used for new publishes.
    Strict,
    /// Logs a warning and accepts the tarball. Used for crates that were
    /// published before the rule existed.
    Legacy,
}

impl TarballCompatibility {
    /// Returns the `tar-codec` decoding rules for this mode.
    ///
    /// Strict mode uses the `tar-codec` defaults and also rejects global pax
    /// headers and pax `size` records that differ from the header `size`
    /// field. Older Cargo versions use the header size, so such archives
    /// would extract different files with old and new Cargo versions. The
    /// global header size limit also covers trailing global headers, which
    /// `allow_global_pax_extensions()` skips.
    ///
    /// Legacy mode accepts quirks of older tar writers, like unterminated
    /// names, base-256 IDs, unknown pax vendor records, contiguous files and
    /// data after the end-of-archive marker. Neither mode accepts repeated pax
    /// keywords, which readers resolve differently.
    pub fn decode_policy(self) -> DecodePolicy {
        match self {
            Self::Strict => {
                let pax_policy = PaxDecodePolicy::default()
                    .allow_global_pax_extensions(false)
                    .max_global_extensions_size(0)
                    .cap_size_to_ustar(true);

                DecodePolicy::default().pax_policy(pax_policy)
            }
            Self::Legacy => {
                let pax_policy = PaxDecodePolicy::default()
                    .vendor_extension_policy(PaxVendorExtensionPolicy::AllowUnknown)
                    .allow_base256_uid_and_gid(true);

                DecodePolicy::default()
                    .allow_contiguous_files(true)
                    .trailing_data_policy(TrailingDataPolicy::Ignore)
                    .allow_header_uname_and_gname_without_terminator(true)
                    .allow_gnu_extensions_without_terminator(true)
                    .pax_policy(pax_policy)
            }
        }
    }
}

#[derive(Debug)]
pub struct TarballInfo {
    pub manifest: Manifest,
    /// Notable files derived from the manifest and tarball contents.
    pub notable_files: NotableFiles,
    pub vcs_info: Option<CargoVcsInfo>,
}

#[derive(Debug, thiserror::Error)]
pub enum TarballError {
    #[error("uploaded tarball is malformed or too large when decompressed")]
    Malformed(#[source] std::io::Error),
    #[error("invalid path found: {0}")]
    InvalidPath(String),
    #[error("path contains unsupported character {character:?}: {path:?}")]
    UnsupportedPathCharacter { path: String, character: char },
    #[error("path component ends with a dot or space: {0:?}")]
    TrailingDotOrSpace(String),
    #[error(
        "path component exceeds the maximum length of {max} bytes: {0}",
        max = MAX_PATH_COMPONENT_LEN
    )]
    PathComponentTooLong(String),
    #[error("path exceeds the maximum length of {max} bytes: {0}", max = MAX_PATH_LEN)]
    PathTooLong(String),
    #[error("uploaded tarball is invalid: {0}")]
    Decode(DecodeError),
    #[error("unexpected tar entry type {entry_type} found: {path}")]
    UnexpectedEntry {
        path: String,
        entry_type: &'static str,
    },
    #[error("uploaded tarball contains data after the end of the gzip stream")]
    TrailingData,
    #[error("uploaded tarball contains more than {max} entries")]
    TooManyEntries { max: usize },
    #[error("duplicate path found: {0}")]
    DuplicatePath(PathBuf),
    #[error("path is used as both file and directory: {0}")]
    FileDirectoryConflict(PathBuf),
    #[error("metadata file `{path}` exceeds the maximum size of {max} bytes")]
    MetadataFileTooLarge { path: String, max: u64 },
    #[error("Cargo.toml manifest is missing")]
    MissingManifest,
    #[error("Cargo.toml manifest is invalid: {0}")]
    InvalidManifest(#[from] crates_io_cargo_toml::Error),
    #[error("Cargo.toml notable files are invalid: {0}")]
    InvalidNotableFiles(#[source] notable_files::Error),
    #[error("Cargo.toml manifest is incorrectly cased: {0:?}")]
    IncorrectlyCasedManifest(PathBuf),
    #[error("more than one Cargo.toml manifest in tarball: {0:?}")]
    TooManyManifests(Vec<PathBuf>),
    #[error(transparent)]
    IO(#[from] std::io::Error),
}

impl TarballError {
    fn unexpected_entry(path: &Path, entry_type: &'static str) -> Self {
        let path = path.display().to_string();
        Self::UnexpectedEntry { path, entry_type }
    }
}

impl From<DecodeError> for TarballError {
    fn from(error: DecodeError) -> Self {
        match error {
            DecodeError::Framing(FrameError {
                inner: FrameErrorInner::Io { source },
                ..
            }) => Self::Malformed(source),
            error => Self::Decode(error),
        }
    }
}

#[instrument(skip_all, fields(%pkg_name))]
pub async fn process_tarball<R: tokio::io::AsyncRead + Unpin>(
    pkg_name: &str,
    tarball: R,
    policy: TarballPolicy,
) -> Result<TarballInfo, TarballError> {
    let tarball = BufReader::with_capacity(DEFAULT_BUF_SIZE, tarball);
    // All our data is currently encoded with gzip
    let decoder = async_compression::tokio::bufread::GzipDecoder::new(tarball);

    // Don't let gzip decompression go into the weeeds, apply a fixed cap after
    // which point we say the decompressed source is "too large".
    let mut decoder = LimitErrorReader::new(decoder, policy.unpack_size);

    let mut archive =
        TarArchive::new(&mut decoder).with_policy(policy.compatibility.decode_policy());

    let pkg_root = Path::new(&pkg_name);

    let mut vcs_info = None;
    let mut directories = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut manifests = BTreeMap::new();
    let mut num_entries = 0;

    while let Some(member) = archive.next_member().await? {
        if let Some(max) = policy.entries {
            num_entries += 1;
            if num_entries > max {
                return Err(TarballError::TooManyEntries { max });
            }
        }

        let path_str = &member.metadata().path;

        // Verify that all entries actually start with `$name-$vers/`.
        // Historically Cargo didn't verify this on extraction so you could
        // upload a tarball that contains both `foo-0.1.0/` source code as well
        // as `bar-0.1.0/` source code, and this could overwrite other crates in
        // the registry!
        let entry_path = PathBuf::from(path_str);
        let Ok(in_pkg_path) = entry_path.strip_prefix(pkg_root) else {
            return Err(TarballError::InvalidPath(entry_path.display().to_string()));
        };

        // Cargo never writes `.`, `..` or empty components. `..` could also
        // escape the package directory during extraction.
        let is_canonical = match member {
            Member::Directory { .. } => is_canonical_dir_path(path_str),
            _ => is_canonical_file_path(path_str),
        };
        if !is_canonical {
            return Err(TarballError::InvalidPath(entry_path.display().to_string()));
        }

        check_path_length(path_str)?;

        if let Some(character) = path_str.chars().find(|&c| is_unsupported_path_char(c)) {
            let path = path_str.clone();
            let error = TarballError::UnsupportedPathCharacter { path, character };
            policy.enforce_rule(pkg_name, error)?;
        }

        if has_trailing_dot_or_space(path_str) {
            let error = TarballError::TrailingDotOrSpace(path_str.clone());
            policy.enforce_rule(pkg_name, error)?;
        }

        // Crate packages only need regular files and directories. Other entry
        // types have special or implementation-dependent extraction behavior.
        let (size, payload) = match member {
            Member::File { size, payload, .. } => (size, payload),
            Member::Directory { .. } => {
                if !directories.insert(in_pkg_path.to_path_buf()) {
                    policy.enforce_rule(pkg_name, TarballError::DuplicatePath(entry_path))?;
                }
                continue;
            }
            Member::SymbolicLink { .. } => {
                return Err(TarballError::unexpected_entry(&entry_path, "Symlink"));
            }
            Member::HardLink { .. } => {
                return Err(TarballError::unexpected_entry(&entry_path, "Link"));
            }
            Member::Special { kind, .. } => {
                let entry_type = match kind {
                    SpecialKind::CharacterDevice => "Char",
                    SpecialKind::BlockDevice => "Block",
                    SpecialKind::Fifo => "Fifo",
                };
                return Err(TarballError::unexpected_entry(&entry_path, entry_type));
            }
        };

        // Cargo keeps the last copy of a file, but other tar readers may keep
        // the first one.
        if !files.insert(in_pkg_path.to_path_buf()) {
            policy.enforce_rule(pkg_name, TarballError::DuplicatePath(entry_path.clone()))?;
        }

        // Let's go hunting for the VCS info and crate manifest. The only valid place for these is
        // in the package root in the tarball.
        let max_size = policy.metadata_file_size;
        if in_pkg_path == Path::new(".cargo_vcs_info.json") {
            let contents = read_metadata_payload(payload, size, max_size, &entry_path).await?;
            vcs_info = CargoVcsInfo::from_contents(&contents).ok();
        } else if in_pkg_path.as_os_str().eq_ignore_ascii_case("cargo.toml") {
            // Try to extract and read the Cargo.toml from the tarball, silently erroring if it
            // cannot be read.
            let contents = read_metadata_payload(payload, size, max_size, &entry_path).await?;

            let manifest = Manifest::from_str(&contents)?;
            validate_manifest(&manifest)?;

            manifests.insert(entry_path, manifest);
        }
    }

    // In legacy mode, the tar decoder stops at the end-of-archive marker, so
    // the rest of the gzip member has not been read yet.
    drop(archive);
    tokio::io::copy(&mut decoder, &mut tokio::io::sink())
        .await
        .map_err(TarballError::Malformed)?;

    // The gzip decoder stops after the first member, but tools like `gzip`
    // and `bsdtar` also decode any members that follow it.
    let mut tarball = decoder.into_inner().into_inner();
    let mut next_byte = [0];
    let has_trailing_data = tarball.read(&mut next_byte).await? > 0;
    if has_trailing_data {
        policy.enforce_rule(pkg_name, TarballError::TrailingData)?;
    }

    if manifests.len() > 1 {
        let paths = manifests.keys().cloned().collect();
        policy.enforce_rule(pkg_name, TarballError::TooManyManifests(paths))?;
    }

    // Although we're interested in all possible cases of `Cargo.toml` above to protect users
    // on case-insensitive filesystems, cargo only reads `Cargo.toml` on case-sensitive
    // filesystems, so it takes precedence. Existing crates may still use the lowercase
    // `cargo.toml`.
    let entry = manifests.remove_entry(&pkg_root.join("Cargo.toml"));
    let Some((path, mut manifest)) = entry.or_else(|| manifests.pop_first()) else {
        return Err(TarballError::MissingManifest);
    };

    let file = path.file_name().unwrap_or_default();
    if file == "cargo.toml" {
        let error = TarballError::IncorrectlyCasedManifest(file.into());
        policy.enforce_rule(pkg_name, error)?;
    } else if file != "Cargo.toml" {
        return Err(TarballError::IncorrectlyCasedManifest(file.into()));
    }

    if let Some(file) = find_file_directory_conflict(&directories, &files) {
        let error = TarballError::FileDirectoryConflict(pkg_root.join(file));
        policy.enforce_rule(pkg_name, error)?;
    }

    let notable_files =
        NotableFiles::extract(&mut manifest, files).map_err(|error| match error {
            notable_files::Error::Manifest(error) => TarballError::InvalidManifest(error),
            error => TarballError::InvalidNotableFiles(error),
        })?;

    Ok(TarballInfo {
        manifest,
        notable_files,
        vcs_info,
    })
}

/// Returns a file that another file or directory entry is nested under, like
/// `src/lib.rs` in a tarball that also contains `src/lib.rs/foo`, or a file
/// that also appears as a directory entry.
///
/// Such tarballs cannot be extracted to a filesystem.
fn find_file_directory_conflict<'a>(
    dirs: &BTreeSet<PathBuf>,
    files: &'a BTreeSet<PathBuf>,
) -> Option<&'a Path> {
    // `Path` orders by components, so the paths nested under a file sort
    // directly after it.
    files.iter().map(PathBuf::as_path).find(|&file| {
        let conflicts = |path: &PathBuf| path.starts_with(file);
        let next_dir = dirs.range::<Path, _>((Included(file), Unbounded)).next();
        let next_file = files.range::<Path, _>((Excluded(file), Unbounded)).next();
        next_dir.is_some_and(conflicts) || next_file.is_some_and(conflicts)
    })
}

/// Returns whether no component of `path` is empty, `.` or `..`.
fn has_canonical_names(path: &str) -> bool {
    path.split('/').all(|name| !matches!(name, "" | "." | ".."))
}

/// Directories may end with `/` and may name the package root itself.
fn is_canonical_dir_path(path: &str) -> bool {
    has_canonical_names(path.strip_suffix('/').unwrap_or(path))
}

/// Files must name something below the package root.
fn is_canonical_file_path(path: &str) -> bool {
    path.contains('/') && has_canonical_names(path)
}

/// Returns whether any component of `path` ends with a dot or a space.
///
/// On Windows, Cargo unpacks `src/lib.rs.` to `src/lib.rs`, where it can
/// overwrite another file from the crate. Cargo also fails there when it unpacks
/// a file from a directory whose name ends with a space.
fn has_trailing_dot_or_space(path: &str) -> bool {
    path.split('/').any(|name| name.ends_with(['.', ' ']))
}

/// Returns whether new publishes must not use this character in paths.
///
/// This includes all control characters. Windows does not allow U+0001 to U+001F
/// in file names, and terminals can interpret control characters as commands.
fn is_unsupported_path_char(c: char) -> bool {
    c.is_control() || is_invisible(c) || UNSUPPORTED_PATH_CHARS.contains(&c)
}

/// Returns whether a character is invisible or changes the text direction, so
/// that two different paths can look the same.
///
/// These are the characters with the Unicode property
/// `Default_Ignorable_Code_Point` and the line and paragraph separators U+2028
/// and U+2029. Variation selectors are not included, because emoji in file names
/// use them.
fn is_invisible(c: char) -> bool {
    matches!(c,
        '\u{ad}'
        | '\u{34f}'
        | '\u{61c}'
        | '\u{115f}'..='\u{1160}'
        | '\u{17b4}'..='\u{17b5}'
        | '\u{180e}'
        | '\u{200b}'..='\u{200f}'
        | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}'
        | '\u{3164}'
        | '\u{feff}'
        | '\u{ffa0}'
        | '\u{fff0}'..='\u{fff8}'
        | '\u{1bca0}'..='\u{1bca3}'
        | '\u{1d173}'..='\u{1d17a}'
        | '\u{e0000}'..='\u{e00ff}'
        | '\u{e01f0}'..='\u{e0fff}'
    )
}

/// Rejects overly long path components and paths.
fn check_path_length(path: &str) -> Result<(), TarballError> {
    let longest_name = path.split('/').map(str::len).max().unwrap_or_default();
    if longest_name > MAX_PATH_COMPONENT_LEN {
        return Err(TarballError::PathComponentTooLong(path.into()));
    }

    if path.len() > MAX_PATH_LEN {
        return Err(TarballError::PathTooLong(path.into()));
    }

    Ok(())
}

/// Reads a metadata file payload into memory after checking its declared size.
async fn read_metadata_payload<P: MemberPayload<Error = DecodeError>>(
    payload: P,
    size: u64,
    max: u64,
    path: &Path,
) -> Result<String, TarballError> {
    if size > max {
        let path = path.display().to_string();
        return Err(TarballError::MetadataFileTooLarge { path, max });
    }

    let contents = read_payload(payload).await?;
    String::from_utf8(contents)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error).into())
}

/// Reads the remaining payload of a tar member into memory.
pub async fn read_payload<P: MemberPayload>(mut payload: P) -> Result<Vec<u8>, P::Error> {
    let mut contents = Vec::new();
    let mut chunk = Vec::new();
    while payload.next_chunk(&mut chunk, DEFAULT_BUF_SIZE).await? {
        contents.extend_from_slice(&chunk);
    }
    Ok(contents)
}
