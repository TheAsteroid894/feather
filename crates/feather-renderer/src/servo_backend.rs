use std::num::NonZeroIsize;
use std::rc::Rc;

use dpi::PhysicalSize;
use feather_window::{MouseButtonKind, WindowHandle};
use raw_window_handle::{DisplayHandle, RawWindowHandle, Win32WindowHandle};
use servo::{
    DevicePoint, EventLoopWaker, InputEvent, Modifiers, MouseButton, MouseButtonAction,
    MouseButtonEvent, MouseMoveEvent, RenderingContext, Servo, ServoBuilder, WebView,
    WebViewBuilder, WebViewDelegate, WebViewPoint, WheelDelta, WheelEvent, WheelMode,
    WindowRenderingContext,
};

use crate::traits::{
    ContentSource, EvalResult, InputCommand, RenderSurface, RendererBackend, RendererConfig,
    RendererError, RendererResult,
};

struct Win32EventLoopWaker {
    hwnd: isize,
}

impl EventLoopWaker for Win32EventLoopWaker {
    fn clone_box(&self) -> Box<dyn EventLoopWaker> {
        Box::new(Self { hwnd: self.hwnd })
    }

    fn wake(&self) {
        #[cfg(target_os = "windows")]
        if self.hwnd != 0 {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
            unsafe {
                PostMessageW(self.hwnd as HWND, WM_APP + 1, 0, 0);
            }
        }
    }
}

struct FeatherWebViewDelegate {
    hwnd: isize,
}

impl WebViewDelegate for FeatherWebViewDelegate {
    fn notify_new_frame_ready(&self, webview: WebView) {
        webview.paint();
        #[cfg(target_os = "windows")]
        if self.hwnd != 0 {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::Graphics::Gdi::InvalidateRect;
            unsafe {
                InvalidateRect(self.hwnd as HWND, std::ptr::null(), 0);
            }
        }
    }
}

/// Servo-backed HTML/CSS/JS renderer backend (enabled with `--features servo`).
pub struct ServoBackend;

impl ServoBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ServoBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl RendererBackend for ServoBackend {
    fn name(&self) -> &'static str {
        "servo"
    }

    fn version(&self) -> &'static str {
        "0.9.0"
    }

    fn is_chromium_free(&self) -> bool {
        true
    }

    fn create_surface(
        &mut self,
        window: &WindowHandle,
        _config: RendererConfig,
    ) -> RendererResult<Box<dyn RenderSurface>> {
        eprintln!("[feather-servo] 1/5 initializing rustls + Win32WindowHandle");
        let _ = rustls::crypto::ring::default_provider().install_default();

        let hwnd_nz = NonZeroIsize::new(window.raw_handle).ok_or_else(|| {
            RendererError::InitializationFailed("window handle cannot be null".to_string())
        })?;

        let display_handle = DisplayHandle::windows();
        let mut win32_handle = Win32WindowHandle::new(hwnd_nz);
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
            let hinst = unsafe { GetModuleHandleW(std::ptr::null()) } as isize;
            win32_handle.hinstance = NonZeroIsize::new(hinst);
        }
        let raw_win_handle = RawWindowHandle::Win32(win32_handle);
        let window_handle = unsafe { raw_window_handle::WindowHandle::borrow_raw(raw_win_handle) };

        eprintln!("[feather-servo] 2/5 creating WindowRenderingContext");
        let size = PhysicalSize::new(960, 620);
        let rendering_context = Rc::new(
            WindowRenderingContext::new(display_handle, window_handle, size)
                .map_err(|e| RendererError::InitializationFailed(format!("{e:?}")))?,
        );

        eprintln!("[feather-servo] 3/5 building Servo");
        let waker = Box::new(Win32EventLoopWaker {
            hwnd: window.raw_handle,
        });
        let servo = ServoBuilder::default().event_loop_waker(waker).build();

        eprintln!("[feather-servo] 4/5 building WebView");
        let delegate = Rc::new(FeatherWebViewDelegate {
            hwnd: window.raw_handle,
        });
        let webview = WebViewBuilder::new(&servo, rendering_context.clone())
            .delegate(delegate)
            .build();

        eprintln!("[feather-servo] 5/5 surface ready");

        Ok(Box::new(ServoRenderSurface {
            servo,
            webview,
            rendering_context,
            source: None,
        }))
    }
}

