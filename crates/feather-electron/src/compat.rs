use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// Support level of an Electron or Chromium API in Feather.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompatLevel {
    Supported,
    Partial,
    Unsupported,
}

/// Diagnostic warning emitted when an unsupported or partial API is accessed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatWarning {
    pub api: String,
    pub level: CompatLevel,
    pub message: String,
}

/// Records compatibility warnings instead of silently no-oping Chromium APIs.
#[derive(Debug, Default)]
pub struct CompatibilityTracker {
    warnings: Mutex<Vec<CompatWarning>>,
}

impl CompatibilityTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluates a known Electron/Chromium API name and records a warning if needed.
    pub fn check_api(&self, api: &str) -> CompatLevel {
        match api {
            "app" | "BrowserWindow" | "ipcMain" | "ipcRenderer" => CompatLevel::Supported,
            "dialog" | "Menu" | "Tray" | "Notification" | "contextBridge" => CompatLevel::Partial,
            "webContents.debugger" | "crashReporter" | "netLog" | "desktopCapturer" => {
                self.warn(
                    api,
                    CompatLevel::Unsupported,
                    "Chromium-specific API is not supported by Feather",
                );
                CompatLevel::Unsupported
            }
            _ => {
                self.warn(
                    api,
                    CompatLevel::Unsupported,
                    "API is not yet mapped in Feather",
                );
                CompatLevel::Unsupported
            }
        }
    }

    pub fn warn(&self, api: impl Into<String>, level: CompatLevel, message: impl Into<String>) {
        let warning = CompatWarning {
            api: api.into(),
            level,
            message: message.into(),
        };
        log::warn!("[compat:{:?}] {}: {}", warning.level, warning.api, warning.message);
        if let Ok(mut guard) = self.warnings.lock() {
            guard.push(warning);
        }
    }

    pub fn warnings(&self) -> Vec<CompatWarning> {
        self.warnings.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_chromium_apis_record_explicit_warnings() {
        let tracker = CompatibilityTracker::new();
        assert_eq!(tracker.check_api("BrowserWindow"), CompatLevel::Supported);
        assert_eq!(
            tracker.check_api("webContents.debugger"),
            CompatLevel::Unsupported
        );
        assert_eq!(tracker.warnings().len(), 1);
    }
}
