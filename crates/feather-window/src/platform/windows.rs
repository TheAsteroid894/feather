use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Once;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{InvalidateRect, ScreenToClient, UpdateWindow, ValidateRect};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CREATESTRUCTW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW,
    DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetClientRect, GetMessageW,
    GetWindowLongPtrW, IDC_ARROW, LoadCursorW, MSG, PostQuitMessage, RegisterClassExW,
    SW_HIDE, SW_SHOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongPtrW,
    SetWindowPos, SetWindowTextW, ShowWindow, TranslateMessage, WM_APP, WM_CHAR, WM_CLOSE,
    WM_DESTROY, WM_DPICHANGED, WM_GETMINMAXINFO, WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEWHEEL, WM_MOUSEMOVE, WM_MOVE, WM_NCCREATE,
    WM_NCDESTROY, WM_PAINT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETFOCUS, WM_SIZE, WNDCLASSEXW,
    WS_MAXIMIZEBOX, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_THICKFRAME,
};

use crate::{
    MouseButtonKind, WindowConfig, WindowError, WindowEvent, WindowHandle, WindowId, WindowResult,
};

/// Custom Win32 message posted by background threads (e.g. Servo `EventLoopWaker`).
pub const WM_FEATHER_WAKE: u32 = WM_APP + 1;

static NEXT_WINDOW_ID: AtomicU64 = AtomicU64::new(1);
static INIT_DPI_AND_CLASS: Once = Once::new();

const CLASS_NAME: &str = "FeatherNativeWindowClass";

struct WindowState {
    id: WindowId,
    min_width: Option<u32>,
    min_height: Option<u32>,
    on_event: Box<dyn FnMut(WindowEvent)>,
}

/// Native Win32 window wrapper.
pub struct NativeWindow {
    id: WindowId,
    hwnd: HWND,
    _state: Box<WindowState>,
}