/// Active Servo rendering surface bound directly to a Win32 [`WindowHandle`].
pub struct ServoRenderSurface {
    servo: Servo,
    webview: WebView,
    rendering_context: Rc<WindowRenderingContext>,
    source: Option<ContentSource>,
}

impl RenderSurface for ServoRenderSurface {
    fn load(&mut self, source: ContentSource) -> RendererResult<()> {
        let parsed = match &source {
            ContentSource::Html(html) => {
                let encoded =
                    url::form_urlencoded::byte_serialize(html.as_bytes()).collect::<String>();
                url::Url::parse(&format!("data:text/html;charset=utf-8,{encoded}"))
                    .map_err(|e| RendererError::LoadFailed(e.to_string()))?
            }
            ContentSource::File(path) => url::Url::from_file_path(path).map_err(|_| {
                RendererError::LoadFailed(format!("invalid path: {}", path.display()))
            })?,
            ContentSource::Url(raw) => {
                url::Url::parse(raw).map_err(|e| RendererError::LoadFailed(e.to_string()))?
            }
        };

        eprintln!("[feather-servo] loading URL");
        self.webview.load(parsed);
        self.source = Some(source);
        self.servo.spin_event_loop();
        eprintln!("[feather-servo] URL loaded + spun");
        Ok(())
    }

    fn resize(&mut self, width: u32, height: u32) -> RendererResult<()> {
        if width > 0 && height > 0 {
            let physical = PhysicalSize::new(width, height);
            self.rendering_context.resize(physical);
            self.webview.resize(physical);
            self.servo.spin_event_loop();
        }
        Ok(())
    }

    fn render(&mut self) -> RendererResult<()> {
        self.servo.spin_event_loop();
        self.webview.paint();
        self.rendering_context.present();
        Ok(())
    }

    fn handle_input(&mut self, input: InputCommand) {
        let event = match input {
            InputCommand::MouseMove { x, y } => InputEvent::MouseMove(MouseMoveEvent::new(
                WebViewPoint::Device(DevicePoint::new(x as f32, y as f32)),
            )),
            InputCommand::MouseButton {
                button,
                pressed,
                x,
                y,
            } => {
                let action = if pressed {
                    MouseButtonAction::Down
                } else {
                    MouseButtonAction::Up
                };
                let btn = match button {
                    MouseButtonKind::Left => MouseButton::Primary,
                    MouseButtonKind::Right => MouseButton::Secondary,
                    MouseButtonKind::Middle => MouseButton::Auxiliary,
                };
                InputEvent::MouseButton(MouseButtonEvent::new(
                    action,
                    btn,
                    WebViewPoint::Device(DevicePoint::new(x as f32, y as f32)),
                ))
            }
            InputCommand::Wheel {
                delta_x,
                delta_y,
                x,
                y,
            } => InputEvent::Wheel(WheelEvent::new(
                WheelDelta {
                    x: delta_x as f64,
                    y: delta_y as f64,
                    z: 0.0,
                    mode: WheelMode::DeltaPixel,
                },
                WebViewPoint::Device(DevicePoint::new(x as f32, y as f32)),
                Modifiers::empty(),
            )),
            InputCommand::Char(_) => return,
        };
        self.webview.notify_input_event(event);
        self.servo.spin_event_loop();
    }

    fn eval_js(&mut self, _script: &str) -> RendererResult<EvalResult> {
        Ok(EvalResult::Undefined)
    }

    fn current_source(&self) -> Option<&ContentSource> {
        self.source.as_ref()
    }
}
