use thiserror::Error;

use crate::lifecycle::AppState;

/// Result type for `feather-core` operations.
pub type CoreResult<T> = Result<T, CoreError>;

/// Errors produced by `feather-core`.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("invalid application configuration: {0}")]
    InvalidConfig(String),

    #[error("invalid lifecycle transition from {from:?} to {to:?}")]
    InvalidLifecycleTransition { from: AppState, to: AppState },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
