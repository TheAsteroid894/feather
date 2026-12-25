use std::path::PathBuf;

use feather_core::SecurityConfig;
use feather_window::WindowConfig;
use serde::{Deserialize, Serialize};

/// Electron-compatible `webPreferences` subset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebPreferences {
    pub preload: Option<PathBuf>,
    pub context_isolation: bool,
    pub node_integration: bool,
    pub sandbox: bool,
}

impl Default for WebPreferences {
    fn default() -> Self {
        let defaults = SecurityConfig::default();
        Self {
            preload: None,
            context_isolation: defaults.context_isolation,
            node_integration: defaults.node_integration,
            sandbox: defaults.sandbox,
        }
    }
}

impl From<&WebPreferences> for SecurityConfig {
    fn from(prefs: &WebPreferences) -> Self {
        Self {
            context_isolation: prefs.context_isolation,
            node_integration: prefs.node_integration,
            sandbox: prefs.sandbox,
        }
    }
}

/// Electron-compatible `BrowserWindow` constructor options.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserWindowOptions {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub resizable: bool,
    pub frame: bool,
    pub show: bool,
    pub web_preferences: WebPreferences,
}

impl Default for BrowserWindowOptions {
    fn default() -> Self {
        Self {
            title: "Feather".to_string(),
            width: 1024,
            height: 700,
            min_width: Some(320),
            min_height: Some(240),
            x: None,
            y: None,
            resizable: true,
            frame: true,
            show: true,
            web_preferences: WebPreferences::default(),
        }
    }
}

impl From<&BrowserWindowOptions> for WindowConfig {
    fn from(opts: &BrowserWindowOptions) -> Self {
        Self {
            title: opts.title.clone(),
            width: opts.width,
            height: opts.height,
            min_width: opts.min_width,
            min_height: opts.min_height,
            x: opts.x,
            y: opts.y,
            resizable: opts.resizable,
            frameless: !opts.frame,
            visible: opts.show,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_window_options_map_to_feather_types() {
        let opts = BrowserWindowOptions {
            title: "My Electron App".to_string(),
            frame: false,
            ..Default::default()
        };
        let win_cfg = WindowConfig::from(&opts);
        assert_eq!(win_cfg.title, "My Electron App");
        assert!(win_cfg.frameless);

        let sec_cfg = SecurityConfig::from(&opts.web_preferences);
        assert!(sec_cfg.context_isolation);
        assert!(!sec_cfg.node_integration);
    }
}
