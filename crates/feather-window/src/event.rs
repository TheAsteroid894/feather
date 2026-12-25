/// Unique identifier for a Feather window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// Events emitted by a native window.
#[derive(Debug, Clone, PartialEq)]
pub enum WindowEvent {
    Created { id: WindowId },
    Resized { id: WindowId, width: u32, height: u32 },
    Moved { id: WindowId, x: i32, y: i32 },
    Focused { id: WindowId, focused: bool },
    DpiChanged { id: WindowId, dpi: u32, scale_factor: f32 },
    Paint { id: WindowId },
    CloseRequested { id: WindowId },
    Destroyed { id: WindowId },
}
