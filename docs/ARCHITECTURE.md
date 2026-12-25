# Feather Architecture & Technology Evaluation

This document records the key architectural decisions and trade-offs made for Feather before integrating heavy external engines.

---

## 1. HTML / CSS Rendering Engine (`feather-renderer`)

| Engine | License | Maintenance | Windows Support | Binary / Redistribution | Verdict |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Servo** | MPL-2.0 (Open Source) | Active (Linux Foundation / Igalia) | First-class 64-bit MSVC | Pure Rust + SpiderMonkey/GStreamer deps | **Primary Phase 2 Target** |
| **Ultralight** | Proprietary Core + LGPL/BSD parts | Active | Windows x64 DLLs | Free tier caps at 60 FPS, disables JS JIT & media, <$100k revenue | Optional commercial backend only |
| **Sciter** | Proprietary (`sciter.dll` free for non-commercial/dynamic) | Active | Windows DLL | Closed source, custom JS/CSS dialect | Rejected as primary (poor Electron parity & closed core) |
| **WebView2 / CEF** | Proprietary / BSD (Chromium) | Active | Windows | Bundles/uses Chromium | **Explicitly Forbidden** |

### Trade-off & Mitigation
Servo's embedding API is still evolving and brings heavy build dependencies (SpiderMonkey, GStreamer). To avoid coupling the entire runtime to Servo's API churn during Phase 1, `feather-renderer` defines a minimal, engine-agnostic trait boundary (`RendererBackend`, `RenderSurface`, `RendererConfig`). Phase 1 ships with a zero-dependency `NativeSurfaceBackend` (Win32 GDI/software framebuffer) so windowing, lifecycle, and IPC can be built and tested immediately.

---

## 2. JavaScript Engine & Node.js Integration (`feather-node`)

Electron runs V8 + Node.js in the same process model, which drives high baseline RAM (100–300 MB+ for "Hello World").

| Approach | Memory Overhead | npm / Native Addon Parity | Build Complexity |
| :--- | :--- | :--- | :--- |
| **Embedded `rusty_v8` / `libnode`** | High (25–45 MB+ binary, V8 heap) | Full | Very High (GN/Ninja C++ builds) |
| **`rquickjs` (QuickJS-NG) + Rust Node shims** | Very Low (< 5 MB) | Partial (pure JS npm packages; no N-API C++ addons) | Low (small C lib) |
| **On-demand Node.js Sidecar (`node.exe` IPC)** | Low when idle; isolated | Full Node.js + npm + N-API | Low (uses system/bundled Node) |

### Trade-off & Mitigation
`feather-node` defines a clean `NodeHost` trait and security policy (`NodeIntegrationPolicy`). In Phase 3, Feather can support both:
1. A lightweight in-process JS/TS shim layer (via `rquickjs` or the renderer's JS engine) for simple apps.
2. An optional managed Node.js worker bridge over Windows Named Pipes for apps requiring full `npm` / native N-API compatibility.

---

## 3. Native Windowing (`feather-window`)

- **Chosen:** Direct Win32 bindings via `windows-sys` (`0.59`).
- **Why not `winit`?** `winit` abstracts away HWND-level features needed for Electron `BrowserWindow` parity: native Win32 menus (`HMENU`), system tray (`Shell_NotifyIconW`), dark-mode titlebars (`DwmSetWindowAttribute`), custom frameless hit-testing (`WM_NCHITTEST`), and embedding native child HWNDs/surfaces.
- **Cross-platform path:** `feather-window` exposes a platform-agnostic `WindowHandle`, `WindowConfig`, and `WindowEvent` enum, isolating Win32 code inside `src/platform/windows.rs`. Linux (X11/Wayland) and macOS (Cocoa) backends can be added behind `#[cfg(target_os = ...)]` without changing `feather-core` or `feather-electron`.

---

## 4. Electron Compatibility & Honesty (`feather-electron`)

Electron exposes hundreds of Chromium-specific APIs (`webContents.debugger`, `crashReporter`, `netLog`, Pepper/PPAPI, Widevine DRM, Chrome extensions). Feather **never** silently no-ops unsupported APIs:
- `CompatibilityReport` and `CompatWarning` log structured diagnostics whenever an app invokes a partial or unsupported Electron/Chromium API.
- `feather-cli` will scan `package.json` and JS/TS imports in Phase 4 to generate a pre-flight compatibility report before running an Electron app.
