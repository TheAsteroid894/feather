use feather_window::WindowHandle;

use crate::traits::{
    ContentSource, EvalResult, RenderSurface, RendererBackend, RendererConfig, RendererError,
    RendererResult,
};

/// Phase 1 zero-dependency native surface backend.
///
/// Renders a native Win32 GDI diagnostic/welcome surface on Windows so the
/// Feather runtime, window lifecycle, and IPC can be exercised before Servo
/// integration in Phase 2.
#[derive(Debug, Default)]
pub struct NativeSurfaceBackend;

impl NativeSurfaceBackend {
    pub fn new() -> Self {
        Self
    }
}

impl RendererBackend for NativeSurfaceBackend {
    fn name(&self) -> &'static str {
        "feather-native-surface"
    }

    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    fn is_chromium_free(&self) -> bool {
        true
    }

    fn create_surface(
        &mut self,
        window: &WindowHandle,
        config: RendererConfig,
    ) -> RendererResult<Box<dyn RenderSurface>> {
        Ok(Box::new(NativeRenderSurface {
            window: *window,
            config,
            width: 1024,
            height: 700,
            source: None,
        }))
    }
}

/// Active Phase 1 native surface bound to a [`WindowHandle`].
pub struct NativeRenderSurface {
    window: WindowHandle,
    config: RendererConfig,
    width: u32,
    height: u32,
    source: Option<ContentSource>,
}

impl RenderSurface for NativeRenderSurface {
    fn load(&mut self, source: ContentSource) -> RendererResult<()> {
        if let ContentSource::File(path) = &source {
            if !path.exists() {
                return Err(RendererError::LoadFailed(format!(
                    "HTML file does not exist: {}",
                    path.display()
                )));
            }
        }
        self.source = Some(source);
        self.render()
    }

    fn resize(&mut self, width: u32, height: u32) -> RendererResult<()> {
        self.width = width;
        self.height = height;
        Ok(())
    }

    fn render(&mut self) -> RendererResult<()> {
        #[cfg(target_os = "windows")]
        {
            paint_win32_surface(self.window.raw_handle, self.width, self.height, self.source.as_ref());
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (&self.window, &self.config);
        }
        Ok(())
    }

    fn eval_js(&mut self, _script: &str) -> RendererResult<EvalResult> {
        if !self.config.javascript_enabled {
            return Err(RendererError::ScriptError(
                "JavaScript is disabled for this surface".to_string(),
            ));
        }
        Err(RendererError::Unsupported(
            "JavaScript execution requires Phase 2 Servo/JS engine integration",
        ))
    }

    fn current_source(&self) -> Option<&ContentSource> {
        self.source.as_ref()
    }
}

#[cfg(target_os = "windows")]
fn paint_win32_surface(
    raw_hwnd: isize,
    width: u32,
    height: u32,
    source: Option<&ContentSource>,
) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateFontW, CreateSolidBrush, DT_LEFT, DT_WORDBREAK, DeleteObject, DrawTextW, FillRect,
        GetDC, ReleaseDC, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
    };

    if raw_hwnd == 0 || width == 0 || height == 0 {
        return;
    }

    let hwnd = raw_hwnd as HWND;
    let hdc = unsafe { GetDC(hwnd) };
    if hdc.is_null() {
        return;
    }

    let bg_rect = RECT {
        left: 0,
        top: 0,
        right: width as i32,
        bottom: height as i32,
    };

    unsafe {
        // Dark slate background (#12151C -> COLORREF 0x001C1512)
        let bg_brush = CreateSolidBrush(0x001C_1512);
        FillRect(hdc, &bg_rect, bg_brush);
        DeleteObject(bg_brush);

        // Top accent bar (#38BDF8 -> COLORREF 0x00F8BD38)
        let accent_rect = RECT {
            left: 0,
            top: 0,
            right: width as i32,
            bottom: 4,
        };
        let accent_brush = CreateSolidBrush(0x00F8_BD38);
        FillRect(hdc, &accent_rect, accent_brush);
        DeleteObject(accent_brush);

        SetBkMode(hdc, TRANSPARENT as i32);

        let font_name: Vec<u16> = OsStr::new("Segoe UI").encode_wide().chain(Some(0)).collect();
        let title_font = CreateFontW(
            30,
            0,
            0,
            0,
            600,
            0,
            0,
            0,
            0,
            0,
            0,
            5,
            0,
            font_name.as_ptr(),
        );
        let body_font = CreateFontW(
            18,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            0,
            0,
            0,
            5,
            0,
            font_name.as_ptr(),
        );

        let old_font = SelectObject(hdc, title_font);
        SetTextColor(hdc, 0x00FA_F4F0);
        let mut title_rect = RECT {
            left: 40,
            top: 36,
            right: (width as i32 - 40).max(100),
            bottom: 90,
        };
        let mut title_wide: Vec<u16> = OsStr::new("Feather Runtime (Phase 1)")
            .encode_wide()
            .collect();
        DrawTextW(
            hdc,
            title_wide.as_mut_ptr(),
            title_wide.len() as i32,
            &mut title_rect,
            DT_LEFT,
        );

        SelectObject(hdc, body_font);
        SetTextColor(hdc, 0x00C8_B8A8);
        let source_desc = match source {
            Some(ContentSource::Html(html)) => {
                format!("Loaded inline HTML ({} bytes)", html.len())
            }
            Some(ContentSource::File(path)) => format!("Loaded file: {}", path.display()),
            Some(ContentSource::Url(url)) => format!("Loaded URL: {url}"),
            None => "No content loaded".to_string(),
        };
        let body_text = format!(
            "Native Win32 window active ({width}x{height} px)\n\
             Renderer: feather-native-surface (Chromium-free, no WebView2)\n\
             {source_desc}\n\n\
             Ready for Phase 2 Servo HTML/CSS/JS integration."
        );
        let mut body_wide: Vec<u16> = OsStr::new(&body_text).encode_wide().collect();
        let mut body_rect = RECT {
            left: 40,
            top: 96,
            right: (width as i32 - 40).max(100),
            bottom: (height as i32 - 40).max(140),
        };
        DrawTextW(
            hdc,
            body_wide.as_mut_ptr(),
            body_wide.len() as i32,
            &mut body_rect,
            DT_LEFT | DT_WORDBREAK,
        );

        SelectObject(hdc, old_font);
        DeleteObject(title_font);
        DeleteObject(body_font);
        ReleaseDC(hwnd, hdc);
    }
    let _ = null_mut::<std::ffi::c_void>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_backend_reports_chromium_free() {
        let mut backend = NativeSurfaceBackend::new();
        assert!(backend.is_chromium_free());
        assert_eq!(backend.name(), "feather-native-surface");

        let handle = WindowHandle::new(feather_window::WindowId(1), 0);
        let mut surface = backend
            .create_surface(&handle, RendererConfig::default())
            .expect("surface creation");

        surface
            .load(ContentSource::Html("<h1>Hello Feather</h1>".to_string()))
            .expect("load html");
        assert!(surface.current_source().is_some());

        let err = surface.eval_js("1 + 1").unwrap_err();
        assert!(matches!(err, RendererError::Unsupported(_)));
    }
}
