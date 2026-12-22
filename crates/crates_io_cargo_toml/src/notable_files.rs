use crate::{
    Error as ManifestError, Manifest, MaybeInherited, PathsFileSystem, Product, StringOrBool,
};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

/// README file names that Cargo detects when `package.readme` is unset.
const DEFAULT_README_FILES: [&str; 3] = ["README.md", "README.txt", "README"];

/// Changelog file name detected at the package root, ignoring ASCII case.
const CHANGELOG_FILE: &str = "CHANGELOG.md";

/// Metadata describing a package source file.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
#[schema(as = NotableFile)]
pub struct SourceFile {
    /// The path relative to the package root.
    ///
    /// If `exists` is `false`, the path may contain `..` or be absolute.
    pub path: String,
    /// Whether the file is present in the package source inventory.
    ///
    /// This field is omitted if the file is present.
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub exists: bool,
}

impl SourceFile {
    fn existing(path: &Path) -> Self {
        let path = utf8_path(path);
        Self { path, exists: true }
    }

    fn missing(path: &Path) -> Self {
        let path = utf8_path(path);
        Self {
            path,
            exists: false,
        }
    }
}

/// Metadata describing a library target.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
#[schema(as = NotableLibraryFile)]
pub struct LibraryMetadata {
    /// The library source file.
    #[serde(flatten)]
    pub source: SourceFile,
    /// The target name used by Cargo.
    pub name: String,
    /// Whether the library is a procedural macro.
    ///
    /// This field is omitted if the library is not a procedural macro.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_proc_macro: bool,
}

/// Metadata describing a binary target.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
#[schema(as = NotableBinaryFile)]
pub struct BinaryMetadata {
    /// The binary source file.
    #[serde(flatten)]
    pub source: SourceFile,
    /// The target name used by Cargo.
    pub name: String,
}

/// Notable files of a package, like its build script, targets, README, and
/// changelog.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
pub struct NotableFiles {
    /// The package build script.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub build: Option<SourceFile>,
    /// The package library target, if declared or inferred.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub lib: Option<LibraryMetadata>,
    /// The package binary targets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bins: Vec<BinaryMetadata>,
    /// The package README, if declared or detected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub readme: Option<SourceFile>,
    /// The package changelog, if detected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub changelog: Option<SourceFile>,
}

/// The stored outcome of package notable files analysis.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
#[serde(untagged)]
pub enum NotableFilesAnalysis {
    /// Notable files analysis failed permanently.
    Error {
        #[schema(inline)]
        status: ErrorStatus,
    },
    /// Notable files analysis completed successfully.
    Success(NotableFiles),
}

impl NotableFilesAnalysis {
    /// Returns the notable files, or `None` if the analysis failed.
    fn files(&self) -> Option<&NotableFiles> {
        match self {
            Self::Error { .. } => None,
            Self::Success(files) => Some(files),
        }
    }

    /// Returns whether the package has a library target, or `None` if the
    /// analysis failed.
    pub fn has_lib(&self) -> Option<bool> {
        self.files().map(|files| files.lib.is_some())
    }

    /// Returns the names of the binary targets, or `None` if the analysis
    /// failed.
    pub fn bin_names(&self) -> Option<Vec<String>> {
        let files = self.files()?;
        Some(files.bins.iter().map(|bin| bin.name.clone()).collect())
    }
}

impl From<NotableFiles> for NotableFilesAnalysis {
    fn from(metadata: NotableFiles) -> Self {
        Self::Success(metadata)
    }
}

/// The status stored for a failed notable files analysis.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorStatus {
    /// Notable files analysis failed permanently.
    Error,
}

impl NotableFiles {
    /// Completes a manifest and extracts metadata using its package path inventory.
    ///
    /// The inventory must contain package-relative paths. Completing the manifest
    /// mutates it to include inferred targets and defaults.
    pub fn extract<I, P>(manifest: &mut Manifest, paths: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let paths = paths
            .into_iter()
            .map(|path| normalize_path(path.as_ref()))
            .collect::<Result<Vec<_>, _>>()?;

        let fs = PathsFileSystem::new(paths);
        manifest.complete_from_abstract_filesystem(&fs)?;

        let build = manifest
            .package
            .as_ref()
            .and_then(|package| match package.build.as_ref() {
                Some(StringOrBool::String(path)) => Some(path.as_str()),
                Some(StringOrBool::Bool(true)) => Some("build.rs"),
                Some(StringOrBool::Bool(false)) => None,
                None => None, // No build script was declared or discovered.
            })
            .map(|path| source_file(path, &fs))
            .transpose()?;

        let lib = manifest
            .lib
            .as_ref()
            .map(|library| library_metadata(library, &fs))
            .transpose()?;

        let bins = manifest
            .bin
            .iter()
            .map(|binary| binary_metadata(binary, &fs))
            .collect::<Result<_, _>>()?;

        let readme = match manifest.package.as_ref().and_then(|p| p.readme.as_ref()) {
            Some(_) => declared_readme(manifest).map(|path| match normalize_path(path) {
                Ok(normalized) => find_case_insensitive(&normalized, &fs),
                Err(_) => SourceFile::missing(path),
            }),
            None => DEFAULT_README_FILES
                .into_iter()
                .find_map(|path| fs.find_case_insensitive(path))
                .map(SourceFile::existing),
        };

        let changelog = fs
            .find_case_insensitive(CHANGELOG_FILE)
            .map(SourceFile::existing);

        Ok(Self {
            build,
            lib,
            bins,
            readme,
            changelog,
        })
    }

