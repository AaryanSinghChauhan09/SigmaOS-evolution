#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Evolution integration component
//!
//! Locates the Evolution mail client (native `evolution` binary or the
//! `org.gnome.Evolution` Flatpak), reports its version, launches it with
//! `mailto:` URIs or folders, and manages the per-user configuration and
//! mail storage directories Evolution uses.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Errors returned by Evolution integration operations.
#[derive(Debug)]
pub enum EvolutionError {
    /// Evolution could not be found on this system.
    NotInstalled,
    /// A filesystem or process operation failed.
    Io(std::io::Error),
}

impl std::fmt::Display for EvolutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => write!(
                f,
                "evolution not installed (looked for 'evolution' on PATH and org.gnome.Evolution flatpak)"
            ),
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for EvolutionError {}

impl From<std::io::Error> for EvolutionError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Result alias for Evolution integration operations.
pub type EvolutionResult<T> = Result<T, EvolutionError>;

fn xdg_dir(env_var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(env_var)
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(fallback)))
        .unwrap_or_else(|| PathBuf::from("/tmp").join(fallback))
}

/// How Evolution is installed on this system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvolutionBackend {
    /// `evolution` resolved on `PATH`.
    Native(PathBuf),
    /// `org.gnome.Evolution` installed as a Flatpak.
    Flatpak,
}

/// Evolution configuration
#[derive(Debug, Clone)]
pub struct EvolutionConfig {
    pub config_path: PathBuf,
    pub mail_path: PathBuf,
}

impl Default for EvolutionConfig {
    fn default() -> Self {
        Self {
            config_path: xdg_dir("XDG_CONFIG_HOME", ".config").join("evolution"),
            mail_path: xdg_dir("XDG_DATA_HOME", ".local/share").join("evolution/mail"),
        }
    }
}

impl EvolutionConfig {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
    pub fn with_mail_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.mail_path = path.into();
        self
    }

    /// Evolution stores per-account data under `<mail_path>/<account>/`.
    /// List account directory names. Missing directory yields empty list.
    pub fn list_accounts(&self) -> EvolutionResult<Vec<String>> {
        let mut out = Vec::new();
        if !self.mail_path.is_dir() {
            return Ok(out);
        }
        for entry in std::fs::read_dir(&self.mail_path)? {
            let path = entry?.path();
            if path.is_dir()
                && let Some(name) = path.file_name().and_then(|n| n.to_str())
            {
                out.push(name.to_owned());
            }
        }
        out.sort();
        Ok(out)
    }
}

/// A located Evolution installation.
#[derive(Debug, Clone)]
pub struct Evolution {
    backend: EvolutionBackend,
}

impl Evolution {
    /// Detect Evolution: `evolution` on PATH, then the
    /// `org.gnome.Evolution` Flatpak.
    pub fn detect() -> EvolutionResult<Self> {
        if let Ok(path) = find_on_path("evolution") {
            return Ok(Self {
                backend: EvolutionBackend::Native(path),
            });
        }
        if flatpak_installed("org.gnome.Evolution") {
            return Ok(Self {
                backend: EvolutionBackend::Flatpak,
            });
        }
        Err(EvolutionError::NotInstalled)
    }

    /// Whether any Evolution installation is present.
    pub fn is_installed() -> bool {
        Self::detect().is_ok()
    }

    /// The resolved backend.
    pub fn backend(&self) -> &EvolutionBackend {
        &self.backend
    }

    /// Query `evolution --version` and return the first non-empty line.
    pub fn version(&self) -> EvolutionResult<String> {
        let output = self.command().arg("--version").output()?;
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_owned)
            .ok_or(EvolutionError::NotInstalled)
    }

    /// Launch Evolution. `uris` may contain `mailto:` links or folder
    /// paths. Returns the child process handle.
    pub fn launch(&self, uris: &[impl AsRef<Path>]) -> EvolutionResult<std::process::Child> {
        let mut cmd = self.command();
        for uri in uris {
            cmd.arg(uri.as_ref());
        }
        Ok(cmd.spawn()?)
    }

    /// Compose a new message via `evolution mailto:<addr>?subject=...`.
    /// The URI is passed through untouched; callers own encoding.
    pub fn compose(&self, mailto_uri: &str) -> EvolutionResult<std::process::Child> {
        Ok(self.command().arg(mailto_uri).spawn()?)
    }

    fn command(&self) -> Command {
        match &self.backend {
            EvolutionBackend::Native(path) => Command::new(path),
            EvolutionBackend::Flatpak => {
                let mut cmd = Command::new("flatpak");
                cmd.args(["run", "org.gnome.Evolution"]);
                cmd
            }
        }
    }
}

fn find_on_path(name: &str) -> std::io::Result<PathBuf> {
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("{name} not found on PATH"),
    ))
}

fn flatpak_installed(app_id: &str) -> bool {
    Command::new("flatpak")
        .args(["info", "--user", app_id])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
        || Command::new("flatpak")
            .args(["info", app_id])
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_default_paths() {
        let config = EvolutionConfig::new();
        assert!(config.config_path.ends_with("evolution"));
        assert!(config.mail_path.ends_with("evolution/mail"));
    }

    #[test]
    fn test_list_accounts_reads_dirs() {
        let tmp = std::env::temp_dir().join(format!("evo-acct-{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("work")).unwrap();
        std::fs::create_dir_all(tmp.join("personal")).unwrap();
        std::fs::write(tmp.join("file.txt"), b"x").unwrap();
        let config = EvolutionConfig::new().with_mail_path(&tmp);
        let accounts = config.list_accounts().unwrap();
        assert_eq!(accounts, vec!["personal".to_string(), "work".to_string()]);
        std::fs::remove_dir_all(&tmp).ok();
    }

    #[test]
    fn test_list_accounts_missing_dir_empty() {
        let config = EvolutionConfig::new().with_mail_path("/nonexistent/evo-mail-xyz");
        assert!(config.list_accounts().unwrap().is_empty());
    }

    #[test]
    fn test_builder_methods() {
        let config = EvolutionConfig::new()
            .with_config_path("/a")
            .with_mail_path("/b");
        assert_eq!(config.config_path, PathBuf::from("/a"));
        assert_eq!(config.mail_path, PathBuf::from("/b"));
    }
}
