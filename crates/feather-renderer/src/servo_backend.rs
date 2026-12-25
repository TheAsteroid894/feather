use std::rc::Rc;

use dpi::PhysicalSize;
use feather_window::{MouseButtonKind, WindowHandle};
use servo::{
    DeviceIntRect, DeviceIntSize, DevicePoint, EventLoopWaker, InputEvent, Modifiers, MouseButton,
    MouseButtonAction, MouseButtonEvent, MouseMoveEvent, RenderingContext, Servo, ServoBuilder,
    SoftwareRenderingContext, WebView, WebViewBuilder, WebViewDelegate, WebViewPoint, WheelDelta,
    WheelEvent, WheelMode,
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
        let _ = rustls::crypto::ring::default_provider().install_default();

        let waker = Box::new(Win32EventLoopWaker {
            hwnd: window.raw_handle,
        });
        let servo = ServoBuilder::default().event_loop_waker(waker).build();

        let size = PhysicalSize::new(960, 620);
        let rendering_context = Rc::new(
            SoftwareRenderingContext::new(size)
                .map_err(|e| RendererError::InitializationFailed(format!("{e:?}")))?,
        );

        let delegate = Rc::new(FeatherWebViewDelegate {
            hwnd: window.raw_handle,
        });
        let webview = WebViewBuilder::new(&servo, rendering_context.clone())
            .delegate(delegate)
            .build();

        Ok(Box::new(ServoRenderSurface {
            window: *window,
            servo,
            webview,
            rendering_context,
            width: size.width,
            height: size.height,
            bgra_scratch: Vec::new(),
            source: None,
        }))
    }
}

/// Active Servo rendering surface bound to a Win32 [`WindowHandle`].
pub struct ServoRenderSurface {
    window: WindowHandle,
    servo: Servo,
    webview: WebView,
    rendering_context: Rc<SoftwareRenderingContext>,
    width: u32,
    height: u32,
    bgra_scratch: Vec<u8>,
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
            ContentSource::File(path) => url::Url::from_file_path(path)
                .map_err(|_| RendererError::LoadFailed(format!("invalid path: {}", path.display())))?,
            ContentSource::Url(raw) => {
                url::Url::parse(raw).map_err(|e| RendererError::LoadFailed(e.to_string()))?
            }
        };

        self.webview.load(parsed);
        self.source = Some(source);
        self.servo.spin_event_loop();
        Ok(())
    }

    fn resize(&mut self, width: u32, height: u32) -> RendererResult<()> {
        if width > 0 && height > 0 {
            self.width = width;
            self.height = height;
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

        if self.width > 0 && self.height > 0 {
            let rect = DeviceIntRect::from_size(DeviceIntSize::new(
                self.width as i32,
                self.height as i32,
            ));
            if let Some(rgba) = self.rendering_context.read_to_image(rect) {
                #[cfg(target_os = "windows")]
                blit_rgba_to_hwnd(
                    self.window.raw_handle,
                    rgba.width(),
                    rgba.height(),
                    rgba.as_raw(),
                    &mut self.bgra_scratch,
                );
                #[cfg(not(target_os = "windows"))]
                let _ = (&self.window, &rgba, &mut self.bgra_scratch);
            }
        }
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

#[cfg(target_os = "windows")]
fn blit_rgba_to_hwnd(
    raw_hwnd: isize,
    width: u32,
    height: u32,
    rgba: &[u8],
    bgra_scratch: &mut Vec<u8>,
) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, GetDC, ReleaseDC, SRCCOPY,
        StretchDIBits,
    };

    if raw_hwnd == 0 || width == 0 || height == 0 {
        return;
    }

    bgra_scratch.resize(rgba.len(), 0);
    for (dst, src) in bgra_scratch.chunks_exact_mut(4).zip(rgba.chunks_exact(4)) {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = src[3];
    }

    let mut bmi: BITMAPINFO = unsafe { std::mem::zeroed() };
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = width as i32;
    bmi.bmiHeader.biHeight = -(height as i32);
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let hwnd = raw_hwnd as HWND;
    let hdc = unsafe { GetDC(hwnd) };
    if hdc.is_null() {
        return;
    }
    unsafe {
        StretchDIBits(
            hdc,
            0,
            0,
            width as i32,
            height as i32,
            0,
            0,
            width as i32,
            height as i32,
            bgra_scratch.as_ptr().cast(),
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        ReleaseDC(hwnd, hdc);
    }
}
