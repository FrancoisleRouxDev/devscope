// types.rs - shared data structures.
// Defines ScanOptions, FileStats, LanguageStats and ScanResult, with
// PyO3 conversions so they cross the Rust -> Python boundary cleanly.
// (Example logic: field set mirrors the planned data contract in the README.)

#[cfg(feature = "python")]
use pyo3::prelude::*;

/// Options passed in from Python. Every field has a default.
#[cfg(feature = "python")]
#[cfg_attr(feature = "python", pyclass(get_all, set_all))]
#[derive(Clone, Debug, serde::Serialize)]
pub struct ScanOptions {
    /// Extra directory/file names to skip, on top of .gitignore.
    pub extra_ignores: Vec<String>,
    /// Skip files larger than this many bytes (avoids huge generated files).
    pub max_file_size: u64,
}

#[cfg(feature = "python")]
#[pymethods]
impl ScanOptions {
    #[new]
    #[pyo3(signature = (extra_ignores=Vec::new(), max_file_size=5_000_000))]
    fn new(extra_ignores: Vec<String>, max_file_size: u64) -> Self {
        Self { extra_ignores, max_file_size }
    }
}

/// Line counts for a single file.
#[cfg(feature = "python")]
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct FileStats {
    pub path: String,
    pub language: String,
    pub code: u64,
    pub comments: u64,
    pub blanks: u64,
}

#[cfg(feature = "python")]
impl FileStats {
    pub fn total_lines(&self) -> u64 {
        self.code + self.comments + self.blanks
    }
}

/// Aggregated counts for one language.
#[cfg(feature = "python")]
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct LanguageStats {
    pub name: String,
    pub files: u64,
    pub code: u64,
    pub comments: u64,
    pub blanks: u64,
}

/// A project folder found under a workspace root.
#[cfg(feature = "python")]
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct ProjectInfo {
    pub path: String,
    pub name: String,
    /// What marked it as a project: "git", "node", "rust", "python", ...
    pub kinds: Vec<String>,
    pub size_bytes: u64,
    /// Bytes inside rebuildable folders (node_modules, target, venv, ...).
    pub junk_bytes: u64,
    pub junk_dirs: Vec<String>,
    /// Newest modification time (unix seconds) of files outside junk and .git.
    pub last_modified: i64,
}

/// One possible leaked secret. The value itself is never returned.
#[cfg(feature = "python")]
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct SecretFinding {
    pub path: String,
    /// 1-based line number; 0 for whole-file findings (e.g. a private key file).
    pub line: u64,
    pub kind: String,
}

/// Files and bytes for one category (Images, Video, Archives, ...).
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct CategoryStats {
    pub name: String,
    pub files: u64,
    pub bytes: u64,
}

/// One file in a folder report.
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct FolderFile {
    pub path: String,
    pub size: u64,
    /// Modification time, unix seconds (0 if unknown).
    pub modified: i64,
    pub category: String,
    /// Why it is listed as clutter ("installer", "copy"); empty otherwise.
    pub reason: String,
}

/// A top-level subfolder and how much it holds.
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct DirStat {
    pub path: String,
    pub name: String,
    pub files: u64,
    pub bytes: u64,
}

/// Files whose last change falls in an age range.
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct AgeBucket {
    pub label: String,
    pub files: u64,
    pub bytes: u64,
}

/// General analysis of any folder (Downloads, Documents, a drive, ...).
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct FolderReport {
    pub root: String,
    pub total_files: u64,
    pub total_bytes: u64,
    pub duration_ms: u64,
    /// Code projects found inside (used to pick the best view).
    pub project_count: u64,
    pub categories: Vec<CategoryStats>,
    pub largest_files: Vec<FolderFile>,
    pub largest_dirs: Vec<DirStat>,
    pub age_buckets: Vec<AgeBucket>,
    pub clutter: Vec<FolderFile>,
}

/// Files with identical content.
#[cfg(feature = "python")]
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct DuplicateGroup {
    pub size: u64,
    pub paths: Vec<String>,
    /// Space freed by keeping just one copy: size * (copies - 1).
    pub wasted: u64,
}

/// Everything the API needs to answer one scan request.
#[cfg(feature = "python")]
#[cfg_attr(feature = "python", pyclass(get_all))]
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct ScanResult {
    pub root: String,
    pub total_files: u64,
    pub total_lines: u64,
    pub code: u64,
    pub comments: u64,
    pub blanks: u64,
    pub duration_ms: u64,
    pub languages: Vec<LanguageStats>,
    pub largest_files: Vec<FileStats>,
}