impl NativeWindow {
    /// Creates and optionally displays a native Win32 window.
    pub fn create(
        config: WindowConfig,
        on_event: impl FnMut(WindowEvent) + 'static,
    ) -> WindowResult<Self> {
        ensure_initialized()?;

        let id = WindowId(NEXT_WINDOW_ID.fetch_add(1, Ordering::Relaxed));
        let mut style = if config.frameless {
            WS_POPUP
        } else {
            WS_OVERLAPPEDWINDOW
        };

        if !config.resizable && !config.frameless {
            style &= !(WS_THICKFRAME | WS_MAXIMIZEBOX);
        }

        let mut rect = RECT {
            left: 0,
            top: 0,
            right: config.width as i32,
            bottom: config.height as i32,
        };
        unsafe {
            AdjustWindowRectEx(&mut rect, style, 0, 0);
        }
        let outer_width = rect.right - rect.left;
        let outer_height = rect.bottom - rect.top;

        let x = config.x.unwrap_or(CW_USEDEFAULT);
        let y = config.y.unwrap_or(CW_USEDEFAULT);

        let mut state = Box::new(WindowState {
            id,
            min_width: config.min_width,
            min_height: config.min_height,
            on_event: Box::new(on_event),
        });

        let class_wide = to_wide(CLASS_NAME);
        let title_wide = to_wide(&config.title);
        let hinstance = unsafe { GetModuleHandleW(null()) };

        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class_wide.as_ptr(),
                title_wide.as_ptr(),
                style,
                x,
                y,
                outer_width,
                outer_height,
                null_mut(),
                null_mut(),
                hinstance,
                (&mut *state as *mut WindowState).cast(),
            )
        };

        if hwnd.is_null() {
            return Err(WindowError::CreationFailed(format!(
                "CreateWindowExW returned null (last error: {})",
                std::io::Error::last_os_error()
            )));
        }

        if config.visible {
            unsafe {
                ShowWindow(hwnd, SW_SHOW);
                UpdateWindow(hwnd);
            }
        }

        (state.on_event)(WindowEvent::Created { id });

        Ok(Self {
            id,
            hwnd,
            _state: state,
        })
    }

    /// Returns the Feather [`WindowId`].
    pub fn id(&self) -> WindowId {
        self.id
    }

    /// Returns a copyable [`WindowHandle`] wrapping the Win32 `HWND`.
    pub fn handle(&self) -> WindowHandle {
        WindowHandle::new(self.id, self.hwnd as isize)
    }

    /// Shows the window.
    pub fn show(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_SHOW);
        }
    }

    /// Hides the window.
    pub fn hide(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    /// Updates the window title bar text.
    pub fn set_title(&self, title: &str) -> WindowResult<()> {
        let wide = to_wide(title);
        let ok = unsafe { SetWindowTextW(self.hwnd, wide.as_ptr()) };
        if ok == 0 {
            return Err(WindowError::OperationFailed(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        Ok(())
    }

    /// Resizes the window's outer dimensions.
    pub fn set_size(&self, width: u32, height: u32) -> WindowResult<()> {
        let ok = unsafe {
            SetWindowPos(
                self.hwnd,
                null_mut(),
                0,
                0,
                width as i32,
                height as i32,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
        if ok == 0 {
            return Err(WindowError::OperationFailed(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        Ok(())
    }

    /// Moves the window to the specified screen coordinates.
    pub fn set_position(&self, x: i32, y: i32) -> WindowResult<()> {
        let ok = unsafe {
            SetWindowPos(
                self.hwnd,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            )
        };
        if ok == 0 {
            return Err(WindowError::OperationFailed(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        Ok(())
    }

    /// Returns the current client area `(width, height)` in pixels.
    pub fn client_size(&self) -> (u32, u32) {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        unsafe {
            GetClientRect(self.hwnd, &mut rect);
        }
        (
            (rect.right - rect.left).max(0) as u32,
            (rect.bottom - rect.top).max(0) as u32,
        )
    }

    /// Marks the window client area as needing a repaint.
    pub fn request_redraw(&self) {
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    /// Destroys the native window.
    pub fn close(&self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

/// Runs the Win32 message loop until `WM_QUIT` is posted.
pub fn run_event_loop() -> WindowResult<()> {
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    loop {
        let ret = unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) };
        if ret == -1 {
            return Err(WindowError::OperationFailed(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        if ret == 0 {
            break;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

fn ensure_initialized() -> WindowResult<()> {
    let mut reg_error: Option<WindowError> = None;
    INIT_DPI_AND_CLASS.call_once(|| {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }

        let class_wide = to_wide(CLASS_NAME);
        let hinstance = unsafe { GetModuleHandleW(null()) };
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0x0020, // CS_OWNDC for OpenGL/GPU rendering contexts
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_wide.as_ptr(),
            hIconSm: null_mut(),
        };

        let atom = unsafe { RegisterClassExW(&wc) };
        if atom == 0 {
            reg_error = Some(WindowError::ClassRegistrationFailed(
                std::io::Error::last_os_error().to_string(),
            ));
        }
    });

    if let Some(err) = reg_error {
        return Err(err);
    }
    Ok(())
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lparam as *const CREATESTRUCTW;
        if !cs.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (*cs).lpCreateParams as isize);
        }
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
    if state_ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let state = &mut *state_ptr;
    let id = state.id;

    match msg {
        WM_SIZE => {
            let width = (lparam & 0xFFFF) as u32;
            let height = ((lparam >> 16) & 0xFFFF) as u32;
            (state.on_event)(WindowEvent::Resized { id, width, height });
            0
        }
        WM_MOVE => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            (state.on_event)(WindowEvent::Moved { id, x, y });
            0
        }
        WM_SETFOCUS => {
            (state.on_event)(WindowEvent::Focused { id, focused: true });
            0
        }
        WM_KILLFOCUS => {
            (state.on_event)(WindowEvent::Focused { id, focused: false });
            0
        }
        WM_DPICHANGED => {
            let dpi = (wparam & 0xFFFF) as u32;
            let scale_factor = dpi as f32 / 96.0;
            (state.on_event)(WindowEvent::DpiChanged {
                id,
                dpi,
                scale_factor,
            });
            0
        }
        WM_GETMINMAXINFO => {
            use windows_sys::Win32::UI::WindowsAndMessaging::MINMAXINFO;
            let info = lparam as *mut MINMAXINFO;
            if !info.is_null() {
                if let Some(min_w) = state.min_width {
                    (*info).ptMinTrackSize.x = min_w as i32;
                }
                if let Some(min_h) = state.min_height {
                    (*info).ptMinTrackSize.y = min_h as i32;
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            (state.on_event)(WindowEvent::MouseMove { id, x, y });
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN
        | WM_MBUTTONUP => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let (button, pressed) = match msg {
                WM_LBUTTONDOWN => (MouseButtonKind::Left, true),
                WM_LBUTTONUP => (MouseButtonKind::Left, false),
                WM_RBUTTONDOWN => (MouseButtonKind::Right, true),
                WM_RBUTTONUP => (MouseButtonKind::Right, false),
                WM_MBUTTONDOWN => (MouseButtonKind::Middle, true),
                _ => (MouseButtonKind::Middle, false),
            };
            (state.on_event)(WindowEvent::MouseButton {
                id,
                button,
                pressed,
                x,
                y,
            });
            0
        }
        WM_MOUSEWHEEL => {
            let mut pt = POINT {
                x: (lparam & 0xFFFF) as i16 as i32,
                y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
            };
            ScreenToClient(hwnd, &mut pt);
            let wheel_delta = ((wparam >> 16) & 0xFFFF) as i16 as f32 / 120.0;
            (state.on_event)(WindowEvent::MouseWheel {
                id,
                delta_x: 0.0,
                delta_y: wheel_delta * 40.0,
                x: pt.x,
                y: pt.y,
            });
            0
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wparam as u32) {
                (state.on_event)(WindowEvent::CharInput { id, ch });
            }
            0
        }
        WM_FEATHER_WAKE => {
            (state.on_event)(WindowEvent::UserWake { id });
            0
        }
        WM_PAINT => {
            (state.on_event)(WindowEvent::Paint { id });
            ValidateRect(hwnd, null());
            0
        }
        WM_CLOSE => {
            (state.on_event)(WindowEvent::CloseRequested { id });
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            (state.on_event)(WindowEvent::Destroyed { id });
            PostQuitMessage(0);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win32_window_creates_and_resizes_cleanly() {
        let mut cfg = WindowConfig::new("Feather Test Window", 640, 480);
        cfg.visible = false;
        let win = NativeWindow::create(cfg, |_| {}).expect("CreateWindowExW should succeed");
        assert_ne!(win.handle().raw_handle, 0);
        win.set_title("Updated Title").expect("SetWindowTextW");
        let (w, h) = win.client_size();
        assert!(w > 0 && h > 0);
        win.close();
    }
}
