use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::error::{CoreError, CoreResult};

/// Top-level runtime configuration for a Feather application.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Human-readable application name.
    pub name: String,
    /// Semantic version string.
    pub version: String,
    /// Optional path to the application root directory.
    pub app_dir: Option<PathBuf>,
    /// Security defaults applied to renderer and Node.js bridges.
    pub security: SecurityConfig,
}

impl AppConfig {
    /// Creates an [`AppConfig`] with secure defaults.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: "0.1.0".to_string(),
            app_dir: None,
            security: SecurityConfig::default(),
        }
    }

    /// Validates configuration invariants before runtime startup.
    pub fn validate(&self) -> CoreResult<()> {
        if self.name.trim().is_empty() {
            return Err(CoreError::InvalidConfig(
                "application name cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// Security policy for Feather renderer contexts and Node.js integration.
///
/// Defaults follow least-privilege principles: context isolation and sandboxing
/// are enabled, while direct renderer Node.js integration is disabled.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct SecurityConfig {
    /// Isolates preload/runtime globals from untrusted page scripts.
    pub context_isolation: bool,
    /// Exposes Node.js APIs directly in renderer contexts (discouraged).
    pub node_integration: bool,
    /// Restricts renderer OS privileges where supported by the backend.
    pub sandbox: bool,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            context_isolation: true,
            node_integration: false,
            sandbox: true,
        }
    }
}
