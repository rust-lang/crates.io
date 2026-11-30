use std::collections::BTreeSet;
use std::fs::read_dir;
use std::io;
use std::path::{Component, Path, PathBuf};

/// A trait for abstracting over filesystem operations.
///
/// This trait is primarily used for target auto-discovery in the
/// [`complete_from_abstract_filesystem()`](crate::Manifest::complete_from_abstract_filesystem) method.
pub trait AbstractFilesystem {
    /// Returns a set of file and folder names in the given directory.
    ///
    /// This method should return a [`std::io::ErrorKind::NotFound`] error if the
    /// directory does not exist.
    fn file_names_in<T: AsRef<Path>>(&self, rel_path: T) -> io::Result<BTreeSet<Box<str>>>;
}

/// A [`AbstractFilesystem`] implementation that reads from the actual filesystem
/// within the given root path.
pub struct Filesystem<'a> {
    path: &'a Path,
}

impl<'a> Filesystem<'a> {
    pub fn new(path: &'a Path) -> Self {
        Self { path }
    }
}

impl AbstractFilesystem for Filesystem<'_> {
    fn file_names_in<T: AsRef<Path>>(&self, rel_path: T) -> io::Result<BTreeSet<Box<str>>> {
        Ok(read_dir(self.path.join(rel_path))?
            .filter_map(|entry| {
                entry
                    .ok()
                    .map(|e| e.file_name().to_string_lossy().to_string().into_boxed_str())
            })
            .collect())
    }
}

/// An [`AbstractFilesystem`] backed by a list of package-relative paths.
///
/// The paths are kept sorted, so that all descendants of a directory form a
/// contiguous range that can be found with a binary search.
pub struct PathsFileSystem(Vec<PathBuf>);

impl PathsFileSystem {
    /// Creates an abstract filesystem from package-relative paths.
    pub fn new(mut paths: Vec<PathBuf>) -> Self {
        paths.sort_unstable();
        Self(paths)
    }

    /// Returns whether the backing path list contains the exact path.
    pub fn contains<P: AsRef<Path>>(&self, path: P) -> bool {
        let path = path.as_ref();
        self.0.binary_search_by_key(&path, PathBuf::as_path).is_ok()
    }

    /// Returns the path that matches the given path, ignoring ASCII case.
    ///
    /// An exact match takes precedence. Otherwise, the first matching path in
    /// sorted order is returned.
    pub fn find_case_insensitive<P: AsRef<Path>>(&self, path: P) -> Option<&Path> {
        let path = path.as_ref();
        if let Ok(index) = self.0.binary_search_by_key(&path, PathBuf::as_path) {
            return Some(&self.0[index]);
        }

        let mut paths = self.0.iter().map(PathBuf::as_path);
        paths.find(|candidate| candidate.as_os_str().eq_ignore_ascii_case(path))
    }
}

impl AbstractFilesystem for PathsFileSystem {
    fn file_names_in<T: AsRef<Path>>(&self, rel_path: T) -> io::Result<BTreeSet<Box<str>>> {
        let mut rel_path = rel_path.as_ref();

        // Deal with relative paths that start with `./`
        let mut components = rel_path.components();
        while components.next() == Some(Component::CurDir) {
            rel_path = components.as_path();
        }

        let start = self.0.partition_point(|path| path.as_path() < rel_path);
        let file_names = self.0[start..]
            .iter()
            .map_while(move |path| path.strip_prefix(rel_path).ok())
            .filter_map(|name| match name.components().next() {
                Some(Component::Normal(path)) => path.to_str(),
                _ => None,
            })
            .map(From::from)
            .collect();

        Ok(file_names)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fs(paths: &[&str]) -> PathsFileSystem {
        PathsFileSystem::new(paths.iter().map(PathBuf::from).collect())
    }

    #[test]
    fn find_case_insensitive_prefers_exact_match() {
        let fs = fs(&["README.md", "readme.md"]);
        let path = fs.find_case_insensitive("readme.md");
        assert_eq!(path, Some(Path::new("readme.md")));
    }

    #[test]
    fn find_case_insensitive_ignores_ascii_case() {
        let fs = fs(&["docs/Readme.md"]);
        let path = fs.find_case_insensitive("DOCS/README.MD");
        assert_eq!(path, Some(Path::new("docs/Readme.md")));
    }

    #[test]
    fn find_case_insensitive_returns_first_sorted_match() {
        let fs = fs(&["readme.md", "Readme.md"]);
        let path = fs.find_case_insensitive("README.md");
        assert_eq!(path, Some(Path::new("Readme.md")));
    }

    #[test]
    fn find_case_insensitive_returns_none_without_match() {
        let fs = fs(&["README.md"]);
        assert_eq!(fs.find_case_insensitive("README.txt"), None);
    }
}
