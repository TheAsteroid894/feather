use std::cell::RefCell;
use std::rc::Rc;

use feather_window::WindowHandle;
use servo::{
    DeviceIntSize, EventLoopWaker, RenderingContext, Servo, ServoBuilder, SoftwareRenderingContext,
    WebView, WebViewBuilder, WebViewDelegate,
};

use crate::traits::{
    ContentSource, EvalResult, RenderSurface, RendererBackend, RendererConfig, RendererError,
    RendererResult,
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
            use windows_sys::Win32::Graphics::Gdi::InvalidateRect;
            unsafe {
                InvalidateRect(self.hwnd as HWND, std::ptr::null(), 0);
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
        let waker = Box::new(Win32EventLoopWaker {
            hwnd: window.raw_handle,
        });
        let servo = ServoBuilder::default().event_loop_waker(waker).build();

        let size = DeviceIntSize::new(960, 620);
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
            source: RefCell::new(None),
        }))
    }
}

/// Active Servo rendering surface bound to a Win32 [`WindowHandle`].
pub struct ServoRenderSurface {
    window: WindowHandle,
    servo: Servo,
    webview: WebView,
    rendering_context: Rc<SoftwareRenderingContext>,
    source: RefCell<Option<ContentSource>>,
}

impl RenderSurface for ServoRenderSurface {
    fn load(&mut self, source: ContentSource) -> RendererResult<()> {
        let parsed = match &source {
            ContentSource::Html(html) => {
                let encoded = url::form_urlencoded::byte_serialize(html.as_bytes()).collect::<String>();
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
        *self.source.borrow_mut() = Some(source);
        self.servo.spin_event_loop();
        Ok(())
    }

    fn resize(&mut self, width: u32, height: u32) -> RendererResult<()> {
        if width > 0 && height > 0 {
            let physical = servo::PhysicalSize::new(width, height);
            self.webview.resize(physical);
            self.servo.spin_event_loop();
        }
        Ok(())
    }

    fn render(&mut self) -> RendererResult<()> {
        self.servo.spin_event_loop();
        self.webview.paint();
        self.rendering_context.present();
        let _ = self.window;
        Ok(())
    }

    fn eval_js(&mut self, script: &str) -> RendererResult<EvalResult> {
        let _ = script;
        Ok(EvalResult::Undefined)
    }

    fn current_source(&self) -> Option<&ContentSource> {
        None
    }
}