    /// Returns an error if a notable file is missing from the file inventory.
    pub fn require_existing_sources(&self) -> Result<(), Error> {
        if let Some(source) = &self.build
            && !source.exists
        {
            return Err(Error::MissingSourceFile {
                target: "build script".into(),
                path: source.path.clone(),
            });
        }

        if let Some(library) = &self.lib
            && !library.source.exists
        {
            return Err(Error::MissingSourceFile {
                target: format!("library target `{}`", library.name),
                path: library.source.path.clone(),
            });
        }

        if let Some(binary) = self.bins.iter().find(|binary| !binary.source.exists) {
            return Err(Error::MissingSourceFile {
                target: format!("binary target `{}`", binary.name),
                path: binary.source.path.clone(),
            });
        }

        if let Some(readme) = &self.readme
            && !readme.exists
        {
            return Err(Error::MissingSourceFile {
                target: "README".into(),
                path: readme.path.clone(),
            });
        }

        Ok(())
    }

    /// Returns an error if the declared README only matches a file whose path
    /// differs in case.
    ///
    /// Cargo 1.62 and later always package the declared README under its
    /// exact path.
    pub fn require_exact_readme(&self, manifest: &Manifest) -> Result<(), Error> {
        if let Some(readme) = &self.readme
            && readme.exists
            && let Some(declared) = declared_readme(manifest)
        {
            let path = utf8_path(&normalize_path(declared)?);
            if readme.path != path {
                let found = readme.path.clone();
                return Err(Error::ReadmeCaseMismatch { path, found });
            }
        }

        Ok(())
    }
}

/// An error encountered while extracting or validating package notable files.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The manifest could not be completed from the file inventory.
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    /// A target path is absolute or escapes the package root.
    #[error("target path `{0}` is outside the package root")]
    OutsidePackage(String),
    /// A target path resolves to the package root rather than a source file.
    #[error("target path `{0}` resolves to the package root")]
    PackageRoot(String),
    /// A completed target is missing a required field.
    #[error("{target} target is missing its `{field}` field")]
    MissingTargetField {
        /// A human-readable target identifier.
        target: String,
        /// The missing manifest field.
        field: &'static str,
    },
    /// A notable file is missing from the file inventory.
    #[error("{target} source file `{path}` is missing from the package")]
    MissingSourceFile {
        /// A human-readable target identifier.
        target: String,
        /// The package-relative source path.
        path: String,
    },
    /// The declared README only matches a file whose path differs in case.
    #[error("README source file `{path}` only exists as `{found}` in the package")]
    ReadmeCaseMismatch {
        /// The declared package-relative README path.
        path: String,
        /// The package-relative path of the file that differs only in case.
        found: String,
    },
}

fn library_metadata(
    library: &Product,
    inventory: &PathsFileSystem,
) -> Result<LibraryMetadata, Error> {
    let name = target_field(library.name.as_deref(), "library", "name")?;
    let path = target_field(library.path.as_deref(), "library", "path")?;

    Ok(LibraryMetadata {
        source: source_file(path, inventory)?,
        name: name.to_string(),
        // Cargo also accepts `crate-type = ["proc-macro"]`, but warns against it.
        is_proc_macro: library.proc_macro
            || library
                .crate_type
                .iter()
                .flatten()
                .any(|crate_type| crate_type == "proc-macro"),
    })
}

fn binary_metadata(binary: &Product, inventory: &PathsFileSystem) -> Result<BinaryMetadata, Error> {
    let target = binary
        .name
        .as_deref()
        .map(|name| format!("binary `{name}`"))
        .unwrap_or_else(|| "binary".to_string());
    let name = target_field(binary.name.as_deref(), &target, "name")?;
    let path = target_field(binary.path.as_deref(), &target, "path")?;

    Ok(BinaryMetadata {
        source: source_file(path, inventory)?,
        name: name.to_string(),
    })
}

fn target_field<'a>(
    value: Option<&'a str>,
    target: &str,
    field_name: &'static str,
) -> Result<&'a str, Error> {
    value.ok_or_else(|| Error::MissingTargetField {
        target: target.to_string(),
        field: field_name,
    })
}

fn source_file(path: &str, inventory: &PathsFileSystem) -> Result<SourceFile, Error> {
    let normalized = normalize_path(Path::new(path))?;
    let exists = inventory.contains(&normalized);
    let path = utf8_path(&normalized);

    Ok(SourceFile { path, exists })
}

/// Returns the README path declared in the manifest, if any.
fn declared_readme(manifest: &Manifest) -> Option<&Path> {
    match manifest.package.as_ref()?.readme.as_ref()? {
        MaybeInherited::Local(StringOrBool::String(path)) => Some(Path::new(path)),
        MaybeInherited::Local(StringOrBool::Bool(true)) => Some(Path::new("README.md")),
        MaybeInherited::Local(StringOrBool::Bool(false)) => None,
        // Published manifests have workspace inheritance resolved already.
        MaybeInherited::Inherited { .. } => None,
    }
}

/// Looks up a path case-insensitively, like Cargo on macOS and Windows.
fn find_case_insensitive(path: &Path, inventory: &PathsFileSystem) -> SourceFile {
    match inventory.find_case_insensitive(path) {
        Some(path) => SourceFile::existing(path),
        None => SourceFile::missing(path),
    }
}

fn utf8_path(path: &Path) -> String {
    let path = path.to_str().expect("manifest paths are valid UTF-8");
    path.to_string()
}

fn normalize_path(path: &Path) -> Result<PathBuf, Error> {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(component) => normalized.push(component),
            Component::ParentDir if normalized.pop() => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::OutsidePackage(path.display().to_string()));
            }
        }
    }

    if normalized.as_os_str().is_empty() {
        Err(Error::PackageRoot(path.display().to_string()))
    } else {
        Ok(normalized)
    }
}

fn default_true() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

fn is_false(value: &bool) -> bool {
    !value
}
