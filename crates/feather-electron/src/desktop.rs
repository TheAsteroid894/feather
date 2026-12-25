use serde::{Deserialize, Serialize};

/// Electron-compatible `dialog` options (Phase 3 Win32 Common Item Dialog).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DialogOptions {
    pub title: Option<String>,
    pub default_path: Option<String>,
    pub multi_select: bool,
}

/// Electron-compatible `Menu` item definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItem {
    pub id: Option<String>,
    pub label: String,
    pub enabled: bool,
    pub submenu: Vec<MenuItem>,
}

/// Electron-compatible `Tray` icon configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrayOptions {
    pub tooltip: String,
    pub icon_path: Option<String>,
}

/// Electron-compatible `Notification` payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationOptions {
    pub title: String,
    pub body: String,
    pub silent: bool,
}
