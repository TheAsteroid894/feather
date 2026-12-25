//! `feather-electron` maps Electron APIs (`app`, `BrowserWindow`, `ipcMain`,
//! `ipcRenderer`, `dialog`, `Menu`, `Tray`, `Notification`) to Feather's
//! native runtime.
//!
//! Unsupported Chromium-specific APIs are never faked: calling or checking
//! them records explicit [`CompatWarning`] entries via [`CompatibilityTracker`].

pub mod browser_window;
pub mod compat;
pub mod desktop;
pub mod ipc;

pub use browser_window::{BrowserWindowOptions, WebPreferences};
pub use compat::{CompatLevel, CompatWarning, CompatibilityTracker};
pub use desktop::{DialogOptions, MenuItem, NotificationOptions, TrayOptions};
pub use ipc::{IpcBus, IpcMessage};
