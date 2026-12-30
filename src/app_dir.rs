//! App data folder paths.

use std::path::{Path, PathBuf};

/// Environment variable that overrides the data folder (used by tests).
pub const DATA_DIR_ENV: &str = "XGUARD_DATA_DIR";

/// Where XGuard keeps its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    /// The data folder (default `%APPDATA%/DunganSoft/XGuard`).
    pub data_dir: PathBuf,
    /// The encrypted database file.
    pub db_path: PathBuf,
    /// The DPAPI-locked database key file.
    pub key_path: PathBuf,
    /// The log folder.
    pub log_dir: PathBuf,
}

impl AppDirs {
    /// Resolve the paths from the environment and the OS app data folder.
    pub fn resolve() -> Result<Self, String> {
        let override_dir = std::env::var_os(DATA_DIR_ENV).filter(|v| !v.is_empty()).map(PathBuf::from);
        let app_data = directories::BaseDirs::new().map(|b| b.data_dir().to_path_buf());
        Self::resolve_with(override_dir, app_data.as_deref())
    }

    /// Resolve the paths from an explicit override and app data folder.
    /// Pure: does not touch the environment or the filesystem.
    pub fn resolve_with(override_dir: Option<PathBuf>, app_data_dir: Option<&Path>) -> Result<Self, String> {
        if let Some(dir) = override_dir {
            return Ok(Self::from_root(dir));
        }
        let base = app_data_dir
            .ok_or_else(|| "cannot find the user app data folder".to_string())?;
        Ok(Self::from_root(base.join("DunganSoft").join("XGuard")))
    }

    /// Build the paths from a data folder.
    pub fn from_root(root: impl Into<PathBuf>) -> Self {
        let data_dir = root.into();
        Self {
            db_path: data_dir.join("xguard.db"),
            key_path: data_dir.join("xguard.key"),
            log_dir: data_dir.join("logs"),
            data_dir,
        }
    }

    /// Create the data folder and the log folder.
    pub fn ensure(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.log_dir)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_paths_live_under_app_data_dungansoft_xguard() {
        let root = Path::new("C:/Users/me/AppData/Roaming");
        let dirs = AppDirs::resolve_with(None, Some(root)).unwrap();
        assert_eq!(dirs.data_dir, root.join("DunganSoft").join("XGuard"));
        assert_eq!(dirs.db_path, dirs.data_dir.join("xguard.db"));
        assert_eq!(dirs.key_path, dirs.data_dir.join("xguard.key"));
        assert_eq!(dirs.log_dir, dirs.data_dir.join("logs"));
    }

    #[test]
    fn override_path_wins() {
        let temp = std::env::temp_dir().join("xguard-override-test");
        let dirs = AppDirs::resolve_with(Some(temp.clone()), None).unwrap();
        assert_eq!(dirs.data_dir, temp);
        assert_eq!(dirs.db_path, temp.join("xguard.db"));
    }

    #[test]
    fn missing_app_data_folder_is_a_clear_error() {
        let err = AppDirs::resolve_with(None, None).unwrap_err();
        assert!(err.contains("app data"), "unexpected error: {err}");
    }

    #[test]
    fn ensure_creates_data_and_log_folders_under_temp() {
        let root = std::env::temp_dir().join(format!("xguard-appdirs-{}", std::process::id()));
        let dirs = AppDirs::from_root(&root);
        dirs.ensure().unwrap();
        assert!(dirs.data_dir.is_dir());
        assert!(dirs.log_dir.is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }
}
