use serde::{Deserialize, Serialize};

/// Configuration options for creating a native Feather window.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowConfig {
    /// Window title displayed in the title bar and taskbar.
    pub title: String,
    /// Initial client/window width in logical pixels.
    pub width: u32,
    /// Initial client/window height in logical pixels.
    pub height: u32,
    /// Optional minimum width constraint.
    pub min_width: Option<u32>,
    /// Optional minimum height constraint.
    pub min_height: Option<u32>,
    /// Optional initial X screen coordinate (`None` centers or lets OS place).
    pub x: Option<i32>,
    /// Optional initial Y screen coordinate.
    pub y: Option<i32>,
    /// Whether the user can resize the window.
    pub resizable: bool,
    /// Whether to omit the native window frame/title bar.
    pub frameless: bool,
    /// Whether the window is shown immediately upon creation.
    pub visible: bool,
}

impl Default for WindowConfig {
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
            frameless: false,
            visible: true,
        }
    }
}

impl WindowConfig {
    /// Creates a [`WindowConfig`] with a custom title and dimensions.
    pub fn new(title: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            title: title.into(),
            width,
            height,
            ..Self::default()
        }
    }
}
