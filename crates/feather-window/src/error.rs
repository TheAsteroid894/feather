use thiserror::Error;

/// Result type for `feather-window` operations.
pub type WindowResult<T> = Result<T, WindowError>;

/// Errors produced by `feather-window`.
#[derive(Debug, Error)]
pub enum WindowError {
    #[error("failed to register window class: {0}")]
    ClassRegistrationFailed(String),

    #[error("failed to create native window: {0}")]
    CreationFailed(String),

    #[error("window operation failed: {0}")]
    OperationFailed(String),

    #[error("platform not yet supported: {0}")]
    UnsupportedPlatform(&'static str),
}
