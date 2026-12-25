#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub use windows::{NativeWindow, run_event_loop};

#[cfg(not(target_os = "windows"))]
mod unsupported {
    use crate::{WindowConfig, WindowError, WindowEvent, WindowHandle, WindowId, WindowResult};

    /// Placeholder window type for non-Windows targets (Linux/macOS planned).
    pub struct NativeWindow;

    impl NativeWindow {
        pub fn create(
            _config: WindowConfig,
            _on_event: impl FnMut(WindowEvent) + 'static,
        ) -> WindowResult<Self> {
            Err(WindowError::UnsupportedPlatform(
                "feather-window currently targets Windows 10/11; Linux and macOS are planned",
            ))
        }

        pub fn id(&self) -> WindowId {
            WindowId(0)
        }

        pub fn handle(&self) -> WindowHandle {
            WindowHandle::new(WindowId(0), 0)
        }
    }

    pub fn run_event_loop() -> WindowResult<()> {
        Err(WindowError::UnsupportedPlatform(
            "feather-window currently targets Windows 10/11; Linux and macOS are planned",
        ))
    }
}

#[cfg(not(target_os = "windows"))]
pub use unsupported::{NativeWindow, run_event_loop};
