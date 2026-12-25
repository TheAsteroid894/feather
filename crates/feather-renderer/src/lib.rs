//! `feather-renderer` defines the engine-agnostic rendering and JavaScript
//! execution traits for Feather.
//!
//! - Default (`NativeSurfaceBackend`): zero-dependency native Win32 GDI surface.
//! - `servo` feature (`ServoBackend`): full HTML/CSS/JS rendering via Servo 0.9.0
//!   (requires Windows MSVC + C++ Build Tools / LLVM / CMake; see `.github/workflows/build-servo-windows.yml`).

pub mod native_surface;
#[cfg(feature = "servo")]
pub mod servo_backend;
pub mod traits;

pub use native_surface::{NativeRenderSurface, NativeSurfaceBackend};
#[cfg(feature = "servo")]
pub use servo_backend::{ServoBackend, ServoRenderSurface};
pub use traits::{
    ContentSource, EvalResult, InputCommand, RenderSurface, RendererBackend, RendererConfig,
    RendererError, RendererResult,
};
