use std::path::PathBuf;

use feather_window::{MouseButtonKind, WindowHandle};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Result type for `feather-renderer` operations.
pub type RendererResult<T> = Result<T, RendererError>;

/// Errors produced by a renderer backend or surface.
#[derive(Debug, Error)]
pub enum RendererError {
    #[error("renderer initialization failed: {0}")]
    InitializationFailed(String),

    #[error("failed to load content: {0}")]
    LoadFailed(String),

    #[error("JavaScript execution failed: {0}")]
    ScriptError(String),

    #[error("unsupported renderer capability: {0}")]
    Unsupported(&'static str),
}

/// Content that can be loaded into a [`RenderSurface`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContentSource {
    /// Raw HTML document string.
    Html(String),
    /// Path to a local HTML file on disk.
    File(PathBuf),
    /// HTTP, HTTPS, or custom `feather://` URL.
    Url(String),
}

/// Per-surface renderer configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RendererConfig {
    pub javascript_enabled: bool,
    pub devtools_enabled: bool,
    pub transparent: bool,
    pub user_agent: Option<String>,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self {
            javascript_enabled: true,
            devtools_enabled: false,
            transparent: false,
            user_agent: Some("Feather/0.1 (Chromium-free)".to_string()),
        }
    }
}

/// Result returned from evaluating JavaScript inside a surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EvalResult {
    Undefined,
    String(String),
    Json(serde_json::Value),
}

/// Pluggable rendering engine factory (e.g., Servo in Phase 2, NativeSurface in Phase 1).
pub trait RendererBackend: Send {
    /// Human-readable backend name.
    fn name(&self) -> &'static str;

    /// Backend version string.
    fn version(&self) -> &'static str;

    /// Confirms this backend does not embed Chromium or WebView2.
    fn is_chromium_free(&self) -> bool;

    /// Attaches a new rendering surface to an existing native window.
    fn create_surface(
        &mut self,
        window: &WindowHandle,
        config: RendererConfig,
    ) -> RendererResult<Box<dyn RenderSurface>>;
}

/// Input events forwarded from the native window to a [`RenderSurface`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputCommand {
    MouseMove { x: i32, y: i32 },
    MouseButton {
        button: MouseButtonKind,
        pressed: bool,
        x: i32,
        y: i32,
    },
    Wheel {
        delta_x: f32,
        delta_y: f32,
        x: i32,
        y: i32,
    },
    Char(char),
}

/// Active rendering surface bound to a single Feather window.
pub trait RenderSurface {
    /// Loads HTML, a local file, or a URL into the surface.
    fn load(&mut self, source: ContentSource) -> RendererResult<()>;

    /// Notifies the surface that the host window client area resized.
    fn resize(&mut self, width: u32, height: u32) -> RendererResult<()>;

    /// Renders the current frame to the host window.
    fn render(&mut self) -> RendererResult<()>;

    /// Forwards a pointer, scroll, or character input event to the surface.
    fn handle_input(&mut self, _input: InputCommand) {}

    /// Evaluates a JavaScript snippet inside the surface context.
    fn eval_js(&mut self, script: &str) -> RendererResult<EvalResult>;

    /// Returns the currently loaded [`ContentSource`], if any.
    fn current_source(&self) -> Option<&ContentSource>;
}
