use std::{
    fs,
    path::{Path, PathBuf},
};

/// A conservative workspace authorization policy for managed execution.
///
/// Roots are canonicalized at construction. Path checks are performed against
/// canonical targets so symlinks and Windows junctions cannot escape a root.
/// Write checks canonicalize the parent and refuse to traverse a final symlink.
#[derive(Clone, Debug)]
pub struct WorkspacePolicy {
    roots: Vec<PathBuf>,
}

impl WorkspacePolicy {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, String> {
        Self::with_roots(std::iter::once(root))
    }

    pub fn with_roots<I, P>(roots: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = P>,
        P: Into<PathBuf>,
    {
        let mut canonical_roots = Vec::new();
        for root in roots {
            let root = root.into();
            let canonical = fs::canonicalize(&root)
                .map_err(|e| format!("cannot authorize workspace {}: {e}", root.display()))?;
            if !canonical.is_dir() {
                return Err(format!(
                    "workspace root is not a directory: {}",
                    canonical.display()
                ));
            }
            if !canonical_roots
                .iter()
                .any(|existing| existing == &canonical)
            {
                canonical_roots.push(canonical);
            }
        }
        if canonical_roots.is_empty() {
            return Err("workspace policy requires at least one root".into());
        }
        Ok(Self {
            roots: canonical_roots,
        })
    }

    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    pub fn contains(&self, path: &Path) -> bool {
        self.roots.iter().any(|root| path.starts_with(root))
    }

    /// Resolve an existing path and require it to live under an authorized root.
    pub fn validate_existing(&self, path: &Path) -> Result<PathBuf, String> {
        let canonical = fs::canonicalize(path)
            .map_err(|e| format!("cannot resolve {}: {e}", path.display()))?;
        if !self.contains(&canonical) {
            return Err(format!(
                "path {} is outside authorized workspaces {}",
                canonical.display(),
                self.roots
                    .iter()
                    .map(|root| root.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        Ok(canonical)
    }

    /// Resolve a write target without following a final symlink. The parent
    /// must already exist and be authorized; the returned path is canonical for
    /// the parent with the original file name appended.
    pub fn validate_write(&self, path: &Path) -> Result<PathBuf, String> {
        let parent = path
            .parent()
            .ok_or_else(|| format!("path has no parent: {}", path.display()))?;
        let file_name = path
            .file_name()
            .ok_or_else(|| format!("path has no file name: {}", path.display()))?;
        let canonical_parent = fs::canonicalize(parent)
            .map_err(|e| format!("cannot resolve parent {}: {e}", parent.display()))?;
        if !self.contains(&canonical_parent) {
            return Err(format!(
                "write parent {} is outside authorized workspaces",
                canonical_parent.display()
            ));
        }
        if let Ok(metadata) = fs::symlink_metadata(path) {
            if metadata.file_type().is_symlink() {
                return Err(format!(
                    "refusing to write through symlink {}",
                    path.display()
                ));
            }
        }
        Ok(canonical_parent.join(file_name))
    }
}
