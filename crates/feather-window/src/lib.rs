//! `feather-window` provides native OS window creation, positioning, sizing,
//! and event loop management. On Windows 10/11 it uses direct Win32 APIs via
//! `windows-sys` without any Chromium or WebView2 dependency.

pub mod config;
pub mod error;
pub mod event;
pub mod platform;

pub use config::WindowConfig;
pub use error::{WindowError, WindowResult};
pub use event::{MouseButtonKind, WindowEvent, WindowId};
pub use platform::{NativeWindow, run_event_loop};

/// Lightweight, copyable reference to a native window handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowHandle {
    pub id: WindowId,
    /// Platform-native handle (`HWND` on Windows, `0` if headless/stub).
    pub raw_handle: isize,
}

impl WindowHandle {
    /// Creates a new [`WindowHandle`].
    pub fn new(id: WindowId, raw_handle: isize) -> Self {
        Self { id, raw_handle }
    }
}
