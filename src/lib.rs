#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Evolution email client integration component
//!
//! Provides Evolution email client configuration and account management for SigmaOS.

use std::path::PathBuf;

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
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
            config_path: home_dir().join(".config/evolution"),
            mail_path: home_dir().join(".local/share/evolution/mail"),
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
}

/// Check if Evolution is installed
pub fn is_evolution_installed() -> bool {
    std::process::Command::new("evolution")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evolution_config_default() {
        let config = EvolutionConfig::new();
        assert_eq!(config.config_path, home_dir().join(".config/evolution"));
    }
}
